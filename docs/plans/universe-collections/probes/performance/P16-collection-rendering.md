# P16 — collection rendering allocation and callback semantics

- Status: PROPOSED
- Subsystem: List/Array rendering, StringBuilder/StringBuildRegion.
- Hypothesis: preserving snapshot-before-display semantics while writing directly into one output buffer removes one host `Vec<String>` allocation and reduces peak memory; later source rendering can approach that result after canonical display-text support exists.

## Baselines

1. current native List/Array: Value snapshot + `Vec<String>` parts + join;
2. one-output-buffer native planning draft;
3. eventual source snapshot + typed StringBuilder reference;
4. source + StringBuildRegion specialization.

## Workloads

- empty;
- singleton Int;
- 8/64/1k/10k primitive values;
- short Strings requiring quoted/debug display;
- long Strings;
- nested Lists/Arrays;
- user objects with custom display/toString;
- callback mutation of receiver;
- callback throw at first/middle/last element.

## Metrics

- wall time;
- host allocations;
- temporary bytes;
- element snapshot bytes;
- temporary rendered-part bytes;
- final output reallocations;
- display callback count;
- VM sends/op;
- peak memory.

## Required semantics

- element order identical;
- String elements retain canonical quoted/debug form;
- exactly one display activation per snapshotted element;
- mutation during an element callback does not alter the current snapshot-rendered sequence;
- thrown callback stops at the same logical element;
- no heap borrow held across user callback.

## Decision

Land the one-output-buffer mechanical optimization if it materially reduces allocation without semantic drift. Do not move rendering policy to Telos until canonical display-text and source snapshot mechanisms are available.
