# Boundary A r4 — pattern recovery and implied cursor dispatch

Source base: 7c2122ef9 on candidate/boundary-a-p123-20261215;
original frozen foundation 7a1087731. The prior narrow Any fix remains.

## Exact fault localization

`trace-retry.log` establishes the actual declaration owner of T:
`universe.option.Option`, binder index 0. In Map.removingAll, the while-let
scrutinee `it.next` has no canonical type, and the coverage recovery
subject is Unit with UnknownType(DynamicMessageSend). The explicitly
qualified Option::Some candidate opens against this recovery placeholder,
falling back to its generic case template and binding the declaration T.
This is not failed substitution of an authenticated Option<K> subject.

`bootstrap-after-pattern.log` identifies the earlier loss of evidence:
`source.iter` resolves successfully on parameter I, returning the exact
symbolic associated projection `<I as Iterate>::Cursor` (requirement 1).
`it.next` is then attempted on that same ready projection; no selected
getter result is logged. Ordinary assumed dispatch in context.rs enumerates
only direct matching conformance keys (plus an existential receiver key).
It does not discover the implied `<I as Iterate>::Cursor |= Iter` header
obligation from `I |= Iterate` as a callable candidate. The generic proof
engine has a header-implication path (generic_evidence.rs, lexical_
conformance_implication); proof availability and executable dispatch are
distinct. A completed lexical proof alone is not a runtime witness slot.

## Scoped correction and qualification

Commit 45f01965b routes the three expression pattern entrypoints (if-let,
while-let, match) through the existing resolve_pattern_for_knowledge
helper. For known subjects the original resolver is unchanged. For unknown
or dynamic subjects recovery can still describe pattern structure, but
live binding knowledge and remapped binding rows retain the original
unknown/dynamic reason rather than a fabricated canonical payload type.
The existing coverage block remains; this is a binding-authority correction,
not permission to lower a blocked pattern.

A standalone test constructs minimal source-owned Option metadata from
bootstrapped declarations and uses the ordinary expression analyzer. The
single executed unit test passes all nine combinations of three pattern
forms and Unknown(DynamicMessageSend), Dynamic(RuntimeReflection), or
known Option<Int>. For known cases the binding is Int; unavailable cases
retain their original knowledge and have no local_type. This fixture does
not require canonical image publication. The first diagnostic compilation
failed due to ambiguous String::as_ref; corrected retry executed normally.
No pre-fix test binary was built with the added witness. The actual pre-fix
production trace demonstrates the leaked declaration binder independently.

Two post-fix canonical product tests still fail with InferenceBlocked. In
the rollback trace the first blocked global proposition is now
TypeId(3047) |= EmbedReal (one non-ready query), rather than the previous
Map K coordinate. The stable owner of the new subject is not captured;
coordinate comparison across revisions alone is insufficient to infer an
owner. No compatible artifact was emitted. Do not qualify source-denied
execution. Source and semantic changes are limited to the isolated candidate.

## Next owner-coordinated work

1. Prove the exact header implication for I::Cursor |= Iter using the
   existing generic proof engine and the same contextual proof authority
   used by projection normalization. Use a synthetic trait pair and a
   negative control with the header conformance removed. Verify the
   Iter::Item / Iterate::Item equality chain independently.
2. Reconcile ordinary assumed dispatch with header-implied subjects. Do
   not fabricate a direct lexical slot, substitute K for the cursor, or
   treat an unavailable query as a definitive negative. `AssumedTraitDispatchSelection`
   carries a conformance key and requirement. `GenericEvidenceLayout::build`
   allocates slots from transported constraints; `caller_evidence_slot_for`
   only checks exact slots or rekeys impl parameters to declaration
   parameters. A new assumed dispatch site must have a genuine projected
   header prerequisite witness in the caller's executable environment.
   Inspect existing exact header evidence in semantic_lowering.rs before
   selecting an implementation. Coordinate with proof owner; no new wire
   schema allocation by consolidation without a contract review.
3. Re-run the isolated canonical test with the r3 rollback/subject trace to
   identify the new EmbedReal proposition; don't paper over it with a
   general suppression rule. Keep independent minimal-source budget
   failure and pinned artifact mismatch on the recovery ledger.
4. New foundational commit 0f0170a43 changes the type store, substitution,
   and conformance matching. This invalidates the previous claim of
   byte-identical store contracts for the moving HEAD; re-audit P2/P3
   prefix compatibility and requalify against a coordinated snapshot.
   Live foundation also has concurrent edits to expression.rs/context.rs;
   apply this candidate's three call-site changes selectively after owner
   coordination, not by overwriting those files.

P4 deferred. Debug builds only, stopped interception target reused;
last core test executable contains diagnostic instrumentation. Rebuild
before subsequent qualification. Diagnostic-only source changes were
removed; patches and raw logs are retained in this directory.
