# fruit-rollout: Trace-Based Benchmark for RL Rollout Environments

## Context

Make RL coding agent rollouts cheaper by measuring where CPU goes. Need a benchmark before optimizing — extract real traces from Claude Code sessions, replay them, measure resources.

## Root Cause

No tooling exists to extract agent tool-call sequences from Claude Code and replay them under measurement. Without this, optimization is guesswork.

## Risks

| Risk | Level | Mitigation |
|------|-------|------------|
| SQLite only has 3 sessions / 281 messages | Low | Synthetic traces cover this gap. More sessions accumulate over time. |
| Bash commands may fail during replay (missing deps, network) | Medium | Record failures as results, don't abort. |
| macOS vs Linux resource measurement APIs differ | Medium | Abstract behind trait. macOS for dev, Linux for prod. |

## Implementation

**Language: Rust** — better fit for eventual FUSE/overlayfs/process work.

```
fruit-rollout/
├── Cargo.toml                            (new)
├── src/
│   ├── main.rs                           (new) clap CLI entrypoint
│   ├── trace.rs                          (new) Trace/Step types, JSON serde
│   ├── extract.rs                        (new) SQLite parsing — match tool_use to tool_result ★
│   ├── replay/
│   │   ├── mod.rs                        (new) Backend trait + engine loop ★
│   │   └── baseline.rs                   (new) Baseline: real temp dir, real Command
│   ├── measure.rs                        (new) Resource measurement: CPU, RAM, disk I/O, wall time
│   ├── swarm.rs                          (new) Concurrent N-trace replay for amortized measurement ★
│   └── report.rs                         (new) Text table from result JSONs
└── testdata/synthetic/
    ├── edit-compile-test.json            (new)
    └── npm-install.json                  (new)
```

### CLI

```
fruit-rollout extract --db ~/.claude/__store.db --all --out traces/
fruit-rollout replay --trace traces/session-xxx.json --backend baseline [--init-dir /path/to/repo]
fruit-rollout swarm --traces traces/ --backend baseline --concurrency 10
fruit-rollout report --results results/
```

### Resource measurement (measure.rs)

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

Backend interface gains `SharedState` for cross-rollout resources (cache dirs, CoW layers, etc.).

## Proof

1. `fruit-rollout extract --all` produces valid trace JSON from existing SQLite sessions
2. `fruit-rollout replay` on synthetic trace reports non-zero CPU/wall/memory
3. `fruit-rollout swarm` on 3+ traces shows aggregate resource stats
4. `fruit-rollout report` prints comparison table
