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
