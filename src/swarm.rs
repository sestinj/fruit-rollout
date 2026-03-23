use anyhow::Result;
use std::time::Instant;

use crate::profile::Profile;
use crate::strategy::SwarmResult;
use crate::trace::Rollout;

/// Run a swarm: execute rollouts according to a profile (backend + scheduling).
pub fn run(rollouts: &[Rollout], profile: &Profile) -> Result<SwarmResult> {
    let backend = profile.make_backend()?;
    let strategy = profile.make_strategy();

    let start = Instant::now();
    let (results, timeline) = strategy.execute(rollouts, backend)?;
    let total_wall_time_ms = start.elapsed().as_millis() as u64;

    Ok(SwarmResult {
        profile: profile.name.clone(),
        results,
        timeline,
        total_wall_time_ms,
    })
}
