use anyhow::Result;

use crate::backend::Backend;
use crate::replay;
use crate::trace::{Rollout, RolloutResult};

/// Results from running multiple rollouts.
pub struct SwarmResult {
    pub results: Vec<RolloutResult>,
    pub total_wall_time_ms: u64,
}

/// Run multiple rollouts sequentially against a shared backend.
/// The backend may cache state across runs (e.g. CachedBackend).
pub fn run(rollouts: &[Rollout], backend: &dyn Backend) -> Result<SwarmResult> {
    let start = std::time::Instant::now();
    let mut results = Vec::with_capacity(rollouts.len());

    for (i, rollout) in rollouts.iter().enumerate() {
        eprintln!(
            "[swarm] Running rollout {}/{}: {}",
            i + 1,
            rollouts.len(),
            rollout.id
        );
        let result = replay::run(rollout, backend)?;
        results.push(result);
    }

    Ok(SwarmResult {
        results,
        total_wall_time_ms: start.elapsed().as_millis() as u64,
    })
}
