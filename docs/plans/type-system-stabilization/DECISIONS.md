# Decisions

This file separates settled planning decisions from implementation choices that still require evidence.

## Settled

### D01 — Specifications remain authoritative

`docs/spec/` defines language behavior. This plan tracks implementation against it and must not weaken semantic laws to match current code.

### D02 — C0 is representation closure, not feature work

The first task is to make every introduced fundamental type variant structurally consumable by the semantic/proof pipeline. The current `LocalType::Intersection` exhaustiveness failures are P0.

### D03 — Union audits are semantic, not mechanical

Every union consumer must be classified before adding an intersection branch. Depending on the algorithm, intersection may be:

- structurally identical traversal;
- semantic dual;
- deliberately unsupported;
- irrelevant;
- a proof operation requiring a new rule.

No blind `Union | Intersection` replacement pass.

### D04 — Exact compiler authority is mandatory

TypeForm `==`, `hash`, `|`, `&`, subtype, and equivalence lower to compiler/runtime intrinsics only when semantic checking selected the exact compiler-owned callable. Source spelling is never sufficient authority.

### D05 — Static type execution needs explicit representation adapters

The target model has explicit transitions between:

```text
Kinded<K>
Value<TypeForm<K>>
Residual<K>
```

The current `source_eval_lane == Kinded` special case inside `TypeIntersection` execution is transitional. C1 will either introduce an explicit value-to-kinded operational adapter or prove that a more general typed operational result model subsumes it. The final design may not remain intersection-specific.

### D06 — Semantic operations remain bounded and conservative

Cancellation, unknown/projection state, and budget exhaustion do not become negative semantic facts. In particular, inability to prove sibling disjointness does not justify `A & B = Never`.

### D07 — Canonical representation is deterministic but need not distribute eagerly

Follow T0966/T0969: deterministic member ordering and stable canonicalization are required; distributive expansion is not required and must not cause exponential normalization.

### D08 — Runtime identity is semantic identity

Pointer identity, descriptor allocation identity, process-local type IDs, and artifact-local pool indices are not semantic TypeForm identity.

### D09 — Membership has one kernel

`is`, type patterns, handler matching, `TestOf.admits`, `TestOf.narrow`, reflective membership, and applicable static evaluation must agree with the canonical membership relation.

### D10 — TestOf-to-Narrow is not assumed

Current specs explicitly reserve/defer the blanket `TestOf<B> |= Narrow<B>` obligation. Do not add a source `impl` or synthesized witness unless the checker capability is intentionally implemented and validated.

### D11 — Source-denied artifacts are hard completion gates

A feature that works only while source or in-memory semantic state is present is not portable completion.

### D12 — Generated Universe state is finalized last

Temporary regeneration may be used for development, but final `artifacts/universe.telosc` and generated native-surface outputs are produced only after source/schema stabilization and then validated against fingerprints.

## Ratification/evidence needed

### D13 — Reverse descriptor projection normalization policy

Determine whether noncanonical `TypeDescriptor.Intersection` input is normalized or rejected at the public projection boundary. Whichever policy is selected must be consistent with descriptor-canonicalization authority and security/resource limits.

### D14 — LocalType intersection proof semantics

For every proof-local operation, decide whether intersection is traversed structurally, normalized, distributed, treated as a GLB, or deliberately left opaque. C0 may add only semantics justified by the operation being repaired.

### D15 — Static operational encoding

C1 must choose the exact representation for value-to-kinded adaptation and version the semantic operational artifact if the wire format changes.
