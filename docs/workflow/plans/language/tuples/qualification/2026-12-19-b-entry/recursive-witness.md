# A2-08 shared projection decision

Resolved in the [branch decision record](../../../../../../../STABLE_TUPLES_DECISIONS.md). A-residual owns recursive projection before C.

## Invariant and trigger

Plan §7 requires review when recursive witness composition changes a
downstream interface. A selected prerequisite with its own executable
constraints must carry those proofs in the selected callable's lexical
layout. No consumer may reconstruct a proof by searching again.

## Evidence

For a chain where A requires B and B requires C, the slot selecting B
must carry C when B's selected implementation needs it. This is a
source inspection of the contract, with no new execution claim.

- `telos-semantic/src/generic_evidence.rs` rejects a nonempty prerequisite
  header in both materialization paths via `UnsupportedPrerequisiteEvidence`.
- `telos-core/src/modules/semantic_lowering.rs` projects a selection as
  `ProjectedAntecedentSlot::Selection { slot, selection, selector }`.
  `project_antecedent_slots` rejects recursive exact environments.
  `TraitInvocationSpec::antecedent_slots` contains only flat entries.
- `telos-core/src/modules/compile.rs` and
  `telos-core/src/typing/runtime_conformance.rs` consume this same projection
  and construct default antecedents with empty child slots.
- `telos-core/src/artifact/validate.rs` checks a flat table for concrete
  antecedents. For forwarded recipes it requires empty children on selections.
- `RuntimeConformanceSlotRecipe::Selection` can carry nested slots and
  `materialize_single_conformance_slot_against` can install them. Those
  capabilities alone cannot recover evidence the projection omits.

## Decision requested

Either retain rejection of recursive cases during B and assign A2-08
to A-residual, or authorize a shared proof-bearing projection with
bounded recursive construction and matching admission across consumers.
The latter must preserve proof identity, budgets, cancellation and
cycle rejection. No schema allocation is implied. No guard was removed
and no recursive implementation was attempted.
