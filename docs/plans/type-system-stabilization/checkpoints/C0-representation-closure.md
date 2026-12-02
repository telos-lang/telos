# C0 — Representation closure

## Objective

Restore buildability and prove that the newly introduced intersection representations are consumed intentionally by every affected semantic/runtime algorithm.

## Immediate blockers

Repair the confirmed non-exhaustive `LocalType::Intersection` matches in:

1. `telos-semantic/src/artifact/export/proof.rs`
2. `telos-semantic/src/artifact/roots.rs`
3. `telos-semantic/src/checker/context.rs`
4. `telos-semantic/src/conformance_identity.rs`
5. `telos-semantic/src/types/proof.rs`

Do not add wildcard arms.

## Required semantic classification

For each site answer:

- Is the operation structural recursion?
- Is intersection behavior identical to union traversal?
- Is it the semantic dual of union?
- Does it require a GLB-specific proof rule?
- Is intersection deliberately unsupported here?
- Does local member order affect identity/export and, if so, what canonical order is required?

## Broader audit

Search all union counterparts in:

```text
LocalType
TypeData
ScopedTypeData
TypeNode
ScopedTypeNode
RuntimeOverlayTypeNode
TypeV1
```

Classify every analogous location. Do not mechanically add an intersection branch where semantics differ.

Priority modules include:

- `types/rigid.rs`
- `types/proof.rs`
- `checker/gadt_proof.rs`
- `checker/context.rs`
- `conformance_identity.rs`
- `checker/pattern.rs`
- `checker/coverage/*`
- `artifact/*proof*`
- `artifact/roots.rs`
- substitution/environment/projection/variance/inference
- runtime identity/environment/inspection/membership

## Artifact proof-local requirements

If the proof wire schema has a union local-type variant but no intersection variant, introduce the corresponding wire representation with:

- version/schema review;
- recursive export/import;
- allocation accounting;
- type/root relocation;
- malformed input validation;
- round-trip tests.

If it already exists, close only the missing consumers.

## Verification

Minimum:

```bash
cargo check -p telos-semantic -p telos-core -p telos-compiler-artifact
```

Then rerun:

```bash
cargo test -p telos-semantic static_type_intersection_lowers_and_preserves_glb_semantics -- --nocapture
```

## Exit criteria

- no non-exhaustive intersection failures;
- every union-only consumer is classified in the implementation journal;
- structural traversals visit all intersection children;
- proof/local export/import is round-trip safe;
- no wildcard was used to silence a representation gap;
- focused semantic compilation succeeds.
