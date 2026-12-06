# Semantic authority and eligibility

Status: **RATIFIED IMPLEMENTATION SPECIFICATION**

This document defines the proof that permits Telos callable activation and generic dispatch to be bypassed by a runtime intrinsic.

The governing rule is:

> Intrinsic eligibility is a semantic fact published by the checker/semantic-lowering pipeline. The compiler consumes that fact. The VM executes it. No later layer re-discovers eligibility from syntax or runtime coincidence.

---

## 1. Ownership

Semantic/checker-owned code determines:

- exact selected callable;
- whether that callable may be bypassed;
- canonical runtime-intrinsic operation;
- legal representation lane;
- whether representation is guarded or guaranteed;
- authority class;
- semantic coverage;
- bilateral orientation where applicable;
- whether activation-dependent behavior would be skipped.

The compiler does not recompute those facts.

The VM does not infer them.

---

## 2. Forbidden authority sources

The following are never sufficient to authorize RIF:

- selector spelling;
- owner/type display name;
- source operator token;
- a matching `Value` tag by itself;
- native function pointer identity;
- previous successful executions;
- inline-cache contents;
- a current method-table entry;
- guessed nominal type;
- AST text matching;
- a source wrapper that merely “looks trivial”.

These may be useful diagnostics or runtime data, but they do not establish semantic authority.

---

## 3. Exact callable is the first authority class

The first implementation emits only:

```rust
RuntimeIntrinsicAuthoritySpec::ExactCallable
```

For bilateral operators, the initial forcing source is:

```rust
CandidateBinding::Exact(callable)
```

from the existing bilateral semantic plan.

The semantic meaning required is that the selected declaration cannot be replaced by override/redispatch for this call edge.

Virtual/current-world authority is deferred.

---

## 4. Exact callable mapping

The exact `CallableId` must resolve through the runtime-intrinsic registry:

```text
CallableId
  -> RuntimeIntrinsicBinding
      operation
      exact native key or certified wrapper identity
      supported representation shapes
      exact-callable domain representation
      trusted operation descriptor + lane contracts
```

Example:

```text
canonical typed Number::*(_) Int arm
  -> NumberMul
```

No compiler-side selector table is allowed.

If the selected callable is not in the registry, the site is not intrinsic-eligible.

---

## 5. Native typed-arm identity is exact

For typed native declarations, authority includes the exact `PrimitiveKey` arm.

Two native rows sharing owner and selector but differing in arm are distinct.

The registry and artifact admission must preserve:

```text
owner
side
selector
typed arm
```

as existing native identity requires.

Selector-level mapping is insufficient.

---

## 6. Bilateral first-wave eligibility

The first bilateral implementation accepts only sites where exactly one semantic orientation is executable.

Accepted shape:

```text
direct executable + reflected refuted
OR
direct refuted + reflected executable
```

The executable orientation must be admitted with:

```rust
OrientationPlan::Admitted {
    binding: CandidateBinding::Exact(callable),
    entry: EntryEvidence::Proven,
    ...
}
```

Reject in the first wave:

- `CandidateBinding::Virtual`;
- `OrientationPlan::Residual`;
- two executable orientations;
- unresolved direct/reflected preference;
- any case where RIF would suppress a valid reflected override/decline behavior.

The intrinsic site records the selected orientation explicitly where required.

---

## 7. Two-candidate sites remain generic initially

Do not place an intrinsic before bilateral preference logic on arbitrary two-candidate sites.

Doing so could bypass:

- strict RHS-subtype preference;
- reflected override precedence;
- private `Unsupported` decline;
- candidate-specific entry evidence.

A later two-candidate intrinsic design must prove both candidate identities and preference semantics. It is not part of the baseline architecture.

---

## 8. Entry evidence

Intrinsic lowering requires the semantic entry obligations that ordinary invocation would perform to be discharged or proven irrelevant.

Baseline rule:

```text
EntryEvidence::Proven
  -> potentially eligible

runtime entry guard / unresolved entry evidence
  -> not eligible
```

Do not move a general call-entry guard into the intrinsic executor merely to make the site qualify.

---

## 9. Checked/intercepted boundary rule

Callable activation may carry observable boundary behavior.

RIF is eligible only if bypassing activation does not skip:

- checked call boundaries;
- interception/proxy behavior;
- caller authority checks;
- access checks not already discharged;
- contract enforcement;
- effect/capability transition;
- any other activation-level observable semantics.

Baseline policy:

```text
no runtime boundary obligation
  -> potentially eligible

runtime checked/intercepted/authority boundary
  -> generic or selected-call path
```

RIF is not a mechanism for moving these checks into arbitrary kernels.

---

## 10. Call-environment rule

If invocation requires a runtime call-environment recipe whose construction or evidence is semantically meaningful, baseline RIF is not legal.

Initial policy:

```text
no invocation-dependent RuntimeCallEnvironmentRecipe
    -> potentially eligible

environment required
    -> selected/generic invocation
```

A future intrinsic may consume equivalent pre-materialized evidence only through an explicit architectural extension.

---

## 11. Result evidence

The intrinsic operation descriptor defines the canonical result contract.

Semantic eligibility must establish that the selected callable's result contract is compatible with that descriptor.

For first-wave scalar operations, prefer sites whose result type/shape is statically established.

Where the ordinary path performs a result validation that RIF would bypass, one of these must hold:

1. the result property is guaranteed by the trusted canonical kernel/operation descriptor; or
2. equivalent validation remains in the exact execution-lane contract.

Do not silently remove checked-result behavior.

---

## 12. Decline evidence

`NativeDecline`/private decline semantics are not errors and cannot be ignored.

Preferred first-wave evidence:

```text
DeclineEvidence::ProvenNever
```

If the ordinary primitive is conservatively `MayDecline` but the intrinsic fast shape is a total subset, eligibility may rely on:

```rust
RuntimeIntrinsicTotality::TotalOnFastShape
```

only when the trusted exact execution-lane contract proves:

```text
exact callable binding
+ exact operation
+ exact representation shape
+ coverage
=> no decline on this lane
```

For complete-domain coverage, the descriptor must prove totality/decline behavior for the whole claimed domain.

---

## 13. Semantic domain versus representation shape

These are separate facts.

Example:

```text
semantic domain:
    Int × Int

fast representation:
    ImmediateInt × ImmediateInt
```

A LargeInt is semantically valid Int but does not satisfy the immediate lane.

The site therefore records both semantic authority and representation proof.

---

## 14. Guarded representation proof

Emit:

```rust
RuntimeRepresentationProof::Guarded(shape)
```

when semantic type/callable authority is known but runtime physical representation may vary.

Example:

```text
lhs: Int
rhs: Int

possible representations:
  immediate Int
  LargeInt
```

The VM may test only the physical representation needed by the executor.

---

## 15. Guaranteed representation proof

Emit:

```rust
RuntimeRepresentationProof::Guaranteed {
    shape,
    basis: RuntimeRepresentationGuaranteeBasis::CanonicalDomain,
}
```

only when the trusted exact callable/operation semantic domain itself guarantees that every legal runtime value has `shape`.

This is stronger than ordinary semantic type proof and must be independently re-checkable by artifact admission.

The first admitted basis is `CanonicalDomain`. It is suitable only for domains whose representation is unique under the runtime ABI, such as an explicitly validated Float/Bool/Char domain.

It is **not** suitable for `Int -> ImmediateInt`, because LargeInt is also Int.

Compiler-local constant/range/dataflow facts do not become `Guaranteed` under this basis. They remain guarded until a future stable evidence/certificate format is ratified and formally admissible.

A valid guaranteed proof authorizes `RuntimeIntrinsic` with no normal representation-miss path.

---

## 16. Guaranteed proof must be durable

A `Guaranteed` fact must survive all transformations between proof publication and execution.

For `CanonicalDomain`, durability comes from the runtime ABI + trusted operation/callable semantic domain, not from a compiler-local flow fact.

If later lowering can introduce a wrapper carrier, existential form, or another legal representation, `CanonicalDomain` is not valid for that site.

Formal artifact admission rechecks the guarantee basis. When in doubt, emit `Guarded`.

Any future dataflow/range guarantee needs a separately specified stable certificate/evidence form; it may not reuse `CanonicalDomain` as a label for compiler-local certainty.

---

## 17. Coverage proof

Semantic lowering records:

```rust
RuntimeIntrinsicCoverage::FastShapeOnly
```

or:

```rust
RuntimeIntrinsicCoverage::CompleteSemanticDomain
```

### FastShapeOnly

The intrinsic is authorized only for the selected representation lane.

Shape miss enters ordinary Telos fallback.

### CompleteSemanticDomain

The intrinsic owns all legal runtime representations for the authorized semantic operation.

A fast-lane miss enters an intrinsic semantic slow lane, not generic dispatch.

Complete-domain coverage requires explicit operation-descriptor support.

---

## 18. Overflow does not affect eligibility

For Int add/sub/mul:

```text
ImmediateInt × ImmediateInt
```

remains a successful representation match even if the machine result overflows i64.

Overflow changes result representation, not input eligibility.

It is handled by the canonical integer promotion kernel.

---

## 19. Existential carriers

Baseline semantic publication does not claim raw representation through an existential carrier unless a shared unwrapping rule exists.

If runtime values may be existentially wrapped and the representation proof does not explicitly account for that carrier, the site must be guarded/fail closed or remain generic.

Do not let the VM recursively unwrap based on ad hoc operation logic.

---

## 20. Static evaluation interaction

Static evaluation outranks RIF.

If the expression is fully evaluated at compile time, executable runtime-intrinsic metadata is unnecessary for that expression.

RIF must not be used as a substitute for constant folding or compile-time execution.

---

## 21. Virtualization interaction

Virtualization/scalar replacement outranks RIF.

If an aggregate can be eliminated, do not materialize it solely because a structural intrinsic exists.

Semantic publication should not force physical construction of an otherwise virtualizable value.

---

## 22. Generic selected-call integration

The authority model applies to the selected call edge, not syntax.

The same eligibility framework must be consumable by:

- bilateral operators;
- ordinary operator syntax;
- unary method syntax;
- exact selected normal calls;
- certified wrappers.

The compiler receives one `RuntimeIntrinsicLoweringSpec` regardless of surface form.

---

## 23. Rich site identity

The runtime-intrinsic map is keyed by the exact lowering site, conceptually:

```rust
RuntimeIntrinsicSiteKey {
    site: LoweringSite,
    orientation: Option<BilateralOrientation>,
}
```

This prevents accidental collision between semantic events sharing a source range.

A source range alone is not the final authority key.

---

## 24. Native metadata publication

Canonical native declarations gain separate metadata:

```rust
runtime_intrinsic = NumberMul
```

The surface generator preserves it into the canonical native surface.

Registry construction uses that generated canonical surface.

This keeps the source of truth with the declaration rather than a VM table.

---

## 25. Native registry validation

During canonical Universe/native-surface validation, reject mappings where:

- operation is unknown;
- callable arity is incompatible;
- callable kind/side is incompatible;
- typed arm is not allowed by the operation descriptor;
- declared result/effect contract contradicts the intrinsic descriptor;
- duplicate exact `PrimitiveKey` mappings disagree;
- exact-callable domain representation metadata is invalid;
- a supported shape/coverage combination has no trusted execution-lane contract;
- canonical kernel is unavailable;
- operation descriptor has no legal shape for that binding.

This is analogous to other canonical native expectation validation but remains a separate runtime-intrinsic channel.

---

## 26. Structural descriptor and exact execution-lane contract

Eligibility uses two trusted layers.

The operation structural descriptor defines representation-independent facts:

```text
operand count
result count
```

The exact execution-lane contract is selected by:

```text
exact callable binding
+ representation shape
+ coverage
```

and defines:

```text
totality
may allocate
may raise
may decline
requires call environment
requires caller authority
requires native context
may reenter
fusion/quickening/micro-run eligibility
```

This must be lane-specific. For example, `NumberMul` immediate Int execution may allocate on overflow while its Float lane does not.

If the selected lane requires native context or caller authority that RIF cannot reproduce, the site is ineligible.

The artifact cannot weaken this rule.

---

## 27. Source-wrapper authority

A source wrapper becomes intrinsic-eligible only through a checker/compiler-owned certificate.

Certificate inputs include:

- exact wrapper callable;
- stable body/semantic digest;
- exact delegated callable;
- delegated intrinsic operation;
- proof of no additional effects/control flow;
- proof of equivalent errors/result;
- proof of equivalent authority/call-environment behavior;
- semantic/compiler normalization versions.

A body edit or normalization-version change invalidates the certificate.

No runtime AST-text pattern matching is allowed.

---

## 28. Wrapper equivalence requirement

A certified wrapper must add no behavior that would be skipped by direct kernel execution.

Prohibited examples unless explicitly modeled:

- extra validation;
- logging/tracing visible to user semantics;
- interception points;
- authority changes;
- resource accounting not present in the delegated kernel;
- result transformation;
- error translation;
- additional allocation with observable identity;
- control-flow hooks.

Certification is semantic equivalence, not syntactic triviality.

---

## 29. Artifact admission re-establishes authority

Portable authority is not trusted merely because the compiler emitted it.

Admission revalidates against:

- stable callable identity;
- canonical intrinsic registry;
- operation/shape legality;
- authority class;
- coverage;
- native anchor/certificate;
- current native catalog fingerprint/ABI;
- formal semantic snapshot where required.

Only then is a runtime executor materialized.

---

## 30. Negative eligibility matrix

The baseline must publish **no** intrinsic site for:

| Condition | Result |
|---|---|
| selector matches but callable is unrelated | no intrinsic |
| callable is virtual | no intrinsic |
| bilateral orientation remains residual | no intrinsic |
| two orientations remain executable | no baseline intrinsic |
| entry guard unresolved | no intrinsic |
| checked/intercepted boundary | no intrinsic |
| call environment required | no intrinsic |
| caller authority must be established at activation | no intrinsic |
| operation registry has no exact binding | no intrinsic |
| shape unsupported by binding | no intrinsic |
| decline semantics not proven/covered | no intrinsic |
| representation guarantee cannot survive lowering | guarded or no intrinsic |
| existential representation contract unknown | guarded miss or no intrinsic |
| source wrapper lacks certificate | no intrinsic |

---

## 31. Positive first-wave numeric proof

A first-wave Int arithmetic site may publish RIF when all of the following hold:

```text
exact canonical callable
AND registry maps callable -> NumberAdd/Sub/Mul
AND exactly one bilateral orientation is executable
AND entry evidence is proven
AND no checked/intercepted boundary
AND no invocation-dependent call environment
AND decline is ProvenNever or TotalOnFastShape
AND semantic operands are compatible with Int domain
AND ImmediateIntImmediateInt is a supported fast shape
```

Then publish:

```rust
RuntimeIntrinsicLoweringSpec {
    operation: NumberAdd,
    callable,
    representation: Guarded(ImmediateIntImmediateInt),
    authority: ExactCallable,
    coverage: FastShapeOnly, // until complete-domain lane lands
    native_key: Some(...),
    orientation: Some(...),
}
```

---

## 32. Positive comparison proof

Comparisons `<`, `<=`, `>`, `>=` follow the same authority rules.

They should be included early because once representation is admitted their kernel is:

```text
machine compare
-> immediate Bool
```

with no arithmetic overflow/result allocation.

The semantic layer must publish the exact canonical comparison callable rather than relying on operator spelling.

---

## 33. Counters are not authority

Runtime counters may record:

- hits;
- shape misses;
- semantic slow-lane hits;
- generic fallbacks.

They must never change whether a site is semantically authorized.

Adaptive policy may later choose whether to use an already-authorized optimization, but it may not create authority from observation.

---

## 34. Governing semantic rule

> If bypassing callable activation would skip any semantic behavior that has not already been proved irrelevant or reproduced by the trusted intrinsic contract, the site is not RIF-eligible.
