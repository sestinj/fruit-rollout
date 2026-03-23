//! Hardlink backend: fast environment copy using filesystem hardlinks.
//!
//! ## How hardlinks work
//!
//! A hardlink is a directory entry pointing to an existing inode (file data on disk).
//! Unlike a regular copy, no file data is duplicated — just a new name is created
//! pointing to the same bytes.
//!
//! ```text
//! Regular copy: read 4KB from A → write 4KB to B → 8KB total on disk
//! Hardlink:     create dir entry B → points to same inode as A → 4KB total
//! ```
//!
//! The I/O cost of hardlinking 10,000 files is roughly the same as creating 10,000
//! empty files — just directory entry writes, no data movement.
//!
//! ## Tradeoff vs overlayfs
//!
//! Hardlinks have NO copy-on-write semantics. If the agent writes to a hardlinked
//! file, it modifies the original data — corrupting the cache. Overlayfs handles
//! this transparently via copy-up.
//!
//! We mitigate this by treating the cache as disposable: if we detect corruption
//! (or just don't care about cache durability), we rebuild on next miss.
//!
//! In practice, hardlinks are useful for:
//! - Environments where most files are read-only (node_modules/, .git/)
//! - Quick benchmarking when overlayfs isn't available (macOS, unprivileged containers)
//! - Understanding WHY overlayfs exists (it solves the write-sharing problem)

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use super::baseline::{self, BaselineBackend};
use super::{Backend, Environment};
use crate::measure;
use crate::trace::{EnvironmentSpec, PhaseResult, Step, StepResult};

pub struct HardlinkBackend {
    cache_dir: PathBuf,
    cache: Mutex<HashMap<String, PathBuf>>,
}

struct HardlinkEnv {
    work_dir: PathBuf,
    _temp_dir: tempfile::TempDir,
}

impl Environment for HardlinkEnv {
    fn work_dir(&self) -> &Path {
        &self.work_dir
    }
}

impl HardlinkBackend {
    pub fn new() -> Result<Self> {
        let cache_dir = tempfile::tempdir()
            .context("creating hardlink cache dir")?
            .keep();
        Ok(HardlinkBackend {
            cache_dir,
            cache: Mutex::new(HashMap::new()),
        })
    }

    fn spec_hash(spec: &EnvironmentSpec) -> String {
        let mut hasher = Sha256::new();
        let serialized = serde_json::to_string(spec).unwrap_or_default();
        hasher.update(serialized.as_bytes());
        hex::encode(hasher.finalize())
    }
}

impl Drop for HardlinkBackend {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.cache_dir).ok();
    }
}

impl Backend for HardlinkBackend {
    fn name(&self) -> &str {
        "hardlink"
    }

    fn setup(&self, spec: &EnvironmentSpec) -> Result<(Box<dyn Environment>, PhaseResult)> {
        let hash = Self::spec_hash(spec);

        let cache = self.cache.lock().unwrap();
        let cached_path = cache.get(&hash).cloned();
        drop(cache);

        if let Some(cached_dir) = cached_path {
            // Cache HIT: hardlink all files from cache instead of copying data.
            //
            // This is dramatically faster than a full copy for large directories
            // because no file data is read or written — only directory entries
            // are created. For a 500MB node_modules/ with 30,000 files, this
            // takes ~100ms instead of ~5s for a full copy.
            let start = Instant::now();
            let measure_start = measure::snapshot()?;

            let temp_dir = tempfile::tempdir().context("creating temp dir for hardlink env")?;
            let work_dir = temp_dir.path().to_path_buf();

            hardlink_dir_recursive(&cached_dir, &work_dir)
                .context("hardlinking from cache")?;

            let measure_end = measure::snapshot()?;
            let phase_result = measure::diff(&measure_start, &measure_end, start.elapsed());

            eprintln!(
                "  [hardlink] cache HIT (hash: {}...) — hardlinked in {}ms",
                &hash[..12],
                phase_result.wall_time_ms
            );

            Ok((
                Box::new(HardlinkEnv {
                    work_dir,
                    _temp_dir: temp_dir,
                }),
                phase_result,
            ))
        } else {
            // Cache MISS: full setup, then cache the result.
            let baseline = BaselineBackend;
            let (env, phase_result) = baseline.setup(spec)?;

            let cache_entry = self.cache_dir.join(&hash);
            std::fs::create_dir_all(&cache_entry)?;
            baseline::copy_dir_recursive(env.work_dir(), &cache_entry)
                .context("caching for hardlink")?;

            let mut cache = self.cache.lock().unwrap();
            cache.insert(hash.clone(), cache_entry);

            eprintln!(
                "  [hardlink] cache MISS (hash: {}...) — full setup in {}ms, now cached",
                &hash[..12],
                phase_result.wall_time_ms
            );

            Ok((env, phase_result))
        }
    }

    fn execute_step(
        &self,
        env: &dyn Environment,
        index: usize,
        step: &Step,
    ) -> Result<StepResult> {
        let baseline = BaselineBackend;
        baseline.execute_step(env, index, step)
    }
}

/// Recursively hardlink all files from src to dst. Directories are created (not linked).
///
/// Key difference from copy: `std::fs::hard_link` vs `std::fs::copy`.
/// hard_link creates a new directory entry pointing to the same inode — no data I/O.
/// Directories can't be hardlinked (kernel limitation), so we create those normally.
fn hardlink_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    for entry in
        std::fs::read_dir(src).with_context(|| format!("reading dir: {}", src.display()))?
    {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            std::fs::create_dir_all(&dst_path)?;
            hardlink_dir_recursive(&src_path, &dst_path)?;
        } else {
            // This is the key line. Instead of:
            //   std::fs::copy(&src_path, &dst_path)?;  // reads + writes all data
            // We do:
            std::fs::hard_link(&src_path, &dst_path)
                .with_context(|| {
                    format!(
                        "hardlinking {} -> {}",
                        src_path.display(),
                        dst_path.display()
                    )
                })?;
        }
    }
    Ok(())
}
