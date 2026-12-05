# RIF-007 — Protocol kernel specialization

Priority: **P2**  
State: **OPEN**  
Depends on: scalar RIF stability and RTO-004/conformance target architecture.

## Goal

Remove repeated protocol dispatch inside standard algorithms when exact witness/iterator behavior is already proven.

## Iterator lane

Candidates:

- Range iterator;
- List/Array/Slice/Vector iterators;
- String byte/char/code-point iterators;
- Map/Set iterators.

A specialized `next` kernel can remove one dynamic send per element.

## Hash/equality lane

Map/Set may execute many hash/equality operations per public lookup/update.

When exact canonical witnesses are proven:

```text
Hash<Int>
Hash<String>
Hash<Symbol>
Hash<Char>
Hash<Bool>
```

use exact kernels inside trie/probe logic.

## Authority

Consume canonical trait/conformance evidence.

Do not create an Iterator-specific or Hash-specific resolver.

If witness activation itself remains semantically relevant, use RTO-004 selected activation rather than forcing a RIF kernel.

## Data model

Prefer extending `RuntimeIntrinsicOperation`/site shape only when the protocol kernel really has scalar-operation semantics.

For algorithm-internal witness caches, a separate reusable witness-kernel descriptor may be cleaner; decide after profiling rather than overloading the scalar bytecode.

## Metrics

Measure:

- sends per element/probe;
- hash/equality activations;
- iterator next activations;
- whole workload speedup.

## Exit criteria

Start only if post-scalar profiling proves protocol dispatch remains material.
