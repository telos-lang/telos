# P10 — Atomic registry/world publication and concurrent histories

**Status:** NOT RUN. Bounded abstract history checker, structural-model-derived compatibility/history vectors, and controls are authored but unrun; VM adapter pending.

## Claim and failure mode

The published root pairs a world, retained-code dependency registry, and generation. If a loader adds an obligation after a publisher reads the registry, the publisher must revalidate or fail its commit. Checking the old registry and then swapping only the world pointer is unsound.

## Histories to acquire

Start with world W0 satisfying obligations `old` and `new`, registry `{old}`, generation 0. Candidate W1 satisfies only `old`.

1. Pause publication after validating against generation 0; register code requiring `new`; resume commit. The stale attempt must fail, retry against the new root, or reject.
2. Reverse the order: publish W1 first, then attempt registration. Registration must reject before the new code can execute.
3. Overlap two individually valid publishers. Ensure neither overwrites the other's committed state without a new validation basis.
4. Race registry removal, a new frozen handle, and publication. Removal cannot make obligations disappear while code remains callable.
5. Race capture with commit. A capture concurrent with the commit may select either linearization order; one begun after the completed commit must see the new world.

Record invocation and response events, observed generations, retry attempt identities, code-registration visibility, and captured roots. Use one monotonic event sequencer; do not compare unsynchronized wall clocks as if they supplied a total real-time order.

## Structural-model history bridge

`model/linearizability_vectors.py` now derives the abstract compatibility
oracle used by the bounded history checker from concrete structural-model
dependencies. W0 is checked to satisfy both the old Call and an exact old-target
Direct assumption; compatible W1 is checked to satisfy the Call while rejecting
that Direct assumption. If that partition changes, the generator refuses to
emit the canonical histories.

The generator authors histories for a stale overlapping publisher after a new
Direct registration, a publish-then-register rejection, captures overlapping a
commit that may legally observe either side, and a deliberately broken capture
that begins only after W1 committed but reports W0. These are correspondence
fixtures between the structural checker and the abstract atomic-object oracle,
not production concurrency evidence. None was executed in this continuation.

## Executable bounded oracle

[runtime/linearizability.py](../../probes/runtime/linearizability.py) searches sequential orders preserving completed-before-invoked constraints. [Controls](../../probes/runtime/test_linearizability.py) define the JSON input. Compatibility is a supplied independent finite-world oracle; the search checks atomic-object behavior, not the correctness of that oracle.

Future commands from `probes/runtime/`:

```sh
python3 -m unittest -v test_linearizability
python3 linearizability.py /absolute/path/to/history.json --max-states 100000
# From probes/: model-derived correspondence vector
python3 -m model.linearizability_vectors overlap-stale-publish > /tmp/p10-history.json
python3 runtime/linearizability.py /tmp/p10-history.json --max-states 100000
```

Each `register`/`publish` is one attempt. `expected_generation` models compare-and-commit; `stale` is distinct from incompatible `rejected`. Retry attempts must have separate IDs. The seed object retains all dependencies and has no unload operation; scenario 4 requires an extension and a reachability oracle before it can be checked. Do not represent unload by deleting input dependencies.

## Acceptance and limits

Every bounded complete history must have a legal sequential explanation. Preserve the witness order or minimal counterexample, compatibility oracle, barriers, and all input events. Search-budget exhaustion, incomplete calls, and unsupported operations are INCONCLUSIVE, never PASS. A deliberately broken load/publication race must yield a non-linearizable history.

Successful bounded search is not a proof for arbitrary schedules or weak memory. After the actual synchronization design exists, add a small model of its memory-order operations, prove/refine it to the atomic object, and use the relevant concurrency model checker. Do not choose a Rust dependency or synchronization protocol solely for this paper packet.
