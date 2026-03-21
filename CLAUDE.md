# fruit-rollout

## Motivation

RL training for long-horizon coding agents is brutally expensive on CPU. Each "rollout" — where the agent takes a sequence of actions in a sandboxed container (reading/writing files, running bash commands, compiling, testing) — requires real compute for every step. At massive scale (millions of rollouts), the CPU bill dominates. The LLM inference is already the expensive part; the environment execution shouldn't be.

The practical trigger: watching Claude Code sessions run tool calls — file reads, writes, bash commands like `tsc`, `npm test`, `eslint` — and realizing that in an RL training loop, each of those steps runs in its own container, often redundantly across parallel rollouts. Thousands of containers all running `npm install` with the same `package.json`. Thousands of `tsc` cold-starts. Full repo copies for every rollout when the agent only touches 3 files.

## Goal

Build tooling to measure and then drastically reduce the CPU cost of RL rollout environments for coding agents.

**Phase 1 (current):** Measurement. Extract real traces from Claude Code sessions, replay them, and measure exactly where CPU/memory/disk goes. You can't optimize what you can't measure.

**Phase 2:** Optimization. Build alternative environment backends (overlayfs, tool shims, lazy filesystems, shared caches, process pooling) and benchmark them against the baseline using the same traces.

**Phase 3:** Production system. A rollout environment service that can run thousands of concurrent rollouts with dramatically lower per-rollout cost.

## Language

Rust. Chosen because the eventual work involves FUSE filesystems, process management, syscall-level measurement, and overlayfs — all areas where Rust's systems-level control matters.

## Key Data Source

Claude Code sessions on this machine provide realistic rollout traces. The tool call sequences (file reads, writes, bash commands) are exactly what an RL coding agent would do. Data lives in `~/.claude/__store.db` (SQLite with structured tool call JSON) and `~/.claude/debug/` (debug logs with timing data).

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
