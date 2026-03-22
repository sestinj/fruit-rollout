# Ideas & Optimization Directions

## Filesystem Layer (Highest Leverage)

### Copy-on-Write Snapshots
Every rollout gets a read-only lower layer (repo + toolchain) and a thin writable upper layer via overlayfs. Forking an environment becomes a metadata-only operation. Structure layers so the read-only portion is maximally large — `node_modules/` (hundreds of MB) should always be shared.

### Content-Addressable Package Store
Like pnpm but for the rollout infra. Global CAS for all packages across all rollouts. Construct `node_modules/` as a read-only FUSE mount with symlinks to the store. Eliminates terabytes of duplication at scale.

### Lazy Filesystem Materialization
Most files in a repo are never read during a typical rollout. Build a FUSE filesystem that:
- Starts with only a metadata tree (filenames, sizes, permissions)
- Materializes file contents on first read from a backing store
- Writes go to a local tmpfs overlay
- Tracks which files were actually accessed (useful telemetry)

Similar to Google's citc or Microsoft's VFS for Git. A monorepo might have 100K files but the agent touches 50.

### Filesystem Checkpointing
For tree search / beam search over agent trajectories: snapshot the filesystem state cheaply at any step (btrfs snapshots = near-instant). Rewind to a checkpoint and branch if a trajectory looks unpromising. Filesystem cost is basically zero with CoW.

## Process & Container Execution

### CRIU (Checkpoint/Restore in Userspace)
Set up a fully initialized dev environment (node running, TypeScript compiler loaded, deps resolved), then CRIU-snapshot the entire process tree + memory. Spawning a new rollout = restoring from checkpoint. Skips 5-10s of cold-start per rollout. Combine with Firecracker for VM-level snapshots.

### Firecracker microVMs
Real VM isolation in ~125ms boot time. Better security than containers for executing arbitrary agent-generated code. Firecracker supports native snapshot/restore.

### Process Pooling & Pre-warming
Maintain a pool of pre-initialized environments. When a rollout finishes, reset the filesystem (cheap with CoW) and recycle. Amortizes startup costs toward zero.

## Tool Replacement & Acceleration

### Drop-in Fast Replacements
| Slow Tool | Fast Replacement | Speedup |
|-----------|-----------------|---------|
| `tsc` | `swc` (type-stripping) or `esbuild` | 10-100x |
| `webpack` | `esbuild` or `turbopack` | 10-50x |
| `jest` | `vitest` | 2-5x |
| `eslint` | `oxlint` (Rust) | 50-100x |
| `prettier` | `dprint` or `biome` | 10-30x |
| `pip install` | `uv` | 10-100x |
| `npm install` | `pnpm` or `bun install` | 2-10x |

Key insight: for RL training, you often don't need full fidelity. A `tsc` shim could run `swc` first for syntax checking, only invoke real `tsc` type checker if syntax passes, cache results by content hash, and run in persistent server mode.

### Universal Tool Daemon
Lightweight process that intercepts common CLI invocations and routes them to persistent, warm backends:
```
agent runs:  $ tsc --noEmit
intercepted: tool-daemon → sends changed files to warm tsserver → returns errors
actual cost: ~50ms instead of ~5s
```

### Compilation Caching
Content-hash inputs (source + config), cache outputs (artifacts, lint results, test results), share across all rollouts. First `tsc` invocation populates cache, 999 others get instant results. Especially powerful for early rollout steps where many agents explore similar initial actions.

## Execution Optimization

### Short-Circuit Execution
Some commands can be answered without forking a shell:
- `cat file.txt` → read from VFS directly
- `ls -la` → answer from filesystem metadata
- `grep pattern file` → run in-process
- `echo "..." > file` → direct write

Build a command interceptor that pattern-matches common agent commands and handles them in-process. `fork() + exec() + shell parsing` overhead is significant at thousands of invocations per rollout.

### Speculative Execution
Predict likely next commands based on trajectory (after file write, agent almost always runs build/test). Start execution speculatively. If prediction is correct, result is ready instantly.

### Idle Resource Reclamation
During model inference (seconds), the environment is idle. Memory-compress (zswap/zram), reduce CPU to near-zero, or swap to disk. "Serverless for RL environments" — pay for compute only during command execution.

## Infrastructure

### Local Package Registry
Caching proxy (Verdaccio for npm, devpi for pip). First install hits real registry, all subsequent installs across all rollouts served from local cache.

### io_uring for Async I/O
For custom tooling (FUSE, command interceptor), use io_uring. Syscall overhead savings are significant at high operation counts.

### Shared Memory for Common State
Multiple rollouts on same repo share read-only state (AST caches, type info, dependency graphs) via `/dev/shm`.

## WASM-Based Tool Execution

**Status:** Explored, not prioritized. See [WASM_EXPLORATION.md](WASM_EXPLORATION.md) for full analysis.

**Core idea:** Rewrite common agent tools (tsc, eslint, grep, etc.) as WASM modules. Get near-zero startup, perfect isolation, trivially snapshotable memory, and KB-level overhead per instance. Use LLMs to generate purpose-built WASM implementations from tool specifications rather than manually porting.

**Why it's not prioritized for Phase 1-2:** WASM doesn't reduce CPU for equivalent work — it's actually ~1.2-2x slower than native. The real CPU wins come from caching (skip computation entirely) and deduplication (compute once, share results), which work regardless of execution substrate. WASM is primarily a density/isolation story, relevant in Phase 3 when packing 100K+ rollouts per machine matters.

**When it becomes relevant:** If per-rollout memory overhead becomes the binding constraint, or if process startup CPU turns out to dominate (unlikely given caching), or if we need isolation stronger than namespaces but lighter than VMs.

## Training-Specific

### Tiered Fidelity
Early in RL training when the policy is bad, most rollouts fail quickly — use cheap, low-fidelity environments. As policy improves, switch to higher fidelity. Curriculum learning applied to environment cost.

### Environment-Aware Reward Shaping
Since you control the environment, instrument everything. Track which files the agent reads, command timing, whether the agent loops. Useful for reward shaping and diagnosing policy failures.

### Deterministic Replay
Record all I/O at the environment boundary. Replay rollouts without executing anything — useful for reward model training and trajectory analysis.
