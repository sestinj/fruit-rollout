//! Overlayfs backend: Copy-on-Write filesystem for near-zero-cost environment forking.
//!
//! ## How overlayfs works
//!
//! Overlayfs is a union filesystem in the Linux kernel. It presents a merged view
//! of multiple directory layers:
//!
//! ```text
//! merged/      ← process sees this (combined view)
//!   lower/     ← read-only base layer (shared across all rollouts)
//!   upper/     ← writable layer (per-rollout, catches modifications)
//!   work/      ← kernel bookkeeping (required by overlayfs)
//! ```
//!
//! - **Reads** check upper first, then lower. No copy unless the file was modified.
//! - **Writes** to files from lower trigger a "copy-up": the file is copied to upper,
//!   then the write is applied to the upper copy. Lower is never touched.
//! - **New files** go directly to upper.
//!
//! ## Why this is fast
//!
//! The `mount()` syscall for overlayfs is metadata-only — it doesn't copy any files.
//! A 500MB `node_modules/` in lower is instantly available in merged without any I/O.
//! Only files the agent actually modifies get copied to upper (typically 3-10 files).
//!
//! ## How we use it
//!
//! First run (cache miss): full setup via baseline, then cache the result as a lower layer.
//! Subsequent runs (cache hit): mount a new overlay with the cached lower + fresh upper.
//! Each rollout gets an isolated writable view for the cost of one mount() call.

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Instant;

use super::baseline::{self, BaselineBackend};
use super::{Backend, Environment};
use crate::measure;
use crate::trace::{EnvironmentSpec, PhaseResult, Step, StepResult};

pub struct OverlayfsBackend {
    /// Top-level directory holding all our overlayfs state.
    state_dir: PathBuf,
    /// Maps environment spec hash -> cached lower layer path.
    cache: Mutex<HashMap<String, PathBuf>>,
    /// Counter for generating unique overlay mount dirs.
    counter: Mutex<u64>,
}

struct OverlayEnv {
    work_dir: PathBuf,
    /// The mount point — we need to unmount on drop.
    mount_point: PathBuf,
    /// Keep the per-rollout dirs alive.
    _rollout_dir: PathBuf,
}

impl Environment for OverlayEnv {
    fn work_dir(&self) -> &Path {
        &self.work_dir
    }
}

impl Drop for OverlayEnv {
    fn drop(&mut self) {
        // Unmount the overlay. If this fails, the OS will clean up eventually.
        Command::new("umount")
            .arg(&self.mount_point)
            .output()
            .ok();
    }
}

impl OverlayfsBackend {
    pub fn new() -> Result<Self> {
        let state_dir = tempfile::tempdir()
            .context("creating overlayfs state dir")?
            .keep();
        std::fs::create_dir_all(state_dir.join("layers"))?;
        std::fs::create_dir_all(state_dir.join("rollouts"))?;
        Ok(OverlayfsBackend {
            state_dir,
            cache: Mutex::new(HashMap::new()),
            counter: Mutex::new(0),
        })
    }

    fn spec_hash(spec: &EnvironmentSpec) -> String {
        let mut hasher = Sha256::new();
        let serialized = serde_json::to_string(spec).unwrap_or_default();
        hasher.update(serialized.as_bytes());
        hex::encode(hasher.finalize())
    }

    fn next_id(&self) -> u64 {
        let mut counter = self.counter.lock().unwrap();
        let id = *counter;
        *counter += 1;
        id
    }
}

impl Drop for OverlayfsBackend {
    fn drop(&mut self) {
        // Clean up all state. Unmounts should have happened via OverlayEnv::drop.
        std::fs::remove_dir_all(&self.state_dir).ok();
    }
}

impl Backend for OverlayfsBackend {
    fn name(&self) -> &str {
        "overlayfs"
    }

    fn setup(&self, spec: &EnvironmentSpec) -> Result<(Box<dyn Environment>, PhaseResult)> {
        let hash = Self::spec_hash(spec);

        let cache = self.cache.lock().unwrap();
        let cached_lower = cache.get(&hash).cloned();
        drop(cache);

        if let Some(lower_dir) = cached_lower {
            // Cache HIT: mount a new overlay with the cached lower layer.
            //
            // This is where overlayfs shines. Instead of copying 100+ files,
            // we just call mount() — a single syscall that sets up a merged view.
            // The lower layer (potentially hundreds of MB) is shared read-only.
            // Only files the agent modifies will be copied to upper.
            let start = Instant::now();
            let measure_start = measure::snapshot()?;

            let id = self.next_id();
            let rollout_dir = self.state_dir.join("rollouts").join(format!("r{}", id));
            let upper = rollout_dir.join("upper");
            let work = rollout_dir.join("work");
            let merged = rollout_dir.join("merged");

            std::fs::create_dir_all(&upper)?;
            std::fs::create_dir_all(&work)?;
            std::fs::create_dir_all(&merged)?;

            // The actual overlayfs mount. This is the key operation:
            //   lowerdir = read-only base (shared)
            //   upperdir = writable layer (per-rollout)
            //   workdir  = kernel scratch space
            let mount_opts = format!(
                "lowerdir={},upperdir={},workdir={}",
                lower_dir.display(),
                upper.display(),
                work.display()
            );

            let status = Command::new("mount")
                .args(["-t", "overlay", "overlay", "-o", &mount_opts])
                .arg(&merged)
                .status()
                .context("mounting overlayfs")?;

            if !status.success() {
                anyhow::bail!("overlayfs mount failed (exit {})", status.code().unwrap_or(-1));
            }

            let measure_end = measure::snapshot()?;
            let phase_result = measure::diff(&measure_start, &measure_end, start.elapsed());

            eprintln!(
                "  [overlayfs] cache HIT (hash: {}...) — mounted overlay in {}ms",
                &hash[..12],
                phase_result.wall_time_ms
            );

            Ok((
                Box::new(OverlayEnv {
                    work_dir: merged.clone(),
                    mount_point: merged,
                    _rollout_dir: rollout_dir,
                }),
                phase_result,
            ))
        } else {
            // Cache MISS: do full setup, then save the result as a lower layer.
            let baseline = BaselineBackend;
            let (env, phase_result) = baseline.setup(spec)?;

            // Copy the post-setup state into a permanent lower layer directory.
            let layer_dir = self.state_dir.join("layers").join(&hash);
            std::fs::create_dir_all(&layer_dir)?;
            baseline::copy_dir_recursive(env.work_dir(), &layer_dir)
                .context("caching lower layer")?;

            let mut cache = self.cache.lock().unwrap();
            cache.insert(hash.clone(), layer_dir);

            eprintln!(
                "  [overlayfs] cache MISS (hash: {}...) — full setup in {}ms, layer cached",
                &hash[..12],
                phase_result.wall_time_ms
            );

            // First rollout uses the baseline env directly (it's already set up).
            Ok((env, phase_result))
        }
    }

    fn execute_step(
        &self,
        env: &dyn Environment,
        index: usize,
        step: &Step,
    ) -> Result<StepResult> {
        // Execution is identical to baseline — the optimization is entirely in setup.
        let baseline = BaselineBackend;
        baseline.execute_step(env, index, step)
    }
}
