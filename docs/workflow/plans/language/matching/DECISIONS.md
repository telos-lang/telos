# Matching decisions

This ledger separates normative language decisions, implementation-architecture decisions, and deferred gates.

## A. Normative language decisions already owned elsewhere

### D-N1 — Closed sums are `data`

Sum-shaped `data` declarations own the closed case set. This plan does not introduce an `enum` declaration keyword.

### D-N2 — Variant matching uses canonical semantic case identity

A case match is determined by canonical variant/exact-case semantics, not runtime tag number, display spelling, or payload shape.

### D-N3 — Coverage shares the canonical type algebra

Reachability, impossibility, redundancy, and exhaustiveness consume semantic subtype/exact/union/intersection/closed-domain facts.

### D-N4 — Type patterns are `name is T`

They use compiler-owned membership and the same semantic relation as `is`.

### D-N5 — Product decomposition is viewer-projection limited

Patterns may observe only viewer-projectable structural components. Slot-only state is never destructurable.

### D-N6 — Tuple lanes remain distinct

Positional and labeled Tuple coordinates are semantically distinct. `_: name` is the restricted labeled pun already implemented.

### D-N7 — Rest/family spellings are distinct

- List rest: `*rest`
- Record rest: `**rest`
- selector-family gap: `...`
- whole selector family: `Case*`

These are not one generic rest operator.

### D-N8 — Or patterns use `|`

Reachable alternatives must publish compatible common bindings/proofs.

### D-N9 — Char patterns use scalar identity

No user equality dispatch.

### D-N10 — No current pattern-guard syntax

Do not add guard syntax inside this program.

### D-N11 — Nominal product decomposition (ratified 2026-12-01)

Contextual `(x, y)` / `{id, name}` and qualified `Point(x, y)` /
`Account {id, name}` are admitted, including applied targets such as
`Pair<Int>(x, y)`. Canonical semantic resolution distinguishes Product
from Variant. Neither form invokes construction or user-defined extraction.
Declarations require irrefutability; ordered lanes and viewer-visible
completeness are preserved. Empty projected surfaces admit empty qualified
patterns.

### D-N12 — Variant patterns select projected candidate sets

Match every reachable, accessible exact case with the specified projected
shape; retain distinct canonical VariantIds and join compatible bindings.
Hidden constructor selectors cannot disambiguate observable decomposition.
Complete internal coverage is distinct from authority-filtered witness
presentation.

Authority: [product decomposition](../../../../spec/lang/product/decomposition-and-reflection.md),
[sum payloads](../../../../spec/lang/product/sums-and-variants.md).

## B. Implementation architecture decisions for this plan

### D-A1 — One semantic pattern pipeline

Pattern syntax resolves to PatternResolution; coverage consumes a derived CoveragePattern; core consumes projected ExecutablePattern. Later layers never re-resolve semantic identity.

### D-A2 — Staged binding commit is mandatory

Refutable runtime patterns stage bindings and commit only after complete success. New TypeTest/Product/rest forms use the same frame model.

### D-A3 — Pattern sites share recursive semantics but keep site failure policy

Current policies are documented in `architecture/pattern-sites.md`.

In particular, existing `for` mismatch raises; this program does not reinterpret `for` as filtering.

### D-A4 — Product and Variant get separate semantic IR

Nominal data Product matching must not be encoded as a fake Variant. Static `StaticValueData::Data` matching moves to Product semantics in C3.

### D-A5 — TypeTest pattern semantics factor from checker/type_test

C1 reuses/factors target formation, proof, runtime evidence, and diagnostics. It does not duplicate them in checker/pattern.

### D-A6 — Static/runtime parity is a checkpoint gate

A pattern form is not complete when only semantic analysis or runtime execution works.

### D-A7 — Artifacts/incremental are feature scope

Every new PatternResolution form closes freeze/export/import/root/fingerprint/source-denied/incremental consumers before checkpoint completion.

### D-A8 — Tooling output must round-trip

Generated pattern syntax must parse and resolve to the intended semantic identity. Placeholder pseudo-syntax is not accepted.

### D-A9 — Runtime fast paths remain implementation mechanisms

Current class tests for recognized Tuple/List/Record/Map do not define semantic identity. New forms must use certified executable semantics.

### D-A10 — Optimize after semantic closure

Decision DAGs, switches, virtual matching, projection fusion, and allocation elimination belong in C5 unless required to make generic semantics executable.

## C. C0 decisions still required

These are blockers, not recommendations hidden inside implementation tasks.

- sequence pattern admitted domain and rest result;
- Record exact/subset/rest semantics;
- Map exact/subset semantics;
- explicit confirmation of existing `for` mismatch policy as current program contract.

See `QUESTIONS.md`.

## D. Deferred language proposals

Not part of C1–C5:

- guards;
- ranges;
- arbitrary exact literal domains;
- extractors/active patterns;
- alias patterns;
- pattern intersections;
- filtering `for`.

They require separate language specification before implementation.
