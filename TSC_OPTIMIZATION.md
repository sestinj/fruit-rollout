# Optimizing TypeScript Compilation in Rollout Environments

*Analysis date: 2026-03-25*

## The Problem

In RL rollout environments, agents frequently run `tsc --noEmit` to check whether their code edits introduced type errors. At scale (thousands of concurrent rollouts), the CPU cost of TypeScript compilation dominates. This document analyzes the bottleneck, evaluates alternatives, and proposes a layered optimization strategy.

## Where tsc Spends Its Time

`tsc --extendedDiagnostics` reveals the phase breakdown:

| Phase | % of total time | What it does |
|-------|-----------------|--------------|
| Parse | 10-15% | Source text → AST |
| Bind | 5-7% | Scope analysis, symbol tables |
| **Check** | **60-95%** | Full structural type system, generics, inference |
| Emit | 0-15% | Generate .js/.d.ts (0% with `--noEmit`) |
| I/O + program construction | 5-15% | Reading files, loading config, building program |

Real-world data (from Spiko engineering, 3,363 files / 25k LoC):
- Parse: 0.69s, Bind: 0.42s, **Check: 4.69s (68%)**, Total: 6.91s

Pathological cases (complex generics, large unions): Check rises to **95%** of total.

**Type checking is the bottleneck.** Parsing is cheap. Emit is irrelevant for `--noEmit`. The structural type system with generics, conditional types, mapped types, and type inference is inherently expensive and single-threaded.

### Typical tsc --noEmit times

| Project size | Lines | Time |
|-------------|-------|------|
| Small | <10k | 1-3s |
| Medium | 10-100k | 5-20s |
| Large | 100-500k | 20-60s |
| Very large | 500k+ | 60-180s |

## The Alternatives

### ts-go (TypeScript 7.0, stable since Jan 2026)

Microsoft's official Go port of the TypeScript compiler. **Full type-checking fidelity — same errors, same semantics.**

| Metric | tsc | ts-go | Improvement |
|--------|-----|-------|-------------|
| VS Code (1.5M lines) | 89s | 8.7s | **10.2x** |
| Small project check phase | 0.103s | 0.003s | **30x** |
| Memory usage | 67 MB | 23 MB | **2.9x less** |

The check phase sees disproportionate speedup (30x on small projects) — likely algorithmic improvements beyond just "compiled language." Larger projects converge to ~10x overall.

**Why it matters for rollouts:** Drop-in replacement. Same errors. 10x less CPU. No fidelity risk.

### SWC (Rust) and esbuild (Go) — Transpile-only

Both strip types and transform syntax. **Neither type-checks.**

| Tool | Speed vs tsc (transpile) | Type checking | Startup |
|------|-------------------------|---------------|---------|
| SWC | 20x faster | None | ~10ms |
| esbuild | 45x faster | None | ~5ms |

esbuild is consistently ~20% faster than SWC in benchmarks.

**For rollouts:** Useful only as a **syntax pre-filter** — if the file doesn't parse, you can reject it in <10ms without invoking the type checker.

## Layered Optimization Strategy

Four layers, each catching a different class of invocations:

```
Request: tsc --noEmit
  │
  ├─ Layer 1: Content-hash cache ──→ cache hit (0 CPU) ──→ return cached result
  │                                   cache miss ↓
  ├─ Layer 2: Syntax pre-filter ──→ syntax error (<10ms) ──→ return error
  │                                   syntax OK ↓
  ├─ Layer 3: Warm tsserver ──────→ incremental check (50-500ms) ──→ return result
  │                                   cold start / complex change ↓
  └─ Layer 4: ts-go --noEmit ────→ full check (1-8s) ──→ return result
```

### Layer 1: Content-addressed caching

**Speedup: ∞x on cache hit. Expected hit rate: 30-80% at scale.**

Cache key: `hash(tsconfig.json, hash(each source file), typescript version)`

Why the hit rate is high:
- Thousands of rollouts on the same repo (A7) — identical starting state
- Early in RL training, agents try similar edits (many reach the same states)
- Many agent steps don't change .ts files at all (reading, running tests, etc.)

Cost of implementation: Low. This is generic bash-command caching — not TypeScript-specific. Intercept the command, hash inputs, check cache, return or execute.

### Layer 2: Syntax pre-filter (SWC/esbuild)

**Cost: <10ms. Catches ~30-40% of agent errors.**

Agent mistakes like missing brackets, invalid syntax, JSX errors, and typos in keywords are all caught by parsing alone. Run esbuild's parser on changed files before invoking the type checker.

This layer is especially valuable early in training when the policy is bad and makes obvious syntax errors frequently.

### Layer 3: Warm TypeScript language service (incremental)

**Cost: 50-500ms per check. This is what VS Code does internally.**

Keep a persistent `tsserver` process (or ts-go equivalent) with the full project type graph in memory. When the agent edits a file:

1. Push the file change to the language service via `updateSourceFile`
2. The service incrementally re-checks only the changed file + dependents
3. Return diagnostics

This eliminates:
- Process startup (~500ms for tsc, ~100ms for ts-go)
- Program construction from disk (~2-23s depending on project size and tool)
- Re-parsing/re-binding unchanged files
- Re-checking unaffected type relationships

The key insight: even `tsc --incremental` has a **~23s overhead** just to load `.tsbuildinfo` and reconstruct the program. A warm in-memory service skips this entirely.

**Implementation:** The Universal Tool Daemon from IDEAS.md. Intercept `tsc --noEmit`, route to persistent tsserver, return diagnostics.

### Layer 4: ts-go full check (fallback)

**Cost: 1-8s for most projects (10x better than tsc).**

Used for: first invocation (before the language service is warm), cache misses on novel edits, and fidelity verification.

## Expected Performance at Scale

For a medium project (500 files, ~50k lines), single `tsc --noEmit` baseline: ~15s.

### Per-invocation costs

| Approach | Time | CPU cost | Fidelity |
|----------|------|----------|----------|
| Cold `tsc --noEmit` | ~15s | ~15s | Perfect |
| Cold `tsgo --noEmit` | ~1.5s | ~1.5s | Perfect |
| Warm tsserver incremental (1-3 files) | 50-500ms | 50-500ms | Perfect |
| Content-hash cache hit | ~1ms | ~0 | Perfect |
| esbuild syntax check (changed files only) | <10ms | <10ms | Syntax only |

### Swarm of 1,000 rollouts (same repo)

Assumptions: 50% cache hits, 10% syntax errors caught early, 35% incremental checks, 5% full checks.

| Strategy | Total CPU-seconds | vs baseline |
|----------|-------------------|-------------|
| Baseline (cold tsc every time) | 15,000 | 1x |
| ts-go only (no caching) | 1,500 | 10x |
| Cache + ts-go full | 825 | ~18x |
| Cache + syntax filter + incremental + ts-go | **~120** | **~125x** |

The cache is the dominant factor. At higher rollout counts with more cache hits, the improvement grows further.

## Aggressive Assumptions for Shortcuts

Per ASSUMPTIONS.md, our environment allows several shortcuts that wouldn't work in general:

1. **Determinism (A8.2):** `tsc --noEmit` on the same inputs always produces the same output. Caching is safe without invalidation complexity.

2. **Same base environment (A7):** All rollouts start from the same project state. The first rollout warms the cache/language service; all others benefit.

3. **Small edit deltas:** Agents typically change 1-3 files per step. Incremental checking is maximally effective.

4. **No emit needed:** We only care about errors, not generated JavaScript. This skips the emit phase entirely.

5. **Non-adversarial agents (A1):** We don't need to worry about agents crafting inputs to exploit cache collisions or trick the syntax filter.

6. **Tiered fidelity is acceptable (for RL):** Early in training, a fast approximate check (syntax + shallow types) produces a reward signal that's "good enough" for policy gradient updates. Full fidelity only matters as the policy matures and edits become subtler.

7. **File-level change tracking:** The rollout environment controls the filesystem, so we know exactly which files changed since the last check. No need to scan or diff — the edit operation itself tells us.

## Implementation Priority

| Priority | What | Effort | Impact | Fidelity risk |
|----------|------|--------|--------|---------------|
| 1 | Content-hash caching (generic, all tools) | Medium | Huge | None |
| 2 | tsc → tsgo shim (drop-in replacement) | Low | 10x on misses | None |
| 3 | Persistent tsserver daemon | High | 50-500ms incremental | None |
| 4 | esbuild syntax pre-filter | Low | Fast-reject 30-40% | N/A (pre-filter) |
| 5 | Tiered fidelity (approximate checking) | High | Training speedup | Moderate (requires validation) |

## Open Questions

- **ts-go incremental mode status:** Does ts-go support `--incremental` and/or a language service protocol? If so, Layer 3 becomes significantly easier.
- **Cache key granularity:** File-level hashing is simple but conservative. Could we hash at the export-signature level (only invalidate when a file's public API changes)?
- **Cross-rollout language service sharing:** Can we fork a warm tsserver via CoW (CRIU or overlayfs on its memory) to give each rollout a pre-warmed checker? This would eliminate the cold-start problem entirely.
- **Empirical cache hit rates:** Need real traces to measure actual hit rates across training runs. The 30-80% estimate is informed speculation.

---

*This analysis feeds into Phase 2 (optimization) of the fruit-rollout project. See IDEAS.md for the broader optimization landscape and ASSUMPTIONS.md for the foundational assumptions driving these decisions.*
