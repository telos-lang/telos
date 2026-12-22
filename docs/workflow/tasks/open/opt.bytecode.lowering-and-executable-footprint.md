---
ticket_code: T0051
---

# opt.bytecode.lowering-and-executable-footprint — Reduce compiler lowering lookup work and executable side-table footprint

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** chunk.rs::add_instruction now uses cache_site_for_ip and sparse invoke_sites/global_caches. scope.rs::resolve_local_in still scans; add_constant still appends.

**Remaining** Compare constant identities and overflow, closure capture and source spans before changing lowering. Profile slot probes and constant duplication on large and small functions; the sparse cache mapping has its own closed evidence.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P1–P2 | Evidence: opt.bytecode.compact-bytecode-cache-site-storage structural evidence is recorded; integrated timing combines ranks 9–11; remaining items require profiling | Dependencies: opt.compile.incremental-query-locality/008/010; opt.runtime.dispatch-route-and-family-execution/012 hot path. Ownership: compiler backend, PERF001/PERF002/PERF004.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Exact findings

- telos-core/src/chunk.rs::add_instruction (~935) pushes code, span and both Cell<Option<InlineCache>> and Cell<Option<GlobalCache>> for every instruction, including non-call/non-global opcodes. Chunk (~789–816) has dense per-ip caches and separate sparse variant construction cache. Memory scales with total instructions rather than eligible cache sites. Existing fusion leaves dead Invoke at ip+1 intentionally to preserve jumps/parallel arrays; do not blindly compact.
- Chunk::add_constant (~945) appends every value, checks u16 index limit. Compiler::add_constant (compiler/lib/scope.rs:31) delegates directly. Repeated symbol/immediate constants can consume duplicate slots; actual repeated rate and observable identity need measurement. Do not coalesce mutable objects or distinct closure templates by superficial equality.
- compiler/lib/scope.rs::resolve_local_in (~595) reverse linear scan of all locals per reference, resolve_upvalue_in (~670) recurses enclosing functions and repeats searches. For large body with L locals and R refs, worst lookup work O(L*R) plus nesting; typical small scopes may be faster linear. resolve_captured_mutable separately searches same scopes; preserve shadowing and capture flags.
- compiler/lib/class_decl.rs (~369/374) position searches members for generated constructor projection by range/side/selector; investigate repeated searches on large class. compiler/lib/mod.rs (~917) clones impl definition for lowering; quantify AST retention before refactoring.

## Solution

Profile emitted code bytes/opcodes, number of eligible send/global sites, cache entry size, constants repeated by identity, lookup probes and AST cloning. Use dense compact per-ip mapping (sentinel or typed cache slot index) into arrays only for eligible sites, or embed cache index in existing opcode operands when compatible. Compare cache lookup branch/load vs retained memory; prefer compact direct indexed hot lookup, not HashMap per send. Preserve all cache keys, world guards, code immutability and GC weak/strong rules. Rebuild mapping during validated executable import and after fusion, with exact original ip for diagnostic/cache sites; do not change portable schema unless needed and versioned. Existing public chunk tests relying length invariant need deliberate migration. Consider span compression (run-length or side map) only if errors/debug/source maps remain exact.

Dedup constants by exact representation for eligible immutable immediates/symbols (and proven safe handles) using per-chunk map with deterministic first-use order. Keep identity-sensitive literals, templates, distinct allocation semantics separate. For floats preserve exact bits including NaN/signed zero semantics; not guest equality. Limit still checked on unique index, not silently widen without artifact version. Test large repeated selectors and >u16 unique overflow. For tiny chunks use small linear or existing append if hash overhead not justified.

Use lexical scope index Symbol -> stack of active local slots (or thresholded map for large scopes); update on declaration/scope pop, preserve reverse shadowing, uninitialized/mutable flags and exact upvalue capture chain. Cache resolved upvalue slot under exact active scope version, no stale negative after declaration. Return mutability with capture resolution to avoid independent scan where sound. Index class member identities once for constructor projections if measured. Borrow immutable AST/Arc products rather than deep cloning lowering defs; preserve source ownership and deterministic order.

## Acceptance

- Large synthetic body/class: compare lookup probes, unique constants, code/spans/cache bytes and lowering time. Small functions and bare send release do not regress materially. Warm cache hit path exact across mutation; no extra cache on ineligible opcode.
- Golden bytecode/disassembly/portable artifact, fused jump target and dead successor, source ranges, exception traces, closure captures/shadowing/nonlocal return, rest/global caches, mutable literal identity, overflow errors, source-denied execution. Forced GC cache/root tests.
- Preserve established hoisted callable and superinstruction optimization; no broad bytecode rewrite without measurements. If code size dominates, consider later compact executable instruction encoding with versioned validation; not mandatory for initial milestone.


## 2026-12-03 architecture verification

**Verdict: CONFIRMED for representation and lexical-lookup scaling; magnitude needs measurement.**

Every `Chunk::add_instruction` still pushes one `Cell<Option<InlineCache>>` and one `Cell<Option<GlobalCache>>`, although comments state only Invoke and Get/SetGlobal sites can populate them. Cache storage therefore scales with total opcode count rather than eligible site count.

`resolve_local_in` still reverse-scans all active locals for each lookup, and `resolve_upvalue_in` recursively repeats local searches through enclosing compiler frames. This establishes O(L) local resolution and O(depth*L) upvalue search per reference in the straightforward worst case. Constant insertion still appends without deduplication, but duplicate rate and identity-safe candidates remain unmeasured.

Do not replace dense cache arrays before measuring hot lookup and retained executable bytes; a compact site-index table must preserve direct cache access and instruction-index identity. Lexical scope indexing is a separate implementation slice and must preserve shadowing/capture/mutability semantics.

See `../audits/2026-12-03-architecture-verification/compiler-architecture.md`.

## Next-wave execution linkage (2026-12-05)

Residual implementation/qualification: [opt.semantic.lexical-symbol-index](../planned/opt.semantic.lexical-symbol-index.md), [opt.artifact.executable-cache-decision](opt.artifact.executable-cache-decision.md). Preserve existing verified foundations and original authority/resource contracts. This linkage is planning only, not new production implementation or performance evidence.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)
