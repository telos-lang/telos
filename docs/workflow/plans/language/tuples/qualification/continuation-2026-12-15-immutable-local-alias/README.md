# Immutable local alias producer authority — integration candidate

Baseline: 0a64b3547, isolated feat/stable-tuples-pack-authority-candidate.
This restricted profile adds one optional LocalAlias proof to the proposed,
not ratified, V74 producer evidence. It does not allocate another semantic
schema or relax executable V47 cross-module admission.

## Implemented profile

An immutable simple-name let initialized from an immutable entry formal
records the exact initializer expression while checking source. An expanded
pack use of that local publishes this proof with the ordinary contribution.
The proof is fingerprinted, exported, validated and relocated alongside the
other body-local producer identities.

Executable validation follows the real local cell from reservation through
initialization to the pack read. Its abstract state records the actual
initializer instruction; the producer must be the checked entry parameter,
not a same-typed spare or substituted source span. Mutable locals, arbitrary
initializers, captured cells, aliases of aliases and projection chains rooted
in aliases are not admitted by this new restricted profile.

For checked pack prototypes, direct child captures conservatively remove
authority from captured entry/local/scratch cells. No positive captured-alias
qualification is claimed. Broader existing Tuple flow remains separate.

## Qualification state at this checkpoint

- library-check.log: isolated debug library compilation passed.
- Added semantic V74 encode/decode and row-relocation witness plus forged
  initializer cases.
- Added independent P7 alias initializer/read substitution controls.
- Added source-backed nested generic replay through an immutable local alias.
- Focused tests are not yet qualified at this source checkpoint; concurrent
  builds contended for the shared target lock. Record subsequent receipts
  separately, including any failures.

No release build, source-denied package execution or full corpus. Preserve
the integration-owner compatibility gate. Use configured sccache and existing
debug target, CARGO_INCREMENTAL=0 and RUST_MIN_STACK=33554432.

## Final isolated qualification

Source checkpoint 985ce241b72ba0027d1eaec8e78e3089c34cc958.
The pending status above is superseded by the final debug receipts:

- telos-pack-alias-semantic.log: 1/1 V74 producer codec/relocation test
  passed, including two forged alias initializer controls and prior
  literal/projection controls.
- telos-pack-alias-artifact.log: 4/4 P7 tests passed, including the
  immutable local alias positive witness and four adversarial substitutions
  (initializer formal, direct original formal, same-typed spare, forged span).
- telos-pack-alias-kernel.log: 5/5 source-backed kernel tests passed, including
  the new actual generic caller-frame replay through let saved = value.
  This uses the freshly built isolated candidate test binary.
- 10/10 focused tests in total, not the full suite or full package admission.

The local alias proof is qualified for direct immutable, noncaptured
entry-formal aliases. No claim for arbitrary initializers, transitive aliases,
captured locals or composed projection chains rooted at a local alias.

Next: qualify composed getter + RangeSlice chains under the existing checked
slice result and key authority, then extend the local root profile only with
explicit source-to-initializer identity and independent executable proof.
Coordinate portable foreign-provider admission before any schema change.

Receipt logs retain command output; trailing empty lines were removed for git diff --check.
