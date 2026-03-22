use anyhow::{Context, Result};
use std::time::Instant;

use crate::backend::Backend;
use crate::measure;
use crate::trace::{Rollout, RolloutResult};

/// Replay a rollout against a backend: setup environment, execute trace, measure everything.
pub fn run(rollout: &Rollout, backend: &dyn Backend) -> Result<RolloutResult> {
    // Phase 1: Environment setup.
    let (env, setup_result) = backend
        .setup(&rollout.environment)
        .context("materializing environment")?;

    // Phase 2: Execute trace steps.
    let exec_start = Instant::now();
    let exec_measure_start = measure::snapshot()?;

    let mut step_results = Vec::with_capacity(rollout.trace.steps.len());

    for (i, step) in rollout.trace.steps.iter().enumerate() {
        let result = backend.execute_step(env.as_ref(), i, step)?;
        step_results.push(result);
    }

    let exec_measure_end = measure::snapshot()?;
    let exec_wall = exec_start.elapsed();
    let execution_result = measure::diff(&exec_measure_start, &exec_measure_end, exec_wall);

    Ok(RolloutResult {
        rollout_id: rollout.id.clone(),
        setup: setup_result,
        execution: execution_result,
        step_results,
    })
}
