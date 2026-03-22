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

/// Cached backend: caches the post-setup environment state.
///
/// First time an environment spec is seen: full setup (same as baseline), then
/// snapshot the result into a cache directory.
///
/// Subsequent times: copy from cache instead of re-running setup commands.
/// This simulates what overlayfs/snapshots would do in production — the setup
/// cost is paid once and amortized across rollouts.
pub struct CachedBackend {
    cache_dir: PathBuf,
    /// Maps environment spec hash -> cached directory path.
    cache: Mutex<HashMap<String, PathBuf>>,
}

struct CachedEnv {
    work_dir: PathBuf,
    _temp_dir: tempfile::TempDir,
}

impl Environment for CachedEnv {
    fn work_dir(&self) -> &Path {
        &self.work_dir
    }
}

impl CachedBackend {
    pub fn new() -> Result<Self> {
        let cache_dir = tempfile::tempdir()
            .context("creating cache dir")?
            .keep();
        Ok(CachedBackend {
            cache_dir,
            cache: Mutex::new(HashMap::new()),
        })
    }

    /// Hash an environment spec to get a cache key.
    fn spec_hash(spec: &EnvironmentSpec) -> String {
        let mut hasher = Sha256::new();
        // Hash the serialized spec — any change in source, setup commands, or env vars
        // produces a different hash.
        let serialized = serde_json::to_string(spec).unwrap_or_default();
        hasher.update(serialized.as_bytes());
        hex::encode(hasher.finalize())
    }
}

impl Drop for CachedBackend {
    fn drop(&mut self) {
        // Clean up the cache directory.
        std::fs::remove_dir_all(&self.cache_dir).ok();
    }
}

impl Backend for CachedBackend {
    fn name(&self) -> &str {
        "cached"
    }

    fn setup(&self, spec: &EnvironmentSpec) -> Result<(Box<dyn Environment>, PhaseResult)> {
        let hash = Self::spec_hash(spec);

        let cache = self.cache.lock().unwrap();
        let cached_path = cache.get(&hash).cloned();
        drop(cache);

        if let Some(cached_dir) = cached_path {
            // Cache HIT: copy from cached post-setup state.
            let start = Instant::now();
            let measure_start = measure::snapshot()?;

            let temp_dir = tempfile::tempdir().context("creating temp dir for cached env")?;
            let work_dir = temp_dir.path().to_path_buf();

            baseline::copy_dir_recursive(&cached_dir, &work_dir)
                .context("copying from cache")?;

            let measure_end = measure::snapshot()?;
            let phase_result = measure::diff(&measure_start, &measure_end, start.elapsed());

            eprintln!(
                "  [cached] cache HIT for env spec (hash: {}...) — copied from cache in {}ms",
                &hash[..12],
                phase_result.wall_time_ms
            );

            Ok((
                Box::new(CachedEnv {
                    work_dir,
                    _temp_dir: temp_dir,
                }),
                phase_result,
            ))
        } else {
            // Cache MISS: do full setup (delegate to baseline), then cache the result.
            let baseline = BaselineBackend;
            let (env, phase_result) = baseline.setup(spec)?;

            // Snapshot into cache.
            let cache_entry = self.cache_dir.join(&hash);
            std::fs::create_dir_all(&cache_entry)?;
            baseline::copy_dir_recursive(env.work_dir(), &cache_entry)
                .context("caching post-setup environment")?;

            let mut cache = self.cache.lock().unwrap();
            cache.insert(hash.clone(), cache_entry);

            eprintln!(
                "  [cached] cache MISS for env spec (hash: {}...) — full setup in {}ms, now cached",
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
        // Execution is the same as baseline — the optimization is in setup.
        let baseline = BaselineBackend;
        baseline.execute_step(env, index, step)
    }
}
