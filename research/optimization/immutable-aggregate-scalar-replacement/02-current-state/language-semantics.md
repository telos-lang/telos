# Language semantics — initial normative audit

Source authority: docs/spec/lang/product/README.md and its chapters (Telos NEXT, ratified 2026-11-29, amended 2026-11-30). TDR-0080 is the older accepted allocation-identity and representation ruling, not a replacement for the newer specification. Normative rules are not proof of implementation completeness.

| Rule | IASR obligation | Authority |
|---|---|---|
| Complete structural state, shallow immutability, allocation identity absent | May eliminate physical box, not component evaluation or identity of referenced mutable objects | model.md §§1–4 |
| Ordered ordinal vs unordered FieldKey coordinates | Canonical shape paths must not confuse source evaluation order, logical identity and physical layout | model.md §§2–3 |
| Hidden slot-only components remain structural | No public projection does not imply no semantic demand; equality/hash and materialization must include complete state | components.md §3 |
| Exact applied type includes phantom arguments | Physical compatibility is insufficient for semantic identity; retain reification recipe | model.md §§6–7; TDR-0080 §§6–10 |
| Structural exactness, equality and hash independent of backing allocation | Virtual and materialized paths must agree, preserving authorized behavior | model.md §6; TDR-0080 §14 |
| No stable backing addresses/layout ABI for ordinary Data | Physical representation can change, but explicit future FFI contracts may differ | TDR-0080 §§8,16 |
| Constructor authority separate from projection | Use canonical admission and initialization evidence; never rederive from visible getter shape | construction.md §9; product README |
| Exactly-once initialization and no early publication | All required expressions run once; failure publishes no completed value | initialization.md §§1–3 |
| Explicit args first in source order, omitted defaults in declaration order, then ordered body initializers | Dead-result elimination cannot discard effects or reorder defaults; canonical field ordering cannot reorder evaluation | initialization.md §§2–3 |
| Partial self and definite initialization | Reads must be from initialized slots; no arbitrary completed receiver before publication | initialization.md §§4–5 |
| Exact variants share product substrate, not semantic categories | Preserve variant identity, discriminant and GADT proof; separate eligibility | TDR-0080 §13; product README |

## Immediate consequence for candidate legality

Virtual shape recognition is not by itself a proof of constructor equivalence. The live ConstructData dispatch has a distinct represented-slot build path and GetDataComponent may perform represented reads. A virtual leaf substituting an argument for an observable logical component must prove equivalence of initialization/conversion and projection behavior, not only that a constructor ID resolves. The audit has not established which recipes admit represented slots, which conversions can fail, or whether semantic lowering already excludes them from IASR. Treat this as an open legality boundary rather than a diagnosed production bug.

A mutable lexical binding can hold an immutable product; replacing its value does not authorize mutation of an old backing object. Compute all new leaves before publishing, preserving old aliases and failure behavior. This is a derived optimization obligation, not a new language rule.

## Remaining audit

Read full construction/decomposition/behavior/recognized-products/const-data/sums-and-variants chapters, general callable evaluation and exceptional control flow, capture/alias rules, reflection, collection storage contracts and native representation contracts. Verify implementation conformance and identify any spec/implementation gaps. No language change proposed.

## Observation, reflection and recognized-product constraints

The remaining authoritative product chapters reinforce that IASR is permitted substantial representation freedom but cannot replace canonical structural authority.

Projection surface is not complete structural state. Slot-only and otherwise inaccessible components still participate in exactness, structural equality and derived hashing even when no public projection can read them. A virtual representation may omit a physical aggregate, but a complete-state operation must still have every semantic component value or conservatively materialize. Public decomposition/reflection must consume the same authority-filtered canonical projection and must not leak hidden arity, labels or types.

Tuple, Record and Pack are recognized by exact owner identity, not by shape. They share Data value laws while retaining distinct exact applications and topology: Tuple/Pack ordered, Record keyed by FieldKey. Record source expression order is initialization order, not semantic/storage coordinate order. IASR may share physical machinery across them but must not structurally coerce equivalent-looking nominal owners.

const data uses the same runtime Data model. Static construction/folding is legal only when it preserves the same explicit-expression order, defaults, initialization, complete-state publication and member identity as runtime construction. IASR should consume static facts where available but must not create a separate “compile-time product” representation authority.

A sum root is not itself a product. Each exact variant owns its complete payload product and distinct component identities; root structural requirements are projection contracts, not hoisted storage. Exact-variant payloads obey the ordinary product component model, including hidden state and complete-state equality/hash. Variant virtualization must therefore retain VariantId/discriminant and GADT specialization separately from payload leaf availability.

## Semantic consequences for representation planning

The representation fact key cannot be “same leaf shape” alone. At minimum it must retain or reference:
- exact semantic owner/type identity;
- product topology and canonical component identities;
- exact variant identity where applicable;
- complete structural state versus viewer-projectable demand;
- canonical initialization/evaluation obligations;
- runtime reification evidence at dynamic boundaries.

Physical layout compatibility can be a separate equivalence relation used only after semantic correctness is established.

## Constructor/default implementation boundary

The authoritative NEXT product specification defines a richer initialization machine than the live executable Data implementation currently carries. Normatively, construction must:

1. evaluate explicit arguments in call-site order;
2. install all explicit values;
3. evaluate omitted defaults in declaration order;
4. evaluate ordered body structural initializers in body declaration order;
5. publish only after every structural slot is initialized.

The live source does not yet encode that full model. DataComponentSyntax contains local_name, external_label, annotation, spans and attributes, but no initializer/default expression. The tuple/record data parser consumes a component through its type annotation and immediately records DataComponentSyntax; it does not parse an = default on that component. Algebraic declaration formation correspondingly builds DataComponentSemantic and DataConstructorParameter without defaultability/initializer metadata.

DataConstructionLoweringSpec therefore describes the currently executable complete-argument constructor surface. VM construct_data_value_with_mapping_slice requires the number of incoming arguments to equal the mapping length and ultimately requires the component slice length to equal the physical layout's complete component count.

This is an implementation-scope gap relative to the authoritative language spec, not evidence that defaults are semantically irrelevant.

### IASR consequence

Current LANG005 can reason about the implemented complete-construction subset without silently skipping live default/body-initializer execution because those features are not represented in the live Data construction AST/semantic product.

When defaults/body structural initializers land, IASR eligibility must be revised before accepting those constructions. It must either:

- virtualize the canonical initialization machine, preserving explicit/default/body order, partial-self legality, exceptions and exactly-once publication semantics; or
- decline virtualization until canonical construction has produced every logical component; or
- use another canonical initialization bridge that exposes fully initialized logical leaves without allocating the final aggregate.

Never extend the current assumption “constructor arguments are all structural components” to the future full Data model.
