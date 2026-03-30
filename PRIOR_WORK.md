# Prior Work

Research papers, blog posts, and systems documenting the practical challenges of RL rollout environments at scale. Organized by relevance to fruit-rollout.

*Last updated: 2026-03-30*

## Direct competitors / closest work

### SWE-MiniSandbox (Feb 2026)
**Paper**: https://arxiv.org/abs/2602.11210

Container-free RL environments using mount namespaces + chroot instead of Docker. The most rigorous public measurement of container overhead at high concurrency.

**Key numbers at N=256 parallel environments (single node)**:
- 5% storage vs Docker baseline (13.5 GB vs 295 GB on SWE-smith)
- 27% setup time vs Docker (23.62s vs 88.86s average)
- Container prep: 123.79s; MiniSandbox: 116.25s — gap narrows because I/O contention is the ceiling for both
- Kernel overhead (namespace creation, mount config, chroot setup) = 35.3% of prep time despite no user-level computation
- Multi-node (2 nodes): MiniSandbox scales near-linearly (20.72s), containers barely improve (113.67s)

**What they don't do** (our opportunity): no overlayfs/CoW, no content-addressable caching, no warm environment pools, no reset-and-reuse.

### SWE-World (Feb 2026)
**Paper**: https://arxiv.org/abs/2602.03419

Bypassed Docker entirely with an LLM-based environment simulator. Interesting because it quantifies why Docker-based data collection is brittle.

**Key findings**:
- Prior datasets covered only 10-11 repos because most fail to build in containers. SWE-World recovered 16,550 instances across 3,763 repos.
- Container management is the "central bottleneck" — different repos need different install procedures and dependency constraints.
- Surprising: training data from their LLM surrogate outperformed Docker-collected trajectories (52.2% vs 51.4% resolve rate), suggesting Docker brittleness introduces systematic biases.

## Production RL systems

### PrimeIntellect — INTELLECT-3 / prime-rl
**Technical report**: https://arxiv.org/abs/2512.16144
**Blog post**: https://www.primeintellect.ai/blog/intellect-3
**Environments Hub**: https://www.primeintellect.ai/blog/environments
**Code**: https://github.com/PrimeIntellect-ai/prime-rl

The leading open-source async RL framework for coding agents. 106B MoE model trained on 512 H200s with 4,000+ concurrent sandboxes.

**Architecture**: Three decoupled async components — Inference (vLLM), Orchestrator (rollout coordination via ZMQ), Trainer (FSDP2). Off-policy with `max_async_level=2`.

**Scaling walls they hit (Section 2.3 of technical report)**:
1. **K8s API server saturation**: Standard exec-through-API-server caused 2.5s per command at scale. Built Rust gateway with Headless Services to bypass.
2. **DNS overwhelm**: CoreDNS couldn't handle A-record churn from thousands of ephemeral pods. Deployed custom high-throughput CoreDNS.
3. **Readiness detection thundering herd**: Kopf-based K8s controllers process reconciliation sequentially. Thousands of simultaneous pod boots caused seconds-long reporting delays. Fix: sandbox sidecar sends direct webhook to training backend.
4. **Why async**: "The slowest rollouts per step create unbearable bottlenecks with eager synchronization." Off-policy training eliminates sync barriers.

**Their sandbox optimizations** (startup latency, NOT runtime sharing):
- Rust gateway bypassing K8s API server
- `nsenter` + privileged sidecar for direct namespace injection
- Container Image Streaming (lazy pull)
- Warm pod pools, 20,000+ pre-built Docker images
- Sandbox provisioning overlapped with first-turn reasoning
- Burstable QoS to oversubscribe CPU during idle periods
- gVisor (runsc) for user-space kernel isolation
- 256 sandboxes per node, each with full filesystem copy

**What they did NOT optimize** (our target): no overlayfs/CoW between sandboxes on same node, no shared package caches, no content-addressable dedup, no reset-and-reuse pools.

### AReaL (ByteDance/Ant Group, June 2025)
**Paper**: https://arxiv.org/abs/2505.24298

Fully async RL system. Best treatment of data staleness and why async training works.

**Key findings**:
- Synchronous baseline: "generation must wait until the longest output in the batch is completed." Variable-length reasoning traces (up to 32K tokens) make this devastating.
- Naive PPO with stale data showed catastrophic performance degradation.
- **Moderate staleness (4-8 steps) barely hurts performance** while enabling 2-3x speedup. Unbounded staleness still hurts.
- Interruptible generation (pausing in-flight rollouts when new weights arrive) gave 12-17% throughput increase despite mixing model versions within a trajectory.
- Memory-IO bound regime: distributing inference across more GPUs reduces per-GPU batch size, pushing into memory-bound territory where more devices don't help.
- Speedups: 2.77x (1.5B), 2.02x (7B), 1.49x (32B) — diminishing returns at scale as training becomes the bottleneck.

### RollArt (ByteDance, Dec 2025)
**Paper**: https://arxiv.org/abs/2512.22560

Disaggregated RL infrastructure at 3,000+ GPUs. The most detailed measurement of where time actually goes.

**The critical finding that challenges "inference dominates"**:
- In successful rollouts: LLM generation 54%, env init 15%.
- In failed rollouts: `env.reset` consumes **78% of rollout time**. Failed iterations: 513s avg vs 366s success.
- Environment failures happen **~once every 10 iterations** — not rare corner cases.
- Root cause: network contention from hundreds of workers simultaneously pulling Docker images.
- Fix: multi-tiered caching with internal image registry mirror → >99.99% env.reset success rate.

**Other findings**:
- Dedicated reward GPUs achieved only 7.4% utilization. Serverless deployment → 88%.
- At 3,000+ GPUs, after optimizing inference, `get_batch` consumed 62% of iteration time because rollouts couldn't generate trajectories fast enough. Optimizing one thing exposes the next bottleneck.
- Weight sync: 29.6s over TCP vs 9.4s over RDMA (3.14x difference).

### NVIDIA ProRL Agent (Mar 2026)
**Paper**: https://arxiv.org/abs/2603.18815

Decoupled "Rollout-as-a-Service" architecture.

**Key findings**:
- Tmux overhead: replacing tmux-based terminal multiplexing with direct ptyprocess reduced per-command latency from 0.78s to 0.42s (46% improvement). Non-trivial at scale.
- Token retokenization drift: when text trajectories are retokenized, token sequences differ from rollout-time generation. Subtle correctness bug that corrupts training signal. Fix: propagate token IDs unchanged throughout pipeline.
- HPC clusters forbid Docker daemons. They use Singularity (.sif files) with fakeroot simulation.
- Three-stage pipeline (INIT/RUN/EVAL) allows phases to overlap across jobs, preventing slow evaluations from stalling rollout generation.
- Min-heap load balancer routes entire tasks to single inference backends to maximize prefix cache reuse.

### RepoForge (Jul 2025)
**Paper**: https://arxiv.org/abs/2508.01550

End-to-end data curation pipeline for SWE agent training.

**Storage quantification**:
- 1.4 GB per Docker image baseline, ~7 GB per running container.
- At 128 concurrent: 896 GB runtime storage. At 7,304 tasks: exceeds 10 TB.
- **14x storage reduction** via automated dependency merging (thousands of images → 937 shared images) and minimal runtime environments. Per-instance: 1.4 GB → 102 MB.

## Evaluation infrastructure at scale

### AI21 — 200,000 SWE-bench runs
**Blog**: https://www.ai21.com/blog/scaling-agentic-evaluation-swe-bench/

The most operationally honest writeup about what breaks at scale.

**What broke**:
- Attempted to provision ~16,000 Docker containers for one evaluation window. Failed due to resource contention.
- Fresh K8s pods independently downloaded same files from HuggingFace → rate-limited thousands of times.
- Docker-based design assumed `docker run` works inside K8s pods → privileged access complications.
- Sequential evaluation thinking couldn't handle "long, branching, and stateful" agent trajectories.

**Key pivot**: Identified what can be shared (repos, MCP servers, dependencies) vs what needs isolation (execution state). Multi-tenant shared environments cut evaluation from hours to ~20 minutes.

**Other lessons**: Separating patch generation from test evaluation enabled retry without regeneration.

### Nebius — SWE-rebench infrastructure
**Blog**: https://nebius.com/blog/posts/infrastructure-behind-swe-rebench

Running 8,000+ K8s pods for large-scale SWE-bench data collection.

**What broke**:
- kubectl status inference not available in Python SDK — reimplemented pod tracking to prevent indefinite pending states.
- Zombie pods from killed agent processes consumed resources → automated cron cleanup.
- Disk I/O was the bottleneck for repo processing → tmpfs mounts for intermediate work.
- Rate-limited by PyPI, Docker Hub, Ubuntu archives → needed internal mirrors.
- Container-in-container was painful → switched to rootless Buildah/Podman.
- Per-instance tuning: median usage for CPU requests, conservative limits (4 CPUs, 16 GB).

### Epoch AI — SWE-bench in one hour
**Blog**: https://epoch.ai/blog/swebench-docker

67 GB for all 2,290 SWE-bench instances (10x smaller than official via layer deduplication). MIT licensed. Full SWE-bench Verified in 62 minutes on a 32-core machine.

## Surveys and overviews

### "When LLMs Grow Hands and Feet" — Jiachen Liu (Sep 2025)
**Blog**: https://amberljc.github.io/blog/2025-09-05-agentic-rl-systems.html

Best architectural overview of the agentic RL systems landscape.

**Key observations**:
- "Simply plugging AI agent rollout into a traditional LLM RL framework doesn't work." Existing systems built for stateless single-turn, not multi-step tool-using agents.
- Traditional frameworks max out at ~8 concurrent rollouts with Docker containers. Production needs 80-100+ per node.
- Three major challenges: integration complexity (heterogeneous agents), environment management bottleneck (sandbox scaling), long-tail task problem (variable completion times).
- Remaining unsolved: agent-aware scheduling, reproducibility across distributed environments, sparse reward credit assignment.

## Cross-cutting themes

**What every team hits, roughly in order**:
1. Docker image storage explodes (RepoForge: 10+ TB, SWE-MiniSandbox: 605 GB vs 89 GB optimized)
2. Container startup latency dominates at scale (RollArt: env.reset is 78% of time during failures)
3. I/O contention is the real ceiling (SWE-MiniSandbox: both approaches converge at N=256 due to I/O)
4. Kernel overhead accumulates silently (35.3% of prep time from namespace/mount/chroot operations)
5. DNS/control plane becomes the bottleneck once you fix everything else (PrimeIntellect: CoreDNS overwhelm)
6. External registry rate limits (AI21: HuggingFace; Nebius: PyPI/Docker Hub/Ubuntu)

**What nobody has built** (the fruit-rollout opportunity):
- Overlayfs / CoW between concurrent sandboxes on the same node
- Content-addressable deduplication of repo state
- Shared package caches across concurrent rollouts
- Reset-and-reuse environment pools (not just warm startup pools)
- Unified measurement framework for per-rollout CPU/memory/disk cost

---

## Benchmark metrics

The metrics below are what prior work uses to evaluate sandbox/environment infrastructure. We should measure all of these so we can compare directly and avoid optimizing one dimension while regressing on others.

### Per-environment metrics

| Metric | Unit | Who measures it | Why it matters |
|--------|------|----------------|----------------|
| **Storage per instance** | MB | SWE-MiniSandbox (0.27 MB/task SWE-smith, 178 MB/task SWE-bench Verified), RepoForge (1.4 GB baseline → 102 MB optimized) | Storage explodes at N=256+. Determines how many envs fit on a node. |
| **Environment prep time** | seconds | SWE-MiniSandbox (23.6s vs 88.9s Docker), RepoForge (58s vs 537s Docker build) | Directly gates rollout start. Dominates failed iterations. |
| **Per-command execution latency** | seconds | ProRL (0.42s optimized vs 0.78s with tmux), PrimeIntellect (2.5s via K8s API vs sub-second direct) | Per-step overhead × dozens of steps per rollout. Adds up. |
| **Memory per running instance** | MB | SWE-MiniSandbox (implicit), RepoForge (~7 GB per running container baseline) | At N=256, determines RAM ceiling. CoW/sharing directly reduces this. |
| **Timeout/failure rate per instance** | count | SWE-MiniSandbox (0.31-0.39 vs 0.83-0.93 Docker), RollArt (~10% of iterations) | Failures dominate aggregate training time. Lower = more stable training. |
| **Reward computation time** | seconds | SWE-MiniSandbox (10-11s vs 15-16s Docker) | Includes test suite execution. Often the longest single step. |

### Concurrency/scaling metrics

| Metric | Unit | Who measures it | Why it matters |
|--------|------|----------------|----------------|
| **Amortization ratio** | ratio (N×single / actual-N) | fruit-rollout (our key metric), implied by all others | The core question: how much cheaper is N concurrent vs N × single? |
| **Prep time at N=128** | seconds | SWE-MiniSandbox (20.1s vs 87.5s Docker) | Mid-scale concurrency. I/O contention starts to matter. |
| **Prep time at N=256** | seconds | SWE-MiniSandbox (116.3s vs 123.8s Docker, single node) | High concurrency. Both approaches converge due to I/O ceiling. |
| **Prep time at N=256 (multi-node)** | seconds | SWE-MiniSandbox (20.7s on 2 nodes vs 113.7s Docker) | Multi-node scaling. Namespace approach scales linearly; Docker doesn't. |
| **I/O bandwidth utilization** | MB/s | SWE-MiniSandbox (modeled at ~2000 MB/s budget) | The actual ceiling at high concurrency. |
| **Kernel overhead fraction** | % of prep time | SWE-MiniSandbox (35.3% from namespace/mount/chroot) | Irreducible cost of isolation. Sets the floor for any namespace-based approach. |
| **Total storage at N concurrent** | GB | RepoForge (896 GB at N=128 Docker, >10 TB at N=7304) | Disk capacity planning. CoW/dedup directly reduces this. |

### System-level / training integration metrics

| Metric | Unit | Who measures it | Why it matters |
|--------|------|----------------|----------------|
| **Rollout throughput** | instances/sec | ProRL (0.37 inst/s), RollArt (2.65-4.58× over sync) | End-to-end measure of how fast the environment layer feeds training. |
| **GPU utilization** | % | ProRL (78% with load balancing, 42% without), RollArt (7.4% reward GPU → 88% serverless) | Environment bottlenecks show up as GPU idle time. |
| **Training iteration time** | seconds | RollArt (365.7s success, 513.3s failure) | The metric the trainer cares about. Env overhead is a component. |
| **Weight sync latency** | seconds | RollArt (6.9-29.6s TCP, 5.5-9.4s RDMA depending on model size) | Not our layer, but determines how much latency budget the env layer has. |
| **env.reset success rate** | % | RollArt (>99.99% after caching fix) | Reliability metric. Failed resets are the #1 training destabilizer. |
| **Time breakdown** | % | RollArt (54% generation, 23% training, 15% env init, 8% other — successful iterations) | Where the wall time actually goes. Our target is the env init fraction. |
| **Data staleness** | policy versions behind | AReaL (η=4-8 is safe, unbounded hurts) | Async training tolerance. Faster envs → less staleness → better training signal. |
| **End-to-end training speedup** | × | AReaL (1.49-2.77× over sync), RollArt (2.05× over veRL+) | The metric that matters for cost. |

### Metrics we should add (not measured by prior work)

| Metric | Unit | Why |
|--------|------|-----|
| **CoW page fault overhead** | microseconds | overlayfs adds copy-on-write page faults on first write. Need to measure this is negligible vs I/O savings. |
| **Shared layer hit rate** | % of file reads served from shared lower layer | Measures how effectively CoW sharing works for real traces. |
| **Environment reset time** | milliseconds | Time to reset a warm environment (clear upper layer, reset state) vs full teardown+rebuild. The pooling payoff. |
| **Cache hit rate** | % of tool calls served from cache | Content-addressable caching effectiveness across concurrent rollouts. |
| **Dependency dedup ratio** | ratio | Unique bytes stored / total bytes referenced across N environments. Measures content-addressable dedup effectiveness. |
| **Peak I/O bandwidth per env** | MB/s | Per-environment I/O demand, to model when the I/O ceiling binds. |

---

## Ideas from prior work

### Dependency graph optimization (extends RepoForge's image merging)

RepoForge achieved 14x storage reduction by merging thousands of Docker images into 937 shared images and installing only what each task needs. This can be pushed further:

**The idea**: Build a dependency graph across all environment specs in a training run. Packages form a DAG (e.g., `react` depends on `loose-envify` depends on `js-tokens`). Instead of per-environment `node_modules/`, construct a global content-addressable package store (like pnpm's) and create per-environment views as read-only bind mounts with only the needed subset.

**Why it compounds with CoW**: The overlayfs lower layer contains the shared dependency tree. Each rollout's upper layer only materializes files the agent actually modifies. Combined with the dependency graph, you get:
1. One copy of each package version on disk (content-addressed)
2. Per-environment views constructed as bind mounts (zero copy)
3. Agent writes captured in thin CoW upper layer
4. Reset = drop upper layer, remount (milliseconds)

**How to build it**:
- Parse `package-lock.json` / `requirements.txt` / `Cargo.lock` from environment specs
- Build a union dependency graph across all concurrent environments
- Pre-populate a content-addressable store keyed by `hash(package-name, version, platform)`
- Construct per-environment filesystem views with hardlinks or bind mounts from the store
- Measure the dedup ratio: total referenced bytes / unique stored bytes

This is essentially pnpm's architecture applied to the rollout environment layer, but across all concurrent rollouts on a node rather than within a single project.

**Expected impact**: SWE-bench environments are heavily Python (pip/conda). A single training run might have 256 environments all needing slightly different subsets of the same ~50 popular packages. Content-addressed dedup should reduce package storage from O(N × packages) to O(unique_packages), with per-environment views as metadata-only operations.
