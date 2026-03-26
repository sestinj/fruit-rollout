use anyhow::Result;
use std::path::Path;

use crate::trace::{EnvironmentSpec, PhaseResult, Step, StepResult};

pub mod baseline;
pub mod cached;
pub mod git_cache;
pub mod hardlink;
pub mod overlayfs;
pub mod step_cache;

/// A materialized environment that tool calls execute against.
///
/// Send required so environments can be used in threads spawned by strategies.
pub trait Environment: Send {
    /// The working directory for this rollout.
    fn work_dir(&self) -> &Path;
}

/// A backend knows how to set up environments and execute tool calls.
///
/// Send + Sync required because strategies may share a single backend across
/// multiple threads (e.g. parallel strategy). This is safe because our backends
/// use Mutex for interior mutability (caches, counters).
pub trait Backend: Send + Sync {
    /// Materialize an environment from a spec. Returns the env + setup measurements.
    fn setup(&self, spec: &EnvironmentSpec) -> Result<(Box<dyn Environment>, PhaseResult)>;

    /// Execute a single trace step in the given environment.
    fn execute_step(
        &self,
        env: &dyn Environment,
        index: usize,
        step: &Step,
    ) -> Result<StepResult>;

    /// Name of this backend for reporting.
    fn name(&self) -> &str;
}
