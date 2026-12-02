# Visual component gallery

The gallery demonstrates native website diagrams, portable static outputs and editable models. It also points to chapter-local figures.

## Selected class tower

![Selected nominal class tower, Object and Value strata](class-tower.diagram.svg)

Object and Value are disjoint nominal strata. The Data branch carries structural value semantics; opaque kernel values are not Data. Selected examples only. [Model](class-tower.diagram.json).

## Class/metaclass correspondence

![Parallel superclass chains with class-of cross-links](class-metaclass.diagram.svg)

Vertical arrows point to superclasses; horizontal links identify class-of. The right chain reconnects through Class, Behavior, Object and Any. [Model](class-metaclass.diagram.json).

## Semantic relationships

![Illustrative store inherits Object, conforms to Readable and subtypes OrderReader](semantic-relations.diagram.svg)

Nominal inheritance, trait conformance and structural subtyping are distinct. [Model](semantic-relations.diagram.json).

## Pattern chapter figures

| Component | Chapter-local source and output |
|---|---|
| Anatomy | [StockBalance model](../../patterns/domain/validated-construction/diagrams/stock-balance.diagram.json) · [SVG](../../patterns/domain/validated-construction/diagrams/stock-balance.diagram.svg) |
| Typed pipeline | [Associated-stage model](../../patterns/capabilities/typed-pipeline/diagrams/associated-stage-composition.diagram.json) · [SVG](../../patterns/capabilities/typed-pipeline/diagrams/associated-stage-composition.diagram.svg) |
| Organization map | [Decorator model](../../patterns/mediation/decorator/diagrams/recipe-organization.diagram.json) · [SVG](../../patterns/mediation/decorator/diagrams/recipe-organization.diagram.svg) |
| Composition | [Record expansion model](../../patterns/structural/shape-composition/diagrams/record-expansion.diagram.json) · [SVG](../../patterns/structural/shape-composition/diagrams/record-expansion.diagram.svg) |
| Dispatch matrix | [Route model](../../patterns/dispatch/multimethod/diagrams/route-coverage.diagram.json) · [SVG](../../patterns/dispatch/multimethod/diagrams/route-coverage.diagram.svg) |

All figures identify their source/provenance in the model and their semantic scope in the visible figure. No diagram is a runtime test receipt.

## Extended diagram components

### Sequence diagrams

![Interceptor entry and return order](../../patterns/mediation/decorator-stack/diagrams/interceptor-round-trip.diagram.svg)

Illustrative nested call with one proceed per layer. Entry travels from outer to inner; successful return unwinds the stack in reverse. Policies may alter this behavior.

### State-machine diagrams

![Phase-indexed order transitions](../../patterns/domain/type-state/diagrams/indexed-order-lifecycle.diagram.svg)

The miniature begins with Order<Pending>, approves to Order<Approved>, then settles to an Int result. The final node is an observation endpoint, not a new Order type. The original Pending value is not consumed linearly.

### Type-lattice diagrams

![Union and intersection in the subtype order](../../patterns/structural/structural-projection/diagrams/union-intersection-lattice.diagram.svg)

Selected algebraic relations for incomparable proper types A and B, with distinct displayed nodes. Union is their least upper bound, intersection their greatest lower bound. For some concrete choices nodes coincide; this is not the full type lattice.

### Structural-lane diagrams

![Complete Pack replay retains both lanes](../../patterns/structural/typed-variadics/diagrams/report-pack-lanes.diagram.svg)

The miniature Pack(7, 300, currency: USD, audited: true) carries two positional and two keyed arguments. Complete replay preserves the lane distinction and labels.

### More examples

| View | Chapter |
|---|---|
| Interceptor entry and return order | [Open chapter](../../patterns/mediation/decorator-stack/README.md) |
| Authorization before cache access | [Open chapter](../../patterns/mediation/decorator-stack/cache-authorization-order.md) |
| Bound family acquisition and invocation | [Open chapter](../../patterns/behavioral/operation-capability/bound-family.md) |
| Exact Method selection and checked invocation | [Open chapter](../../patterns/behavioral/operation-capability/exact-method.md) |
| Registration and checked command delivery | [Open chapter](../../patterns/dispatch/typed-router/README.md) |
| Repeated proceed calls | [Open chapter](../../patterns/mediation/decorator/retry-decorator.md) |
| Independent cursor pulls | [Open chapter](../../patterns/collections/iterator/cursor-factory.md) |
| Compare and update transaction | [Open chapter](../../patterns/architecture/revisioned-repository/optimistic-revision.md) |
| Phase-indexed order transitions | [Open chapter](../../patterns/domain/type-state/README.md) |
| Shared resource admission gate | [Open chapter](../../patterns/domain/type-state/stateful-resource-gate.md) |
| Resource transaction lifecycle | [Open chapter](../../patterns/architecture/resource-scope/README.md) |
| Cursor exhaustion is sticky | [Open chapter](../../patterns/collections/iterator/indexed-cursor.md) |
| Strict zip termination and mismatch | [Open chapter](../../patterns/collections/lazy-pipeline/strict-zip.md) |
| Revocable capability state | [Open chapter](../../patterns/capabilities/authority-delegation/revocable-capability.md) |
| Membership test branches | [Open chapter](../../patterns/reflection/checked-refinement/flow-refinement.md) |
| Complete Pack replay retains both lanes | [Open chapter](../../patterns/structural/typed-variadics/README.md) |
| Heterogeneous positional row | [Open chapter](../../patterns/structural/typed-variadics/heterogeneous-row.md) |
| Tuple prefix and positional expansion | [Open chapter](../../patterns/structural/shape-composition/tuple-prefix.md) |
| Record view preserves named coordinates | [Open chapter](../../patterns/structural/structural-projection/minimal-record-view.md) |
| Union and intersection in the subtype order | [Open chapter](../../patterns/structural/structural-projection/README.md) |
| Refinement narrows the static type | [Open chapter](../../patterns/reflection/checked-refinement/README.md) |

## Semantic visualization workspace

### Named coordinate projection

![Named coordinate projection](../../patterns/structural/structural-projection/diagrams/record-coordinate-projection.diagram.svg)

A consumer requires order and total. The left side expands the source-backed InvoiceFields shape; the right side is an illustrative required view. The arrows express matching coordinates, not a proven width-subtyping judgment.

### Record expansion with member-level mapping

![Record expansion with member-level mapping](../../patterns/structural/shape-composition/diagrams/invoice-coordinate-expansion.diagram.svg)

The actual InvoiceFields declaration expands DocumentIdentity and DocumentDates, then adds total. Each named coordinate retains its provenance and type.

### Argument coordinates bind to selector lanes

![Argument coordinates bind to selector lanes](../../patterns/structural/typed-variadics/diagrams/pack-selector-mapping.diagram.svg)

Illustrative mapping of the complete replay example. Positions match in order and named arguments retain their labels; this diagram does not implement binding.

### WorkflowStep declaration anatomy

![WorkflowStep declaration anatomy](../../patterns/capabilities/capability-contract/diagrams/workflow-step-declaration.diagram.svg)

Source-linked declaration anatomy from the commerce example. Select the associated type or behavior to inspect its actual declaration line.

### Structural state and behavioral observation

![Structural state and behavioral observation](../../patterns/domain/semantic-product/diagrams/settlement-product-anatomy.diagram.svg)

The private-looking internal component remains part of the declared state. The observation method is not a fourth coordinate. This figure describes the source declaration, not an observed runtime result.

### Family and Method acquisition contracts

![Family and Method acquisition contracts](../../patterns/behavioral/operation-capability/diagrams/callable-acquisition-anatomy.diagram.svg)

The four acquisition forms illustrate receiver binding and live versus frozen selection. Exact Method invocation takes a checked message and an explicit receiver. The cards annotate source usages rather than claiming these are literal Universe declarations.

### Two-dimensional route resolution

![Two-dimensional route resolution](../../patterns/dispatch/multimethod/diagrams/route-resolution-space.diagram.svg)

Explore four argument combinations from the commerce route set. Each authored case displays applicability and the most specific expected implementation. This is not a runtime execution receipt.

### Missing intersection route creates ambiguity

![Missing intersection route creates ambiguity](../../patterns/dispatch/multimethod/diagrams/route-ambiguity-space.diagram.svg)

Illustrative counterfactual with the intersection arm removed: neither applicable specialized route dominates the other for Physical / Online. The general route is dominated. No arbitrary tie-break is represented.

### Owner, delegated surface and admission boundary

![Owner, delegated surface and admission boundary](../../patterns/capabilities/authority-delegation/diagrams/restricted-authority-boundaries.diagram.svg)

Illustrative separation of owner authority, a restricted read-only grant and a dynamic admission gate. A retained reference is not automatically confined by static typing; returned values may carry authority of their own.

### Evidence for a well-formed typed pipeline

![Evidence for a well-formed typed pipeline](../../patterns/capabilities/typed-pipeline/diagrams/associated-evidence-derivation.diagram.svg)

The Pipeline formation contract requires two independent conformances and equality of the intermediate associated types. The conclusion represents formation under the written premises; no behavioral law is inferred.

### Conditional evidence derivation

![Conditional evidence derivation](../../patterns/capabilities/derived-capability/diagrams/conditional-evidence-derivation.diagram.svg)

Illustrative conditional conformance law. Element evidence is necessary for a provider whose declared conformance depends on it; the rule must actually exist and cannot be inferred from a similar representation.

### Compile-time construction and runtime reuse

![Compile-time construction and runtime reuse](../../patterns/static/static-computation/diagrams/payment-terms-evaluation.diagram.svg)

The source defines PaymentTerms with defaults observing earlier components and a const standardTerms value. Runtime observation is depicted conceptually; no static evaluation or execution result is asserted by this figure.

### Persistent update and shared storage

![Persistent update and shared storage](../../patterns/collections/collection-builder/diagrams/persistent-storage-sharing.diagram.svg)

Illustrative persistent tree update: a new root and changed branch coexist with the old version, while an unchanged leaf can be shared. This is a storage design illustration, not a claim about exact Map allocation or current implementation layout.

### Mutable builder and frozen snapshot

![Mutable builder and frozen snapshot](../../patterns/collections/collection-builder/diagrams/storage-freeze-boundary.diagram.svg)

Illustrative freeze boundary: a builder has mutable storage, and a frozen value has stable storage. Later mutation must preserve the frozen value. The separate storage boxes do not assert the implementation always copies.


## Universe source-linked views

### Universe callable class relationships

![Universe callable class relationships](../../patterns/behavioral/operation-capability/diagrams/universe-callable-class-relations.diagram.svg)

Selected nominal superclass declarations in the current Universe sources. UnboundFamily and Method are Object subclasses, whereas Family, BoundMethod and Proceed inherit Function. Ranks organize the drawing; only the labeled edges assert immediate superclass relations.

### Live family and receiver binding contracts

![Live family and receiver binding contracts](../../patterns/behavioral/operation-capability/diagrams/universe-family-contract.diagram.svg)

The actual Universe family declarations distinguish live bound acquisition, unbound acquisition and the structural selector-domain specification. This is selected source anatomy, not a claim of complete runtime support.

### Reified Method metadata and binding

![Reified Method metadata and binding](../../patterns/reflection/semantic-mirror/diagrams/universe-method-reflection.diagram.svg)

Selected actual Method and BoundMethod declarations from Universe. Observational metadata belongs to the reified exact method, while binding produces a Function. The drawing does not invent additional invocation methods.

### Iterable source versus stateful cursor

![Iterable source versus stateful cursor](../../patterns/collections/iterator/diagrams/universe-iteration-contracts.diagram.svg)

The Universe Iterate and Iter traits define separate source and pull capabilities. Their associated Item types must agree; selecting a member opens the corresponding source line.

### Bounded and frozen storage contracts

![Bounded and frozen storage contracts](../../patterns/collections/collection-builder/diagrams/universe-dense-storage-contract.diagram.svg)

Actual internal storage declarations. BoundedStorage owns mutable capacity and initialized elements; FrozenStorage exposes the stable read surface. Freeze copies initialized values without a deep freeze of payloads, according to the source documentation.


## Automatically projected source declarations

These models are generated from the same lexical module outline used by the package source browser. They preserve source signatures and exact lines but do not assert resolved types or visibility. The live source browser has a Diagrams view for each catalogued module.

### PositionalPackView · source declaration

![PositionalPackView · source declaration](../../patterns/structural/typed-variadics/diagrams/source-declaration-bddda21987abacbacca9.diagram.svg)

### LabeledPackView · source declaration

![LabeledPackView · source declaration](../../patterns/structural/typed-variadics/diagrams/source-declaration-e35eb1951e753c160359.diagram.svg)

### Family · source declaration

![Family · source declaration](../../patterns/behavioral/operation-capability/diagrams/source-declaration-78810816a74e3bf533e8.diagram.svg)

### Iter · source declaration

![Iter · source declaration](../../patterns/collections/iterator/diagrams/source-declaration-d3dc12e8d875616fe681.diagram.svg)

