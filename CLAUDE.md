# fruit-rollout

## Motivation

RL training for long-horizon coding agents is brutally expensive on CPU. Each "rollout" — where the agent takes a sequence of actions in a sandboxed container (reading/writing files, running bash commands, compiling, testing) — requires real compute for every step. At massive scale (thousands of concurrent rollouts), the CPU bill is enormous and entirely unoptimized.

The concrete picture: PrimeIntellect's INTELLECT-3.1 runs 4,000+ concurrent sandboxes during training, each allocated 2 CPU cores + 4GB RAM + 4GB disk. That's ~8,000 CPU cores just for environment execution in a single training run. Every sandbox is fully independent — its own filesystem, its own copy of the repo, its own installed dependencies. 256 sandboxes on the same node, all with their own copy of the same repo and the same `node_modules/`.

The industry has solved sandbox *startup latency* (PrimeIntellect's Prime Sandboxes achieve sub-second provisioning). Nobody has solved sandbox *runtime sharing* — overlayfs between concurrent sandboxes, shared package caches, reset-and-reuse pools. The wins compound with concurrency, which is exactly the regime production RL training operates in.

## Prior Art: prime-rl (PrimeIntellect)

[prime-rl](https://github.com/PrimeIntellect-ai/prime-rl) is the leading open-source async RL framework for coding agents. Understanding its architecture informs where fruit-rollout fits.

**Architecture**: Three decoupled async components — Inference (vLLM), Orchestrator (rollout coordination), Trainer (FSDP2). Off-policy by design: inference generates rollouts from a policy up to k steps behind the trainer, eliminating sync barriers.

**Environment execution**: Delegated to the [verifiers](https://github.com/willccbb/verifiers) library → `SandboxEnv` → `prime-sandboxes` SDK → Kubernetes pods. Each rollout gets a fresh sandbox via `create(cpu, mem, disk) → execute_command(id, cmd) → destroy(id)`.

**What they optimized (startup latency)**:
- Rust gateway bypassing K8s API server (was hitting 2.5s/command at scale)
- `nsenter` + privileged sidecar for direct namespace injection
- Container Image Streaming (lazy pull — sandbox operational before full download)
- Warm pod pools for static runtimes
- 20,000+ pre-built Docker images for SWE repos
- Sandbox provisioning overlapped with first-turn model reasoning

**What they did NOT optimize (runtime sharing)** — this is our target:
- No overlayfs / CoW between sandboxes on the same node
- No shared package caches across concurrent rollouts
- No content-addressable deduplication of repo state
- No reset-and-reuse environment pools
- Each of 256 sandboxes/node has its own full filesystem copy
- No measurement framework for per-rollout CPU/memory cost

The SWE-World paper (in their ecosystem) explicitly names the problem: *"repeatedly spawning and managing containers for rollouts and validation consumes massive memory, CPU, and storage resources and often destabilizes the training infrastructure."*

## Goal

Build tooling to measure and then drastically reduce the CPU/memory/disk cost of concurrent RL rollout environments for coding agents. The target is **runtime sharing** — making N concurrent sandboxes on the same node cost dramatically less than N × single sandbox.

**Phase 1 (current):** Measurement. Replay realistic rollout traces (from Claude Code sessions and synthetic sandbox workloads) and measure exactly where CPU/memory/disk goes, especially under concurrency.

**Phase 2:** Optimization. Build alternative environment backends (overlayfs, shared caches, warm pools) and benchmark them against the baseline using the same traces. The key metric is the **amortization ratio**: total resources for N concurrent rollouts vs N × single.

**Phase 3:** Production sandbox service. A drop-in replacement for the sandbox execution layer that speaks the same `create → execute_command → destroy` protocol used by systems like prime-rl/verifiers, but backed by shared CoW filesystems, package caches, and environment pools.

## Language

Rust. Chosen because the eventual work involves FUSE filesystems, process management, syscall-level measurement, and overlayfs — all areas where Rust's systems-level control matters.

## Key Data Sources

1. **Public SWE trajectory datasets** — hundreds of thousands of real agent rollouts with full command sequences, freely available on HuggingFace:

   | Dataset | Trajectories | Format | Why it matters |
   |---------|-------------|--------|----------------|
   | [Kwai-Klear/SWE-smith-mini_swe_agent_plus-trajectories-66k](https://huggingface.co/datasets/Kwai-Klear/SWE-smith-mini_swe_agent_plus-trajectories-66k) | 66K | 1 bash cmd per message | **Exact same agent scaffold as INTELLECT-3** |
   | [nebius/SWE-agent-trajectories](https://huggingface.co/datasets/nebius/SWE-agent-trajectories) | 80K | JSON .traj | Largest single dataset, CC-BY-4.0 |
   | [nebius/SWE-rebench-openhands-trajectories](https://huggingface.co/datasets/nebius/SWE-rebench-openhands-trajectories) | 67K | Structured tool calls | OpenAI function-calling format, closest to sandbox protocol |
   | [nvidia/Nemotron-SWE-v1](https://huggingface.co/datasets/nvidia/Nemotron-SWE-v1) | 59K | OpenHands format | From NVIDIA's ProRL "Rollout-as-a-Service" |
   | [SWE-bench/SWE-smith-trajectories](https://huggingface.co/datasets/SWE-bench/SWE-smith-trajectories) | 26K | Tool/XML/ticks | Generated by Claude 3.7 Sonnet |

   Each trajectory contains the full sequence of bash commands, file edits, and stdout/stderr — exactly what runs inside a sandbox during RL training. Combined with SWE-bench task definitions (repo + commit), these reconstruct complete `EnvironmentSpec + Trace` rollouts.

2. **Public Docker images for SWE-bench environments**:
   - [Epoch AI](https://github.com/epoch-research/SWE-bench): **67 GB** for all 2,290 SWE-bench instances (10x smaller than official via layer dedup). MIT licensed. Can run SWE-bench Verified in 62 min on a 32-core machine.
   - [Official SWE-bench](https://hub.docker.com/u/swebench): ~2,294 instance images, ~120 GB at env level.
   - [SWE-smith](https://hub.docker.com/u/jyangballin): 250+ repo images.

3. **Claude Code sessions** on this machine as a secondary trace source. Data in `~/.claude/__store.db`.

## Competitive Landscape

[SWE-MiniSandbox](https://arxiv.org/abs/2602.11210) (Feb 2026) is the closest existing work — uses mount namespaces + chroot instead of Docker. Published numbers at 128-256 parallel envs: 5% storage, 27% setup time, 74% rollout time vs Docker baseline. They don't do overlayfs or content-addressable caching — room to go further. No reusable benchmarking tool published.

## Architecture

See `PLAN.md` for the implementation plan. The core idea:

1. **Traces** — JSON files describing a sequence of tool calls (Bash, Read, Write, Edit, etc.)
2. **Backends** — pluggable environment implementations (baseline = real temp dir + real commands, optimized = CoW fs + tool shims + caches)
3. **Replay engine** — executes traces against a backend while measuring resources
4. **Swarm mode** — concurrent multi-trace replay to measure amortized costs (where shared caches, CoW, etc. pay off)

## Build & Run

```bash
cargo build --release
# Extract traces from Claude Code sessions
./target/release/fruit-rollout extract --db ~/.claude/__store.db --all --out traces/
# Replay a trace
./target/release/fruit-rollout replay --trace traces/session-xxx.json --backend baseline
# Concurrent replay
./target/release/fruit-rollout swarm --traces traces/ --backend baseline --concurrency 10
# View results
./target/release/fruit-rollout report --results results/
```
