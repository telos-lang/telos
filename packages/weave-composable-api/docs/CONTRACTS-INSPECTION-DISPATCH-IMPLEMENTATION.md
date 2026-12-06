# Checked contracts, bounded inspection and Pack dispatch — third tranche

> **Historical checkpoint.** This file records the state of its implementation tranche at the time it was written. For the current package-local surface and verification status, use [HANDOFF.md](HANDOFF.md) and `scripts/verify.sh`.

Scope: `packages/weave-composable-api` only. This checkpoint follows
[COMPOSABLE-API-IMPLEMENTATION.md](COMPOSABLE-API-IMPLEMENTATION.md) and
[PUBLIC-INSTRUMENTS-IMPLEMENTATION.md](PUBLIC-INSTRUMENTS-IMPLEMENTATION.md).
The original weave package and the compiler are untouched.

## Checked contracts

```telos
import weave_composable_api as W
from weave_composable_api import ContractSet
from universe.pack import Pack

let policy = ContractSet<Catalog::Surface>()
let rule = policy.forRoute(&catalog.find(_))
rule.requires<Pack<Int>>("positive ID", |args| { args.positionalSize == 1 })
rule.ensures<Product>("valid product", |product| { product.id > 0 })
rule.ensuresWith<Pack<Int>, Product>("valid response", |args, product| { product.id > 0 })

let service = policy.guard(catalog)
let woven = W.weave<Catalog::Surface>(catalog, policy)
```

`ContractSet<S>` is an explicit strict source-bound configuration.
`forRoute(reference)`, `forRoute(selector:)` and `forRoute(method:)`
reuse the same source-route rules as checked stubs via
`support/exact_route.telos`. Exact monomorphic routable routes only;
overloads, generic routes, rest and assigned parameters fail closed.
Family registration uses the reified family protocol, not a send.
Predicate argument packs must agree exactly; result predicate input
must admit the route's declared result. `ensuresWith` receives both the
selected argument Pack and the normal return value.

The existing `ContractPolicy` remains permissive pattern-based
registration. Both forms share the one `Contracts` interceptor.
`ClauseOutcome` distinguishes Passed, Failed and NotApplicable.
Typed receiver-owned predicate objects replace erased closures capturing
method-generic evidence. This also changes the advanced Clause
representation (the former test closure becomes a PredicateBody).
Attachment snapshots the clause list; predicates may intentionally
retain external mutable state. `ContractStats` exposes checked,
violations, notApplicable, unmatched (per visited phase and clause), and
routeMismatches. Strict pre/post signatures are authenticated before
delivery, and postconditions never execute on downstream errors.
Predicate exceptions propagate rather than being converted to false.
A failed strict applicability test is a violation of route evidence,
not a silently skipped clause. Permissive-only paths do not reify strict
arm metadata.

Direct `guard` and direct `W.weave<S>` (including two explicitly nested
applications) are independently runtime verified. The declared
`Decorator<S> for ContractSet<S>` conformance passes semantic checking.
However `W.weave<S>(target, compose(outer, inner))` fails across an
artifact boundary with `type.generic.constraint_unsatisfied`, even for
two ContractSet<S> values. The isolated negative fixture is
`probes/checked_contract_composition_blocked.telos`. This is a distinct
composition solver gate; do not introduce a generic untyped adapter or
widen source authority to make the call succeed. For now use explicit
nested application or guard.

## Inspector

```telos
let metadata = Inspector.metadata(value)
let inspector = Inspector.activeGetters(depth: 4, nodes: 64)
  .allowing(Selector.parse("name").unwrap)
  .allowing(Selector.parse("next").unwrap)
  .redacting(Selector.parse("secret").unwrap)
let snapshot = inspector.snapshot(value)
System.print(Inspector.render(snapshot))
```

Metadata returns the reified descriptor, viewer-relative surface and
structural projection; no inspected getter is invoked. Active mode is
deny-by-default, with selector allowlists applying at every depth.
Redaction is applied before invocation; skips and ineligible routes take
precedence. Generic, Unit-returning or mixed Unit/non-Unit getter routes
are not read. Non-Unit getters can still have effects. No raw storage
access or private-member authority is fabricated.

Every emitted snapshot node consumes one budget slot; when no slot remains,
the parent is represented as PartialNode rather than invoking another getter
or allocating another child. Redacted, Cycle, Failed and Truncated are
distinct nodes. A failed unique route records the declared result shape,
not the receiver's shape. SnapshotDiff compares complete nodes structurally;
partial captures compare their available rendering rather than claiming
that missing fields were observed absent. Snapshot lists are detached,
not deeply immutable values. Legacy Inspector.standard remains broad active
inspection with a 256-node cap. Scalar comparison no longer invokes
arbitrary object equality against Unit.

The existing TypeText renderer had an executable stack-height mismatch in
its nested route iteration. Factored route rendering and indexed traversals
retain the same descriptor formatting and passed isolated Inspector execution.

## Multimethod

```telos
let collide = Multimethod<String>("collide")
  .onPack<Pack<Shape, Shape>>(|args| { "base" })
  .onPack<Pack<Circle, Shape>>(|args| { "left" })
  .onPack<Pack<Shape, Circle>>(|args| { "right" })
  .onPack<Pack<Circle, Circle>>(|args| { "both" })

let result = collide.call(Circle(), Circle())
let explicit = collide.callPack(Pack(Circle(), Square()))
```

Arbitrary arity is supported through a fixed closed positional Pack type,
rather than a fixed-arity API series. Registration derives parameter
descriptors from that Pack; labels/open tails are rejected.
Selection still uses every argument's exact runtime type and a unique
most-specific case. Typed receiver-owned PackBody checks the original
immutable Pack before invoking a typed body; no list indexing is required
in the new answer path. The single erased return boundary is checked
against R. Duplicate equivalent parameter contracts are rejected before
registration/cache invalidation. Failed lookups do not allocate trie
nodes; successful choices alone consume the bounded cache capacity.
Registration invalidates choices. Existing on0..3/call0..3 adapters
remain, and the existing dynamic add path remains explicit.
The legacy message overload is renamed callMessage to avoid a compiler
underconstrained-generic error on unary variadic calls.

The desired direct `on<*Ps>(body: (*Ps,) -> R)` still cannot authenticate
`value is Pack<*Ps>` with runtime evidence. The minimal producer and
consumer are preserved under `probes/variadic_callable/`.
Diagnostic: `type-test.structural-test-unavailable`, structural membership
against PackFromPacks(Ps, []) cannot be validated from authoritative
runtime evidence. Do not replace that test with unchecked expansion.

## Verification

Final library semantic check: no errors (exit 0).
Independent tests, each building actual sources in a minimal producer
artifact and running a separate consumer:

```sh
python3 packages/weave-composable-api/scripts/check/public_instruments.py testing
python3 packages/weave-composable-api/scripts/check/public_instruments.py contracts
python3 packages/weave-composable-api/scripts/check/public_instruments.py inspector
python3 packages/weave-composable-api/scripts/check/public_instruments.py multimethod
```

Checked-stub, family-stub, strict-mock, strict-stub, checked-contracts,
permissive-contracts, nested-contracts, inspector-active, inspector-budget,
pack-multimethod, multimethod-cache and multimethod-compatibility passed.
The shared verification driver runs these before the full package gates.
The final full runtime target failed at canonical artifact publication:
the same generic evidence count mismatch now occurs in
`dispatch.registry` rather than `dispatch.multimethod`. No full runtime
test cases executed. Bus certification remains blocked by this issue.
The remaining full verification gates and domain reorganization must
not be declared complete. No commits or pushes were made.

## Fourth tranche

See [REGISTRY-INSTRUMENTS-VERIFICATION.md](REGISTRY-INSTRUMENTS-VERIFICATION.md) for successful isolated bus and managed instrument execution, registry lifecycle, and updated package publication results. The earlier bus blocker is superseded.
