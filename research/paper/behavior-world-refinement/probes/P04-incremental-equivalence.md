# P04 — Full versus incremental dependency validation

**Status:** procedure and tests authored; not run.

## Claim under probe

For the dependency constructors implemented in the finite model, rechecking certificates indexed by changed exact receiver/selector route keys produces the same publication verdict and rejection reasons as full dependency validation, provided candidate-world coherence is still checked globally and changed keys are computed from immutable route entries.

## Why it matters

Incremental validation is sound only if every changed fact reaches every certificate that relies on it. Missing route entries matter too: inserting a selector at a previously absent key can invalidate negative-lookup assumptions. Comparing only outcomes from changed positive entries would miss this failure mode.

## Hypotheses

- **H1:** indexed and full publication agree for safe route additions and compatible body changes.
- **H2:** a negative lookup is indexed under the absent route key; inserting that route invalidates the certificate and both validators reject.
- **H3:** an unrelated selector-key change does not require rescanning a call certificate whose complete footprint excludes that key.
- **H4:** malformed or incoherent candidate worlds remain rejected by the global world check even when no dependency key points at the malformed route.
- **H5:** exact `BindingCert` body changes are present in the changed-route footprint and are rejected identically by full and incremental validation.
- **H6:** type-universe and generic-descriptor-universe changes are rejected identically before route-key locality is considered.

## Prerequisites and commands

Run the focused model comparison from `research/paper/probes`:

```sh
python3 -m unittest model.test_incremental
```

The procedure compares `publish` (full retained-dependency scan) and `publish_incremental` (changed-key reverse index). `SelectorAbsentCert` supplies the negative lookup case. The incremental path deliberately runs a full world-well-formedness check; this probe tests selective dependency revalidation, not fully incremental world construction.

## Positive and negative controls

Positive controls: covariant specialization and a compatible body-digest change under a call-only certificate; an unrelated selector insertion outside the certificate footprint. Negative controls: insert a route at a key recorded absent by newly loaded code; change a body protected by an exact `BindingCert`; introduce a comparable result-widening specialization; add an incoherent route outside every dependency footprint; and change the fixed type or generic-descriptor universe. For every candidate, compare acceptance, structured reasons, and the resulting state; rejection must return the exact prior state in both paths.

## Oracle and limitations of the index

The full scan is the reference for this model's finite dependency semantics. The incremental path computes the changed-key set by structural comparison of old/new route entries, builds an index from all retained code certificates, and rechecks affected code dependencies. The index explicitly includes the footprints of `CallCert`, `BindingCert`, and `SelectorAbsentCert`. This is not a separately proved theorem: extending dependency constructors or adding non-route world facts requires extending both their footprint and the equivalence test. Generic/type universes are fixed across a publication sequence in this model.

## Pass, fail, and unavailable

- **Pass:** full and incremental verdicts, reasons, and resulting abstract state agree for all controls; negative insertion and exact-binding mutation are indexed and rejected; malformed/result-nonmonotone worlds fail the global coherence check in both paths; and fixed-universe changes reject before locality.
- **Fail:** a candidate accepted by incremental validation is rejected by full validation, the two paths disagree on rejection reason or state transition, insertion at a negative key is missed, an exact binding/body mutation is skipped, a world-invalid candidate escapes the global check, or unrelated edits change an unaffected call's verdict.
- **Unavailable:** command not run, incomplete history, or a model setup failure before both paths examine the same candidate.

## Evidence to retain

Retain command transcript, old/new route-key sets, indexed code IDs, complete dependency IDs, both verdicts/reasons, and before/after state identity. Status is currently `not run`. No timings should be reported from this test; a performance claim would require a separately designed benchmark.

## Code map

- Footprints/index: [`model/core.py`](../../probes/model/core.py), `DependencyIndex`, `CallCert.footprint`, and `SelectorAbsentCert.footprint`.
- Full and changed-key publication: [`model/core.py`](../../probes/model/core.py), `publish` and `publish_incremental`.
- Equivalence controls: [`model/test_incremental.py`](../../probes/model/test_incremental.py).
