# G4 / W3 — runtime Element projection and native binding investigation

Status: runtime recipe preparation; public native migration blocked.

## Retained implementation

- `telos-core/src/typing/environment.rs`: canonical Tuple Element projection
  support in ordinary and scoped runtime recipes, including closedness checks
  for scoped lambdas. Shared `instantiate_tuple_observation` selects G3
  element or integer lookup calculus, retains exact runtime type conversion,
  and commits the overlay only after successful resolution.
- At projection validation now requires the exact corresponding canonical
  source selector (named At or subscript), not either selector interchangeably.
- Tests extend ordinary and scoped projection fixtures with Element reduction
  and invalid source identity cases.

## Native binding experiment and disposition

Attempted a source-owned native `at(Int) -> Option<Element>` declaration
using the existing erased Object -> Object shape ABI. The native function
required the exact semantic callable record, declared return projection,
and activated runtime type environment before invoking the existing exact
Option result recipe helper. No physical-value type inference fallback.

The generated catalog contained 565 primitive records and compiled. The
first ordinary checked public execution probe failed before entering the
primitive: argument contract requires semantic callable metadata. A second
probe used exact primitive provenance and stable callable metadata lookup
to distinguish binding failure from missing metadata. It failed with
"Tuple at source callable metadata is absent". These observations establish
missing published/loaded metadata, not the precise stage of its loss.

The public native declaration, experimental primitive, special-case
signature guard, and VM binding/environment changes were withdrawn.
The existing source wrapper was restored and the catalog regenerated
(564 records). No executable schema or precise return publication change
is retained. Other worktree changes are preserved.

## Next investigation

Trace the exact callable across:
1. ABI-erased source anchor admission and covering impl canonicalization
   (`impls.rs`, especially `abi_erased_native_source_anchor_error`).
2. `build_effective_surface` native_anchors, canonical baseline seeding, and
   session signature settlement. Verify the actual canonical snapshot has
   the native_id and source declaration, not just a dispatch entry.
3. Runtime metadata export (`metadata/export.rs`), canonical compiler image
   assembly, artifact serialization and pool indexing. Assert the exact
   stable owner/side/selector/primary-arm record survives source denial.
4. Once binding is proven, qualify owner parameter reification and broad
   result recipes for hit, miss, empty, mixed and open Tuple bounds before
   introducing exact-key result recipes or narrowing checker publication.

Do not route by selector alone, bypass checked argument authority, or treat
V61 RelocatedCandidate as native execution authority.

## Verification

- Initial ordinary runtime projection regression passed.
- Native migration probes failed as described above.
- Catalog restoration succeeded (564 records); git diff --check passed.
- Final focused tests recorded below after completion.

Raw logs: /tmp/telos-g4-element-recipe.log,
 /tmp/telos-g4-native-at-e2e.log, /tmp/telos-g4-native-at-e2e2.log,
 /tmp/telos-g4-native-at-restored-e2e.log,
 /tmp/telos-g4-element-recipe-final.log.

## Recovery follow-up

The interrupted qualification was rerun in the next tranche: both ordinary/scoped
recipe tests and the restored public at regression passed (3/3). See
[Native anchor admission](2026-12-11-g4-w3-native-anchor-admission.md) for the
producer correction and additional verification.
