---
ticket_code: T0007
---

# opt.runtime.protocol-kernel-specialization — Protocol kernel specialization

Priority: **P2**  
State: **OPEN**  
Depends on: accepted scalar RIF substrate; opt.call.statically-selected-direct-invoke/direct selected-call architecture; stable conformance/witness materialization.  
Should begin only after post-scalar profiling proves protocol dispatch remains material.

## 1. Objective

Remove repeated trait/protocol/witness dispatch from hot standard algorithms when semantic analysis and executable materialization already know the exact canonical witness behavior.

Primary targets:

```text
iterator advancement
Range stepping
hash witnesses
equality witnesses
Map/Set probe kernels
```

This ticket is intentionally later than scalar RIF because the semantic authority problem is stronger: a protocol call is not automatically equivalent to a raw scalar operation merely because the concrete value type is known.

---

## 2. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../SEMANTIC-AUTHORITY.md](../../plans/optimization/runtime/intrinsics/SEMANTIC-AUTHORITY.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../INTRINSIC-CATALOG.md](../../plans/optimization/runtime/intrinsics/INTRINSIC-CATALOG.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)

---

## 3. Prerequisite architecture

Do not begin until the repository has a stable executable representation for exact selected conformance/witness targets.

opt.runtime.protocol-kernel-specialization must reuse that authority.

It must not invent:

- an Iterator-specific resolver;
- a Hash-specific resolver;
- a second conformance cache;
- selector-based witness lookup.

If the current exact-target system still requires activation to preserve semantics, use opt.call.statically-selected-direct-invoke rather than RIF.

---

## 4. Authority requirement

A protocol kernel can bypass activation only when all of the following are proven:

```text
exact witness/conformance identity
AND exact selected callable
AND witness target cannot be replaced for this execution edge
AND call-environment/conformance evidence is already materialized or irrelevant
AND activation adds no checked/intercepted/authority semantics
AND canonical kernel is registered
```

Merely knowing:

```text
value runtime class = Int
```

is not sufficient if witness selection remains contextual.

---

## 5. Runtime target materialization

Materialize protocol specialization into a compact immutable runtime target.

Conceptually:

```rust
pub struct ResolvedProtocolKernel {
    pub executor: ProtocolKernelExecutor,
    pub witness: ResolvedWitnessIdentity,
    pub flags: ProtocolKernelFlags,
}
```

The exact type may reuse/generalize `ResolvedRuntimeIntrinsic` if the scalar execution contract remains a clean fit.

Do not force every protocol target into `RuntimeIntrinsicOperation` if doing so would erase witness/conformance identity.

---

## 6. Scalar-operation reuse rule

When a protocol witness delegates exactly to an already-existing scalar intrinsic operation, reuse that scalar executor.

Example:

```text
canonical Hash<Int> witness
  -> exact Int hash kernel
```

may point to the same canonical hash helper/executor.

The witness authority still remains explicit in the protocol specialization metadata.

Do not duplicate Int hash semantics inside Map/Set code.

---

## 7. Iterator lane

Candidates, in priority order after profiling:

```text
Range iterator
List/Array/Slice/Vector iterator
String iterator
Map/Set iterator
```

The potential win is high because one dynamic protocol call can occur per element.

The first iterator specialization should be one with:

- exact canonical state representation;
- trivial `next` kernel;
- no user callback;
- no mutation/interception semantics;
- clear end-of-iteration representation.

Range is the preferred first target if it remains hot after scalar loop optimizations.

---

## 8. Iterator state contract

An iterator kernel must preserve exactly:

- state mutation;
- exhaustion semantics;
- returned Option/value representation;
- numeric overflow/end behavior;
- concurrent/mutation invalidation rules if any;
- GC rooting;
- source-visible errors.

Do not specialize only the yielded value while leaving state semantics implicit.

---

## 9. Range stepping

For canonical numeric Range:

```text
current
end
step
direction/bounds policy
```

may be representable as a compact state machine.

Before adding a specialized kernel, verify whether compiler loop lowering/virtualization can eliminate the iterator object entirely.

Optimization order remains:

```text
loop scalar replacement
> specialized Range kernel
> exact selected call
> generic protocol dispatch
```

opt.runtime.protocol-kernel-specialization must not block a stronger loop optimization.

---

## 10. Hash/equality lane

Map/Set probes can perform many witness invocations per public operation.

First canonical candidates:

```text
Hash<Int>
Hash<String>
Hash<Symbol>
Hash<Char>
Hash<Bool>

Eq<Int>
Eq<String>
Eq<Symbol>
Eq<Char>
Eq<Bool>
```

Exact actual names follow Telos protocol declarations.

---

## 11. Map/Set integration

The Map/Set probe algorithm should accept a pre-resolved exact witness/kernel descriptor rather than send a protocol method repeatedly.

Conceptually:

```text
public lookup/update
-> resolve/materialize exact witness once
-> probe loop
    -> direct hash/equality kernel
```

Do not resolve witness per bucket/probe.

If Map/Set already has a witness cache, extend/reuse it rather than creating a RIF-specific parallel cache.

---

## 12. Hash semantics

Hash specialization must preserve:

- canonical hash seed/policy;
- equality/hash consistency;
- numeric normalization;
- String byte/Unicode policy;
- Symbol identity semantics;
- process/runtime reproducibility expectations already defined by Telos.

Do not replace a canonical hash with a faster host-default hasher.

---

## 13. Equality semantics

Equality witness specialization must preserve the exact protocol's semantics.

Do not silently substitute:

- identity/sameness;
- raw storage equality;
- host primitive equality;

unless that is exactly what the selected witness specifies.

For Float-like values, NaN/signed-zero semantics require particular care.

---

## 14. Caching/invalidation

Any protocol kernel cache must be tied to the same stable conformance/witness authority as the existing runtime.

For baseline exact immutable authority, no world-generation revalidation should be needed.

If a future selected witness can change with runtime world state:

- generation/current-world validation belongs in the shared witness-target architecture;
- opt.runtime.protocol-kernel-specialization consumes the validated target;
- the kernel hot path does not perform hierarchy/conformance search.

---

## 15. Call-environment rule

If the witness requires per-call type/conformance environment construction, RIF kernel bypass is not legal until equivalent reusable evidence exists.

Do not silently drop generic evidence for speed.

In such cases opt.call.statically-selected-direct-invoke exact selected activation may still be the correct optimization.

---

## 16. Allocation policy

Hash/equality scalar kernels should normally allocate zero.

Iterator `next` may allocate only when the semantic result/state representation requires it.

Option-producing iterator results should use existing allocation-free Some metadata where compatible.

Measure and assert allocations explicitly.

---

## 17. Artifact persistence

Protocol kernel authority must be source-free portable.

The artifact must carry stable:

- witness/conformance identity;
- selected callable identity;
- delegated operation/kernel identity;
- any required immutable specialization data.

Do not serialize process-local witness objects, function pointers, or world generations.

Formal admission reconstructs the runtime target.

---

## 18. Instrumentation

Add structural counters for:

```text
protocol_kernel_attempt
protocol_kernel_hit
protocol_kernel_fallback
iterator_next_activation
hash_witness_activation
equality_witness_activation
map_probe_hash_kernel
map_probe_eq_kernel
```

Counter names may follow the repository's perf infrastructure.

The key requirement is to quantify eliminated dispatch per element/probe.

---

## 19. Benchmarks

Minimum post-scalar benchmark families:

- Range-heavy loop;
- List/Vector iteration;
- String iteration;
- Map lookup hit/miss;
- Set contains hit/miss;
- collision-heavy Map/Set probe;
- mixed user-defined witness regression control.

Measure:

- sends per element/probe;
- activations;
- allocations;
- whole-workload time.

---

## 20. Negative tests

No protocol kernel bypass when:

- witness remains virtual/dynamic;
- conformance selection depends on unresolved environment;
- user-defined witness can override selected behavior;
- checked/intercepted boundary exists;
- witness callable may decline in a way kernel does not model;
- exact target identity is unavailable;
- source-free admission cannot reconstruct witness authority.

---

## 21. Non-goals

opt.runtime.protocol-kernel-specialization does not implement:

- a general trait JIT;
- devirtualization of arbitrary user protocol calls;
- speculative inline caches;
- new protocol semantics;
- a second conformance resolver;
- callback inlining.

---

## 22. Exit criteria

opt.runtime.protocol-kernel-specialization is complete for a protocol family only when:

1. exact witness authority is formally materialized;
2. repeated per-element/per-probe dispatch is eliminated;
3. the canonical kernel is shared with ordinary semantics;
4. source-free artifact admission reconstructs the specialization;
5. structural counters show activation removal;
6. whole-workload profiling shows the protocol dispatch was worth specializing;
7. user-defined/dynamic witness cases remain unchanged.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/vm/runtime_intrinsic.rs implements runtime intrinsic plans and guarded input acquisition. Existing scalar kernels are not proof of general iterator or hash/equality protocol specialization.

Specify exact protocol authority and mutation/state behavior; qualify iterator, range and keyed-collection lanes separately. No tests or builds were run for this review.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
