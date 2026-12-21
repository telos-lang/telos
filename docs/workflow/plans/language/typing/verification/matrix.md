# Verification matrix

## C0 — representation/build

| Gate | Command/test | Required |
|---|---|---|
| semantic/core/artifact compile | `cargo check -p telos-semantic -p telos-core -p telos-compiler-artifact` | PASS |
| LocalType intersection export/import | focused artifact proof tests | PASS |
| local root traversal | focused artifact root tests | PASS |
| proof/conformance/GADT local intersection | focused semantic tests | PASS |

## C1 — static execution

| Gate | Required |
|---|---|
| `static_type_intersection_lowers_and_preserves_glb_semantics` | PASS |
| static union kinded-result parity | PASS |
| nested `(A & B) | C` | PASS |
| type application containing computed intersection | PASS |
| local/branch Type value to kinded result | PASS |
| portable operational adapter/result-domain round trip | PASS |
| budget/cancellation propagation | PASS |

## C2 — algebra/identity

| Property | Required |
|---|---|
| T0500–T0515 supported-fragment tests | PASS |
| T0961–T0966 normalization | PASS |
| T0970–T0975 consistency/termination/order | PASS |
| equality reflexive/symmetric/transitive | PASS |
| equality implies equal hash | PASS |
| union/intersection permutation invariance | PASS |
| higher-kinded TypeForm equality | PASS |
| user-defined operator non-interception | PASS |

## C3 — reflection/artifacts

| Gate | Required |
|---|---|
| semantic intersection TypeV1 round trip | PASS |
| malformed intersection rejection | PASS |
| proof-local intersection round trip | PASS |
| relocation into different type store | PASS |
| TypeDescriptor intersection materialize/project round trip | PASS |
| authority/closedness rejection cases | PASS |
| stable fingerprint/order tests | PASS |

## C4 — membership

| Gate | Required |
|---|---|
| runtime intersection membership ALL semantics | PASS |
| static/runtime admission parity | PASS |
| TestOf bound preservation | PASS |
| runtime-selected RHS evaluation once | PASS |
| source-denied structural TestOf | PASS |
| exact-case membership | PASS |
| unsupported untestable constituent fails closed | PASS |
| all executable membership surfaces agree | PASS |

## C5 — executable portability

| Gate | Required |
|---|---|
| V24 runtime union compatibility | PASS |
| V25 subtype/equivalent RuntimeTypeOp | PASS |
| V26 identity/hash compatibility | PASS |
| V27 intersection compatibility | PASS |
| V26 source-denied identity | PASS |
| V27 source-denied intersection | PASS |
| stack/arity/operand validation | PASS |
| user-defined op remains ordinary dispatch | PASS |

## C6 — stabilization

| Gate | Required |
|---|---|
| `cargo test -p telos-semantic` | PASS |
| `cargo test -p telos-core` | PASS |
| `cargo test -p telos-compiler-artifact` | PASS |
| relevant metadata/native-surface tests | PASS |
| `packages/http` | PASS or attributable external blocker |
| `packages/telos-parser` | PASS or attributable external blocker |
| `examples/ecom` | PASS or attributable external blocker |
| bounded performance workloads | no unresolved pathological regression |
| final Universe/native regeneration | PASS |
| source-denied tests after final regeneration | PASS |

## Property/fuzz corpus

Generate bounded type graphs from:

- Any/Never/Unit;
- nominal inheritance DAGs;
- exact cases;
- applied constructors;
- tuples/records/callables;
- union/intersection;
- higher-kinded TypeForms where supported.

Persist discovered minimal counterexamples as deterministic regression tests.
