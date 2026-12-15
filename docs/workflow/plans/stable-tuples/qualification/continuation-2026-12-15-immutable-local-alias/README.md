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
