# Corpus runner and tuple migration

The 38 original tuple drivers moved to `telos-core/tests/fixtures/language/tuples/`. The mixed-expansion regression moved alongside them as a separate driver. The provider and consumer moved to `tests/fixtures/modules/tuples/` with their manifests. The runner now shares the authenticated TelosDoc execution path and sets the VM product mode before execution. The VM compiles source with that mode during module materialization. Parse and semantic rejections occur before product lowering.

The five non-source files are accounted for individually.

- `fixtures/README.md` moved to the tuple language root.
- `fixtures/optimization/README.md` moved to the tuple optimization directory.
- `fixtures/artifact-roundtrip/README.md` moved with the packages.
- `fixtures/artifact-roundtrip/provider/Archon.toml` moved with the provider.
- `fixtures/artifact-roundtrip/consumer/Archon.toml` moved with the consumer.

The one-off migration script was retired after checking callers. Historical plan references and evidence snapshots remain historical. Verification is in progress.

## Source mapping

| Previous path under tuple fixtures | New path under language/tuples |
|---|---|
| `tuple-extreme-coordinates.telos` | `access/extreme_coordinates.telos` |
| `tuple-lookup.telos` | `access/lookup.telos` |
| `tuple-option-results.telos` | `access/option_results.telos` |
| `tuple-construction.telos` | `construction/construction.telos` |
| `tuple-escape-and-forwarding.telos` | `construction/escape_and_forwarding.telos` |
| `tuple-evaluation-order.telos` | `construction/evaluation_order.telos` |
| `tuple-key-authority.telos` | `construction/key_authority.telos` |
| `tuple-rest-capture.telos` | `construction/rest_capture.telos` |
| `tuple-runtime-errors.telos` | `construction/runtime_errors.telos` |
| `tuple-static-construction-keys.telos` | `construction/static_construction_keys.telos` |
| `tuple-static-evaluation.telos` | `construction/static_evaluation.telos` |
| `tuple-value-identity.telos` | `construction/value_identity.telos` |
| `tuple-variadic-lanes.telos` | `construction/variadic_lanes.telos` |
| `negative/closed-target-extra-label.telos` | `negative/closed_target_extra_label.telos` |
| `runtime-failures/duplicate-computed-label.telos` | `negative/duplicate_computed_label.telos` |
| `runtime-failures/duplicate-expansion-label.telos` | `negative/duplicate_expansion_label.telos` |
| `negative/duplicate-fixed-label.telos` | `negative/duplicate_fixed_label.telos` |
| `negative/float-index.telos` | `negative/float_index.telos` |
| `negative/immutable-ordinal.telos` | `negative/immutable_ordinal.telos` |
| `negative/impossible-integer-lookup.telos` | `negative/impossible_integer_lookup.telos` |
| `negative/impossible-symbol-lookup.telos` | `negative/impossible_symbol_lookup.telos` |
| `negative/incompatible-tail-payload.telos` | `negative/incompatible_tail_payload.telos` |
| `negative/missing-required-label.telos` | `negative/missing_required_label.telos` |
| `negative/positional-projection-of-open-tail.telos` | `negative/positional_projection_of_open_tail.telos` |
| `negative/reordered-label-subtyping.telos` | `negative/reordered_label_subtyping.telos` |
| `negative/reordered-union-projection.telos` | `negative/reordered_union_projection.telos` |
| `negative/unknown-computed-label-prefix.telos` | `negative/unknown_computed_label_prefix.telos` |
| `negative/unknown-expansion-prefix.telos` | `negative/unknown_expansion_prefix.telos` |
| `negative/unstable-ordinal.telos` | `negative/unstable_ordinal.telos` |
| `optimization/tuple-fusion.telos` | `optimization/fusion.telos` |
| `tuple-structural-projection.telos` | `projection/structural_projection.telos` |
| `tuple-subtyping.telos` | `projection/subtyping.telos` |
| `tuple-union-receivers.telos` | `projection/union_receivers.telos` |
| `tuple-reflection-sequences.telos` | `reflection/reflection_sequences.telos` |
| `tuple-type-reflection.telos` | `reflection/type_reflection.telos` |
| `tuple-unit-and-bottom.telos` | `reflection/unit_and_bottom.telos` |
| `tuple-slicing.telos` | `slicing/slicing.telos` |
| `tuple-type-members-and-generics.telos` | `typing/type_members_and_generics.telos` |

The two `artifact-roundtrip/{provider,consumer}/src/main.telos` sources moved to `tests/fixtures/modules/tuples/{provider,consumer}/src/main.telos`.

## First blocking producer

A disposable cold/session comparison on
`control-flow/control_flow_and_truth_table.telos` returned the same error from
both paths. The diagnostic was `type.generic.underconstrained`, “generic
inference has insufficient value-producing evidence” in
`universe:collection.bytes` at 16555..16622, 18004..18060 and 18960..19016.
The comparison was removed after the result was captured in
`/tmp/runner-cold-session.log`. This is a Universe semantic producer failure
before the selected fixture reaches bytecode generation.

## Focused verification

- Inventory and selection rules passed. The latest inventory reported 1,034
  drivers across 80 groups and one helper. The manifest reflects these
  registrations.
- The wrong parse-diagnostic negative control passed by observing the expected
  assertion failure. The immutable ordinal passed in both product modes.
- Both tuple modes were attempted for 39 drivers. The initial run reported
  2 passed and 76 failed. After the first semantic failure, reuse of the
  interrupted session caused additional transaction errors. The runner now
  discards the session after any caught failure. Those 76 results do not
  establish independent fixture failures.
- The package host test first rejected the source's test header during
  production module loading. The package source now uses a normal module
  header and retains its expectations and executable checks.
- The raising-subscript test reached a project context and then hit the
  canonical Universe underconstraint. No validated current artifact was
  available for the separate artifact-backed path.
- The display and iteration host tests initially used untyped compilation.
  They failed with `constructor.semantic_product_missing` and
  `missing required canonical for-iteration lowering spec`, respectively.
  Their helpers now compile with checked lowering and no expectation
  instrumentation. The follow-up tests remain subject to the Universe gate.
- The product-mode discriminator also stopped at the same Universe failure.
  Its bytecode comparison remains unverified.
- The G1 and G3 export scripts passed `--check`. The results were 41 shapes,
  325 relations, 1,278 memberships, 180 generated Symbol lookups and 12,056
  generated slices.
- Targeted CLI, bench, script and test searches found no remaining live
  references to the old tuple fixture paths or converter. Historical plan
  references remain as historical records.

## Final tuple run

The runner now starts each driver and mode with an independent compilation
session. Reusing a successful session also exposed a canonical-parent
assertion in the semantic overlay, so discarding only failed sessions was
insufficient.

The rerun in `/tmp/runner-final-tuples-tuple_cases_in_both_product_modes.log`
completed all 78 attempts. The 14 rejection drivers passed in both modes.
The 21 original positives, two runtime failures, optimization input and
mixed-expansion regression failed in both modes before execution with the
three `universe:collection.bytes` underconstrained diagnostics. The result
was 28 passed and 50 failed. The 76 original outcomes account for 28 passed
and 48 failed. Runtime and optimization behavior remain unverified.

## Final focused checks

- The Cargo list contained 93 tests and no ignored tests. The inventory and
  selection tests passed 2/2, the support tests passed 3/3, and the tuple
  oracle presence test passed 1/1.
- An exact immutable-ordinal selection passed both modes. An unknown path, a
  helper path and an ambiguous stem each failed as intended. The wrong-phase
  and wrong-diagnostic controls passed by observing their expected failures.
- The semantic rejection path now selects the snapshot module by both source
  text and display path. A focused exact case passed both modes after this
  identity check. The full tuple-negative selection then passed 28 outcomes
  and failed four runtime outcomes on the same Universe producer.
- The corrected package, display and iteration host tests still stopped at
  the canonical Universe underconstraint. Package parity, bytecode shape,
  runtime allocation and the validated-artifact raising-subscript path remain
  unverified. The shared Universe artifact was unchanged.
- The final source-level whitespace check passed. No workspace suite,
  release gate, commit or push was run.

## Live Universe rerun

The parent corrected the three `universe:collection.bytes` underconstraints.
The full tuple selector then completed all 78 attempts in
`/tmp/runner-live-tuples.log` with 50 passed and 28 failed. Twelve failing
drivers hit `specialized typed-route arm has no exact canonical callable
metadata` in both modes. The two duplicate-label runtime drivers returned
`DuplicateArgumentLabel { label: "name" }` instead of the original
`DuplicateProductLabel` Tuple authority. The structured assertions remain
in place. The first reproducer is
`tuples/access/extreme_coordinates.telos` at `t[small..large]`.

The freshly built corpus binary passed the inventory, selector rules, tuple
oracle presence and exact display output tests. The inventory currently has
1,040 drivers in 80 groups and one imported helper. The earlier counts above
refer to earlier runs.

The live raising-subscript test reached the same metadata error at
`t[#ready]`. Both package tests stopped in their cold source controls on
the same metadata error at `value[1..]`; the smaller package fixture's
unconstrained `None` comparison was corrected first. The artifact capture,
validation, VM bootstrap, SlotMap execution and fresh-process source-denial
gate passed 1/1 and produced `/tmp/runner-full-universe.telosc`. The
separate tuple artifact checks are recorded below when complete.

## Validated-artifact tuple gate

The strict isolated artifact run in `/tmp/runner-artifact-tuples.log`
completed all 78 attempts with 74 passed and 4 failed. The original 38
drivers account for 72 passed and 4 failed. The separate mixed-expansion
regression passed both modes. Only the computed-label and expanded-label
runtime failures remain red. Both returned
`DuplicateArgumentLabel { label: "name" }`; the oracle requires
`DuplicateProductLabel` for the Tuple. The VM maps duplicate pack labels
before tuple completion, at `pack_builder_error` in `vm/dispatch.rs`.

The raising-subscript test and both package tests passed 1/1 each with
`TELOS_DENY_SOURCE_BOOTSTRAP=1` and the validated full artifact. The package
tests deleted provider and consumer source before loading and checked output.
The live-source raising-subscript and package controls still failed at
canonical callable metadata, so cold-source parity remains unverified.
The artifact-backed corpus uses strict artifact validation without the deny
variable because freshness validation itself consults the Universe provider.
The exact display-output test passed with the live Universe. The iteration
disassembly probe passed with the artifact after explicit generic None values
and an integer cursor removed underconstrained source expressions. Its
zero-allocation and no-wrapper bytecode assertions remain unchanged.

## Final focused results

- `corpus::iteration_disasm` passed 1/1 with the live Universe and 1/1
  with the isolated artifact. The probe uses an explicitly typed None and an
  integer cursor. The original no-closure, zero-allocation and no-wrapper
  bytecode checks remain in place.
- `tuples::product_mode_controls_tuple_materialization_decision` passed
  1/1 with the live Universe. It supplies a checked Tuple shape to the
  compiler's materialization decision using each VM's selected mode, checks
  the uninstrumented Tuple construction bytecode, and verifies both runtime
  values in each mode. The first attempted bytecode discriminator selected a
  construct that materialized in both modes, so it was replaced.
- `corpus::corpus_inventory` and `corpus::corpus_selection_rules` passed
  1/1 each. The final inventory is 1,040 drivers, 81 groups and one helper.
  The functional selector now runs its three active drivers alongside nine
  pending drivers. The manifest includes the new stream continuation driver.
- `output::display_override_stays_on_fixture_sink` passed 1/1 with exact
  output bytes. The three validated-artifact source-denied tuple host tests
  passed 1/1 each. The live-source controls still require the metadata fix
  described above. The strict artifact tuple gate remains 74/78, with the
  four duplicate-label outcomes failing the structured error assertion.

The final focused Cargo command output is in
`/tmp/runner-final-discriminator-inventory.log`. The standalone artifact
was written to `/tmp/runner-full-universe.telosc`, and the repository's
shared artifact was left unchanged. No workspace-wide or release suite was run.
