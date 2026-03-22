use anyhow::Result;
use std::path::Path;

use crate::trace::{EnvironmentSpec, PhaseResult, Step, StepResult};

pub mod baseline;
pub mod cached;
pub mod hardlink;
pub mod overlayfs;

/// A materialized environment that tool calls execute against.
pub trait Environment {
    /// The working directory for this rollout.
    fn work_dir(&self) -> &Path;
}

/// A backend knows how to set up environments and execute tool calls.
pub trait Backend {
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
