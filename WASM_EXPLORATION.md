# WASM-Based Tool Execution for Rollout Environments

*Explored 2026-03-22. Status: interesting long-term, not prioritized for Phase 1-2.*

## The Idea

Instead of running real tools (tsc, eslint, node, grep, etc.) as native processes in each rollout, rewrite them as WASM modules that execute in a lightweight runtime. Potentially use LLMs to generate these reimplementations from tool specifications.

## What You'd Get

| Property | Native process | WASM module |
|----------|---------------|-------------|
| Startup overhead | 10-50ms (fork/exec, dynamic linker, interpreter bootstrap) | ~microseconds (module instantiation) |
| Memory overhead | ~MB (process metadata, heap, shared libs) | ~KB (linear memory, no kernel structures) |
| Isolation | Requires namespaces/cgroups/VMs | Built into execution model (sandbox by default) |
| Snapshotting | Complex (CRIU, Firecracker, kernel state) | Trivial (linear memory = flat byte array, memcpy) |
| Determinism | Non-deterministic (scheduling, timestamps, env) | Deterministic by default (no syscalls, no side effects) |
| Per-operation CPU | Baseline | ~1.2-2x slower (bounds checking, indirect calls) |

## What Already Exists as WASM

| Tool | WASM status | Notes |
|------|-------------|-------|
| TypeScript stripping | **Ready** | `@swc/wasm-typescript` — SWC compiled to WASM |
| TS/JS transpilation | **Ready** | `esbuild-wasm` — full bundler/transpiler |
| TS type checking | **Approaching** | TypeScript 7.0 rewrite (Go) makes WASM target plausible |
| File operations (read/write/edit) | **Trivial** | Just memory operations on a virtual FS |
| grep/sed/awk/cat/ls | **Trivial** | Small, well-specified, easy to reimplement |
| JSON parsing | **Trivial** | |
| Test runners | **Medium** | Runner is simple; code under test needs a JS runtime |
| Package managers (npm, cargo) | **Hard** | Network I/O, script execution, complex resolution |
| Full Node.js | **Hard** | V8 + libuv + native modules |

## The LLM Rewrite Angle

Many tools have clear specifications. An LLM could generate purpose-built WASM modules that implement "the subset of tsc that this rollout needs" rather than the entire compiler:

- `tsc --noEmit` → parse TS, check types, report errors. Spec = TypeScript's type system.
- `eslint` with config → parse JS/TS, apply rules, report violations. Each rule is individually specified.
- `jest` for a test file → discover tests, run them, report pass/fail.

This isn't "compile tsc to WASM" — it's "generate a new tool that behaves like tsc for this specific codebase." Much more tractable, but introduces fidelity risk.

## Why It's Not Prioritized

**WASM doesn't reduce CPU for equivalent computation.** It's actually slower per-operation. The biggest CPU wins come from:

1. **Caching** — don't compute at all (hash inputs → cached output). Works regardless of execution substrate.
2. **Deduplication** — compute once across 10K rollouts. Also substrate-independent.
3. **Setup amortization** — CoW/overlayfs. Also substrate-independent.

WASM's advantages (density, isolation, snapshotting) are primarily relevant at extreme scale (Phase 3, 100K+ concurrent rollouts) where per-rollout memory overhead becomes the binding constraint.

## Hybrid Architecture (If Pursued)

```
Rollout arrives
  → Analyze trace: what tools does it use?
  → For each tool call:
      Can we handle it with a WASM shim?     → fast path (microseconds, KB)
      Unsupported/exotic tool?               → slow path (real process, namespace)
  → Route to appropriate backend
```

Expected coverage: ~95% fast path for typical coding agent workloads (file ops + common build tools). The 5% that needs real execution (docker, curl, complex scripting) falls back to namespace+overlayfs.

## Hard Problems

**Fidelity.** WASM tsc shim must produce exactly the same errors as real tsc, or the RL reward signal is corrupted. Testable by running both paths on a corpus and measuring divergence, but hard to guarantee at the tail.

**Coverage long tail.** Agents use git, python, cargo, make, curl, etc. Each needs a shim or fallback. The question is whether the distribution is concentrated enough that a small number of shims covers most rollouts.

**Extensible runtimes.** Jest loads arbitrary user code, uses require(), spawns child processes. You can't easily WASM-ify tools that are themselves extensible runtimes — the execution boundary leaks.

## Comparison to Morph Cloud / Firecracker

Morph Cloud (cloud.morph.so) solves a related problem: sub-250ms snapshot/branch/restore of full VMs, likely built on Firecracker microVMs. Their "Infinibranch" gives you CoW forking at the VM level.

| | Morph/Firecracker | WASM shims | Our approach (namespace+overlayfs) |
|---|---|---|---|
| Per-instance overhead | ~5MB | ~KB | ~1-2MB |
| Tool compatibility | Full (real OS) | Partial (shims only) | Full (real OS) |
| Startup | ~125-250ms | ~microseconds | ~10ms |
| Vendor dependency | Yes | No | No |
| Snapshotting | VM-level (heavy but complete) | Trivial (memcpy) | Filesystem-level (overlayfs) |

Morph validates the "snapshot warm env, fork cheaply" architecture. But they operate at the VM layer — heavier than we need. We can get the same CoW semantics at the filesystem layer with much less overhead.

## When To Revisit

- If measurement shows process startup CPU is a bigger fraction than expected
- If per-rollout memory becomes the binding constraint before CPU
- If we reach Phase 3 scale (100K+ concurrent) and need sub-MB per-rollout overhead
- If TypeScript 7.0 ships with a WASM target, making high-fidelity tsc-in-WASM free
