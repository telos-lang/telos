# RIF-007 — Protocol kernel specialization

Priority: **P2**  
State: **OPEN**

## Goal

Remove repeated dynamic protocol dispatch *inside* standard algorithms once exact witness/iterator behavior is proven.

## Candidate A — iterator stepping

Exact standard iterators:

- List/Array/Slice/Vector;
- Range;
- String byte/char/code-point;
- Map/Set.

A proven iterator `next` can use a specialized step kernel instead of one send per element.

## Candidate B — Hash/equality witnesses

For Map/Set with exact canonical witnesses such as Int/String/Symbol/Char/Bool:

```text
dynamic Hash/equality send per trie probe
    ->
exact witness kernel
```

This has potentially larger leverage than call-site-only specialization because one public operation may perform many internal probes.

## Authority

Consume existing trait/conformance evidence. Do not create a Hash-specific or Iterator-specific resolver.

RTO-004 selected target architecture remains the fallback/precedent where the operation still requires callable activation.

## Stop condition

Do not begin before scalar RIF architecture is stable and profiling shows protocol dispatch is material.
