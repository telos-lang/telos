# Requirements traceability

This file maps normative requirements to implementation surfaces and verification obligations.

## Intersection algebra

| Spec requirement | Meaning | Implementation surfaces | Required evidence |
|---|---|---|---|
| T0500 | intersection is a proper type | TypeStore, kind checking, artifact validation | kind tests + malformed artifact rejection |
| T0501 | commutative identity | relation/identity/hash/normalization | A&B == B&A; hash equality |
| T0502 | associative identity | flattening + semantic identity | nested permutations |
| T0503 | idempotence | TypeStore + semantic identity | A&A == A |
| T0504 | Any identity | TypeStore + bounded kernel | A&Any == A |
| T0505 | Never absorbing | TypeStore + bounded kernel | A&Never == Never |
| T0506/T0507 | result <: each operand | relation kernel | nominal/structural tests |
| T0508 | GLB introduction | relation kernel | L<:A and L<:B => L<:A&B |
| T0509 | subtype absorption | bounded intersection + identity | Dog&Animal == Dog |
| T0510 | identity substitution | equality + intersection | equal operand substitutions |
| T0511–T0513 | monotonicity | relation kernel | bounded generated relation tests |
| T0514 | membership conjunctive | static/runtime membership | all-member membership tests |
| T0515 | disjoint iff Never | solver/disjointness/normalization | exact/disjoint fragments + conservative unknown |

## Normalization

| Spec | Requirement | Implementation obligation |
|---|---|---|
| T0961 | flatten intersection | `TypeStore::intersection`, runtime overlay construction |
| T0962 | unique members | semantic/runtime canonicalizers |
| T0963 | eliminate Any | semantic/runtime canonicalizers |
| T0964 | collapse on Never | semantic/runtime canonicalizers |
| T0965 | remove redundant supertypes | bounded semantic canonicalization, not raw store-only formation |
| T0966 | deterministic semantic order | durable canonicalization/fingerprint/serialization |
| T0969 | no mandatory distribution | prevent exponential eager expansion |
| T0970 | subtype semantic consistency | normalized and unnormalized relation agreement |
| T0971 | disjointness consistency | normalized representation does not change disjointness |
| T0972 | kind preservation | all normalization paths |
| T0973 | termination | bounded/cycle-safe normalizer |
| T0974 | cache independence | cold/warm cache property test |
| T0975 | source-order independence | permutations produce equal canonical identity |

## Type values and identity

| Authority | Requirement | Implementation |
|---|---|---|
| `type-values.md` | TypeForm is canonical public classifier | Universe + checker builtins |
| `type.type-value` T1081/T1082 | reified equality is semantic identity, not object identity | `type_form_identity.rs`, runtime relation adapter |
| T1087 | runtime type values are closed | reification/testability/descriptor projection |
| T1089–T1091 | one membership kernel | semantic/runtime membership surfaces |
| T1093 | `SubtypeOf<B>.asTest` preserves bound | carrier formation |
| T1095 | blanket Narrow conformance is deferred | no accidental witness synthesis |

## Runtime membership

From `type-tests.md`:

- intersection membership is conjunctive;
- runtime intersection tests may short-circuit on first failed constituent;
- statically decided constituents may be removed;
- every unresolved constituent must have a sound runtime test;
- if one unresolved constituent is not testable, the runtime-dependent intersection test is unsupported.

Implementation ownership:

- semantic admission/testability: `telos-semantic/src/static_value/testability.rs`, checker/type-test machinery;
- static membership: `telos-semantic/src/static_value/membership.rs`, static evaluator;
- runtime membership: `telos-core/src/typing/membership.rs`;
- flow narrowing: checker flow/type-test products;
- pattern integration: matching plan dependency.

## Descriptor canonicalization

`descriptor-canonicalization.md` requires:

- semantic identity rather than pointer/local handle identity;
- all producers to use canonical formation paths;
- deterministic semantic member ordering;
- stable portable fingerprints;
- no ad-hoc unsupported approximation;
- cache lifetime not to alter semantics.

Implementation surfaces:

- semantic metadata export/import;
- `telos-core/src/typing/identity.rs`;
- descriptor plan/project/materialize;
- runtime overlay;
- artifact relocation.

## Static execution

`type-level-domains.md` and `static-evaluation.md` require reification to respect classifiers and kinded computations to remain well-kinded.

Plan-level operational invariant:

```text
Kinded<K> --reify--> Value<TypeForm<K>>
Value<TypeForm<K>> --certified denotation--> Kinded<K>
```

The second transition must be explicit in semantics even if the final implementation uses typed operational nodes rather than a literal adapter enum case.

## Compatibility

Executable requirements currently materialize as:

| Capability | Schema | ABI |
|---|---:|---:|
| runtime union | V24 | 14 |
| subtype/equivalence RuntimeTypeOp | V25 | 15 |
| TypeForm equality/hash | V26 | 16 |
| runtime intersection | V27 | 17 |

Verification must prove rejection when a newer instruction is mislabeled with an older compatibility tuple.
