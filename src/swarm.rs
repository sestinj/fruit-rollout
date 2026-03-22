use anyhow::Result;
use std::sync::Arc;
use std::time::Instant;

use crate::backend::Backend;
use crate::strategy::{Strategy, SwarmResult};
use crate::trace::Rollout;

/// Run a swarm: execute rollouts according to a strategy against a backend.
pub fn run(
    rollouts: &[Rollout],
    backend: Arc<dyn Backend>,
    strategy: &dyn Strategy,
) -> Result<SwarmResult> {
    let backend_name = backend.name().to_string();
    let strategy_name = strategy.name().to_string();

    let start = Instant::now();
    let (results, timeline) = strategy.execute(rollouts, backend)?;
    let total_wall_time_ms = start.elapsed().as_millis() as u64;

    Ok(SwarmResult {
        strategy: strategy_name,
        backend: backend_name,
        results,
        timeline,
        total_wall_time_ms,
    })
}
