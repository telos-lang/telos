# An unannotated `let mut` local read after an opaque call carried no type, so a closure returning it under-constrained its generic call

**Status:** fixed in `reconcile_binding_contract_for_opaque_current` (`telos-semantic/src/checker/binding.rs`). `packages/parse/tests/clients/dsl-test.telos` no longer annotates its `let mut` locals.

## Symptom

A generic call whose closure argument ends in such a local got no call specialization. The program then failed at run time with `internal error: no active conformance target for requirement ... Source.size`, because the callee's frame had an empty conformance environment. No diagnostic was shown.

## Cause

The first write-up blamed integer-literal inference in nested blocks. That was wrong: the literal `0` is a plain `Int`. The cause is the opaque-call barrier (`FlowState::invalidate_opaque_calls`). It resets every mutable local's current knowledge. A source-annotated contract survives as `Assumed(contract.ty)`, but an `InferredInitializer` contract fell through to `Unknown(NoTypeEvidence)`. Any call in the closure body (`bytes.at(i)`, `<`) therefore erased the local's type, the join with the assigning branch stayed `Unknown`, and the closure body's result had no type. `check_call` then saw the return type variable with no evidence and published no specialization.

## Fix

An inferred initializer contract is enforced on every write by the same assignment check as an annotation, so it is an equally sound bound after an opaque call. It now survives as `Assumed(contract.ty)` with `EvidenceOrigin::Flow`.

## Still open

Budget exhaustion and an under-constrained closure result in generic call inference still produce no diagnostic when the call status is otherwise unrecorded.
