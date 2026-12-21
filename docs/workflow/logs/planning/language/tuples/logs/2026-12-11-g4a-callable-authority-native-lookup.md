# G4a continuation — exact callable revision and native safe-lookup result preparation

**Checkout:** `feat/const-data` @ `c444b3e76`. Existing worktree changes preserved; nothing staged or committed.
**Disposition:** Focused semantic registry and native result preparation implemented and tested. This does **not** complete G4a/G4b or authorize precise ordinary-call publication.

## Starting state and bootstrap correction

On entry, the worktree already contained a general canonical bootstrap reordering: collect/publish associated member shells, acquire ready member products to a fixed point, then form source callable signatures, preserving the final enum associated namespace. The existing registry separated declaration recognition from body/native execution authority. These edits were preserved, not reimplemented. The previously failing canonical `Tuple.at` test passed, including `Unchecked` body validation and dispatch/signature agreement for at, rawAt, positionals and labeled.

## Changes in this tranche

- `telos-semantic/src/core_surface/tuple_calls.rs`: exact primary-arm and source-annotation provenance checks; semantic declaration-contract product fingerprint; current-contract comparison; immutable result candidate containing its recognized operation, type-store scope, receiver, static key, presence, slot, payload and Option result. Declaration fingerprint excludes body-validation state, not semantic declaration changes. Candidate is not portable evidence or execution authority.
- `telos-semantic/tests/semantic/foundations/tuple_callable_registry.rs`: matching nonprimary arm rejection, source provenance rejection, declaration revision invalidation, candidate scope, union payload aggregation and conditional Unit/Tuple lookup.
- `telos-core/src/primitive/tuple.rs`: strict Int-only physical total-order lookup with signed coordinates and boxed BigInt handling; distinguish valid miss from invalid key or inconsistent carrier. Existing source-typed internal rawAt uses the shared kernel. No other collection indexing helper changed. Prepare a safe native Option construction kernel and a defensive result-recipe acquisition boundary using caller-provided closed/template recipes and active environment. Validate actual applied Option, exact canonical origin and one proper type argument; reject mismatched payload/result classifier including on a miss; require established payload membership for this defensive path. Root selected payload until completion and restore root stack on all outcomes. Stable canonical base metadata identity does not require an already-installed forward class binding; overlay nominal identity is checked against the canonical registered Option root. No public native binding, bytecode, or compiler site authority is claimed.
- `telos-core/src/typing/membership.rs`: focused exact Option tests, including nested Some(None), Option<Never> miss, same specialization for hit/miss with same classifier, wrong result classifier and noncanonical origin rejection, nonmember payload rejection, and template reduction via existing G3 Tuple At runtime recipe instantiation. Widened semantic receiver bound is retained rather than inferred from the actual runtime value.

## Verification

With `RUST_MIN_STACK=16777216 RUSTFLAGS='' -j 2`:
- `cargo test -p telos-semantic --test semantic tuple_callable_registry -j 2`: 2 passed after final registry changes.
- `cargo test -p telos-semantic --test semantic type_member -j 2`: 86 passed on the inherited corrected baseline (before registry-only changes).
- `cargo test -p telos-semantic --test semantic stable_tuple_g3 -j 2`: 8 passed.
- `cargo test -p telos-semantic --test semantic algebraic_owner_scheduling -j 2`: 6 passed.
- `cargo test -p telos-semantic --test semantic canonical_baseline -j 2`: 2 passed.
- `cargo test -p telos-core --lib stable_tuple_g4 -j 2 -- --nocapture`: 3 passed after correcting template origin validation. An intermediate template test exposed the forward-class-binding dependency; resolved by distinguishing exact stable base identity and canonical overlay root identity, not weakening the result shape.
- `cargo test -p telos-core --test core tuple_satisfies_sequence_contract -j 2 -- --nocapture`: failed before lookup in the legacy fixture's direct `VM::compile_closure`, with `missing checked Tuple construction authority at CopyRange { start: 12, end: 16 }`. The fixture does not supply the required G2 checked construction product. Compiler authority was not relaxed.
- `cargo test -p telos-core --test core stable_tuple_g4_legacy_public_at_checked_execution -j 2 -- --nocapture`: 1 passed. New checked source-to-runtime probe in `telos-core/tests/core/language/data_e2e.rs` exercises the transitional public `at` wrapper with positional/labeled, negative, missing and large-integer indices.
- The first core integration test triggered an automatic refresh of the tracked local `artifacts/universe.telosc` because its source digest differed. That artifact is modified in the dirty worktree; it was not reverted or staged. This is not package/source-denied certification. All initiated test commands completed.

## Remaining authority boundaries

1. Ordinary exact dispatch, formal admission and G2 static-key demand/replay must produce a checked call product with exact source/key/receiver authority, G3 dependencies and coherent result constraints before publication.
2. Native result recipe must be carried through the semantic product, source/native binding, lowering, executable instruction/recipe and portable validation. The defensive helper validates recipe consistency, not whether a particular call site authorized that recipe or its key.
3. Retain generic owner-relative result semantics, certify static versus runtime keys and residual/union routes, and test source-denied execution and cold/warm parity. The template tests prove isolated runtime instantiation, not portable executable admission.
4. Public Tuple API migration, all remaining typed arms, and G5 structural projection remain open. Do not advertise G4 complete or enable a refined call without ABI authority.

No specification change, schema allocation, staging, commit, or reset was performed. Existing dirty changes were retained.
