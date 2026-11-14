# Runtime trace checker

Status: authored, unrun. These files neither start Telos nor implement dispatch worlds. `test_trace_oracle.py` contains synthetic controls, not acquired execution evidence.

`trace_oracle.py` checks a complete, serialized, instrumented trace against an independently reviewed manifest. It checks capture freshness, unchanged code digest at entry, single-world dispatch phases, exact arm/body identity, returned exact type, and trace closure. It distinguishes a send captured before publication from a later send of the same old activation.

Future commands, from this directory:

```sh
python3 -m unittest -v test_trace_oracle
python3 trace_oracle.py /absolute/path/to/acquired-trace.json
```

The structural reference model also authors a schema-compatible trace bridge.
From `research/paper/probes`, a future local correspondence check can run:

```sh
python3 -m model.trace_vectors > /tmp/behavior-world-model-trace.json
python3 runtime/trace_oracle.py /tmp/behavior-world-model-trace.json
```

That path is **not independent runtime evidence**: `model.trace_vectors` drives
the Python research machine and serializes its behavior. Its purpose is to
check agreement between the machine model and the offline trace schema/oracle
before a Telos VM adapter exists. A production claim still requires a trace
acquired from the actual Telos authority transitions and an independently
reviewed manifest.

The executable control's `fixture()` gives the wire format. A real trace must come from a VM adapter at the actual authority transitions. The manifest's `admissible` entries, expected targets, and return-domain tags must come from independent review or the finite reference model. Static result domains come from the independent `contracts[code][site]` manifest, never an operand event's claimed result bound. Copying the runtime's selections into the manifest would make the checker circular. `query` is an external canonical key for the exact receiver, selector/module, argument types, generic environment, evidence, and access/lookup context; never reuse one string for different semantic inputs. This seed fixes one query per site/scenario; exercise another exact tuple with a separate manifest or extend the manifest to an independently enumerated query domain.

The accepted event order for a send is `operands`, `capture`, `lookup`, `applicability`, `select`, `bind`, `return`. Events of other sends and publications may interleave. Argument evaluation events are not modeled by this checker; P09 requires separate event counts for that property. Complete traces must end every activation and send. Interrupted traces are not evidence of a runtime defect merely because this checker cannot accept them.

This is a deliberately small offline oracle. It assumes a serialized scheduler/log with lossless sequence numbers. It cannot establish concurrency linearizability, memory ordering, certificate extraction, truthful type tags, native-body soundness, or retention. It does not replay arbitrary effectful method bodies. A manifest's admissibility claim is input, not a proof of compatibility. P01–P07 provide the independent reasoning for compatibility and checker correspondence; P10 addresses concurrent operations.

Before any evidence is promoted, review the unrun checker, run its controls, and mutate the trace as P08/P09 specify. Instrumentation must record real selected identities, not recompute the expected identity after the call. Failed or missing instrumentation is `UNAVAILABLE`, not a passing language test.


## Model-derived linearizability histories

The structural reference model also authors P10 history vectors. From
`research/paper/probes`, a future local correspondence check can run:

```sh
python3 -m model.linearizability_vectors overlap-stale-publish > /tmp/p10-history.json
python3 runtime/linearizability.py /tmp/p10-history.json --max-states 100000
```

`model.linearizability_vectors` derives its abstract compatibility sets from
the structural candidate checker: canonical W0 satisfies both the old Call and
an exact old-target Direct assumption, while compatible W1 satisfies the Call
but not that Direct assumption. It emits stale-publication, post-publication
registration rejection, overlapping-capture, and deliberately broken
post-commit capture histories.

These histories are cross-artifact controls only. They do not establish Telos
synchronization, memory ordering, CAS/lock correctness, or production event
capture.
