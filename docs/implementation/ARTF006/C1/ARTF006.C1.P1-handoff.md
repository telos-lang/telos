---
id: ARTF006.C1.P1
status: COMPLETE
completion: IMPLEMENTED
verification: BASELINE_BLOCKED
---

# ARTF006.C1.P1 handoff

## Current state

The ARTF006.C1.P1 semantic presentation reclosure is implemented on local
`main`. The user asked to work on the tree containing `feat/telos-inspect` and
consolidate it onto `main`. That branch began from `main@38291f4d3` and included
Telos inspect commit `5678f3b8e` and plan commit `90dca5b4e`; it was
fast-forwarded through lifecycle closeout commit `b7c8571c4`. No push was
performed. The scoped formatting follow-up is recorded in `147b77a44`.
Unrelated staged Mosaic example files remain outside the implementation and
formatting commits.

The plan is `COMPLETE` / `IMPLEMENTED` / `BASELINE_BLOCKED`. Focused behavior
and real-Universe gates passed. The workspace format check remains unresolved;
see `FMT-01` and the verification ledger in [CHECKPOINT.md](CHECKPOINT.md).

## Stable interface and invariants

- `PortableApiEntityRefV1` is the only portable presentation identity.
- `PresentationSectionV1` owns the typed documentation facts and existing
  presentation type graph. Relationships are graph authority; bundle indexes
  are derived.
- Compiler semantic products own declaration, member, mutability, dispatch,
  provenance, and relationship facts. Consumers do not parse Telos strings to
  rediscover them.
- `parseCollection` marks references to another included package's symbol or
  member as `collection` and records its package name; duplicate stable
  identities across packages are rejected.
- Metaclass symbols have no owned members. Class-side members remain on their
  Class symbol and keep their original identity when shown on a metaclass page.
- The parity fixture compares only selected Base/Derived module symbols. The
  full-Universe gate checks `Object → Object class → Class` and class-object
  `InstanceOf` Metaclass relationships.
- The large graph worker threshold is 6,048 nodes from local measurements.
  The Universe bundle baseline is 24,062,532 bytes.

## Must-read files

- `docs/implementation/ARTF006/C1/CHECKPOINT.md` — authoritative lifecycle
  state, verification evidence, performance baseline, and the user-directed
  metaclass test-scope amendment.
- `docs/implementation/ARTF006/ARTF006.C1.P1-luna-patch-grade-implementation-plan.md`
  — plan contract and acceptance matrix.
- `phalcom-compiler-artifact/src/presentation.rs` — portable wire and
  validation.
- `phalcom-semantic/src/api_surface.rs` and `phalcom-semantic/src/api_surface/`
  — semantic projection.
- `telos-doc-site/src/bundle.rs` and `apps/telos-docs/src/schema/api-docs.ts`
  — derived bundle and frontend schema.
- `apps/telos-docs/scripts/verify-universe-bundle.ts` — real-Universe
  assertions.

## Deferred issue and verification limits

The 28 Rust files in formatting commit `147b77a44` pass a direct scoped
`rustfmt` check. `cargo fmt --all -- --check` still exits 1 on six unchanged
files from the starting `main`: `phalcom-compiler-artifact/src/codec.rs`,
`phalcom-compiler-artifact/src/semantic/type_store.rs`,
`phalcom-core/src/modules/compile.rs`,
`phalcom-core/src/modules/package_executable.rs`,
`phalcom-core/src/modules/universe_artifact_store.rs`, and
`phalcom-core/tests/core/modules/canonical_artifact.rs`. They remain outside
this patch's scope, so verification remains `BASELINE_BLOCKED`.
Clippy exits 0 with pre-existing warnings. Workspace tests, workspace build,
workspace Clippy with `-D warnings`, and release certification remain unrun.

## Next action

The local fast-forward is complete, and no successor plan is currently
defined. No push was performed. The six remaining formatting differences are
in unchanged baseline files and outside this patch's scope.
