# P01 — Finite dispatch and call-certificate oracle

**Status:** procedure and tests authored; not run.

## Claim under probe

In the declared finite nominal fragment, each `CallCert(T,s,A,G,R)` is satisfied exactly when every runtime receiver/argument tuple admitted by its static bounds has a known, covered, uniquely least dispatch arm whose declared result is below `R`.

## Why it matters

The preservation argument depends on a call contract describing the full finite static domain. Sampling only allocated objects or accepting a merely minimal route would leave uncovered or ambiguous exact tuples. Result covariance is necessary to retain the caller's result type; argument positions use a different variance rule when comparing callable types.

## Hypotheses

- **H1:** the declarative selector and pairwise-minima selector agree for the bounded enumerated route families.
- **H2:** a more-specific `Dog → HtmlText` arm can replace the selected route for a `Dog` tuple while preserving `Call(Animal, format, Animal, Text)`.
- **H3:** result widening, missing coverage, unknown applicability, and incomparable minima are rejected.
- **H4:** world formation independently rejects a uniquely selected more-specific arm whose declared result widens relative to a broader comparable arm, even without relying on a retained caller certificate.
- **H5:** an empty exact call domain is vacuously satisfied in this finite model.

## Prerequisites and procedure

Use only the authored standard-library model. From `research/paper/probes`, the planned focused commands are:

```sh
python3 -m unittest model.test_selector
python3 -m unittest model.test_certificates
```

The selector module includes an incomparable-overlap case. Adding a common `Meet` arm makes it the unique least arm; omitting it leaves two incomparable minima. The certificate module checks the full exact domain, covariant specialization, caller-contract result widening, world-level result monotonicity, a missing exact receiver entry, an empty domain, callable parameter contravariance/result covariance, exact receivers, exact generic descriptors, and unknown guards.

## Controls and independent oracle

Positive controls: the base `Animal → Text` route and the `Dog → HtmlText` specialization. Negative controls: `Dog → Socket` against a retained `Text` call contract; a uniquely selected `Dog → Socket` specialization beneath a broader `Animal → Text` arm, which must make the world itself invalid; a removed `Dog` receiver entry; an unknown guard; duplicate equivalent parameter domains; and a two-arm incomparable overlap without a meet. `select_reference` is a direct denotational definition (“candidate is ≤ every admitting arm”); `select_minima` removes arms pairwise dominated by strictly more-specific arms. The certificate checker uses the algorithmic selector; explicit examples and the exhaustive differential probe compare it to the separately written reference.

## Pass, fail, and unavailable

- **Pass:** all authored cases have their stated outcomes; every bounded selector comparison agrees; no unknown case becomes selected; and the world-level monotonicity control rejects a uniquely selected but result-widening specialization.
- **Fail:** an unsafe result or uncovered tuple is accepted, world formation admits a comparable result-widening arm, the meet case is not selected, declaration order changes an outcome, or the two selector definitions disagree.
- **Unavailable:** command not run, Python unavailable, or a model prerequisite fails before the claimed case is evaluated. Such a result is not a pass.

## Evidence to retain

Keep the unittest transcript and, for the exhaustive procedure, the JSON output described in [`model/README.md`](../../probes/model/README.md). Record exact command, Python version, source revision, bounds, and status. No outcome is presently acquired.

## Limitations

These tests concern finite route metadata only. They do not typecheck method bodies, establish that a body returns its declared result, validate compiler-emitted certificates, or test Telos dispatch. The empty-domain result is vacuous and says nothing about whether a production language should permit such a certificate.

## Code map

- Selector definitions: [`model/core.py`](../../probes/model/core.py), `select_reference` and `select_minima`.
- Certificate domain/checker: [`model/core.py`](../../probes/model/core.py), `CallCert.domain` and `check_call`.
- Focused cases: [`model/test_selector.py`](../../probes/model/test_selector.py), [`model/test_certificates.py`](../../probes/model/test_certificates.py).
