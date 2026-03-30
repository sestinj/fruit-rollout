# fruit-rollout: Trace-Based Benchmark for RL Rollout Environments

## Context

Make RL coding agent rollouts cheaper by measuring where CPU/memory/disk goes under concurrency, then building optimized backends that share resources across concurrent sandboxes. Production systems like prime-rl run 256 sandboxes/node with zero sharing — each gets its own full filesystem, dependencies, and repo copy. The optimization target is the **amortization ratio**: N concurrent rollouts should cost far less than N × single.

## Root Cause

No tooling exists to benchmark the *per-rollout resource cost* of sandbox environments under concurrency, or to compare alternative backends (overlayfs, shared caches, warm pools) against the naive baseline. Without this, optimization is guesswork. The prime-rl ecosystem focuses entirely on GPU throughput metrics (MFU, tokens/sec) — environment CPU cost isn't even measured.

## Key Insight: A Rollout Is More Than Tool Calls

A tool call trace alone doesn't define a rollout. The agent operates *within an environment* — a specific repo at a specific commit, with specific tools installed, possibly with `npm install` already done. Without capturing this environment spec, traces are unreplayable (or replay results are meaningless because you're measuring environment setup variance, not the actual work).

A **rollout** is:

```
Rollout = EnvironmentSpec + Trace
```

Where:
- **EnvironmentSpec** defines the starting state (repo, commit, setup commands, installed tools)
- **Trace** is the sequence of agent tool calls within that environment

This matters for measurement because the same trace replayed in a cold environment vs a warm one will show wildly different numbers. And it matters for optimization because the biggest wins (overlayfs, package caching, process pooling) all target the environment setup, not the tool calls themselves.

## Rollout Format

```json
{
  "id": "rollout-001",
  "environment": {
    "repo": "https://github.com/user/project.git",
    "commit": "abc123",
    "setup_commands": [
      "npm install",
      "npm run build"
    ],
    "env_vars": {
      "NODE_ENV": "development"
    },
    "tools_required": ["node", "npm", "tsc"]
  },
  "trace": {
    "session_id": "session-xxx",
    "steps": [
      {
        "tool": "Read",
        "params": { "path": "src/index.ts" },
        "expected_output_hash": "sha256:..."
      },
      {
        "tool": "Edit",
        "params": {
          "path": "src/index.ts",
          "old_string": "function foo()",
          "new_string": "function bar()"
        }
      },
      {
        "tool": "Bash",
        "params": { "command": "npm test" },
        "expected_exit_code": 0
      }
    ]
  },
  "metadata": {
    "extracted_from": "claude-code-session",
    "extracted_at": "2026-03-22T...",
    "original_duration_ms": 45000
  }
}
```

### Environment Sources

For Phase 1, we support three kinds of environment specs:

1. **Git repo + commit** — clone repo, checkout commit. Most realistic.
2. **Local directory** — copy or bind-mount an existing dir. Fast for testing.
3. **Null environment** — empty temp dir. For synthetic traces that create their own files.

Setup commands run after the environment is materialized. This is where `npm install`, `cargo build`, etc. go — and it's also where much of the CPU cost lives in real rollouts.

## Risks

| Risk | Level | Mitigation |
|------|-------|------------|
| SQLite only has 3 sessions / 281 messages | Low | Synthetic traces cover this gap. More sessions accumulate over time. |
| Bash commands may fail during replay (missing deps, network) | Medium | Record failures as results, don't abort. |
| macOS vs Linux resource measurement APIs differ | Medium | Abstract behind trait. macOS for dev, Linux for prod. |
| Environment setup dominates measurement noise | High | Measure setup and trace execution separately. Report both. |
| Git clone in replay adds network dependency | Medium | Support local dir mode. Cache clones. |

## Implementation

**Language: Rust** — better fit for eventual FUSE/overlayfs/process work.

```
fruit-rollout/
├── Cargo.toml
├── src/
│   ├── main.rs              clap CLI entrypoint
│   ├── trace.rs             Rollout/Trace/Step types, JSON serde
│   ├── environment.rs       EnvironmentSpec + materialization (git clone, local copy, null)
│   ├── extract.rs           SQLite parsing — match tool_use to tool_result, infer env spec
│   ├── replay/
│   │   ├── mod.rs           Backend trait + engine loop
│   │   └── baseline.rs      Baseline: real temp dir, real Command
│   ├── measure.rs           Resource measurement: CPU, RAM, disk I/O, wall time
│   ├── swarm.rs             Concurrent N-trace replay for amortized measurement
│   └── report.rs            Text table from result JSONs
└── testdata/
    ├── synthetic-null-env.json       Trace with null environment (self-contained)
    ├── synthetic-local-env.json      Trace that needs a local project dir
    └── sample-repo/                  Tiny repo for testing local env mode
        ├── package.json
        └── src/
            └── index.ts
```

### CLI

```
# Extract traces from Claude Code sessions
fruit-rollout extract --db ~/.claude/__store.db --all --out traces/

# Replay a single trace
fruit-rollout replay --trace traces/rollout-001.json --backend baseline

# Replay with environment override (use local dir instead of git clone)
fruit-rollout replay --trace traces/rollout-001.json --backend baseline --env-override local:/path/to/repo

# Concurrent replay
fruit-rollout swarm --traces traces/ --backend baseline --concurrency 10

# View results
fruit-rollout report --results results/
```

### Resource measurement (measure.rs)

Measured in **two phases** per rollout:

| Phase | What it captures |
|-------|-----------------|
| **Setup** | Environment materialization: git clone, npm install, setup commands |
| **Execution** | The actual agent tool call trace |

This separation is critical — the biggest optimization opportunities are in setup (overlayfs, package caching, snapshots), and we need to measure them independently.

| Metric | Source (macOS) | Source (Linux) |
|--------|---------------|----------------|
| CPU time (user+sys) | getrusage | getrusage |
| Peak RAM (RSS) | getrusage maxrss | /proc/pid/status VmHWM |
| Disk I/O bytes | ru_inblock/ru_oublock | /proc/pid/io |
| Disk space delta | du before/after | du before/after |
| Wall time | Instant::now | Instant::now |
| Network (later) | — | /proc/pid/net/dev |

### Swarm mode (swarm.rs)

Replays N traces concurrently against a shared backend. Measures:
- Total CPU for N rollouts vs N × single (amortization ratio)
- Shared cache hit rates
- Aggregate peak memory (N concurrent vs N × single)
- Throughput (rollouts/second)
- **Setup amortization** — how much setup cost is saved when N rollouts share the same base environment

Backend interface gains `SharedState` for cross-rollout resources (cache dirs, CoW layers, etc.).

## Phase 1 Proof of Concept

Goal: Get something running end-to-end so we can see real numbers.

### Minimum viable test

1. Define rollout format (trace.rs, environment.rs) — types compile, synthetic JSON round-trips
2. Build null-env replay — create temp dir, execute tool calls, measure wall time + exit codes
3. Build local-dir replay — copy a local project dir, run setup commands, then execute trace
4. `fruit-rollout replay` on a synthetic trace reports non-zero CPU/wall/memory
5. Results written as JSON, `fruit-rollout report` prints a readable summary

### What we defer

- SQLite extraction (extract.rs) — useful but not blocking; we can hand-write traces
- Git clone environment mode — adds network complexity
- Swarm mode — need single replay working first
- Cross-platform measurement — Linux only for now

## Validation Plan

How to prove the value proposition without running a full GPU training loop.

### Step 0: Trace corpus from public data -- DONE

Converter implemented: `scripts/convert_trajectories.py`. Supports streaming from HuggingFace (no full dataset download needed). Extracts commit SHAs from SWE-smith instance IDs. Tested with Kwai-Klear 66K dataset.

```bash
pip install datasets
python scripts/convert_trajectories.py --dataset kwai --out traces/kwai/ --limit 1000
```

### Step 1: Docker environments (requires dedicated machine with ~67 GB disk)

Pull the [Epoch AI SWE-bench Docker images](https://github.com/epoch-research/SWE-bench) — 67 GB for all 2,290 instances, MIT licensed. Docker backend implemented (`docker-seq`, `docker-wave-4` profiles) but requires Docker daemon. Use a dedicated machine with Docker for this step.

### Step 2: Baseline measurement at concurrency -- DONE (git-based)

First real results on 30 SWE-smith trajectories from oauthlib repo, concurrency=4:

| Backend | Total Setup | Avg Setup/Rollout | Setup Speedup |
|---------|------------|-------------------|---------------|
| baseline | 5,366ms | 178ms | 1x |
| cached | 3,774ms | 125ms | 1.4x |
| hardlink | 1,227ms | 40ms | **4.4x** |
| overlayfs | 971ms | 32ms | **5.5x** |

At concurrency=8, baseline setup degrades (178ms→235ms) while optimized backends stay flat — confirming the amortization hypothesis.

```bash
# Reproduce
TRACES=$(ls traces/kwai/*.json | head -30 | tr '\n' ' ')
./target/release/fruit-rollout swarm --traces $TRACES \
  --profiles baseline-wave-4 cached-wave-4 hardlink-wave-4 overlayfs-wave-4
```

### Step 3: Docker baseline comparison (requires dedicated machine)

Run the same traces through the Docker backend (`docker-seq`, `docker-wave-4`) on a machine with Docker. Compare setup cost of fresh containers vs overlayfs/hardlink. This is the production-realistic comparison that matches how prime-rl actually runs.

### Step 4: Live validation (optional, $50-200)

Run [OpenHands](https://github.com/All-Hands-AI/OpenHands) evaluation on 50-100 SWE-bench Verified instances (~$3/instance) to generate traces with full per-step timing. Or use `verifiers` + a cheap local model (Qwen3-0.6B on 1 GPU) via `prime eval run` to generate traces that match the exact prime-rl protocol.

### Step 5: Integration test (optional, requires GPU cluster)

Run prime-rl's `qwen30b_swe` example with our backend replacing `prime-sandboxes`. This is the full end-to-end validation. Only needed once the optimized backends are working and the amortization ratio is proven.

## Phase 2: Optimization Backends (future)

Once baseline measurement works, build alternative backends:
- **overlayfs** — CoW filesystem, shared read-only base layers. 256 sandboxes on the same node share a single base image; each gets a thin writable upper layer. This is where the biggest memory/disk savings live.
- **cached** — content-addressable package store, compilation cache. `npm install` with the same lockfile hits a shared cache instead of downloading + extracting again.
- **pooled** — pre-warmed environment pool, reset-and-reuse. Instead of create/destroy per rollout, reset a warm environment to a snapshot. PrimeIntellect does warm *pod* pools but not warm *filesystem* pools with reset.

Each backend implements the same trait. Swarm mode benchmarks them against baseline using identical traces. The key comparison is the amortization ratio at N=256 (matching prime-rl's per-node concurrency).

## Phase 3: Sandbox Service (future)

A drop-in sandbox execution service compatible with the `verifiers` / `prime-sandboxes` protocol:

```
create_sandbox(cpu, mem, disk) → sandbox_id
execute_command(sandbox_id, command, working_dir, timeout) → stdout, stderr, exit_code
destroy_sandbox(sandbox_id)
```

This is the actual interface used by prime-rl's `SandboxEnv`. If we can serve this API backed by overlayfs + shared caches + warm pools, we plug directly into the existing ecosystem. The target: same correctness, 5-10x lower per-node resource usage at 256 concurrent sandboxes.

### Integration Point

prime-rl's architecture makes this straightforward to adopt:
- `env_server.py` spawns a `ZMQEnvServer` from the `verifiers` library
- `SandboxEnv.setup_state()` calls `CreateSandboxRequest` via the `prime-sandboxes` SDK
- `SandboxEnv.bash()` calls `execute_command` on the sandbox
- We replace the backend behind this SDK — the orchestrator, inference, and training code are unchanged
