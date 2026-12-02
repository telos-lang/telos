# Commerce: from domain values to a typed workflow

**CASE-01 · First case-study slice · Draft; package execution unverified**

This reading-oriented case study follows a real subsystem in examples/ecom. It does not assume that the package currently builds on every toolchain. The source and verification register are the evidence for the examples, and successful execution remains a separate gate.

## 1. Establish a vocabulary

Read [foundation.telos](../../../../../examples/ecom/src/foundation.telos). OrderId, CustomerId, EntityId<E> and Amount<C> preserve distinctions between domains. The operational Money type models USD minor units, not every currency. More advanced currency-indexed amounts are in fiscal and commercial_units; do not conflate their static classifiers with the type-indexed foundation amounts.

## 2. Constrain transitions

Read [inventory.telos](../../../../../examples/ecom/src/inventory.telos). StockBalance.open establishes the starting invariant; reserve and ship return possible new states. An order cannot reserve more than the available quantity by following these intended transition paths. Persistent values do not imply that updating a shared stock store is atomic.

## 3. Compose capabilities

Read [capability_workflow.telos](../../../../../examples/ecom/src/capability_workflow.telos). The pipeline explicitly connects Money to Option<ValidatedAmount> to Option<Money>. The associated output and input relationship is checked at formation, rather than erased and rechecked at each invocation.

## 4. Separate policy and operation

Read [authorization.telos](../../../../../examples/ecom/src/authorization.telos) and [procurement.telos](../../../../../examples/ecom/src/procurement.telos). A static permission kind separates operations that consume different authorization evidence. A trusted production system must additionally check identity, scope and policy lifecycle; the sample token is simulated.

## 5. Explore typed behavior

Read [dispatch_pricing.telos](../../../../../examples/ecom/src/dispatch_pricing.telos). The QuoteService structural contract admits independently compatible providers. The engine declares multiple route arms; the explicit Physical/Online intersection covers the overlap. The test source compares direct, bound and rebound Family calls.

## 6. Follow the verification chain

| Source target | Expected evidence |
|---|---|
| reservationPreservesStockInvariant | Opens 10, reserves 4, ships 4; stock invariant preserved |
| associatedTypesComposeAValidatedPricingPipeline | Positive amount discounted; negative amount rejected |
| callableRoutesAgreeWithDirectMultiDispatch | Direct and acquired routes agree |
| nominal-id | Wrong identifier domain rejected |
| pipeline-mismatch | Incompatible stage relationship rejected |
| private-constructor | Inconsistent balance construction rejected |
| permission-mismatch | Wrong permission classifier rejected |

The package's [verification README](../../../../../examples/ecom/verification/README.md) describes the existing negative harness. It first requires a successful positive package check and verifies the diagnostic's location/category rather than accepting arbitrary nonzero exit. The expected-diagnostics file was empty at the time of drafting, so no strict negative success is claimed.

## Reader exercises

Model a new warehouse identifier without changing its integer representation; add a transition invariant; connect a third workflow stage and intentionally reverse the order; contrast a structural quote provider with a nominal law-bearing trait. Use an isolated example or consumer package for experiments rather than editing production examples.

Related: [semantic scalars](../patterns/domain/semantic-scalars.md), [validated construction](../patterns/domain/validated-construction.md), [typed pipelines](../patterns/capabilities/typed-pipelines.md), [authority and delegation](../patterns/capabilities/authority-and-delegation.md).

### Phase-indexed order transitions

![Phase-indexed order transitions](../patterns/domain/type-state/diagrams/indexed-order-lifecycle.diagram.svg)

The miniature begins with Order<Pending>, approves to Order<Approved>, then settles to an Int result. The final node is an observation endpoint, not a new Order type. The original Pending value is not consumed linearly.

### Complete Pack replay retains both lanes

![Complete Pack replay retains both lanes](../patterns/structural/typed-variadics/diagrams/report-pack-lanes.diagram.svg)

The miniature Pack(7, 300, currency: USD, audited: true) carries two positional and two keyed arguments. Complete replay preserves the lane distinction and labels.

