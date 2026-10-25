---
id: ARTF001.C1.P2.R4
kind: walkthrough
status: IN_PROGRESS
completion: PARTIAL
verification: BASELINE_BLOCKED
date: 2026-10-24
---

# Package execution and determinism closure

This continuation starts at `3690f668ea67dd0041161c88430a654f3dada88c` on
`feat/artifact-universe-consolidation`. It follows the delivered query-owner
test migration. Its focused CI passed both jobs in
[run 40075434005](https://github.com/aureat/phalcom-lang/actions/runs/40075434005).
The separate dirty main checkout was preserved.

## Changes

`package_acceptance.rs` builds the actual SlotMap package in a fresh process
over a full Universe artifact. It removes the copied package's entire `src`
directory, proves source compilation fails, then loads and executes the full
package artifact in another source-denied process. Its output must equal the
source-backed execution byte for byte. Every artifact child asserts zero
canonical Universe source builds.

Hostile variants reject duplicate admission, a corrupted digest, a referenced
external module absent from the admitted prefix, and an executable linked read
to a missing upstream module. Each rejection is followed by valid admission.
The missing-external-module mutation adds a sorted row and a real semantic
edge so that the test reaches the intended admission guard.

The diamond test now removes every package source before admission. It rejects
a missing transitive dependency and duplicate dependency admission, then runs
the valid dependency orders and observes `diamond total 7`.

The complete-file determinism test builds identical SlotMap copies in separate
processes and different checkout paths. Both builds use the same Universe
artifact. Every output byte is compared; no normalization or digest-only
substitute is used.

The existing UUID SHA-1 fixture is copied into an isolated project and executed
through source-backed and artifact-backed VMs. Explicit `List<Int>` expected
bindings correct the fixture's collection-family selection. The three inputs,
expected octets, comparisons and throws are preserved. No hash or equality
implementation changed. Isolation avoids unrelated UUID getter conflicts.

The source-denial workflow now runs these package and SHA-1 controls serially
and includes their relevant source and fixture trigger paths.

## Producer corrections and consultations

The inherited metadata-ordering correction establishes canonical callable
traversal before assigning data-construction ordinals. Each runtime-root
category is sorted before exporter mutation and positional root-reference
construction. Stable parameter keys use their owner and owner-relative ordinal.
Category concatenation and downstream positional mappings are preserved.

`MetadataExporter::build_bundle` orders owned declarations, aliases, callables,
fields and attached constant products before pool allocation. Declaration
callable-reference lists are sorted. Generic parameter and constraint order
remain unchanged. A regression compares complete bundles after opposite
declaration/callable insertion orders.

After those corrections, all non-executable package sections matched across
processes. Read-only consultation decoded the two retained executables and
found exactly 19 differing construction exact-type digests, starting at pool
11, row 0 (`SlotKey`). Clearing only those fields in diagnostic copies made
the complete decoded images equal. Bytecode, recipes, layouts and mappings
already matched.

The construction digest hashes a complete metadata bundle. Its header's
provenance calculation still used physical project paths, bypassing the
publishing identity used by its owners. The adviser approved a correction at
that producer: sort effective `StableProjectRef` values through the existing
context conversion, then use the existing stable-project fingerprint writer.
The explicit package source-fingerprint override remains authoritative.
Source projects retain URI/revision sensitivity, and published/admitted
package fingerprints remain significant.

The new regression uses the actual ambient publishing scope and
`with_project_universe`, without package projection. It failed before the fix
on unequal provenance fingerprints across checkout paths. After the fix, it
compares complete serialized bundles, checks changed package fingerprints
change provenance and the complete-bundle digest, and preserves ordinary
source-path sensitivity. The adviser accepted the patch with no findings.

These consultations classified implementation bugs and the SHA-1 fixture
family mismatch. No numbered-plan amendment, identity scheme, digest contract,
runtime mapping or language-semantics change was needed.

## Focused evidence

All commands used the pinned nightly with empty `RUSTFLAGS` and
`RUSTC_WRAPPER`. Full-package tests reused
`/tmp/artf001-closure-current-universe.telosc` through
`PHALCOM_TEST_FULL_TELOSC_PATH`.

| Check | Completed result | Log |
|---|---|---|
| New construction-provenance regression before correction | Expected failure, one selected test | `/tmp/artf001-construction-provenance-before.log` |
| Metadata package projection regressions after correction | 3 passed | `/tmp/artf001-construction-provenance-after.log` |
| Whole-file SlotMap determinism | 1 passed, 18.13 seconds | `/tmp/artf001-determinism-stable-provenance.log` |
| Source-removed SlotMap execution/hostile controls and diamond | 2 passed, 177.47 seconds | `/tmp/artf001-package-runtime-stable-provenance.log` |
| Three SHA-1 vectors on both VM routes | 1 passed, 161.62 seconds | `/tmp/artf001-sha1-corrected.log` |

The retained Universe input is fixed for the package determinism proof. This
does not certify fresh Universe artifact construction determinism.

## Broader acceptance

The companion [interim acceptance receipt](ARTF001.C1.P2.R4-package-acceptance-receipt.md)
records the executed broader gate matrix, failure classifications and
unfinished coverage. The user initially requested a stop at this boundary,
then authorized delivery. This continuation has been committed and pushed;
focused CI observation remains pending.
`CHECKPOINT.md` remains the shared state. This continuation does not itself
close P2 or authorize promotion of P3, P4, P5 or P6.
