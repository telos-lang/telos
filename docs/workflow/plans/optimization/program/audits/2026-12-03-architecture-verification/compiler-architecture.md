# Compiler architecture verification

## Query locality — opt.compile.incremental-query-locality

**Verdict: NEEDS MEASUREMENT.**

The semantic database already records query requests, direct reuse, revalidated reuse, recomputation and invalidation. It also records invalidation reasons such as changed input, changed dependency, no prior result and incompatible prior result. The session contains several body-revalidation and convergence paths, including parked tentative reads, downstream body revalidation, conformance-witness revalidation and cached dependency refresh.

Those mechanisms are not evidence of redundant execution. A cold Universe build reporting 18,098 recomputed queries includes legitimate first evaluation. This audit has not yet captured a retained-session trace showing the same completed query key/body rerunning with unchanged effective inputs.

opt.compile.incremental-query-locality should remain a measurement-first ticket. The discriminating experiment is a retained semantic session subjected to no-change, span/comment-only, private-body, exported-signature, conformance and constructor-lifecycle edits. Each recomputation must be attributable to a changed input/dependency fingerprint or identified as redundant/no-progress replay.

## Inference and proof work — opt.compile.inference-and-proof-work

**Verdict: PARTIALLY CONFIRMED.**

The broad proof/substitution claim remains unranked. `ConformanceProofContext` already contains recursive proof memoization with visiting/completed states, so multiple proof call sites do not establish repeated uncached proof work.

One independent scaling defect is confirmed in constructor-position inference. `select_constructor_positions` creates every monotone `k`-subset of `n` actual slots before filtering:

```text
candidate count = C(n, k)
retained positions = Θ(C(n,k) * k)
```

This work is unnecessary because the semantic result only needs zero, unique or multiple embeddings plus the established all-unknown trailing convention. The defect is split into opt.semantic.constructor-position-uniqueness.

### opt.semantic.constructor-position-uniqueness replacement model

Precompute each formal's known exact type once. If all are unknown, return the trailing positions directly.

For mixed known/unknown formals, interpret the formals as an ordered subsequence pattern where an unknown formal matches any actual type and a known formal matches only an equal `TypeId`. Compute the leftmost viable embedding with a forward greedy scan and the rightmost viable embedding with a backward scan:

- either scan fails: no embedding;
- both embeddings are identical: unique embedding;
- embeddings differ: multiple embeddings, therefore preserve current `None` result.

The current predicate structure is independent per formal position, so the extremal-embedding test is sufficient. Complexity becomes linear in argument width after known-formal resolution. If future semantics add cross-position constraints, use capped dynamic programming rather than returning to combination enumeration.

## Static evaluation — opt.compile.static-evaluation-reuse-and-cost

**Verdict: NEEDS MEASUREMENT.**

Static evaluation already uses active application and call memo tables. Application memo hits replay semantic cost, several evaluation paths insert memo results, pure callable execution uses `call_memo`, and nested sub-evaluators transfer `application_memo` out and back. Effect-host execution still disables call memo reuse.

Repository search finds `take_application_memo` and `with_application_memo` only at their definitions. This means no cross-root transfer through those helpers was found, but it does not establish that such transfer would help. No current measurement demonstrates significant repeated equivalent pure evaluation across evaluator roots.

The next measurement should separate:

| Quantity | Meaning |
|---|---|
| physical evaluator instructions | host computation actually executed |
| logical fuel replayed | semantic resource charge preserved on memo hit |
| application/call memo hit/miss | effectiveness within current root |
| evaluator root identity | whether equivalent work crosses root lifetime |
| imported canonical nodes/bytes | cost of moving results across compatible stores |
| effect-host context | whether reuse is semantically allowed |

Do not extend memo lifetime until the repeated work and compatible authority/store lineage are both established.

## Priority after this batch

1. Implement or schedule opt.semantic.constructor-position-uniqueness independently; its scaling defect is proven from the algorithm.
2. Instrument retained-session query replay for opt.compile.incremental-query-locality before redesigning convergence.
3. Profile candidate/proof/substitution work for the remainder of opt.compile.inference-and-proof-work.
4. Profile evaluator-root static reuse for opt.compile.static-evaluation-reuse-and-cost; retain current memo architecture unless cross-root repetition is material.


## Frontend and lowering follow-up

### Native and guest parser — opt.frontend.tokenization-and-parser-locality

The native parser has one concrete copy defect independent of parser-wide redesign: `Parser::advance` clones the current token, and `eat` immediately discards that returned value. Since the parser keeps an immutable token buffer for checkpoint restoration, a dedicated cursor-only consume operation can preserve rewind semantics while avoiding unnecessary owned-token cloning at discard sites.

Payload-bearing `peek().clone()` sites need case-by-case ownership analysis. The guest parser's `typeArgumentsAhead` is an explicit forward scan with nested delimiter accounting, but this audit has not shown how often the same cursor/mode is rescanned. Treat guest memoization as measurement-dependent.

### Bytecode side tables and lexical lookup — opt.bytecode.lowering-and-executable-footprint

`Chunk` currently stores two cache cells parallel to every instruction:

```text
code[ip]
spans[ip]
caches[ip]   # only Invoke can populate
gcaches[ip]  # only GetGlobal/SetGlobal can populate
```

That is a clear executable-footprint trade-off: constant-time direct index at eligible sites in exchange for storage at every opcode. Measure eligible-site density and bytes before choosing a compact mapping.

Lexical resolution remains reverse-linear in active locals, and upvalue resolution repeats that search recursively through enclosing compiler functions. A scope-local symbol index can remove that scaling while preserving the current slot order, shadowing and capture flags, but it should be a separate patch from side-table representation.

### Native numeric boundaries — opt.runtime.numeric-native-boundaries-and-value-operations

Large integer extraction returns owned `BigInt` values, cloning heap-backed operands even for operations that only need read access. This is a concrete local optimization surface. The VM's argument-buffer copies are not equivalent: they may be required to keep arguments stable/rooted across native reentry, and this audit does not classify them as waste.
