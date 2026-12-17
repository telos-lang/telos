# Typed argument lowering — implementation and qualification boundary

## Qualified

`generic-lowering-contract.telos` independently exercises an application-local
`LowerArguments<FA>` trait, one generic mapper conformance at Int and Bool,
and an exact positional/labeled result product. The normal Aegis harness
passed check, compile and run using the previously qualified debug driver and
canonical Universe. See `results-contract.json`, `inputs-contract.json`, and
`qualified-generic-lowering-contract.log`.

## Implemented, not yet qualified end to end

The canonical Universe now declares `LowerArguments<FA>` and
`Transformation.lowered<M>(using:)` with a source-arm-dependent result.
`telos-core/src/vm/argument_lowering.rs` implements witness lookup, retained
lane type instantiation, preflight, typed mapper activation, result checking,
GC roots and VM control-stack traversal. No worker activation occurs within
this helper. The new native anchor is generated into the native catalog.
`native-typed-lowering.telos` is the executable candidate for the generic
native handler, positional/labeled lanes, empty products, failed second-lane
lowering before target effects, and subsequent recovery. It is not counted
as a pass and does not replace the existing qualified application gateway.

## Build and admission status

Rust debug builds succeeded for the initial native implementation and the
ABI-erased registration variant. The initial registration failed canonical
Universe native-signature validation; the ABI-erased variant also failed
source-anchor validation. The final registration uses the explicit generic
binder `<M>(using: M) -> Unknown`, retaining the authoritative source bound
and dependent result. The regenerated catalog passes the generator's direct
`--check` (562 declarations). The final Cargo rebuild was cancelled while
waiting on the shared lock held by a concurrent Stable Tuples test build.
It has not produced a new qualified driver or Universe artifact.

The unrelated mandatory Tuple-at producer-sequence validation failure was
also reproduced when the independent contract witness used literal tuple
indexing; the successful independent witness uses exact tuple equality.
This avoids the separate validator failure without erasing the mapper types.
No Stable Tuples validation was weakened or modified for this workaround.

The old debug driver is preserved at
`target/debug/telos-before-typed-lowering`; the canonical Universe artifact
was not replaced. The current `target/debug/telos` is an intermediate build,
not a newly qualified toolchain. Preserve the old compiler/artifact pair.

## Resume

From the const-data root:

```sh
cargo build -p telos-cli --bin telos
p=research/paper/typed-interception/resources/telos/aegis
target/debug/telos universe build \
  --state "$p/build/typed-lowering/state" \
  --output "$p/build/typed-lowering/universe.telosc" --explain
```

Use the isolated Universe artifact for `check`, `compile`, and `run` of
`fixtures/native-typed-lowering.telos` in a temporary package with
`src/.telos` containing `expose .main`. In particular, verify that the
native call environment carries the owner FA binding and the exact mapper
witness, and verify control-stack cleanup after a failed mapper callback.
Only then migrate `src/native_arguments.telos` from the checked Dynamic
bridge and register the new native fixture as a required passing case.
General overloaded nominal and method-generic argument maps remain outside
this implementation slice.


## Continuation — final native registration compiled, Universe blocked

The subsequent debug build succeeded with the final explicit generic native
registration. The direct catalog consistency check also passed (562 declarations).
See `resume-build.log`. The isolated Universe artifact build progressed beyond
native source contracts and failed mandatory Tuple-at producer validation at
prototype 2637, instruction 81. The previous canonical artifact was not replaced.

Source-mode execution is independently blocked during Universe checking. See
`source-native-check.jsonl`: the first diagnostic is in collection.range_map,
line 486, where a generic tuple lookup resolves to Tuple::Element rather than
its declared Option lane. A diagnostic live-source snapshot was copied into
`build/typed-lowering/source-probe/universe` (ignored build output). The broad
return-boundary experiment eliminated the union in the lowerSplit receiver but
not the unresolved Tuple::Element projection; see `source-probe-check.jsonl`
and `source-probe-universe.patch`. A second isolated destructuring experiment
also failed generic checks. Neither patch was applied to canonical source.
No validator or semantic authority was disabled.

## Independently qualified Aegis domain inputs

`fixtures/app-typed-inputs.telos` verifies a generic deferred input envelope
with a local LowerArguments trait, all three actual Worker build arms, endpoint
conversion, manifest composition, typed key retrieval and failure-before-worker
effects. The public callback constructor is not a policy enforcement boundary.
The fixture manually dispatches to the workers and does not exercise the new
native helper. The normal independent generic contract also passes. Evidence:
`domain-inputs/inputs-subset.json`, `domain-inputs/results-subset.json`, and
per-case qualification logs. Both cases passed check, compile and run with
zero unexpected and zero blocked outcomes, using the preserved compiler/artifact
pair.

The harness now registers `native-typed-lowering` as an expected successful run
and accepts `--evidence-dir` to preserve independent qualification results.
Once the canonical Universe builds, run that case explicitly against the new
isolated artifact before migrating the native gateway. Do not accept a domain
fixture pass in place of native traversal or artifact admission.
