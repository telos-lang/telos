# P07 — StringBuilder construction and Rope flattening

- Status: PROPOSED
- Subsystem: text source + compiler string-build regions.
- Hypothesis: nonescaping builder/chunk virtualization and exact final byte sizing remove most tiny-chunk overhead while retaining StringBuilder in Telos.

## Baselines

1. current StringBuilder List<Dynamic> + String.rawJoin;
2. repeated ordinary String `+`;
3. Rope.toString using ordinary StringBuilder.

## Candidates

- inlined builder calls;
- virtual chunk List;
- compiler string-build region;
- exact Rope byteCount supplied to finalization;
- optional bounded tiny-chunk coalescing experiment.

## Workloads

- 10/100/10k one-byte chunks;
- 16-byte chunks;
- mixed tiny and 4-KiB chunks;
- interpolation with 2/8/32 operands;
- Rope flatten at 1 KiB / 1 MiB / 100 MiB logical sizes where practical;
- collection rendering.

## Metrics

- total ns;
- allocations;
- temporary chunk objects/List storage;
- bytes copied;
- rawJoin time;
- conversion callbacks;
- peak/retained memory.

## Correctness

Instrument Dynamic.toString callback trace. Candidate must preserve exact count/order and failure point.

## Escalation

Only propose a growable byte-construction native seam if compiler/build-region optimization leaves material measured overhead.
