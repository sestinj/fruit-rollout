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

## Scale targets

- **A9: Target is thousands of concurrent rollouts per machine, millions total.** The system must scale horizontally across machines, but per-machine density matters — we're optimizing for rollouts-per-dollar, and machine count is a cost multiplier.

- **A10: Per-rollout overhead budget is <10ms.** The environment layer should add negligible latency on top of the actual work (file I/O, process execution). Overhead from isolation, measurement, or orchestration that exceeds this is worth eliminating.

- **A11: Memory overhead per rollout should be <5MB.** At 10,000 concurrent rollouts, environment overhead alone shouldn't exceed 50GB. This constrains the isolation mechanism — full VMs with dedicated kernels may be too expensive at high density.

## Infrastructure

- **A12: Linux-only in production.** macOS support is useful for development but all production rollouts run on Linux. Design decisions can depend on Linux-specific features (overlayfs, cgroups v2, namespaces, /proc).

- **A13: Network access during rollouts is not required.** Agent tool calls don't make network requests. Any dependencies (npm packages, git repos) are pre-fetched during environment setup. This means rollout environments can be fully network-isolated, which simplifies both security and reproducibility.

- **A14: We can require specific kernel versions and capabilities.** We're not shipping to customer machines. If an optimization requires a recent kernel (e.g., overlayfs in user namespaces, io_uring, FUSE), we can mandate it.

## Distribution and orchestration

- **A15: The "image" format is not yet committed.** We have not locked into containers, microVMs, or any particular packaging format. The environment abstraction (EnvironmentSpec → materialized filesystem) should remain format-agnostic so we can choose the right backend for the density/isolation tradeoff.

- **A16: A shared content-addressed store is sufficient for image distribution.** Pre-built environments can be keyed by hash(EnvironmentSpec) and stored in S3 or equivalent. Workers pull by hash. We don't need a full container registry, layer deduplication, or OCI compatibility unless we choose to adopt containers.

- **A17: Rollout placement can be optimized.** Because most rollouts share few base environments (A7), a scheduler can route rollouts to machines that already have the environment cached. This turns a distributed cache problem into a placement problem, which is simpler.

## Measurement

- **A18: Measurement fidelity matters more than measurement overhead.** We'd rather get accurate CPU/memory/IO numbers with 5% overhead than approximate numbers with 0.1% overhead. The point of Phase 1 is to know exactly where resources go.

- **A19: Setup and execution should be measured separately.** The optimization strategies for setup (caching, snapshotting, CoW) are different from those for execution (process pooling, tool shims). Lumping them together hides the signal.

---

*Last reviewed: 2026-03-22*
