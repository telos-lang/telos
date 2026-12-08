# Represented-component soundness gate — provisional remediation design

Status: SOURCE-GROUNDED DESIGN / NOT IMPLEMENTED / NOT AUTHORIZED.

## Existing correctness problem

Current LANG005 can virtualize a positive-arity Data construction without consulting physical-representation effects.

For a represented component:

- canonical Data construction invokes StorageRepresentation.initialize;
- canonical projection invokes StorageRepresentation.read;
- both are ordinary Telos callables and may mutate state or raise;
- virtual construction writes the logical source argument directly into a Value leaf;
- virtual scalar projection reads that leaf with GetLocal.

Therefore current virtualization can skip or delay observable calls.

## Semantic authority already exists

No new semantic analysis is required to know whether a Data component is represented.

SemanticSnapshot.privileged_attributes retains PrivilegedAttributeApplication records across source and artifact import. Each application retains:

- application identity;
- nominal host;
- exact AttributeStorageId when the site denotes storage;
- executed staged hooks;
- completed StagedHookEffect::Represent evidence.

AttributeStorageId::DataComponent carries the exact DataComponentId, including owner declaration and component ordinal.

Artifact import/export preserves the StorageRepresentation effect category and the represented storage identity. The executable artifact layer separately preserves full AttributeRepresentationLoweringSpec, including Initialize/Read/Write witnesses.

The missing piece is compiler projection into product planning.

## Why caller-local attribute_plans is insufficient

ModuleLoweringSemantics.attribute_plans is produced by elaborate_module(snapshot, current_module) and therefore describes declarations owned by the module being lowered.

A source module can construct Data declared in another module/package. ProductPlanner receives only the caller's ModuleLoweringSemantics, so consulting attribute_plans or attribute_representations directly would not provide a complete cross-module answer.

Do not solve this by copying imported representation execution plans into the caller's runtime installation set. That would mix compiler eligibility facts with ownership/publication of runtime representation machinery.

## Minimal conservative fact

Project one compiler-only semantic fact from the complete admitted snapshot:

    represented_data_components:
        BTreeSet<DataComponentId>

or, if only the first correctness gate is required:

    representation_sensitive_data:
        BTreeSet<DeclarationId>

Membership is derived from accepted privileged applications whose:

1. storage is AttributeStorageId::DataComponent(component);
2. executed hook outcome contains StagedHookEffect::Represent;
3. application is admitted/published rather than rejected.

A per-component set is preferred because it preserves exact authority and supports future demand-aware policies. The initial gate can reject a Data virtual shape when any component of its exact declaration is represented.

## Where to expose it

Keep runtime installation and optimization eligibility separate.

Reasonable source-compiler shapes include:

    ModuleLoweringSemantics {
        ...
        product_representation_constraints: Arc<ProductRepresentationConstraints>,
    }

with:

    ProductRepresentationConstraints {
        represented_components: BTreeSet<DataComponentId>,
    }

or an equivalent immutable query object.

This is derived compiler projection, not new semantic truth. The semantic snapshot remains authority.

Avoid adding a field to DataConstructionLoweringSpec solely for this first gate unless artifact/source parity or incremental ownership proves that construction-local transport is materially simpler. DataConstructionLoweringSpec is runtime-facing and serialized; a compiler-only constraint avoids unnecessary artifact schema expansion.

## Planner rule

For VirtualProductKind::Data shape discovery:

    if any canonical component of constructor.owner is represented:
        reject virtual construction as RepresentationEffects

This must apply before:

- local binding virtualization;
- ephemeral constructor-to-projection virtualization;
- nested recursive virtualization of that Data child.

The parent may still remain partially virtual with this child treated as one ordinary materialized Value if source order/canonical construction is preserved.

## Why reject the whole represented Data first

Even if only an unobserved component is represented, initialize executes at canonical construction time. Skipping it can change effects/errors. Therefore demand-only projection does not justify omitting it.

Likewise, preserving initialize but skipping read is not generally valid because read can have effects/errors independent of the returned logical value.

The first sound implementation should not attempt per-adapter purity inference; Telos currently has no effect row authorizing that conclusion.

## Later optimization options

After correctness is restored, represented Data can re-enter IASR only through a stronger mechanism:

### Effect-preserving virtual construction

Execute initialize at the canonical construction point, retain any needed physical state/root, and define whether logical leaves remain available. This begins to resemble split logical/physical representation state and is not the first fix.

### Effect-preserving virtual projection

If canonical read semantics are required, invoke read at each source observation that would have projected materialized storage. This may erase much of the benefit unless the representation adapter is cheap or the physical Data allocation is the dominant cost.

### Proven-elidable adapters

A future effect/purity contract could authorize bypass of selected representation adapters. Such authority must be explicit and validated; selector finality or logical equivalence alone is insufficient.

## Incremental / artifact requirement

The constraint must invalidate/recompute consumer lowering when a dependency changes whether a Data component has StorageRepresentation. Because semantic artifacts already publish privileged attribute effects/storage identities, the compiler projection should consume that canonical imported product rather than inspect source text.

A qualification fixture must cover:

- represented Data declared and used in the same module;
- represented Data imported from another module/package;
- source-free dependency artifact;
- removal/addition of a representation attribute invalidating consumer product planning.

## Interaction with T0025

T0025 lazy materialization must start from this conservative gate. It must not broaden represented Data until it has a separately qualified effect-preservation policy.

The existing T0025 statement that a logical leaf directly satisfies projection is valid for logical value identity, but insufficient for operational semantics when canonical projection includes an effectful read adapter.
