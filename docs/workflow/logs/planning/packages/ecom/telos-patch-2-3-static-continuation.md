# Patch 2 / Patch 3 — static implementation continuation

Status: **IMPLEMENTED IN PART / STATIC REVIEW ONLY / COMPILATION AND RUNTIME GATES OPEN**

Base checked-call admission implementation: `61841a6314f48fdae9faafb56a34a92c4ecbf040`.
Intervening checked-call regression work: `d95c6edf7a397e3a9a7eeb107ba10687e52281d7`.
Runtime implementation commits: `8204e0289446869fb9e868988704c02d4bb842ad`, `e324d7fe86229d1f06c17cf98b96f2d224882fad`.
This document and the new integration discriminator land in the subsequent commit. No tests, build, formatting, or local toolchain regeneration were performed by this GitHub-only implementation pass.

## What landed

### Patch 2

The V51 semantic world now transports independent checked operator identities and exact checked-case-call carrier relations. The compiler attaches actual argument binding reads and the resolved call instruction. Executable admission distinguishes direct payload reads from correlated checked-call results; the initial generic profile is fixed-arity, order-preserving, exact module-function calls with one proper-type binder and a direct or invariant unary nominal carrier. It requires the matching executable call target, call recipe, case origin, actual stack suffix and generic return boundary.

Production capture remains **Reject**. The source and wire changes are not yet verified by a local compiler, and capture enablement is explicitly not part of the static continuation.

### Patch 3

- `telos-core/src/typing/conformance_environment.rs`: same-coordinate sparse union using full `RuntimeConformanceSlot` equality. Nine focused unit tests cover disjoint slots, sparse indices, idempotence, empty identity and every conflict field.
- `telos-core/src/typing/runtime_conformance.rs`: explicit completion API; compiler-projected callee slots are distinct from lexical caller and receiver evidence. Reuse the existing semantic proof and materialization pipeline. Merge only callee-coordinate supplemental slots, rejecting conflicts with the projected slots. Retain projected authority when a semantic reconstruction cannot be performed. Import existing runtime value bindings into the semantic substitution (without introducing a new executable recipe).
- `telos-core/src/typing/relation.rs`: expose the existing paired static-value import adapter to the runtime conformance resolver.
- `telos-core/src/vm/send.rs`: complete conformance after receiver specialization and checked type/value/Self merge, before checked entry or closure/attribute activation.
- `telos-core/tests/core/language/inherent_impl.rs`: add `projected_method_activation_completes_receiver_and_method_evidence`, with two different concrete types satisfying the same trait, reversed and repeated calls to detect slot aliasing.

## Deliberate limits / unresolved runtime issues

1. The completion API has a conservative checked lane. It does not reuse arbitrary same-numbered caller/constructor slots or the old first-populated-slot assumed-evidence fallback. The existing unprojected resolver retains its historical forwarding behavior for compatibility. If a checked-lane invocation needs a witness that is not projected and cannot be re-proven, implement **semantic-keyed forwarding** rather than reverting to positional reuse. Establish source layout and exact instantiated subject/trait/requirement identity before remapping any slot.
2. Metadata-only completion preserves an existing projected environment. It cannot independently reconstruct the full required callee layout from unavailable semantic snapshots. Do not describe this as independent verification of every required slot; add a discriminator for missing required evidence if metadata-only activation exposes it.
3. Ground exact evidence is independently materialized and compared with full projected-slot equality. If tests expose different but equivalent runtime type references, nested environment IDs, or frozen selection representations, investigate canonicalization and proof provenance. Do not replace full comparison with method-object-only equality.
4. The newly imported value lane applies only to existing `RuntimeStaticValueRef` bindings in the final runtime environment. No artifact value-recipe schema change is justified until the value-classifier discriminator demonstrates a missing input.
5. The new source integration regression is uncompiled and unexecuted. Additional VM-level mutation tests for completion (not just the raw merge) remain required. Confirm that the fixture actually traverses the non-empty activation branch; inspect emitted recipe, final frame type/value/Self bindings and witness slots if it does not.
6. Audit the V51 record constructors, import/export compatibility, budget accounting, fingerprint and existing artifact fixtures when compiling; do not patch missing operator or checked-call authority using source spans or a fabricated certificate.

## Required local sequence

Use the exact checked-out branch head and a fresh toolchain build/Universe state. The earlier V50/V51 mismatch was a stale or mismatched toolchain observation, not evidence about Ecom execution. Record both executable and artifact schema versions.

```sh
git fetch origin feat/const-data
git switch feat/const-data
git pull --ff-only
git diff --check
RUSTFLAGS='' cargo check -p telos-compiler-artifact -p telos-semantic -p telos-core
RUSTFLAGS='' cargo test -p telos-core --lib runtime_conformance_environment_merge -- --nocapture
RUSTFLAGS='' cargo test -p telos-core --lib case_provenance -- --nocapture
RUSTFLAGS='' cargo test -p telos-core --lib formal_admission_rejects_malformed_prototype_structure -- --nocapture
RUSTFLAGS='' cargo test -p telos-core --lib resolved_generic_identity_checks_the_callee_return_boundary -- --nocapture
RUSTFLAGS='' cargo test -p telos-semantic --test semantic native_checked_call_transfer -- --nocapture --test-threads=1
```

Re-run the V51 semantic artifact and hostile Eq retarget tests by their current test names. Inspect the selected test counts, not only the process exit status. Use a rebuilt, matching Universe/Archon and distinct clean test state for these next gates:

```sh
RUSTFLAGS='' cargo test -p telos-core --test core projected_method_activation_completes_receiver_and_method_evidence -- --nocapture --test-threads=1
RUSTFLAGS='' cargo test -p telos-core --test core p4_conditional_inherent_call_preserves_conformance_environment -- --nocapture --test-threads=1
RUSTFLAGS='' cargo test -p telos-core --test core owner_and_method_local_evidence_execute_together -- --nocapture --test-threads=1
RUSTFLAGS='' cargo test -p telos-core --test core bounded_generic_caller_forwards_evidence_to_bounded_callee_at_runtime -- --nocapture --test-threads=1
```

Run the complete direct/checked-call adversarial matrix through both package and formal admission with source access denied. Only after those gates pass, implement the planned production capture enablement and its ordinary capture regression. Then run Ecom package construction and the value-classifier build discriminator, Eq and PartialOrd query tests, the complete 15-test query family, the conditional-field method discriminator and finally the full runtime suite. Recount the current catalog; the historical 81/84 count is not an independently verified result at this revision.

See the full plans and earlier handoff for all acceptance requirements. If any focused gate fails, preserve the first actual diagnostic and fix that layer rather than advancing to later Ecom gates.
