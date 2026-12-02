# Capability-oriented programming

All 8 families and 29 named recipes have authored pages. 5 recipes have standalone complete-source drafts; 5 have package-backed source drafts; 19 remain design drafts.

| Head chapter | Intent | Recipe count |
|---|---|---:|
| [Capability Contract](capability-contract/README.md) | Define a cohesive law-bearing semantic ability. | 3 |
| [Capability Composition](capability-composition/README.md) | Combine evidence and explicitly relate associated members. | 3 |
| [Typed Pipeline](typed-pipeline/README.md) | Compose stages with precise intermediate relationships. | 4 |
| [Derived Capability](derived-capability/README.md) | Derive, promote or specialize capabilities under justified evidence. | 4 |
| [Structural Contract](structural-contract/README.md) | Describe a consumer-owned behavioral surface. | 4 |
| [Evidence Value](evidence-value/README.md) | Represent domain evidence through controlled construction and precise indices. | 4 |
| [Authority Delegation](authority-delegation/README.md) | Constrain actual delegated executable authority, not just static views. | 5 |
| [Higher-Kinded Capability](higher-kinded-capability/README.md) | Preserve a generic representation family through computation. | 2 |

---

## Prior catalogue and draft material

# Capability-oriented programming

Historical capability catalogue retained for cross-references.

Capability-oriented design separates semantic ability, compiler evidence, structural availability, executable access, and authority. A trait conformance is not a permission token; a static protocol view is not runtime confinement; a callable may have effects; a frozen arm set does not freeze mutable state.

## Catalogue

| ID | Pattern | Main relationship | Example / verification target |
|---|---|---|---|
| CAP01 | Segregation | Minimal cohesive contract | Reader vs writer; reject unsupported operation |
| CAP02 | Composition/refinement | Conjunction plus associated equality | Copy between matching stores; reject incompatible keys |
| CAP03 | Capability taxonomy | Independent semantic dimensions | Mul/RMul and Output; quantity arithmetic |
| CAP04 | Semantic laws | Evidence is not law verification | Hash/key coherence, sticky Iter exhaustion |
| CAP05 | Typed pipeline | A::Output == B::Input | ecom capability_workflow; recursive composition |
| CAP06 | Fallible pipeline | Preserve stage-specific error type | Decode/parse/validate; first failure stops chain |
| CAP07 | Preserving wrapper | Project target associated types | Instrumented decoder |
| CAP08 | Conditional propagation | Derive only under bounds | Generic pair Hash with lawful implementation |
| CAP09 | Blanket adaptation | General conformance implication | Iter to Iterate; overlap rejection |
| CAP10 | Promotion | Construct stronger capability | Buffer finite stream; bound memory/failure |
| CAP11 | Evidence-directed specialization | Stronger evidence enables algorithm | Hash dedup vs linear; prove semantic parity |
| CAP12 | Consumer protocol | Structural compatibility | Independent reporting providers |
| CAP13 | Open/closed surfaces | Compatibility vs bounded shape | Required routes, extra selectors, exact closedness |
| CAP14 | Forwarding | Compose proven delegated behavior | Storage and search facade; conflicts |
| CAP15 | Extraction | Acquire executable fragment | Pricing Family; omitted selectors |
| CAP16 | Associated construction | Owner retained, no synthetic receiver | Option constructor reference |
| CAP17 | Operation template | Unbound receiver contract | Bind pricing behavior to two engines |
| CAP18 | Evidence values | Restricted construction | ecom permissions; reject forged construction |
| CAP19 | Scoped authority | Static index plus dynamic scope | Environment grant; cross-tenant rejection |
| CAP20 | Attenuation | Closed runtime surface | Read-only repo, dynamic/downcast/reflection negatives |
| CAP21 | Family restriction | Closed callable fragment | Send capability; reject excluded activation |
| CAP22 | Trusted amplification | Combine evidence under policy | Dual approval; distinct principals and scope |
| CAP23 | Revocation | Shared authority state | Gate, in-flight policy, typed failure |
| CAP24 | Decoration | Preserve Arm::Result | Tracing; success/failure paths |
| CAP25 | Transformation | Uniform argument/result maps | Encoded service; overlap rejection |
| CAP26 | Explicit environment | Required operational dependencies | Clock, ID generator, repository |
| CAP27 | Environment substitution | Alternative providers | Production/test/simulation/replay |
| CAP28 | Resource scope | Separate ownership from operation access | Transaction execute vs commit; use after close |
| CAP29 | Higher-kinded abstraction | F: Type -> Type | Mapping constructor family; proposed API |
| CAP30 | Application witness | Typed domain relation, not solver proof | Directed exchange rate; mismatched currencies |

## Writing sequence

1. Foundations: CAP01–04, nominal versus structural contracts, associated ownership, laws.
2. Relational and derived: CAP05–11, exact constraints and negative examples.
3. Structural and executable: CAP12–17, live dispatch, associated vs dot behavior.
4. Authority: CAP18–23, restricted construction, actual confinement, scope and revocation.
5. Infrastructure: CAP24–28, explicit dependencies, typed mediation and lifetime caveats.
6. Advanced: CAP29–30, type-constructor relationships and application evidence.

## Principal sources

[Traits](../../../../../../docs/spec/lang/objects/traits.md), [generic constraints](../../../../../../docs/spec/lang/typing/generic-constraints.md), [associated types](../../../../../../docs/spec/lang/typing/associated-types.md), [iteration](../../../../../../docs/spec/lang/traits/iteration.md), [surfaces](../../../../../../docs/spec/lang/dispatch/surfaces.md), [typed callables](../../../../../../docs/spec/lang/dispatch/typed-callables.md), [authority](../../../../../../docs/spec/lang/dispatch/authority.md), [attenuation](../../../../../../docs/spec/lang/dispatch/capabilities.md), [interception](../../../../../../docs/spec/lang/dispatch/interception.md), [transformers](../../../../../../docs/spec/lang/dispatch/transformers.md).

Initial case studies: examples/ecom/src/capability_workflow.telos, authorization.telos, dispatch_pricing.telos, commercial_units.telos. Read current source before quoting. Treat conditional derivation, revocation, higher-kinded mapping and generic transformation examples as design-level until individually verified.

## Core non-guarantees

Type constraints establish admitted evidence, not arbitrary semantic laws. Private constructors require trusted issuance and must respect reflection authority. Attenuation confines the generated surface, not returned object graphs or native code. Resource scope does not imply ownership, linearity, non-escape or automatic lifetime enforcement. Dependency injection is not an effect system.

## Draft chapters

- [Capability foundations](foundations.md) — CAP01–04, CAP12
- [Typed pipelines](typed-pipelines.md) — CAP05–07
- [Derived and conditional capabilities](derived-capabilities.md) — CAP08–11
- [Authority and delegation](authority-and-delegation.md) — CAP18–23

These drafts group related patterns for instructional flow; they do not mark all catalogue entries covered in full. Individual advanced chapters and verification remain outstanding.
