use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::{Backend, Environment};
use crate::cache_rules::{CacheRule, CacheRuleSet};
use crate::trace::{EnvironmentSpec, PhaseResult, Step, StepResult, ToolCall};

/// Cached result of a bash command execution.
#[derive(Debug, Clone)]
struct CachedStepResult {
    exit_code: Option<i32>,
    output: String,
}

/// Cached file hash entry, keyed by (path, mtime_ns, size).
#[derive(Debug, Clone)]
struct FileHashEntry {
    mtime_ns: i64,
    size: u64,
    content_hash: String,
}

/// Step-level command result cache. Decorates any Backend.
///
/// Intercepts `execute_step` for Bash commands that match a cache rule.
/// Cache keys are computed from the command string + content hashes of files
/// matching the rule's glob patterns. The cache is shared across all rollouts
/// in a swarm run, which is where the main savings come from.
pub struct StepCacheBackend {
    inner: Arc<dyn Backend>,
    rules: CacheRuleSet,
    /// command cache: hash(cache_key) -> result
    cache: Mutex<HashMap<String, CachedStepResult>>,
    /// file content hash cache: (path) -> (mtime, size, hash)
    /// Avoids re-reading files that haven't changed.
    file_hashes: Mutex<HashMap<PathBuf, FileHashEntry>>,
    /// Stats for reporting.
    stats: Mutex<CacheStats>,
}

#[derive(Debug, Default)]
struct CacheStats {
    hits: u64,
    misses: u64,
    skipped: u64, // commands not matching any rule
}

impl StepCacheBackend {
    pub fn new(inner: Arc<dyn Backend>, rules: CacheRuleSet) -> Self {
        eprintln!(
            "  [step-cache] initialized with {} cache rules, wrapping '{}' backend",
            rules.len(),
            inner.name()
        );
        StepCacheBackend {
            inner,
            rules,
            cache: Mutex::new(HashMap::new()),
            file_hashes: Mutex::new(HashMap::new()),
            stats: Mutex::new(CacheStats::default()),
        }
    }

    /// Compute cache key for a bash command given a matching rule.
    /// Key = SHA256(command + sorted file content hashes).
    fn compute_cache_key(
        &self,
        work_dir: &Path,
        command: &str,
        rule: &CacheRule,
    ) -> Result<String> {
        let mut hasher = Sha256::new();
        hasher.update(command.as_bytes());
        hasher.update(b"\x00"); // separator

        // Expand globs and collect matching files.
        let mut files: Vec<PathBuf> = Vec::new();
        for pattern in &rule.key_globs {
            let full_pattern = work_dir.join(pattern);
            let pattern_str = full_pattern.to_string_lossy();
            for entry in glob::glob(&pattern_str)
                .with_context(|| format!("expanding glob: {}", pattern))?
            {
                if let Ok(path) = entry {
                    if path.is_file() {
                        files.push(path);
                    }
                }
            }
        }

        // Sort for determinism.
        files.sort();
        files.dedup();

        // Hash each file's content (with mtime caching).
        for file in &files {
            let relative = file.strip_prefix(work_dir).unwrap_or(file);
            let content_hash = self.hash_file(file)?;
            hasher.update(relative.to_string_lossy().as_bytes());
            hasher.update(b":");
            hasher.update(content_hash.as_bytes());
            hasher.update(b"\n");
        }

        Ok(hex::encode(hasher.finalize()))
    }

    /// Get or compute a content hash for a file, using mtime+size as a fast check.
    fn hash_file(&self, path: &Path) -> Result<String> {
        let metadata = std::fs::metadata(path)
            .with_context(|| format!("stat: {}", path.display()))?;

        let size = metadata.len();
        let mtime_ns = {
            use std::os::unix::fs::MetadataExt;
            metadata.mtime_nsec()
        };

        // Check file hash cache.
        {
            let cache = self.file_hashes.lock().unwrap();
            if let Some(entry) = cache.get(path) {
                if entry.mtime_ns == mtime_ns && entry.size == size {
                    return Ok(entry.content_hash.clone());
                }
            }
        }

        // Cache miss: read and hash the file.
        let content = std::fs::read(path)
            .with_context(|| format!("reading: {}", path.display()))?;
        let hash = hex::encode(Sha256::digest(&content));

        // Store in cache.
        {
            let mut cache = self.file_hashes.lock().unwrap();
            cache.insert(path.to_path_buf(), FileHashEntry {
                mtime_ns,
                size,
                content_hash: hash.clone(),
            });
        }

        Ok(hash)
    }

    /// Invalidate file hash cache entries for paths affected by Write/Edit.
    fn invalidate_file_hash(&self, work_dir: &Path, relative_path: &str) {
        let full_path = work_dir.join(relative_path);
        let mut cache = self.file_hashes.lock().unwrap();
        cache.remove(&full_path);
    }
}

impl Backend for StepCacheBackend {
    fn name(&self) -> &str {
        // Include inner name for clarity in reports.
        // Can't return a formatted string from &str, so use a fixed name.
        "step-cached"
    }

    fn setup(&self, spec: &EnvironmentSpec) -> Result<(Box<dyn Environment>, PhaseResult)> {
        self.inner.setup(spec)
    }

    fn execute_step(
        &self,
        env: &dyn Environment,
        index: usize,
        step: &Step,
    ) -> Result<StepResult> {
        let work_dir = env.work_dir();

        match &step.tool {
            ToolCall::Bash { command, .. } => {
                // Try to find a matching cache rule.
                if let Some(rule) = self.rules.find_match(command) {
                    let start = Instant::now();

                    let cache_key = self.compute_cache_key(work_dir, command, rule)?;
                    let key_time = start.elapsed();

                    // Check cache.
                    let cached = {
                        let cache = self.cache.lock().unwrap();
                        cache.get(&cache_key).cloned()
                    };

                    if let Some(cached_result) = cached {
                        let wall_time = start.elapsed();
                        let mut stats = self.stats.lock().unwrap();
                        stats.hits += 1;
                        let total_hits = stats.hits;
                        let total_misses = stats.misses;
                        drop(stats);

                        eprintln!(
                            "  [step-cache] HIT rule='{}' step={} key_time={}ms (total: {} hits, {} misses)",
                            rule.name, index, key_time.as_millis(), total_hits, total_misses,
                        );

                        return Ok(StepResult {
                            step_index: index,
                            tool: "Bash".to_string(),
                            wall_time_ms: wall_time.as_millis() as u64,
                            cpu_user_ms: 0, // no CPU spent on actual execution
                            cpu_sys_ms: 0,
                            disk_read_bytes: 0,
                            disk_write_bytes: 0,
                            success: true,
                            exit_code: cached_result.exit_code,
                            output_snippet: Some(truncate(&cached_result.output, 500)),
                            error: None,
                            cached: true,
                        });
                    }

                    // Cache miss: execute for real.
                    let result = self.inner.execute_step(env, index, step)?;

                    // Store in cache if the command succeeded (or failed deterministically).
                    {
                        let mut cache = self.cache.lock().unwrap();
                        cache.insert(cache_key, CachedStepResult {
                            exit_code: result.exit_code,
                            output: result.output_snippet.clone().unwrap_or_default(),
                        });
                    }

                    {
                        let mut stats = self.stats.lock().unwrap();
                        stats.misses += 1;
                        eprintln!(
                            "  [step-cache] MISS rule='{}' step={} key_time={}ms exec_time={}ms (total: {} hits, {} misses)",
                            rule.name, index, key_time.as_millis(), result.wall_time_ms,
                            stats.hits, stats.misses,
                        );
                    }

                    Ok(result)
                } else {
                    // No matching rule — execute without caching.
                    {
                        let mut stats = self.stats.lock().unwrap();
                        stats.skipped += 1;
                    }
                    self.inner.execute_step(env, index, step)
                }
            }

            // Write and Edit mutate files — execute them and invalidate affected hashes.
            ToolCall::Write { path, .. } => {
                let result = self.inner.execute_step(env, index, step)?;
                self.invalidate_file_hash(work_dir, path);
                Ok(result)
            }
            ToolCall::Edit { path, .. } => {
                let result = self.inner.execute_step(env, index, step)?;
                self.invalidate_file_hash(work_dir, path);
                Ok(result)
            }

            // Read is side-effect-free, just delegate.
            ToolCall::Read { .. } => self.inner.execute_step(env, index, step),
        }
    }
}

impl Drop for StepCacheBackend {
    fn drop(&mut self) {
        let stats = self.stats.lock().unwrap();
        let cache = self.cache.lock().unwrap();
        eprintln!(
            "  [step-cache] final stats: {} hits, {} misses, {} skipped, {} unique cache entries",
            stats.hits, stats.misses, stats.skipped, cache.len(),
        );
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...[truncated]", &s[..max])
    }
}
