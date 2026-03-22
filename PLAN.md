# fruit-rollout: Trace-Based Benchmark for RL Rollout Environments

## Context

Make RL coding agent rollouts cheaper by measuring where CPU goes. Need a benchmark before optimizing — extract real traces from Claude Code sessions, replay them, measure resources.

## Root Cause

No tooling exists to extract agent tool-call sequences from Claude Code and replay them under measurement. Without this, optimization is guesswork.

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

## Phase 2: Optimization Backends (future)

Once baseline measurement works, build alternative backends:
- **overlayfs** — CoW filesystem, shared read-only base layers
- **cached** — content-addressable package store, compilation cache
- **pooled** — pre-warmed environment pool, reset-and-reuse

Each backend implements the same trait. Swarm mode benchmarks them against baseline using identical traces.

## Phase 3: Production System (future)

Rollout environment service. Takes rollout specs via API, runs them against optimized backends, returns results. Scales to thousands of concurrent rollouts.
