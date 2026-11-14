# P08 — The decisive old-caller experiment

**Status:** NOT RUN. Ordinary runtime sends now retain immutable dispatch snapshots, including frozen typed-route arm membership, but the decisive experiment remains BLOCKED on compiler certificate emission and checked atomic publication. Offline oracle code is authored but unrun.

## Claim and reasoning

The paper's distinctive demonstration is an already-active, already-compiled caller selecting a newly introduced specialization without recompilation. Restarting the program or compiling a new caller proves something weaker. A printed string is insufficient: a stale arm could print the same string. Inspect exact code, arm, body, and world identities.

## Construction

Use pre-existing exact types `Animal`, `Dog`, `Cat`, `Description`, `DogDescription`, and `Socket`. The type universe must not grow during this probe. Let `DogDescription <: Description`; keep `Socket` disjoint. Compile `report(Animal) -> Description` against `describe(Animal) -> Description`. Its certificate covers both `Dog` and `Cat` and does not assert an exact direct binding.

Keep one `report` activation suspended at a deterministic test barrier between two ordinary sends. Save its executable digest, frame identity, compiler invocation count, and emitted certificate. Propose a new `Dog -> DogDescription` arm through the production loader. Commit it, resume the same frame, and send with a `Dog`. The second call must select the new arm; a `Cat` must still select the fallback. An old send captured before the commit must finish using its old arm.

Next propose `Dog -> Socket`; it must be rejected before visibility. Because Telos also requires route-result monotonicity, this candidate may fail world validity before the retained-call check. Record the actual rejection layer; do not claim this alone proves the certificate checker. To isolate the latter, replace an entire valid family with `Animal -> Socket`: this is internally coherent but violates the retained caller's result bound.

## Oracle and controls

The expected selection table is reviewed from the input route sets, independently of runtime logs. [runtime/trace_oracle.py](../../probes/runtime/trace_oracle.py) checks a serialized trace. Its [controls](../../probes/runtime/test_trace_oracle.py) include stale-world capture, wrong body, out-of-contract result, rejected candidate visibility, and changed code digest.

Future offline commands, from `probes/runtime/`:

```sh
python3 -m unittest -v test_trace_oracle
python3 trace_oracle.py /absolute/path/to/acquired-trace.json
```

The VM adapter does not yet exist. Implement it in the owning core test tree using full Universe bootstrap when source behavior requires it. Do not create a fake loader that returns the expected answer.

## Acceptance and evidence

PASS requires the same frame and executable digest, zero intervening caller compilation, new-arm identity on the later send, preserved result membership, old-world completion of the captured send, and zero visibility of the rejected candidate. Preserve raw trace, source/bytecode artifacts, certificates, candidate definitions, loader rejection reason, and build revision. Missing world support is UNAVAILABLE/BLOCKED, not FAIL or PASS. A passing synthetic oracle fixture establishes only that the offline checker recognizes its controls.

This proves one existential execution pattern; P01–P07 and the adversarial probes support the universal research claim.
