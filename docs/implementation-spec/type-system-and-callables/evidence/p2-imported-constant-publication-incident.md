# Implementation incident: imported constant publication

## Identity and trigger

- Plan: P2 static Data and the `const` contract; cross-package artifact verification.
- Repository: `/Users/altunhasanli/telos-lang/telos`, branch `main`, base `65ed85620`, shared dirty worktree.
- Trigger: package publication loses or cannot find a referenced callable owner; any correction affects semantic ownership or the source-free artifact contract.

## Required invariant and expected architecture

An imported constant retains its canonical provider identity. A published module
binding must resolve to its owning callable binding, and its visible-name mapping
must resolve to a serialized binding row. Loading the provider and consumer from
artifacts must not require either package's source.

## Observation and reproducer

`modules_package_chain::nested_static_data_survives_source_free_package_loading`
passes: one package with nested Data and variant constants runs after its source
directory is removed. The cross-package case fails before source removal:

```sh
TELOS_TEST_FULL_TELOSC_PATH="$PWD/artifacts/universe.telosc" TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUSTFLAGS='' RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core imported_static_data_survives_source_free_package_chain -- --nocapture
```

The provider artifact builds. Building the consumer against it fails with:

```text
CanonicalImage(IncompletePublication("validation error: referential integrity error: module static binding references an absent callable analysis"))
```

Replacing the provider's nested Data constant with `const bounds = 3` and
reading it from the consumer produced the same error. This is not evidence of a
Data-specific failure. The test was restored to its nested Data case and remains
failing.

## Relevant path and hypothesis

`session.rs` constructs a module binding index and calls
`ModuleStaticBindingIndex::insert_imported_binding`, which retains the provider
symbol and source-body identity under the consumer's local name.
`artifact/export.rs` serializes the index and requires `fact.source_body` in
`snapshot.callable_analyses`. `semantic/world.rs::validate_module_static_bindings`
also requires each visible symbol to have a binding row. One plausible cause is
that imported callable binding authority is staged separately from the live
callable-analysis table when the consumer is published. The available evidence
does not identify the missing owner or prove that hypothesis.

No implementation correction has been attempted. The prior changes to static
Data lowering and package artifacts belong to the shared worktree; the new tests
are in `telos-core/tests/core/modules/package_chain.rs`.

## Decision requested

Which canonical imported callable-binding authority should consumer publication
use for imported module bindings, and how should it preserve visible aliases and
owner-local ordinals without duplicating or weakening that authority? Identify
the missing owner first, then specify the smallest source-free round-trip and
cross-package regression gates. Do not remove the referential checks merely to
make publication pass.
