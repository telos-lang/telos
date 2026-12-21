# Gap ledger

Status labels:

- **BLOCKER** — prevents relevant compilation/verification.
- **OPEN** — confirmed implementation requirement.
- **VERIFY** — implementation appears present; fresh evidence required.
- **AUDIT** — consumer coverage not yet classified.
- **DEFERRED-SPEC** — specification intentionally does not require implementation now.

| ID | Priority | Status | Gap | Primary ownership |
|---|---:|---|---|---|
| G001 | P0 | BLOCKER | `LocalType::Intersection` missing in proof export | `telos-semantic/src/artifact/export/proof.rs` |
| G002 | P0 | BLOCKER | `LocalType::Intersection` missing in artifact root traversal | `telos-semantic/src/artifact/roots.rs` |
| G003 | P0 | BLOCKER | `LocalType::Intersection` missing in checker local-type rewrite/handling | `telos-semantic/src/checker/context.rs` |
| G004 | P0 | BLOCKER | `LocalType::Intersection` missing in conformance identity | `telos-semantic/src/conformance_identity.rs` |
| G005 | P0 | BLOCKER | `LocalType::Intersection` missing in proof conversion | `telos-semantic/src/types/proof.rs` |
| G006 | P0 | AUDIT | additional LocalType union-only algorithms need classification | semantic proof/checker consumers |
| G007 | P0 | AUDIT | TypeData union-only algorithms need intersection classification | semantic checker/type modules |
| G008 | P0 | AUDIT | TypeNode/overlay union-only runtime algorithms need intersection classification | runtime typing/VM |
| G009 | P0 | OPEN | static operational model has explicit kinded→value adapter but implicit TypeIntersection value→kinded behavior | static IR/evaluator |
| G010 | P0 | OPEN | ensure TypeUnion and future TypeForm-valued operations share the same general lane model | static IR/evaluator |
| G011 | P0 | VERIFY | static intersection GLB test cannot currently run | semantic integration test |
| G012 | P0 | VERIFY | V26 source-denied TypeForm equality/hash test needs fresh pass | core integration |
| G013 | P0 | VERIFY | V27 source-denied TypeForm intersection test needs fresh pass | core integration |
| G014 | P0 | OPEN | add user-defined `|`, `&`, hash/trait/conditional authority regressions | semantic/compiler |
| G015 | P0 | OPEN | equality→hash invariant lacks systematic property coverage | semantic identity |
| G016 | P0 | OPEN | normalization determinism/ordering must be shown independent of process-local IDs | semantic/runtime/artifacts |
| G017 | P0 | OPEN | semantic artifact intersection version/compatibility/relocation matrix incomplete | artifact codecs |
| G018 | P0 | OPEN | proof-local intersection wire support/roots must be closed | semantic artifacts |
| G019 | P0 | VERIFY | descriptor forward/reverse intersection round trip and policy | runtime reflection |
| G020 | P0 | OPEN | `TestOf<B>` admission matrix incomplete for all supported representations | membership |
| G021 | P0 | OPEN | static/runtime membership admission alignment | semantic + runtime |
| G022 | P0 | OPEN | exact-case/disjointness/runtime-testability coverage | membership/solver |
| G023 | P0 | DEFERRED-SPEC | blanket `TestOf<B> |= Narrow<B>` witness | intentionally deferred; do not implement accidentally |
| G024 | P1 | OPEN | computed kinded arguments and mixed local flows need general static execution coverage | static evaluator |
| G025 | P1 | OPEN | static definition `match`, scoped iteration and imported definition composition need regression coverage | static evaluator |
| G026 | P0 | OPEN | bounded semantics must propagate cancellation/budget/unknown without false conclusions | relation/identity/membership |
| G027 | P1 | OPEN | relation/hash/descriptor cache lifetime and world/viewer guards need audit | runtime typing |
| G028 | P1 | OPEN | type algebra normalization performance can be quadratic without memoized/pruned relations | semantic/runtime |
| G029 | P0 | OPEN | final native surface and Universe artifact coherence | generation/bootstrap |
| G030 | P0 | OPEN | relevant full crate suites | verification |
| G031 | P0 | OPEN | `packages/http` integration gate | package integration |
| G032 | P0 | OPEN | `packages/telos-parser` integration gate | package integration |
| G033 | P0 | OPEN | `examples/ecom` integration gate | package integration |
| G034 | P1 | OPEN | remove/productize `TELOS_DEBUG_TYPEFORM` and temporary diagnostics | cleanup |
| G035 | P0 | OPEN | dirty-tree attribution and schema-number collision checks | integration discipline |

## Gap-closing rule

A gap is not closed merely because a branch was added. Closure requires:

1. implementation semantics justified by the owning specification/algorithm;
2. focused tests;
3. artifact/runtime propagation where relevant;
4. failure-path tests for unsupported/invalid forms;
5. no regression in ordinary dispatch or unrelated type forms.
