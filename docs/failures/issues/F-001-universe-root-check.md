# F-001: `archon check packages/universe` fails

**Status:** decision made (Option A chosen by the user); implementation not started.
**Owner area:** Universe root identity (`phalcom-modules`, `phalcom-semantic`, `archon`, `phalcom-core`).
**Index:** [README](../README.md).

## Symptom

```bash
cargo build -p archon
./target/debug/archon check --toolchain . --manifest-path packages/universe/Archon.toml
```

The command exits 1. Two stages of output were observed.

**Stage 1 (before the `***:` diagnostic fix, F-005).** The first error stops the run:

```
archon: universe: portable executable validation error: semantic update failed:
failed to publish canonical static program for DeclarationId { module: ModuleId {
project: Resolved(ResolvedProjectId(2548718125)), path: collections.pack }, name:
"CompletePack" }: Validation(ReferentialIntegrity("unresolved type form expression"))
```

Source: `universe_check_before.log` (scratchpad).

**Stage 2 (path-only `Pack` experiment, before the F-005 fix).** With `Pack` made intrinsic by a path-only match, the run reports about 150 semantic errors across 34 modules. This census is the only full measurement so far. The experiment was later reverted, and it ran before the F-005 fix. See *Measurement caveat* below.

Source: `universe_check_exp1.log` (scratchpad).

## Reproduction

The current committed tree was not re-run on this command after the F-005 fix. Expected current behavior: the `CompletePack` error is now the `AnnotationUnsupported` diagnostic rather than the internal error, and the other Universe errors that are not caused by the `Pack` issue remain. This must be re-measured before Option A is judged. See *Next steps*.

## Trace

1. `archon/src/cli.rs` `act` runs `Builder::run` on the root request.
2. `archon/src/build.rs` `ProjectGraph::visit` loads the root manifest. `manifest_authority_for` returns `ManifestAuthority::CompilerBuiltin` for `packages/universe/Archon.toml`, so the manifest is trusted. The package is still a source root in the plan.
3. The plan is realized by `phalcom-core/src/toolchain/execute.rs` `check_package` (around line 288), then `check_package_from_resolved_graph` (`phalcom-core/src/modules/package_executable.rs` around line 217). The root becomes `ProjectIdentity::Resolved(2548718125)` (`phalcom-modules/src/project.rs` `load_root`, `persistent_project: true`).
4. The root's modules therefore carry `Resolved(...)` identities. Universe-only rules compare the full `ModuleId`:
   - `intrinsic_binding_for_source` (`phalcom-semantic/src/declarations.rs` around line 881) matches `ModuleId::universe(collections.pack)`. It never matches a `Resolved` module, so `Pack` is ordinary and `***:` is rejected.
   - Native bindings (`UNIVERSE_BINDINGS`) and access rules (`MemberInaccessible`) use the same comparison.
5. `***:` on an ordinary type raises `AnnotationUnsupported` (`phalcom-semantic/src/types/annotation.rs` around line 1628). In stage 1 that diagnostic was dropped by the static-body lowering path, which surfaced as the internal error. F-005 fixed that path.

## Known facts

- The canonical Universe build works. It goes through `canonical_universe_program` (`phalcom-core/src/modules/canonical_universe.rs`) and `build_universe_artifact` (`phalcom-core/src/modules/universe_artifact_store.rs`). `artifacts/universe.telosc` is produced by it. That build uses the Universe identity, so the identity-keyed rules match.
- `UNIVERSE_LIVE_ROOT_ENV` (`phalcom-modules/src/builtin.rs`) changes where Universe sources are read in live mode. It does not change identity. A live-mode identity override was searched for and not found.
- The canonical build tolerates ordinary semantic diagnostics. In `phalcom-core/src/modules/canonical_universe.rs`, only two conditions fail it:
  - a `NativeSignatureMismatch` diagnostic (lines around 323–329);
  - a match without a proven coverage proof (`ensure_executable_match_coverage`, line around 330).
  The comment around lines 534–539 says the canonical bootstrap "deliberately retains a narrow diagnostics baseline". So "canonical build succeeds" does not mean "zero diagnostics". The number of diagnostics the canonical snapshot carries is not yet measured.
- The package pipeline needs a `Resolved` entry. `freeze_full_package` (`phalcom-core/src/modules/package_executable.rs` around line 241) rejects a non-resolved entry with "package executable entry is not a resolved package project". Changing identity inside `phalcom-modules` therefore breaks the package path, so the root has to be routed at the archon boundary.

## Measurement caveat

The census below comes from the path-only experiment. That experiment matched `Pack` by path alone, so any user package with a `collections/pack.ph` module would have been treated as intrinsic. It was reverted. The census therefore shows what the root check reports when `Pack` is intrinsic, not what the committed tree reports. The committed tree has not been re-measured.

## Census (path-only experiment, 150 errors)

Kinds, most frequent first:

| Count | Error kind | Example message |
|---:|---|---|
| 35 | `ImplBodylessMemberUnsupported` | bodyless member declarations in inherent impl blocks are not supported |
| 29 | `MemberInaccessible` | member `rawSliceBounds(_)` is not accessible from this declaration |
| 24 | `AnnotationUnresolved` | no intrinsic type-member operation is defined for `Record`::`Fields` |
| 23 | `IncompatibleOverride` | override `new()` is incompatible with the inherited contract from `Class` |
| 13 | `ArgumentMismatch` | argument for label `radix:` does not match expected parameter type `radix` |
| 4 | `KindExpectedType` | intrinsic data facade `RecordFields` has no compiler authority binding |
| 4 | `ImplTargetNotNominal` | inherent impl target must be a nominal type declaration (class, data, or enum) |
| 4 | `ReturnMismatch` | returned value is not assignable to method's declared return type |
| 3 | `ImplConformanceIncomplete` | conformance for `Iterable` does not satisfy all requirements |
| 2 | `AssociatedTypeBindingInvalid` | associated type `Item` binding has no usable type |
| 2 | `AssociatedTypeMissing` | associated type `Item` has no conformance binding |
| 2 | `AnnotationUnsaturatedConstructor` | type constructor requires type arguments and cannot be used directly as a value type |
| 2 | `GenericInferenceConflict` | generic argument constraints conflict |
| 1 | `ImplForeignTarget` | cannot define inherent impl for structural family `Pack` outside its canonical module `universe:collections.pa |
| 1 | `EnumFamilyCategoryConflict` | associated member `[]` on `Tuple` conflicts with another owner member |
| 1 | `BindingInitializerMismatch` | initializer expression is not assignable to declared type |
| **150** | **total** | |

Modules, most frequent first:

| Count | Module |
|---:|---|
| 47 | `collections.tuple` |
| 24 | `collections.record` |
| 18 | `scalar.string` |
| 7 | `concurrency.fiber` |
| 5 | `text.substring` |
| 3 | `collections.interval` |
| 3 | `collections.list` |
| 3 | `option` |
| 3 | `reflection.module` |
| 3 | `reflection.package_object` |
| 3 | `reflection.structural` |
| 3 | `scalar.bool` |
| 3 | `scalar.int` |
| 2 | `scalar.float` |
| 2 | `text.line_map` |
| 2 | `time.calendar.date` |
| 2 | `time.calendar.datetime` |
| 1 | `collections.array` |
| 1 | `collections.bag` |
| 1 | `collections.bijection` |
| 1 | `collections.buffer` |
| 1 | `collections.indexed_dict` |
| 1 | `collections.map` |
| 1 | `collections.mutable_bag` |
| 1 | `collections.ordered_set` |
| 1 | `collections.pack` |
| 1 | `collections.set` |
| 1 | `collections.slice` |
| 1 | `collections.vector` |
| 1 | `errors.unimplemented` |
| 1 | `errors.unsupported` |
| 1 | `object.ellipsis` |
| 1 | `scalar.number` |
| 1 | `text.builder` |

Reading: the bulk is native and access rules (`ImplBodylessMemberUnsupported`, `MemberInaccessible`, `IncompatibleOverride` on `new()`), which are keyed on Universe identity. This supports the identity explanation. Some errors are different in kind (`ArgumentMismatch`, `ReturnMismatch`, `AnnotationUnresolved` on associated members) and may be real Universe source issues that the canonical build tolerates. This has not been checked.

## Options

- **A (chosen).** Make the trusted Universe root compile under canonical identity. The user chose this option. The planned route is at the archon boundary (see *Plan*), because identity changes inside `phalcom-modules` break the package path.
- **B (not chosen).** Stop treating `archon check packages/universe` as a gate. Keep the canonical build (`telos universe ensure` / `build_universe_artifact`) as the Universe gate. Make the root check fail with a clear message instead of an internal error.

## Plan for Option A

1. **Census the canonical side.** Count the error diagnostics in `canonical_universe_formal_image()` (`phalcom-semantic/src/canonical_image.rs` around line 1683), `snapshot().all_diagnostics()` filtered to `Error`. Do this in a small test, not a debug print. Record the count, codes, and modules in this file.
2. **Decide the gate.** Options:
   - the root check passes when the canonical build succeeds and reports zero errors;
   - the root check passes when the canonical build succeeds, and reports the canonical diagnostics as warnings;
   - the root check fails with the canonical error count.
   If the census shows zero errors, the first option is simple. If it shows errors, the gate choice is a user decision.
3. **Implement the boundary route.**
   - Add a `builtin: bool` field to `GraphNode` (`archon/src/build.rs` around line 101), set in `ProjectGraph::visit` from `manifest_authority_for == CompilerBuiltin`.
   - In `archon/src/cli.rs` `act`, for `Check` (and `Build`, if wanted) on a builtin root, run the canonical build instead of the package pipeline, and apply the gate from step 2.
   - Keep the package pipeline unchanged for ordinary packages.
4. **Verify.**
   - `archon check --toolchain . --manifest-path packages/universe/Archon.toml` gives the agreed result.
   - An ordinary package named `universe` at another path still takes the ordinary path (`manifest_authority_for` only trusts the canonical path).
   - Add a regression test for the routing decision.
5. **Update this file and the index** with the measured result.

## Evidence files (scratchpad, not in repo)

- `universe_check_before.log`: stage-1 output.
- `universe_check_exp1.log`: stage-2 census source.
- `universe_check_exp1.log` also shows the path-only experiment's build (`build_exp1.log`).

## Next steps

1. Run the committed-tree root check once and record its output here.
2. Add the canonical diagnostic census test (step 1 above).
3. Decide the gate with the user if the census is non-zero.
4. Implement step 3 and verify (step 4).
