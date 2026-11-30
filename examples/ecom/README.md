# ecom

An interconnected, deterministic commerce and ERP example for Telos. The domain
model is real; payment processing, persistence, tax rates, credentials, and
external integration are simulated. There is no network I/O or database.

The package intentionally exercises ratified language semantics rather than
weakening types to accommodate transient compiler implementation limitations.
It uses sum-shaped `data`, contextual variant names, typed generics, GADT
constructor result specialization, variant-local trait evidence, scoped
constructors, shared sum structural requirements, associated types, static
value-classifier parameters, ordinary functions, closures, and callable
Families.

## Module organization

| Module | Responsibility |
| --- | --- |
| foundation | Nominal identities, USD money, currency-indexed amounts and exchange rates, unit-indexed quantities |
| organization | Tenant, legal entity, branch, cost center and explicit runtime scope |
| authorization | Roles, principals and static value-indexed permission capabilities |
| catalog | Customer, supplier, offerings, common structural contract and recursive bundles |
| inventory | Validated immutable stock balances, reservation, release, shipment and receipt |
| pricing | Explainable ordered discount rules, minor-unit rounding and illustrative tax |
| policies | Higher-order policy composition and bound callable Family reference |
| parcel | Payment typestate, associated credential types, region-indexed shipping and runtime country validation |
| sales | Sales aggregate, immutable lines and typed lifecycle transitions |
| procurement | Foreign currency supplier quotes, requisition, approval, full receipt and three-way matching |
| documents | Invoices, credit notes, typed heterogeneous document keys and archive lookup |
| accounting | Validated immutable double-entry postings, invoice, capture, refund and supplier journals |
| returns | Full-order return, disposition, credit note and refund |
| query | Existing typed field, expression, predicate, sorting and projection GADTs; adapted to shared domain types |
| repository | Persistent fake repository, typed keys, optimistic revisions |
| events | Event topic GADT, typed payload selection, common event timestamp and immutable log |
| workflows | Order-to-cash orchestration integrating pricing, inventory, payment, sales and accounting |
| simulation | Immutable enterprise snapshot, idempotent checkout and single-refund enforcement |
| reporting | Result-indexed metric GADT and aggregation over committed sales |
| manufacturing | Finite recursive bill of materials and consolidated component requirements |
| commands | Result-indexed query, checkout, simulation and reporting commands |
| fixtures | Coherent Meridian enterprise seed data and cross-domain scenarios |
| fiscal | Value-indexed const amounts, synthetic jurisdictions, exact rates, signed rounding and static/runtime quote parity |
| dispatch_pricing | Multi-arm pricing and channel dispatch, structural protocol, exact and pattern Families |
| report_packs | Variadic typed rows, complete/split-lane expansion, query field integration |
| capability_workflow | Associated-type composition and projected equality constraints |
| schema | Reified semantic identity, descriptor canonicalization and viewer-scoped structural observations |
| historical_pricing | Live, unbound, frozen, associated and separately acquired exact callable capabilities |
| logistics_measure | Cross-package exact dimensional arithmetic, static freight profile and runtime charge |
| auditing | Generic implementation-transform attribute and deterministic audit sink |
| product_shapes | Record shape composition, hidden slots, construction defaults and egal |
| properties | Deterministic bounded exhaustive stock and rounding properties |
| generated_properties | Seeded Hypothesis generation and shrink configuration |
| stress | Scaling batches and benchmark registrations |
| commercial_units | Currency-indexed suffixes, exact tariffs and reflected measure arithmetic |
| packaging_units | Domain-owned quantity kinds, unit scaling and typed case/item ratios |
| cold_chain | Affine temperature points, elapsed-time policies and linear deviations |
| literal_resolution | Suffix aliases, lexical shadowing, integer and Float call semantics |
| production_measure | Compile-time manufacturing profile, typed cost, energy and capacity constants |

## Architectural boundaries

- `query.Order` is a read model; `sales.SalesOrder<S>` is a typed write
  aggregate. State transitions preserve the precise phase.
- `Money` is USD minor units in the operational simulation. `Amount<C>`,
  `ExchangeRate<F,T>`, and `Quantity<U>` carry independent nominal type
  relationships. Foreign supplier prices require an explicit exchange rate.
  These sample units are not intended to replace the measure package.
- Static permission parameters distinguish operation kinds, while actual
  principal and tenant/company scope checks remain runtime policy decisions.
  Principals are synthetic inputs, not authenticated real-world credentials.
- Stock and journal values have restricted construction. The journal posting
  chain is immutable; validated balance cannot be invalidated by mutating a
  list of postings. Query result lists and fixture lists are ordinary lists.
- Invoice issuance and payment settlement produce distinct journals. The
  simulation does not model inventory costing, statutory tax, multi-currency
  ledger revaluation, or complete accounts payable settlement.
- The current checkout processes one physical SKU, one warehouse, and a
  positive payable amount. Returns are full-order only. Procurement receives
  the full ordered quantity and requires exact three-way matching.
- The simulation publishes a new immutable state on success. Callers must
  retain the latest snapshot. Optimistic revisions and idempotency operate
  within that snapshot; they are not distributed transaction guarantees.
- A mock capture/refund reference is deterministic within the fixture;
  payment operations are not connected to real financial services.

## Verification boundary

The compiler worktree is actively changing. Do not run runtime verification
until the implementation owner signals readiness.

Before the source expansion, the populated nine-module baseline compiled
successfully after rebuilding a compatible Universe artifact in an isolated
temporary toolchain. Its runtime test run had 16 passes and 9 failures. The
failures were runtime method lookup failures for constrained methods on exact
`OrderField` variants, including `eq`, `gt`, `ascending`, and `isSome`.
The intended method API and a focused regression are retained. The current
expanded package has **not** been compiler-verified or runtime-tested.

Other baseline compiler observations:

- The repository's pre-existing Universe artifact had a native catalog
  fingerprint mismatch against the freshly built compiler.
- A valid sequence literal in the query integration fixture failed with
  `compiler.missing_sequence_literal_lowering`. Explicit list construction
  avoids that baseline lowering path without changing fixture contents.
- GADT contextual construction with nested variant-local result variables
  required intermediate typed projections in the query tests. Preserve the
  GADT projection model; do not erase its type information.

The package manifest lists testkit as a regular dependency because the inline
`@test` registrations and assertion imports are in the package source tree.
No compiler source or shared Universe artifact is changed by this package.

After the implementation owner authorizes verification, use a compiler and
Universe artifact from the same build:

```sh
archon check --toolchain . --manifest-path examples/ecom/Archon.toml
archon test --toolchain . --manifest-path examples/ecom/Archon.toml --lib --no-run
archon test --toolchain . --manifest-path examples/ecom/Archon.toml --lib
```

If the repository's Universe artifact is stale, select a compatible isolated
toolchain instead. Do not interpret a zero-test run as success.

## Compile-time contract coverage

The isolated source-test corpus covers the following contracts. Actual
diagnostic identities and spans must be reviewed once compiler behavior is stable:

| Invalid construction or call | Required guarantee |
| --- | --- |
| USD amount added to EUR amount | Currency relationship |
| Weight quantity passed to a piece unit price | Unit relationship |
| Customer identifier used as a warehouse identifier | Nominal identity |
| Capture a pending payment | Payment typestate |
| Fulfill a draft sales order | Sales typestate |
| Approve a purchase using a refund permission | Static value classifier |
| Pair a domestic shipping service with an international destination | GADT region relationship |
| Supply a bank credential to a card authentication scheme | Associated type relationship |
| Compare customer ID field to an order timestamp | Query field correlation |
| Expect an invoice from a credit-note document key | Document result specialization |
| Subscribe to an order event using a refund payload handler | Typed event topic |
| Expect a monetary result from an integer report metric | Reporting result specialization |

## Verification expansion

The source now includes a dedicated compiler-oriented workload layer, integrated
with the domain modules rather than standalone syntax demonstrations. The
fiscal and freight modules deliberately cross the static/runtime and package
boundaries; the dispatch and historical-pricing modules compare ordinary calls,
bound/unbound references, frozen capabilities and separately acquired exact
implementation invocation. Reports retain heterogeneous argument types and use
the existing GADT field evaluator.

The fiscal classifiers are a separate experimental static-policy API: legacy
operational Money remains USD minor units, and the USD bridge is explicit.
The pricing engine is an alternative policy path, not a replacement for
the existing checkout rules. Historical pricing verifies replay within one
world; it does not yet publish a replacement dispatch world. Freight, tax,
audit events and authorization are synthetic.

The `measure` and `hypothesis` path dependencies are declared in the manifest.
The generated Archon.lock predates these additions and must be refreshed by
Archon once verification resumes. Do not hand-edit its resolution digests.
The schema observation API follows the authoritative 2026-11-30 spec; the
current Universe source still exposes its older structural classification
surface. Treat this as a known implementation dependency, not a reason to
weaken the example into obsolete unconditional shape reflection.

See [verification/README.md](verification/README.md) for the isolated
compile-negative corpus, strict diagnostic harness, feature inventory and
outstanding parity/invalidation gates. The expectation file is deliberately
empty until actual diagnostics are reviewed. No negative test may pass merely
because the compiler crashed or a dependency failed to build.

No compilation, test execution, benchmark, or diagnostic harness execution
was performed for this expansion.


See [numeric literal and static algebra coverage](verification/numeric-literals.md) for the additional workloads and known lexer blockers. These deliberately use the specified suffix notation without compiler workarounds.
