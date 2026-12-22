---
ticket_code: T0006
---

# opt.runtime.source-wrapper-intrinsics — Certified source-wrapper intrinsics

Priority: **P1–P2**  
State: **CLOSED / VERIFIED** ([evidence](../../plans/optimization/runtime/intrinsics/opt.runtime.source-wrapper-intrinsics-EVIDENCE.md))<br>
Depends on: opt.proof.runtime-intrinsic-identity-and-proof, opt.bytecode.bytecode-and-vm-execution, opt.data.structural-stdlib-fast-paths, opt.artifact.artifact-validation-and-parity, opt.call.selected-call-intrinsic-lowering.

## 1. Objective

Eliminate trivial canonical source-wrapper frames when semantic analysis can prove that the wrapper is observationally equivalent to an already-authorized runtime intrinsic.

Canonical pattern:

```telos
size -> Int = self.rawLength
```

Without certification, an exact selected call may still execute:

```text
source wrapper frame
-> delegated canonical/native call
-> storage kernel
```

With certification:

```text
call site
-> existing runtime intrinsic
-> canonical kernel
```

The VM must not pattern-match source text.

---

## 2. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../SEMANTIC-AUTHORITY.md](../../plans/optimization/runtime/intrinsics/SEMANTIC-AUTHORITY.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../ARTIFACT-CONTRACT.md](../../plans/optimization/runtime/intrinsics/ARTIFACT-CONTRACT.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)

---

## 3. Certification boundary

A source wrapper is eligible only when semantic/compiler-owned analysis proves it adds no observable behavior beyond the delegated canonical operation.

Certification is **semantic equivalence**, not textual similarity.

A wrapper must not add:

- extra user-visible side effects;
- extra allocation with observable identity;
- logging/tracing exposed to language semantics;
- checked/intercepted boundary behavior;
- caller-authority transitions;
- capability/effect transitions;
- extra result transformation;
- error translation;
- fallback/decline behavior;
- user-visible traceback/frame identity or stack-introspection behavior that would disappear when the source frame is elided, unless the intrinsic path explicitly preserves equivalent provenance;
- generic/conformance environment semantics not present in the delegated intrinsic;
- callbacks or user code.

---

## 4. Certificate data model

Introduce a stable certificate product.

Conceptually:

```rust
pub struct RuntimeIntrinsicWrapperCertificate {
    pub callable: CallableId,
    pub delegated_callable: CallableId,
    pub operation: RuntimeIntrinsicOperation,

    pub body_digest: StableDigest,

    pub semantic_normalization_version: u32,
    pub compiler_normalization_version: u32,
}
```

Portable form uses stable callable references and an explicit stable digest.

Do not use a raw process hash.

Do not use source text as the runtime proof.

---

## 5. Body/semantic digest

The certificate digest must bind the normalized semantic body, not merely formatting or source bytes.

The digest must change when behavior-relevant structure changes, including:

- delegated target;
- argument order;
- return transformation;
- control flow;
- effects;
- extra calls;
- generic/conformance evidence;
- boundary behavior.

Whitespace/comments alone should not invalidate if the compiler's canonical semantic normalization intentionally ignores them.

The normalization version is part of the certificate so changes in digest meaning invalidate old certificates safely.

---

## 6. Delegated callable identity

The certificate records the exact callable invoked by the wrapper.

For:

```text
List.size -> List.rawLength
```

it must bind the exact stable identity of `List.rawLength`, not selector spelling `rawLength`.

The delegated callable must itself resolve to the certified `RuntimeIntrinsicOperation`.

Admission rechecks this relationship.

---

## 7. Operation identity

The wrapper certificate delegates to an existing canonical operation.

Example:

```text
List.size
  certificate operation = ListLength
  delegated callable    = exact List.rawLength
```

Do not create `ListSizeWrapper` as a separate runtime operation merely to encode the wrapper name.

The whole point is to converge wrapper and raw callable onto the same canonical executor/kernel.

---

## 8. Authority class

Add:

```rust
RuntimeIntrinsicAuthoritySpec::CertifiedWrapper
```

only when the certificate machinery is available end-to-end.

Do not publish this authority variant in a portable schema before admission can validate it.

The compiler publishes the same `RuntimeIntrinsicLoweringSpec` shape used by native exact callables, differing only in authority/certificate anchor.

---

## 9. First wrapper

The first wrapper is:

```text
List.size -> List.rawLength
```

unless current source has changed such that it is not a trivial exact wrapper.

If that exact wrapper no longer exists, select the closest measured canonical size wrapper that delegates one-to-one to an already-implemented structural length intrinsic.

Do not choose a wrapper requiring composition of multiple operations for the first certificate.

---

## 10. Certificate production

Certification belongs in semantic/compiler analysis after the wrapper body is resolved.

The producer must prove:

1. exact wrapper callable identity;
2. exact delegated callable identity;
3. one-to-one argument/receiver forwarding;
4. no additional control flow;
5. no additional effect;
6. no extra boundary/interception behavior;
7. no result transformation;
8. no error translation;
9. error provenance / traceback-frame visibility is equivalent for every raising path, or the delegated operation is proven non-raising;
10. delegated callable maps to the declared runtime operation;
11. generic/conformance environment behavior is irrelevant or equivalent.

Failure of any item means no certificate.

---

## 11. Generic wrapper forms

Do not assume a syntactically generic wrapper is safe.

If the wrapper introduces type parameters, conformance evidence, or `Self` substitution semantics, certification must prove that bypassing its frame does not alter:

- specialization;
- runtime call environment;
- conformance witness selection;
- result runtime type retention.

If this proof is not already available, leave that wrapper generic.

---

## 12. Compiler lowering

opt.call.selected-call-intrinsic-lowering supplies the generic selected-call intrinsic hook.

When the selected wrapper call site has a valid certificate, publish:

```text
operation       = existing delegated operation
authority       = CertifiedWrapper
representation  = delegated operation's proven representation
coverage        = delegated operation's valid coverage
```

The emitted bytecode is the same:

```text
TryRuntimeIntrinsic / RuntimeIntrinsic
```

No wrapper-specific VM instruction.

---

## 13. Artifact representation

Add a stable wrapper-certificate row, conceptually:

```rust
pub struct PortableRuntimeIntrinsicWrapperCertificateV1 {
    pub callable: StableCallableRef,
    pub delegated_callable: StableCallableRef,
    pub operation: PortableRuntimeIntrinsicOperationV1,

    pub body_digest: StableDigest,

    pub semantic_normalization_version: u32,
    pub compiler_normalization_version: u32,
}
```

The intrinsic site references the certificate through a typed ID/anchor.

If this requires a schema increment beyond baseline RIF schema, increment from implementation-time HEAD.

Do not retrofit an untyped blob.

---

## 14. Source-free admission

Formal admission must be able to validate the certificate without source text being present.

Admission proves:

- wrapper stable callable exists;
- delegated stable callable exists;
- operation matches delegated callable's canonical intrinsic mapping;
- certificate digest/version matches the formally captured executable semantic image or trusted compilation product;
- authority class is `CertifiedWrapper`;
- no incompatible native/catalog mapping exists.

If the executable format cannot currently carry enough semantic body identity to revalidate the digest source-free, extend the formal artifact model rather than silently trusting compiler output.

---

## 15. Invalidation

The certificate disappears or fails admission when any of these changes:

- wrapper body semantics;
- delegated callable;
- operation mapping;
- semantic normalization version;
- compiler normalization version;
- callable stable identity;
- canonical native mapping.

Fallback is ordinary selected invocation.

No stale certificate repair occurs in the VM.

---

## 16. No AST peepholes

Explicitly forbidden:

```text
if method_name == "size"
and body string/AST shape resembles rawLength
    emit ListLength
```

in `telos-core` lowering or VM code.

The VM should not know that the operation came from a wrapper.

---

## 17. Verification — positive

For the first wrapper:

1. semantic analysis emits certificate;
2. call site publishes `CertifiedWrapper` RIF spec;
3. source execution uses one runtime intrinsic;
4. source wrapper frame count is zero;
5. delegated native activation count is zero;
6. result equals ordinary wrapper result;
7. any error/traceback provenance remains observationally equivalent;
8. source-free artifact retains same optimization.

---

## 18. Verification — invalidation

Mutate the wrapper fixture/body to add individually:

- an extra local transformation;
- a conditional;
- an extra side-effecting call;
- error translation;
- result conversion;
- behavior that makes the wrapper frame user-visible through traceback/stack inspection;
- different delegated target.

Each must prevent certification or fail artifact admission.

Also test normalization-version mismatch.

---

## 19. Structural acceptance

A successful certified-wrapper hit must eliminate both layers:

```text
source wrapper activation = 0
delegated native activation = 0
```

It must also retain the delegated intrinsic's allocation/guard properties.

---

## 20. Metrics

Measure:

- wrapper call count;
- wrapper frames removed;
- delegated native activations removed;
- intrinsic hits/misses;
- whole-program impact for workloads that use public wrapper APIs.

A wrapper with negligible call frequency should not drive certificate complexity.

---

## 21. Non-goals

opt.runtime.source-wrapper-intrinsics does not implement:

- general inlining;
- arbitrary constant folding;
- multi-operation wrapper superoptimization;
- callback elimination;
- wrapper recognition by name;
- user-authored arbitrary “trust me” intrinsic annotations;
- current-world wrapper caching.

---

## 22. Exit criteria

opt.runtime.source-wrapper-intrinsics is complete when one canonical source wrapper is replaced end-to-end by an existing runtime intrinsic under a durable certificate, including source-free admission, and any behavior-relevant body change reliably removes/rejects that authority.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
