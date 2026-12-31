# Verification and retirement gates

These are commands and acceptance criteria **for implementation**. They
have not been run for this plan. Run the smallest relevant block at each
step. Use the pinned Rust toolchain and run Cargo commands serially.
Record the selected cases and the actual outcome of each command. A
successful exit with no selected case supplies no evidence.

## Local comparison setup

From the consolidation-candidate root, use a fresh directory for the
local provider image, compiler state, receipts and build outputs. Use a
known matching live pair of binaries when available. Otherwise build the
two binaries once in the same environment. Keep a copy of the source
revision and relevant local changes with the results.

```sh
set -eu
root="$(pwd)"
work="$(mktemp -d)"
export CARGO_TARGET_DIR="$work/cargo"
export TELOS_UNIVERSE_SOURCE=live
export TELOS_UNIVERSE_LIVE_ROOT="$root/packages/universe/src"
export TELOS_UNIVERSE_STATE="$work/state"
export RUST_MIN_STACK=33554432
export RUSTFLAGS='' RUSTC_WRAPPER=''
unset TELOS_UNIVERSE_ARTIFACT TELOS_UNIVERSE_ARTIFACT_STRICT TELOS_DENY_SOURCE_BOOTSTRAP
unset TELOS_CORPUS_CASE TELOS_CORPUS_GROUP TELOS_CORPUS_SINGLE TELOS_CORPUS_MODE

cargo build -p telos-cli --bin telos
cargo build -p archon --bin archon
telos="$CARGO_TARGET_DIR/debug/telos"
archon="$CARGO_TARGET_DIR/debug/archon"
"$telos" --version --verbose
mkdir -p "$work/toolchain/artifacts"
cp toolchain.toml "$work/toolchain/toolchain.toml"
image="$work/toolchain/artifacts/universe.telosc"
"$telos" universe build --state "$TELOS_UNIVERSE_STATE" --output "$image" --explain --plain
export TELOS_UNIVERSE_ARTIFACT="$image"
export TELOS_UNIVERSE_ARTIFACT_STRICT=1
manifest="$root/packages/universe/Archon.toml"

universe_test() {
  "$archon" test --offline --locked --toolchain "$work/toolchain" \
    --manifest-path "$manifest" --target-dir "$work/out" --plain "$@"
}
```

Confirm the verbose output reports live mode. Store the image digest and
the exact provider input. A stale workspace lock is a setup failure.
After adding the authorized development edge, regenerate and review the
corresponding resolution change in its own implementation step before
using `--locked`. Archon may still keep workspace test history and package
state under `.telos`. Exercise history and intentionally broken controls
in a disposable checkout with the same working inputs and canonical
source configuration. Never reset somebody else's caches or modify the
tracked artifact as a side effect of this comparison.

## G1 to G3 · Direct package and existing cases

```sh
universe_test --test assertions --catalog
universe_test --test assertions --list
universe_test --test assertions --no-run
universe_test --test assertions --filter testOperandsAreEvaluatedOnce
universe_test --test assertions
"$archon" test --offline --locked --toolchain "$work/toolchain" \
  --manifest-path "$root/Archon.toml" -p universe --test assertions \
  --target-dir "$work/out" --catalog --plain
```

Before the fix, capture the first failing command alone. After the fix,
compare manifest and workspace ID sets. Require seven user and five
extended assertion functions, one execution for the named filter, no body
side effects during inspection, and a direct entry for each runnable case.
Verify the mixed-workspace route in an isolated Archon integration test.

```sh
universe_test --tests --catalog
universe_test --test registration
universe_test --test collections
universe_test --tests
if rg --hidden -n 'Check[.]require|universe_tests[.]support[.]check|class Check|expose [.]support' \
  packages/universe/tests/testing
then
  exit 1
else
  test "$?" -eq 1
fi
```

The search must print zero matches. Check that the obsolete files and
target are absent too. Reconcile the refreshed [existing inventory](existing.csv)
against actual names. Report failures, filtered cases, unintended skips,
two intentionally skipped sample methods and any subsequently added
tests. No full-package success from a collections-only run.

| Control | Required evidence |
|---|---|
| Exact root versus copied manifest, normal package with similar name, multiple selected members | Only the actual provider root receives builtin handling. Normal self-library and dev edges remain. |
| Stale or wrong provider, missing trusted Hypothesis receipt, fabricated registration, modified private entry | Reject before guest execution or perform an authorized fresh producer build. Never accept a name-only match. |
| New test file with no target import, duplicate physical spelling, helper with no registrations | Inventory detects the orphan, collision fails, helper supplies zero cases. |
| One bad assertion, deliberately raised error, user return value, broken constructor and failed formatter | Inspect distinct typed origins and exactly one terminal result per started case, even on failure. Verify operands and origin before rendering. |
| Empty named selection, skipped sample methods and a poisoned deselected body | Missing selection is visible, skips are explicit, no unselected body or receiver runs. |

## G4 · Registration and measurement

After adding the [Option modules](authoring.md), check each kind separately.

```sh
universe_test --test option --catalog
universe_test --test option --kind test --tag option
universe_test --test option --kind example
universe_test --test option --kind property --seed 42
universe_test --test option --kind bench --catalog
"$archon" bench --offline --locked --toolchain "$work/toolchain" \
  --manifest-path "$manifest" --target-dir "$work/out" --test option --plain
universe_test --test option
```

* In the pilot, identify `mappingNoneSkipsTheCallback`,
  `supplyingADefault`, `identityMapPreservesSome` and `mapAndExtract64` by
  distinct IDs and kinds. Require one standalone example, one property
  and no extra catalog rows for its three explicit inputs. Confirm the
  configured property budget was actually exercised. The default run
  produces zero benchmark measurements.
* In a disposable runner fixture, falsify a property. Capture the printed
  `hyp-v1-…` token. Use `--replay "$token"` against that same fixture
  and verify the same ID, counterexample and failure category. An unrelated
  ID, a conflicting kind or sharding must fail. Cover missing strategy,
  invalid explicit input, too many discards and independent root seeds.
* A successful benchmark has positive measured iterations, elapsed time
  and a separate warmup count. A failed entry yields no measurement.
  Check the result independently outside timing. Do not use `--example`
  or `--bench` as substitutes for registration kinds.

## Paired Option pilot

For the first package transfer, copy
[the original driver](../../../../../telos-core/tests/fixtures/language/option/combinators/option_chain_none_short_circuits.telos)
to the destination in [corpus.csv](corpus.csv). The original must still
exist when running this block. A group filter or a function covering
only `map` cannot substitute for this driver.

```sh
TELOS_CORPUS_SINGLE=1 \
TELOS_CORPUS_CASE=option/combinators/option_chain_none_short_circuits.telos \
  cargo test -p telos-core --test language-corpus corpus::run_selected_case -- --exact --nocapture

universe_test --test option --kind test --catalog
universe_test --test option --filter option_chain_none_short_circuits
```

Require exactly one selected program in each runner, the same provider,
`@!phase.run`, group `option.combinators`, and two executed string
observations, `"-1"` for the fallback and `"0"` for callback count.
Change the second expectation to `"1"` in a disposable control. Require a
failure at its original source site with the actual value `"0"` and no
extra evaluation. Restore the passing control and compare the stable ID.
Repeat with `option_combinators_cases` for checked types and with
`absence_none_no_constructor` for semantic rejection. No VM may start for
the last case.

## Expectation matrix

For G5 and G6 use a correct input and a near miss for every row. Test source
selection through the CLI in addition to the lower-level verifier tests.
Scope unsupported capabilities explicitly and leave their source owners
in place.

| Evidence | Positive control | Negative control |
|---|---|---|
| Header and isolation | A valid `@!test` with a malformed body can be listed beside a passing sibling. One independent program counts once. | Reject malformed header, forged authority, stale revision, duplicate registration and a suite importing a negative module. |
| `@expect.diagnostic` | Match parse, semantic and lowering outcomes at the requested stage, including requested severity, location and message. Exercise a successful check with an expected warning. | Wrong phase, code prefix, wrong related owner, duplicate satisfying one directive twice, unexpected error or successful check when rejection was required. |
| `@expect.type`, `@expect.type.binding` | Use an expression with a narrower checked type than its declared binding. Compare each against the right product without changing inference. | Swap the expected types, use an unknown type, or make the required evidence unavailable. |
| `@expect.value.static`, `@expect.tuple.lookup.presence`, `@expect.tuple.lookup.slot` | Check an established static value and known lookup coordinates. Leave the independent tuple driver and modes intact. | Missing static product, wrong slot, dynamic lookup claimed as proven, or evidence borrowed from a nested expression. |
| `@expect` or `@expect.value` | Match actual scalar, structural and floating-point values with declared tolerance. Verify side effects occur once. | Wrong value, missing hit, out-of-tolerance value or mismatch on a later iteration. |
| `@expect.type.runtime`, `@expect.class` | Distinguish a declared supertype, actual generic type and runtime class. | Reject wrong applied argument and lookalike class from another module. |
| `@expect.stdout` and `@expect.stderr` | Use an exact multiline case, both streams, a pre-error write and default terminal-newline matching. | Wrong channel, extra newline in exact mode, lost byte, unrelated fiber write or unexecuted scope. |
| `@expect.error` | Match the Bytes fill error and preserve the declared guest type, message and effects before the raise. | A caught error, different type with the same string, host crash, earlier compilation error or timeout must fail. |
| Phase and mode | Run the same input under supported debug, release and unchecked policies. Parse/check/compile stop without guest execution. | Reject an impossible phase, fallback to a hardcoded mode, stripped evidence misreported as pass and unsupported policy. |
| Selected callable | Active lexical sites and local closures report every occurrence. Selected IDs work after compatible reload. | Never use a sibling's observation, an identical range in a different module or a stale probe mapping. Prove cleanup on throw and cancellation. |

The [directive enum](../../../../../telos-doc/src/directive.rs) establishes
the vocabulary. Parser recognition alone cannot close any row. A blocked
or not-run observation is never a pass.

### Selection and cache controls

Use the actual IDs from the combined catalog. `case_id` below means the
independent Option program ID. Bind it from the catalog before running.
Check suite filtering with a name absent from the physical module spelling.

```sh
universe_test --test option --id "$case_id"
universe_test --test option --filter option.combinators
universe_test --test option --list --shard 1/2
universe_test --test option --list --shard 2/2
```

The two shards must be disjoint and their union must equal the unsharded
selection. The exact ID executes once. A suite filter selects its callable
members without accidentally selecting programs sharing an `@!group`.
In isolation exercise `--failed` after a known failure and `--changed`
after changing a test expectation, imported helper, policy or provider.
An unchanged skip earns no new execution receipt.

## G7 and G8 · Evidence after each removal

Run the paired old selector **before** removal and the affected package
target afterward. Re-run only the remaining core subject and the inventory
when its membership changes. Use the actual Cargo module name for Rust
wrappers. For example, the following constructor filter applies before
the iteration ports.

```sh
cargo test -p telos-core --test core core_iteration_constructors::construction_unfold_infers_generic_arguments_without_explicit_type_args -- --exact
cargo test -p telos-core --test language-corpus corpus::corpus_inventory -- --exact
```

Use the focused runner regressions only when changing their owner. Add
a real canonical-manifest regression and a combined module/callable CLI
regression alongside these. Existing helper-level tests do not cover them.

```sh
cargo test -p archon --test vertical the_test_catalog_lists_tests_without_running_any_body -- --exact
cargo test -p archon --test vertical v2_hypothesis_properties_run_shrink_replay_and_filter_by_kind -- --exact
cargo test -p archon --test vertical v2_bench_test_context_and_failed_changed_shard_selection -- --exact
cargo test -p archon --test workspace test_lane_matrix_matches_standalone_and_workspace -- --exact
cargo test -p archon --test source_tests telosdoc_
```

At the final ownership gate run the direct default package command,
`universe_test`, the full required package selection, and relevant surviving
core groups. Match the [embedded CI policy](../../../../../.github/workflows/ci.yml)
with strict artifact freshness in a separate job. Keep the
[targeted semantic lane](../../../../../.github/workflows/universe-semantic-targeted.yml).
Compare cold and warm manifests and results. In a fresh process with
provider source denied, load the validated image and dependencies and
invoke the previously built private entries. Do not redirect the live
root before canonical manifest admission. Verify denial with a deliberately
missing provider and distinguish artifact-only replay from source checking.
A stale committed image is a separate failure even if the local image passed.

For each transfer the receipt must contain the following fields.

| Field | Evidence |
|---|---|
| Origin | Original relative path, function or group, assertion and expected result, prior status and reason for the move |
| Destination | New module and selector or independent program, stable ID, suite, form, kind and any retained host test |
| Provenance | Revision and dirty inputs, compiler, mode, image and dependency identities, cache state, source availability and seed or replay token where applicable |
| Results | Commands, exit status, expected and actual phase, case counts by outcome, matched observations and hits, first mismatch or unresolved blocker |
| Retirement | Negative control, before/after inventory, surviving scope, removed registration, reviewer or decision owner and checkpoint reference |

A family is complete when every old assertion has a verified destination
or an explicit retained owner, and new coverage has receipts. Keep
implementation completion separate from verification strength. A focused
pass does not grant workspace or release certification.
