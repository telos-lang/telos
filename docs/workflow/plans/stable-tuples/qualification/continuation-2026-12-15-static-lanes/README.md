# Stable Tuples continuation: static lanes and binding ownership

Diagnostic evidence, not G8 acceptance. Debug/test profiles, configured rustflags and sccache retained; CARGO_INCREMENTAL=0. No unrelated worktree cleanup or changes reverted.

## Implementation

- Canonical Tuple.positionals and Tuple.labeled getters declare const native authority. The evaluator projects visible lanes using canonical shared-backing tuple slicing; whole and empty lanes preserve identity/Unit. Static resource charging accounts conservatively for potential initialization of backing prefix hashes.
- Separate module initializer constant identities from seeded module-value aliases. Source declarations retain their body-local storage authority. Semantic prefix and wire validation authenticate direct constant reads via canonical module binding, owner, ordinal and static phase. Reject self-alias and imported-alias ownership of source declarations.
- Empty runtime Tuple slices validate both coordinate ranges and source before Unit normalization. Runtime closed Tuple type rendering preserves labels in base and overlay representations.
- Corpus supports explicit pinned Universe candidate via TELOS_TEST_FULL_TELOSC_PATH.

## Initial evidence

- Static projection kernel regression 1/1; existing cost-model regressions 8/8; static backing regression passed. Cost-specific regression for the new charging branch remains to be added.
- Product unit regressions 9/9. No dedicated closed-type label-rendering regression yet.
- Initial Universe rebuild failed on module static-binding ownership; corrected fresh rebuild succeeded. Candidate container verification passed (7 sections; external authorization not checked by standalone verify).
- Initial wire regression failed because the old positive sample used a self-alias as its source binding; corrected sample is body-local and hostile aliases remain rejected. See subsequent logs for rerun.
- Previous strict corpus baseline 46/62. Do not infer new corpus coverage from kernel or container verification alone.

## Candidate qualification

Corrected wire parity test passed 1/1, Tuple primitive tests 4/4, strict corpus 46/62 (16 failures in eight fixtures; no pass-count regression). Static lane values are reduced, but the static expectation matcher previously supported scalars only. StaticMissing remains without an evaluated value. Candidate replaced repository artifact after checking original SHA-256 was unchanged. Candidate SHA-256: b5ac6ea6828ccd9a981582b7465b093cad0036598f8a8536c26cee77ad0b02da.

Structural expectation matcher now traverses visible Tuple lanes and canonical Option variants; it checks lengths, labels, values and canonical case identity, not display text. Its dedicated regression has been added; see oracle log for verification. This post-corpus change does not establish a new corpus pass count. Remaining required work: safe static lookup reduction, actual checked argument authority for dynamic captures, union-receiver aggregate lookup and native admission, runtime-key Element normalization, Range static values, rest inference and callable/generic authority. No G8 claim.

Structural Tuple expectation regression passed 1/1 (wrong label, value, arity, and hidden coordinate rejected). No post-matcher full corpus run.
