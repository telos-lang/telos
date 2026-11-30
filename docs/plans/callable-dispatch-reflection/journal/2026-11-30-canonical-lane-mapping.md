# Canonical lane mapping and fixed-label inference — 2026-11-30

Worktree `const-data`, branch `feat/const-data`, HEAD `2a52ffec1` plus concurrent dirty changes. Partial K02 integration; no complete checkpoint certified.

## Changes

- `typing/arm_contract.rs`: `ArgumentTemplates` maps canonical parameter roles to the initiating exact selector before generic substitution. Fixed observations and rest captures are separate. `ArgumentTemplates::instantiate` produces the common admission contract. Whole-lane positional, labeled and complete concrete type-pack terms normalize to proper Pack contracts; generic type-pack elements substitute under the fixed environment. Closed lanes project to physical slots by position or label; open and abstract lanes remain unprojected rather than pretending to have a closed shape.
- `primitive/route_reflection.rs`: runtime and descriptor Dynamic-G inference consume the new exact-selector mapping instead of `arm_templates` stopping at the first rest lane. Fixed labeled parameters after rest now participate. Rest captures themselves still contribute no observations, consistent with `telos_semantic::route_kernel::infer_route_generics`. Candidate semantic metadata is ensured before checked value genericity is read. Site contracts use the same mapping. Monomorphic arm environment construction rejects nonempty fixed G. Result-only continuation publication checks are decoupled from argument projection.
- `typing/descriptor_plan.rs`: concrete rest lane type-pack terms project to captured Pack descriptors in the rest-lane context only. This is not a new general descriptor for kind-level type packs. Generic selection signature reification normalizes the instantiated lane before descriptor materialization.
- `vm/interception.rs` and `vm/attribute.rs`: exact selector supplied to generic inference; canonical site and attribute argument projection. Compiler-certified attribute rest Pack recipe remains authoritative for the full declared rest contract.
- `primitive/message.rs` and `tests/core/reflection/conformance.rs`: added regressions for fixed label after rest, generic concrete positional lane, invalid lane membership/arity, fixed and assigned setter lanes, labeled and complete concrete lanes, and descriptive resolution. Four dynamic-rest attribute fixtures in `tests/core/modules/universe.rs` migrated from `data` to `const data`; privileged configuration must reduce to a closed static value (attribute lifecycle specification and const-data semantics). No weakening of compiler validation.

## Verification

Logs: `../evidence/run-2026-11-30-lane-mapping/`.

- `message-final.log`: 5/5 Message unit tests pass.
- `core-final.log`: 15/15 targeted integration tests pass (10 reflection, 4 dynamic rest attribute, 1 checked rest interception).
- `continuation.log`: 1/1 continuation publication dependency test passes.
- `dynamic-rest.log`: historical initial 0/2, both rejected at compile time for runtime-only privileged configuration. Both pass after the focused fixture migration, along with the other two migrated fixtures.
- `check.log`: core test-target check passed. `check-final.log`: final all-target check recorded separately.
- Isolated Universe artifact `/tmp/telos-dispatch-lane-mapping-20261130.telosc` and isolated state; copied prior verified isolated artifact for these runtime-only changes. No shared artifact promoted. Full workspace, fresh cold build, source-free equivalence, GC and performance not re-certified.

## Remaining obligations

- K02: ordinary checked entry and non-rest activation still have legacy template consumers; generic pack binders, concatenated/abstract/open whole-lane reflection and projection require a separate proof-preserving extension. Whole-lane admission is not replaced by per-slot approximation. Current Dynamic-G kernel does not observe rest captures; do not introduce a VM-only inference rule. Unpublished slot and erased instantiation policy still needs explicit closure.
- K03: route formation/direct checked-send selection parity, generic selection frontier and structured failure witnesses remain open. Monomorphic nominal fast path and attribute forwarding selection are retained.
- K04: carry exact declaration-owner specialization and receiver applicability, including inherited generic holder projection and certified conformance slots. Do not accept trait bounds merely because a type environment exists; no conformance witness should be fabricated. Existing attribute forwarding recipes are a useful certified transport precedent.
- K05: unify checked entry/result failures, Family invocation and result checks. Ordinary checked entry currently skips ungrounded/unavailable membership checks; it must not be treated as fully verified.

Changes are uncommitted to preserve concurrent work. No public API or normative language rule changed.
