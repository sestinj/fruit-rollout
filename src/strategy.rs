//! Scheduling strategies for swarm execution.
//!
//! ## Why strategies matter
//!
//! The scheduling strategy interacts with the backend optimization in non-obvious ways:
//!
//! - **Sequential**: one rollout at a time. Cache warms after the first rollout, so
//!   rollouts 2..N all hit the warm cache. Simple, predictable, but doesn't test
//!   real concurrency.
//!
//! - **Parallel(N)**: launch N rollouts simultaneously. On the first wave, ALL N
//!   rollouts may miss the cache because the first one hasn't finished populating
//!   it yet. This reveals the "thundering herd" problem — many concurrent cache
//!   misses are much worse than sequential misses.
//!
//! - **Wave(N)**: maintain N rollouts in-flight at all times. As each finishes,
//!   start the next one. The first N rollouts miss the cache, but subsequent ones
//!   benefit from the warm cache. This is the most realistic production pattern —
//!   it's how a real rollout service would operate with a worker pool.
//!
//! The total wall time for the same set of rollouts can vary dramatically depending
//! on the strategy × backend combination. That's the whole point of measuring.

use anyhow::Result;
use std::sync::Arc;
use std::time::Instant;

use crate::backend::Backend;
use crate::replay;
use crate::trace::{Rollout, RolloutResult};

/// Timeline entry: when each rollout started and finished relative to swarm start.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TimelineEntry {
    pub rollout_id: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub thread_id: usize,
}

/// Result of a swarm run.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SwarmResult {
    /// Name of the profile that produced these results.
    pub profile: String,
    pub results: Vec<RolloutResult>,
    pub timeline: Vec<TimelineEntry>,
    pub total_wall_time_ms: u64,
}

/// A strategy decides how to schedule rollout execution.
pub trait Strategy: Send {
    fn name(&self) -> &str;

    /// Execute all rollouts according to this strategy's scheduling policy.
    /// Returns results and timeline entries.
    fn execute(
        &self,
        rollouts: &[Rollout],
        backend: Arc<dyn Backend>,
    ) -> Result<(Vec<RolloutResult>, Vec<TimelineEntry>)>;
}

/// Run one rollout at a time. Simple baseline scheduling.
///
/// Cache behavior: rollout 1 misses, rollouts 2..N hit warm cache.
/// Total wall time = sum of all individual rollout times.
pub struct Sequential;

impl Strategy for Sequential {
    fn name(&self) -> &str {
        "sequential"
    }

    fn execute(
        &self,
        rollouts: &[Rollout],
        backend: Arc<dyn Backend>,
    ) -> Result<(Vec<RolloutResult>, Vec<TimelineEntry>)> {
        let swarm_start = Instant::now();
        let mut results = Vec::with_capacity(rollouts.len());
        let mut timeline = Vec::with_capacity(rollouts.len());

        for rollout in rollouts {
            let start_ms = swarm_start.elapsed().as_millis() as u64;
            let result = replay::run(rollout, backend.as_ref())?;
            let end_ms = swarm_start.elapsed().as_millis() as u64;

            timeline.push(TimelineEntry {
                rollout_id: rollout.id.clone(),
                start_ms,
                end_ms,
                thread_id: 0,
            });
            results.push(result);
        }

        Ok((results, timeline))
    }
}

/// Launch all rollouts at once, up to `max_concurrent` threads.
///
/// This is the "thundering herd" scenario. If max_concurrent >= rollout count,
/// all rollouts start simultaneously. On a cold cache, they ALL miss — the cache
/// population race means you may get N full setups instead of 1.
///
/// This is useful for stress-testing backends and measuring worst-case behavior.
pub struct Parallel {
    pub max_concurrent: usize,
}

impl Strategy for Parallel {
    fn name(&self) -> &str {
        "parallel"
    }

    fn execute(
        &self,
        rollouts: &[Rollout],
        backend: Arc<dyn Backend>,
    ) -> Result<(Vec<RolloutResult>, Vec<TimelineEntry>)> {
        let swarm_start = Instant::now();

        // Process in chunks of max_concurrent. All rollouts in a chunk
        // start simultaneously — they race for the cache.
        let mut all_results = Vec::with_capacity(rollouts.len());
        let mut all_timeline = Vec::with_capacity(rollouts.len());

        for chunk in rollouts.chunks(self.max_concurrent) {
            let chunk_results: Vec<_> = std::thread::scope(|s| {
                let handles: Vec<_> = chunk
                    .iter()
                    .enumerate()
                    .map(|(i, rollout)| {
                        let backend = Arc::clone(&backend);
                        let swarm_start = &swarm_start;
                        s.spawn(move || {
                            let start_ms = swarm_start.elapsed().as_millis() as u64;
                            let result = replay::run(rollout, backend.as_ref());
                            let end_ms = swarm_start.elapsed().as_millis() as u64;
                            (i, rollout.id.clone(), start_ms, end_ms, result)
                        })
                    })
                    .collect();

                handles.into_iter().map(|h| h.join().unwrap()).collect()
            });

            for (thread_id, rollout_id, start_ms, end_ms, result) in chunk_results {
                all_timeline.push(TimelineEntry {
                    rollout_id,
                    start_ms,
                    end_ms,
                    thread_id,
                });
                all_results.push(result?);
            }
        }

        Ok((all_results, all_timeline))
    }
}

/// Maintain `concurrency` rollouts in-flight at all times.
///
/// As each rollout finishes, immediately start the next one on that thread.
/// This is the most realistic production pattern — a worker pool pulling from
/// a queue.
///
/// Cache behavior: the first `concurrency` rollouts likely miss (they all start
/// before any finishes). But the (concurrency+1)th rollout starts after at least
/// one has finished and warmed the cache. So you get `concurrency` cold starts,
/// then the rest are warm.
///
/// The sweet spot: concurrency = number of CPU cores. Lower wastes resources,
/// higher causes contention.
pub struct Wave {
    pub concurrency: usize,
}

impl Strategy for Wave {
    fn name(&self) -> &str {
        "wave"
    }

    fn execute(
        &self,
        rollouts: &[Rollout],
        backend: Arc<dyn Backend>,
    ) -> Result<(Vec<RolloutResult>, Vec<TimelineEntry>)> {
        use std::sync::Mutex;

        let swarm_start = Instant::now();
        let queue: Mutex<std::collections::VecDeque<(usize, &Rollout)>> =
            Mutex::new(rollouts.iter().enumerate().collect());
        let results: Mutex<Vec<(usize, RolloutResult, TimelineEntry)>> =
            Mutex::new(Vec::with_capacity(rollouts.len()));

        // Spawn `concurrency` worker threads, each pulling from the shared queue.
        std::thread::scope(|s| {
            let handles: Vec<_> = (0..self.concurrency.min(rollouts.len()))
                .map(|thread_id| {
                    let backend = Arc::clone(&backend);
                    let queue = &queue;
                    let results = &results;
                    let swarm_start = &swarm_start;

                    s.spawn(move || -> Result<()> {
                        loop {
                            // Grab next rollout from queue.
                            let next = {
                                let mut q = queue.lock().unwrap();
                                q.pop_front()
                            };

                            let Some((idx, rollout)) = next else {
                                break; // Queue empty, this worker is done.
                            };

                            let start_ms = swarm_start.elapsed().as_millis() as u64;
                            let result = replay::run(rollout, backend.as_ref())?;
                            let end_ms = swarm_start.elapsed().as_millis() as u64;

                            let entry = TimelineEntry {
                                rollout_id: rollout.id.clone(),
                                start_ms,
                                end_ms,
                                thread_id,
                            };

                            results.lock().unwrap().push((idx, result, entry));
                        }
                        Ok(())
                    })
                })
                .collect();

            // Collect errors from worker threads.
            for handle in handles {
                handle.join().unwrap()?;
            }
            Ok::<(), anyhow::Error>(())
        })?;

        // Sort results back into original order.
        let mut collected = results.into_inner().unwrap();
        collected.sort_by_key(|(idx, _, _)| *idx);

        let (all_results, all_timeline): (Vec<_>, Vec<_>) = collected
            .into_iter()
            .map(|(_, result, entry)| (result, entry))
            .unzip();

        Ok((all_results, all_timeline))
    }
}
