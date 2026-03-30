# Assumptions

This document captures properties of our problem and operating environment that drive architectural decisions. It is not a feature list or a plan — it's the set of things we believe to be true about our situation, such that if any of them changed, we'd need to revisit the design.

**This is a living document.** Assumptions get added as we discover them, revised as our understanding sharpens, and invalidated as the problem evolves. When an assumption is invalidated, it should be marked as such (with a date and what changed), not deleted — the history of what we used to believe is valuable.

## Threat model

- **A1: We control all agent code.** The agents running in rollout environments are our own models. We are not running untrusted third-party code. This means isolation is about preventing accidental interference between rollouts, not defending against adversaries.

- **A2: Reliable detection over strong prevention.** Because there are no adversaries (A1), we can trade stronger isolation for cheaper environments, as long as we can reliably detect when a rollout has escaped its intended boundaries (corrupted shared state, leaked into another rollout's filesystem, etc.). Detection + retry is acceptable; silent corruption is not.

- **A3: The host machines are trusted.** We own the fleet. We don't need to protect rollout environments from the host, or the host from compromised orchestration. Standard Linux security primitives (namespaces, cgroups, filesystem permissions) are sufficient.

## Workload characteristics

- **A4: Rollouts are short-lived and stateless.** A rollout runs for seconds to low minutes, then is discarded. There is no need to persist state across rollouts, migrate running rollouts between machines, or support long-lived sessions.

- **A5: Rollouts are embarrassingly parallel.** Each rollout is independent. There is no communication between concurrent rollouts. The only shared resources are read-only (base filesystem layers, package caches, pre-built environment snapshots).

- **A6: Environment setup dominates per-rollout cost.** The expensive part of a rollout is not the agent's tool calls — it's materializing the environment (git clone, npm install, cargo build). Optimizing setup amortization across rollouts is higher leverage than optimizing individual tool call execution.

- **A7: Most rollouts share a small number of base environments.** In a typical training run, thousands of rollouts operate on the same repo at the same commit with the same dependencies. The ratio of unique environment specs to total rollouts is very low — maybe 1:1000 or less.

- **A8: Agent tool calls are mostly filesystem operations and shell commands.** The tool vocabulary is small: read file, write file, edit file, run bash command. We don't need to support arbitrary system calls, network servers, GPUs, or exotic I/O.

- **A8.1: ~~LLM inference is the wall-time bottleneck, not tool execution.~~ REVISED 2026-03-30.** Original assumption was that inference dominates wall time (90%+). RollArt (arxiv 2512.22560) measured the actual breakdown at 3,000+ GPUs: in successful rollouts, LLM generation is 54% and env init is 15%. But environment failures happen ~once every 10 iterations, and in failed iterations `env.reset` consumes **78% of rollout time** (513s avg vs 366s for success). At high concurrency, environment management — not inference — becomes the dominant bottleneck. **Revised assumption**: inference dominates wall time for *individual successful rollouts*, but environment setup/reset dominates *aggregate training time* at scale due to failure frequency and I/O contention. Both tool call CPU efficiency AND environment latency matter. The optimization target is still CPU-seconds and MB-seconds per rollout, but environment wall time is no longer negligible — it directly gates training throughput when hundreds of concurrent workers contend for I/O.

- **A8.2: Most tool call results are deterministic given their inputs.** `tsc --noEmit` on the same source files with the same config produces the same output every time. `cat src/index.ts` returns the same content. This makes aggressive caching viable — hash the inputs (filesystem state + command), cache the output, skip execution entirely on cache hit. The exceptions (timestamps, random seeds, network calls) are rare in typical coding agent workloads.

## Scale targets

- **A9: Target is thousands of concurrent rollouts per machine, millions total.** The system must scale horizontally across machines, but per-machine density matters — we're optimizing for rollouts-per-dollar, and machine count is a cost multiplier.

- **A10: Per-rollout overhead budget is <10ms.** The environment layer should add negligible latency on top of the actual work (file I/O, process execution). Overhead from isolation, measurement, or orchestration that exceeds this is worth eliminating. *Note (2026-03-30): SWE-MiniSandbox found kernel overhead from namespace/mount/chroot operations alone is 35.3% of prep time at N=256. This budget may be too tight for the isolation layer itself — revisit once we have bare metal measurements.*

- **A11: Memory overhead per rollout should be <5MB.** At 10,000 concurrent rollouts, environment overhead alone shouldn't exceed 50GB. This constrains the isolation mechanism — full VMs with dedicated kernels may be too expensive at high density.

## Infrastructure

- **A12: Linux-only in production.** macOS support is useful for development but all production rollouts run on Linux. Design decisions can depend on Linux-specific features (overlayfs, cgroups v2, namespaces, /proc).

- **A13: Network access during rollouts is not required.** Agent tool calls don't make network requests. Any dependencies (npm packages, git repos) are pre-fetched during environment setup. This means rollout environments can be fully network-isolated, which simplifies both security and reproducibility. *Note (2026-03-30): Pre-fetching during setup can itself become a bottleneck — AI21 hit HuggingFace rate limits, Nebius needed internal mirrors for PyPI/Docker Hub/Ubuntu. Internal registry mirrors are a prerequisite for scale.*

- **A14: We can require specific kernel versions and capabilities.** We're not shipping to customer machines. If an optimization requires a recent kernel (e.g., overlayfs in user namespaces, io_uring, FUSE), we can mandate it.

## Distribution and orchestration

- **A15: The "image" format is not yet committed.** We have not locked into containers, microVMs, or any particular packaging format. The environment abstraction (EnvironmentSpec → materialized filesystem) should remain format-agnostic so we can choose the right backend for the density/isolation tradeoff.

- **A16: A shared content-addressed store is sufficient for image distribution.** Pre-built environments can be keyed by hash(EnvironmentSpec) and stored in S3 or equivalent. Workers pull by hash. We don't need a full container registry, layer deduplication, or OCI compatibility unless we choose to adopt containers.

- **A17: Rollout placement can be optimized.** Because most rollouts share few base environments (A7), a scheduler can route rollouts to machines that already have the environment cached. This turns a distributed cache problem into a placement problem, which is simpler.

## Failure and recovery

- **A20: Environment failures are common, not exceptional.** Added 2026-03-30. RollArt measured ~1 in 10 rollout iterations hitting an environment failure (Docker pull contention, container launch failure, I/O pressure). Failed iterations averaged 513s vs 366s for success. The system must handle failures gracefully — fast detection, cleanup (zombie processes/pods), and retry without corrupting the training batch. See also P2 (optimistic execution with fallback).

- **A21: I/O contention is the scaling ceiling, not CPU.** Added 2026-03-30. SWE-MiniSandbox found that at N=256 parallel environments, both container and namespace approaches converge in performance because disk I/O bandwidth (~2000 MB/s) is the shared bottleneck. Concurrent decompression consumed ~50% of total prep time. Optimizations that reduce I/O (CoW sharing, content-addressable dedup) have more leverage at high concurrency than those that reduce CPU.

- **A22: Straggler rollouts dominate batch training time.** Added 2026-03-30. In synchronous/batched training, the slowest rollout in a batch determines when training can proceed. Coding agent trajectories have high variance (3 steps to 50+), creating severe tail latency. Every production system (PrimeIntellect, AReaL, RollArt) moved to async training for this reason. Our environment layer should support non-blocking teardown and fast reset to minimize straggler impact.

## Measurement

- **A18: Measurement fidelity matters more than measurement overhead.** We'd rather get accurate CPU/memory/IO numbers with 5% overhead than approximate numbers with 0.1% overhead. The point of Phase 1 is to know exactly where resources go.

- **A19: Setup and execution should be measured separately.** The optimization strategies for setup (caching, snapshotting, CoW) are different from those for execution (process pooling, tool shims). Lumping them together hides the signal.

## Design principles

These are choices we make in response to the problem characteristics above. They are not facts about the domain — they are strategies we've chosen, and we should revisit them if the assumptions they depend on change.

- **P1: Optimize CPU-seconds AND environment wall time.** Originally "optimize CPU-seconds, not wall time" based on A8.1 (inference dominates). Revised 2026-03-30: environment latency matters at scale because (a) env failures happen ~10% of iterations and dominate those iterations, (b) I/O contention makes env setup the ceiling at high concurrency, (c) straggler rollouts block batch training. Still true that per-machine density ("how many rollouts can this machine sustain?") is the right framing, but fast environment reset is also critical for training throughput. Depends on A8.1 (revised), A21, A22.

- **P2: Optimistic execution with fallback.** Aggressively use the cheapest environment (overlayfs shims, cached results, shared layers) and assume it will work. If a rollout hits an incompatibility — needs sudo, encounters overlayfs edge cases, uses an unsupported tool, or produces suspect results — detect it and transplant the rollout to a full-fidelity environment. This is viable because: conflicts are rare (most rollouts use standard tools in standard ways), conflicts are detectable (EPERM, specific error patterns, command-not-found), retry cost is bounded (restart one rollout, not all), and the fast path is dramatically cheaper. Depends on A1, A2, A5.

- **P3: Don't compute what you can cache.** Content-addressed caching of tool call results is the highest-leverage CPU optimization. Hash the inputs (filesystem state relevant to the command + the command itself), look up cached output, skip execution entirely. First invocation pays full cost; subsequent identical invocations across any rollout cost zero CPU. Depends on A7, A8.2.

- **P4: Measure before optimizing, always.** Every optimization idea must be validated against real traces with real measurements. Phase 1 exists specifically because we don't yet know where the CPU actually goes. Intuitions about "npm install is slow" or "tsc dominates" might be wrong. Depends on A18.

- **P5: Density over isolation strength.** Because agents are non-adversarial (A1), we can trade VM-level isolation for namespace-level isolation and gain 5-10x density. Detection of interference (A2) is sufficient — we don't need prevention. Depends on A1, A2, A3.

- **P6: Reclaim idle resources aggressively.** Because rollouts are idle during inference (A8.1), memory compression, CPU yielding, and resource suspension during inference waits can increase per-machine density. A rollout waiting for inference should consume near-zero resources. PrimeIntellect validates this with burstable QoS classes that oversubscribe CPU during idle periods. Depends on A8.1 (revised).

- **P7: Plan for failure recovery from day one.** Added 2026-03-30. Environment failures at ~10% frequency (A20) means fast detection, zombie cleanup, and retry are not optional. The environment layer must support: detecting hung/crashed rollouts, cleaning up leaked resources (processes, mounts, temp files), and resetting to a clean state without full teardown/rebuild. Depends on A20, A22.

---

## Problem characteristics summary

These are the core facts about our domain that should drive every design decision. If a proposed optimization doesn't exploit at least one of these, question whether it's aimed at the right problem.

1. **Environment management dominates at scale.** For individual successful rollouts, inference dominates wall time. But environment failures (~10% of iterations) and I/O contention at high concurrency make environment setup/reset the aggregate bottleneck for training throughput. Both CPU efficiency and environment latency matter.
2. **Massive parallelism with shared inputs.** Thousands of rollouts, mostly the same repo/deps/config. Deduplication and sharing have enormous leverage.
3. **Small, predictable tool vocabulary.** Read, write, edit, bash. Not arbitrary syscalls. The interface is narrow enough to shim, cache, and optimize per-tool.
4. **Tool calls are mostly deterministic.** Same inputs → same outputs. Caching is safe and high-value.
5. **Rollouts are ephemeral.** No persistence, no migration. Environments can be aggressively recycled.
6. **Non-adversarial agents.** We control the code. Detection > prevention. Lightweight isolation is sufficient.
7. **Environment setup is redundant.** The same setup runs thousands of times across rollouts. Amortization (CoW, snapshots, pre-warming) has huge returns.
8. **Rollouts are independent.** No inter-rollout communication. Embarrassingly parallel. Placement optimization is the only coordination needed.
9. **I/O is the ceiling, not CPU.** At N=256, disk bandwidth is the shared bottleneck. Optimizations that eliminate I/O (CoW, dedup) beat those that merely speed up computation.
10. **Failures are frequent and expensive.** ~10% of iterations hit environment failures. Fast recovery (not just fast setup) is essential for training throughput.

---

*Last reviewed: 2026-03-30. Major revision: A8.1 updated based on RollArt/SWE-World measurements. Added A20-A22, P7. Updated P1, P6. See PRIOR_WORK.md for sources.*
