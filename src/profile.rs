//! Execution profiles: the single source of truth for how rollouts are run.
//!
//! A Profile bundles together everything about execution strategy:
//! - **Backend**: how environments are materialized (baseline, cached, hardlink, overlayfs)
//! - **Scheduling**: how rollouts are scheduled (sequential, parallel, wave)
//! - **Concurrency**: how many rollouts run simultaneously
//!
//! This avoids the problem of having separate --backend, --strategy, --concurrency
//! flags that are really parts of one decision. In production you'd define profiles
//! like "overlayfs with wave scheduling at concurrency 8" and compare whole profiles.
//!
//! ## Usage
//!
//! Profiles can be specified by name (built-in presets) or loaded from JSON files:
//!
//! ```bash
//! # Built-in profile
//! fruit-rollout swarm --traces ... --profile overlayfs-wave-4
//!
//! # Custom JSON file
//! fruit-rollout swarm --traces ... --profile my-config.json
//!
//! # Compare multiple profiles on the same traces
//! fruit-rollout swarm --traces ... --profiles baseline-seq,overlayfs-wave-4
//! ```

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;

use crate::backend::baseline::BaselineBackend;
use crate::backend::cached::CachedBackend;
use crate::backend::hardlink::HardlinkBackend;
use crate::backend::overlayfs::OverlayfsBackend;
use crate::backend::step_cache::StepCacheBackend;
use crate::backend::Backend;
use crate::cache_rules::{CacheRuleConfig, CacheRuleSet};
use crate::strategy::{Parallel, Sequential, Strategy, Wave};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    /// Human-readable name for this profile (used in reports).
    pub name: String,

    /// Backend configuration.
    pub backend: BackendConfig,

    /// Scheduling configuration.
    pub scheduling: SchedulingConfig,

    /// Optional step-level command result caching.
    /// When present, wraps the backend with a StepCacheBackend decorator.
    #[serde(default)]
    pub step_cache: Option<StepCacheConfig>,
}

/// Configuration for step-level command result caching.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepCacheConfig {
    /// Cache rules. If empty, uses built-in defaults for common tools.
    #[serde(default)]
    pub rules: Vec<CacheRuleConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BackendConfig {
    /// No caching, full setup every time.
    Baseline,
    /// Cache post-setup state, copy on reuse.
    Cached,
    /// Cache post-setup state, hardlink on reuse (no data copy).
    Hardlink,
    /// Cache as overlayfs lower layer, mount on reuse (no per-file work).
    Overlayfs,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SchedulingConfig {
    /// One rollout at a time.
    Sequential,
    /// All at once (up to concurrency), then next batch.
    Parallel { concurrency: usize },
    /// Worker pool: maintain concurrency in-flight, start next as each finishes.
    Wave { concurrency: usize },
}

impl Profile {
    /// Build the backend for this profile.
    pub fn make_backend(&self) -> Result<Arc<dyn Backend>> {
        let base: Arc<dyn Backend> = match &self.backend {
            BackendConfig::Baseline => Arc::new(BaselineBackend),
            BackendConfig::Cached => Arc::new(CachedBackend::new()?),
            BackendConfig::Hardlink => Arc::new(HardlinkBackend::new()?),
            BackendConfig::Overlayfs => Arc::new(OverlayfsBackend::new()?),
        };

        // Optionally wrap with step-level command caching.
        if let Some(step_cache_config) = &self.step_cache {
            let rules = if step_cache_config.rules.is_empty() {
                CacheRuleSet::default_rules()?
            } else {
                CacheRuleSet::from_configs(&step_cache_config.rules)?
            };
            Ok(Arc::new(StepCacheBackend::new(base, rules)))
        } else {
            Ok(base)
        }
    }

    /// Build the scheduling strategy for this profile.
    pub fn make_strategy(&self) -> Box<dyn Strategy> {
        match &self.scheduling {
            SchedulingConfig::Sequential => Box::new(Sequential),
            SchedulingConfig::Parallel { concurrency } => Box::new(Parallel {
                max_concurrent: *concurrency,
            }),
            SchedulingConfig::Wave { concurrency } => Box::new(Wave {
                concurrency: *concurrency,
            }),
        }
    }

    /// Effective concurrency (1 for sequential).
    pub fn concurrency(&self) -> usize {
        match &self.scheduling {
            SchedulingConfig::Sequential => 1,
            SchedulingConfig::Parallel { concurrency } | SchedulingConfig::Wave { concurrency } => {
                *concurrency
            }
        }
    }
}

/// Load a profile by name (built-in) or from a JSON file path.
pub fn load(name_or_path: &str) -> Result<Profile> {
    // Try built-in first.
    if let Some(profile) = builtin(name_or_path) {
        return Ok(profile);
    }

    // Try as a file path.
    let path = Path::new(name_or_path);
    if path.exists() {
        let json = std::fs::read_to_string(path)
            .with_context(|| format!("reading profile: {}", path.display()))?;
        let profile: Profile =
            serde_json::from_str(&json).context("parsing profile JSON")?;
        return Ok(profile);
    }

    // Neither built-in nor file. Show available options.
    anyhow::bail!(
        "Unknown profile '{}'. Built-in profiles: {}. Or provide a path to a JSON file.",
        name_or_path,
        BUILTIN_NAMES.join(", ")
    );
}

const BUILTIN_NAMES: &[&str] = &[
    "baseline-seq",
    "cached-seq",
    "hardlink-seq",
    "overlayfs-seq",
    "baseline-wave-4",
    "cached-wave-4",
    "hardlink-wave-4",
    "overlayfs-wave-4",
    "baseline-parallel-4",
    "cached-parallel-4",
    "hardlink-parallel-4",
    "overlayfs-parallel-4",
    "overlayfs-wave-8",
    "overlayfs-wave-16",
    // Step-cached variants: append +stepcache to any profile name.
    "baseline-seq+stepcache",
    "cached-seq+stepcache",
    "cached-wave-4+stepcache",
    "overlayfs-wave-4+stepcache",
    "overlayfs-wave-8+stepcache",
];

/// List all built-in profile names.
pub fn list_builtins() -> &'static [&'static str] {
    BUILTIN_NAMES
}

fn builtin(name: &str) -> Option<Profile> {
    // Check for +stepcache suffix.
    let (base_name, use_step_cache) = if let Some(base) = name.strip_suffix("+stepcache") {
        (base, true)
    } else {
        (name, false)
    };

    // Parse pattern: <backend>-<strategy>[-<concurrency>]
    let parts: Vec<&str> = base_name.splitn(3, '-').collect();
    if parts.len() < 2 {
        return None;
    }

    let backend = match parts[0] {
        "baseline" => BackendConfig::Baseline,
        "cached" => BackendConfig::Cached,
        "hardlink" => BackendConfig::Hardlink,
        "overlayfs" => BackendConfig::Overlayfs,
        _ => return None,
    };

    let scheduling = if parts.len() == 2 {
        // <backend>-seq
        match parts[1] {
            "seq" => SchedulingConfig::Sequential,
            _ => return None,
        }
    } else {
        // <backend>-<strategy>-<concurrency>
        let concurrency: usize = parts[2].parse().ok()?;
        match parts[1] {
            "wave" => SchedulingConfig::Wave { concurrency },
            "parallel" => SchedulingConfig::Parallel { concurrency },
            _ => return None,
        }
    };

    let step_cache = if use_step_cache {
        Some(StepCacheConfig { rules: vec![] }) // empty = use default rules
    } else {
        None
    };

    Some(Profile {
        name: name.to_string(),
        backend,
        scheduling,
        step_cache,
    })
}
