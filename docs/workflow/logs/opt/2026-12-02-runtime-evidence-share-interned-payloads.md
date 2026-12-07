# Runtime evidence — share interned payloads

Date: 2026-12-02
Subplan: [T30.4](../01-initial-typing-performance/TASKS.md)
Status: STRUCTURAL_VERIFIED
Head: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471`, dirty worktree.

## Problem and baseline

The conformance-environment and existential-evidence registries stored an owned payload in the indexed arena and a second deep clone in the interner key. Conformance slots carry method and route handles, selection provenance and invocation environment IDs; existential evidence additionally retains trait views and their slot arrays. Duplicate ownership is proportional to the retained payload size, and cloning a registry duplicated its owned arrays again.

## Implemented change

`telos-core/src/typing/conformance_environment.rs`: both registries now store `Arc` of immutable payloads in arena and interner. Content-based hashing/equality and borrowed lookup remain unchanged; IDs and public borrowed accessors preserve their existing contracts. Unique insertion shares the payload instead of cloning it; registry cloning copies references, not payload arrays. GC root iteration still visits the arena, retaining all selected method and route-arm handles. Checked ID conversion prevents silent wraparound (panic on exhaustion, not a typed resource-limit policy).

| Structural measure | Before | After |
|---|---:|---:|
| Retained payload copies per unique entry | 2 | 1 |
| Deep payload copies on registry clone | 2 per entry | 0 |

Arc headers, counters and hash/index capacity remain; the table is not a claim of 50% total memory reduction. No new lifetime policy or reclaiming arena is introduced.

## Verification

`RUST_MIN_STACK=33554432 TELOS_UNIVERSE_ARTIFACT=/tmp/telos-ecom-continuation.ZOvp5e/universe.telosc TELOS_UNIVERSE_STATE=/tmp/telos-ecom-continuation.ZOvp5e/universe-state cargo test -p telos-core --features perf-observability --lib typing::conformance_environment::tests -- --nocapture`.

[Raw log](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/evidence-payload-sharing.txt): 2/2 passed, 578 filtered, 0.01s test time; build 36.56s. Each test checks pointer equality of arena/interner allocations, repeated interning, shared registry-clone payloads, accessors and method/route root enumeration. Tests are structural unit checks, not a forced-GC guest execution or release benchmark. `git diff --check` passed.

Provenance:

```
45727b1c60c6b058c519e51e33c9628343c2d49169aae4be46a41c4895b1b258  telos-core/src/typing/conformance_environment.rs
2476d578ad94603d00a60042a7c9e11ecb07cc732808b36b50dd51f0327798f7  artifacts/universe.telosc
f8dce9c873370929128c313824d6366173531dfeebeb559334bbda915627ee03  /tmp/telos-ecom-continuation.ZOvp5e/universe.telosc
```

## Remaining risks

Quantify retained bytes and allocator overhead (especially tiny empty entries), validate real guest witness/trait-default/existential paths and forced GC, and design bounded metadata lifetime policy. No RSS or package throughput improvement has been measured.
