# Public testing instruments and typed buses — second tranche

Scope: only `packages/weave-composable-api`. This extends the composition
checkpoint in [COMPOSABLE-API-IMPLEMENTATION.md](COMPOSABLE-API-IMPLEMENTATION.md).

## Typed buses

```telos
from weave_composable_api import Command, CommandBus, handles

data Lookup(id: Int)
impl Command for Lookup { type Result = String }

class Handlers {
  @handles
  lookup(_ query: Lookup) -> String { "item \(query.id)" }
}

let bus = CommandBus()
bus.discover<Lookup>(Handlers())
let result: String = bus.dispatch(Lookup(id: 4))
```

`CommandBus.discover<C>` and `bind<C>` require explicit command evidence
because erased reflection descriptors do not establish the associated result.
The canonical marker is `@handles`; legacy `@Handles` remains accepted during
migration and discovery deduplicates a method carrying both declarations.
Each command type has one handler. Registration checks exact monomorphic
unary positional shape, executable (non-const) route and exact declared
result. It rejects missing and duplicate handlers without invocation or
partial mutation; re-registering the same method on the same receiver is
idempotent. Dispatch selects the exact static command type, not a subtype's
potentially different associated result. The legacy Registry retains
runtime-specific dispatch. Discovery validates marked handler shape before
selecting C. A viewer controls subtype queries; method acquisition remains
subject to its lexical authority.

`EventBus` accepts only exact monomorphic unary positional Unit-returning
handlers. Discovery is atomic with respect to validation; duplicate
receiver/method pairs are idempotent, distinct subscribers remain distinct.
Publication delegates to the existing Registry's most-specific-first
ordering and synchronous fail-fast semantics.

## Checked testing instruments

```telos
let stub = Stub<Catalog::Surface>(on: catalog)
stub.when(&catalog.find(_)).returns(product)
let strict = Stub<Catalog::Surface>(on: catalog, strict: true)
let mock = Mock<Catalog::Surface>(on: catalog)
let selector = Selector.parse("find(_)").unwrap
mock.expect(selector, times: 1)
mock.when(selector: selector).returns(product)
let found = mock.target.find(42)
let report = mock.verify
```

`Stub<S>` registers one unique, exact monomorphic source arm via a selector
(`when(selector:)`), exact Method (`when(method:)`), or Family
(`when(reference)`). The latter inspects its reified selected protocol P
and never executes the reference. Overloaded or generic routes, rest arms
and unsupported assigned parameters fail closed. A family must select one
exact entry with no rest declarations. An exact Method must have the same
signature and an exact declaration route. The reference is used as
registration evidence, not as acquired execution authority.

The answer rule checks the supplied return type against the source result
before registration. A computed response accepts an exact closed typed Pack
and checks all labels and types. Runtime validates the selected arm's
arguments and result against the retained signature before invoking the
answer. Constant, throwing and computed answers use typed receiver-owned
objects rather than a generic escaped frame. Wrong registration leaves the
previous response intact. Partial stubs forward unmatched calls; strict
stubs reject them. Legacy Stubs remains an explicitly dynamic facility.

Mock expects exact selectors with counts; expected calls may forward when
no answer is configured. Unexpected/excess calls are rejected before
delivery; the rejected count persists even if the caller catches an error.
Verification produces a detached list of expected/actual count rows. A
target-free mock is not synthesized.

## Verification and compiler observations

`scripts/check/public_instruments.py testing` copies the actual checked
testing source and dependencies into a minimal producer package, publishes
its artifact, then runs a separate consumer. Verified markers:

```text
##probe checked-stub pass
##probe family-stub pass
##probe strict-mock pass
##probe strict-stub pass
```

During isolated testing, the first computed answer implementation raised
`DeadFrameError` when a closure capturing method-generic type evidence ran
after registration. TypedAnswer<B,R> retains the type parameters on the
receiver and fixes the package path. Nested match/loop lowering initially
failed executable stack-height validation; simplified helper control flow
passed. The Family.selector path did not expose a selector for the exact
reference and Family.spec.pattern failed to materialize an exact pattern;
the checked path uses the reified P surface instead. Generic list
iteration in expectation verification caused a receiver/runtime-binding
conflict; indexed loops passed.

The isolated bus producer previously exposed canonical publication defects in
dispatch evidence. Those compiler/runtime prerequisites have since advanced;
`scripts/check/public_instruments.py buses` is now part of `verify.sh` and the
fixture deliberately covers both canonical `@handles` and compatibility
`@Handles`.

Baseline comparison: extracted HEAD's original weave-composable-api into a
temporary directory and attempted the runtime target. It first failed on
the pre-existing unqualified generic transformResults calls. Applied only
the same direct Proxy.transforming call-site spelling workaround in that
scratch copy. The baseline then reproduced the exact same
`dispatch.multimethod: derived nested proof count 3 does not match source
constraint count 1` publication failure. This establishes that the
publication blocker predates the API revision under the current CLI build.

The final full library semantic check passed with no errors after all source repairs.
Seven full-package regression cases were added in
`tests/public_instruments_test.telos`; full integration execution
remains blocked. Exact Method registration has source semantic coverage but
no positive runtime acquisition fixture yet. The isolated family and
selector forms are runtime verified.

Remaining: variadic multimethod and composition, exact-route contracts,
Inspector revision, domain reorganization and full package parity.

## Third tranche

See [CONTRACTS-INSPECTION-DISPATCH-IMPLEMENTATION.md](CONTRACTS-INSPECTION-DISPATCH-IMPLEMENTATION.md) for later checked contracts, Inspector and Pack multimethod implementation and current verification status. The remaining-work list in this earlier checkpoint is historical.

## Fourth tranche

See [REGISTRY-INSTRUMENTS-VERIFICATION.md](REGISTRY-INSTRUMENTS-VERIFICATION.md) for successful isolated bus and managed instrument execution, registry lifecycle, and updated package publication results. The earlier bus blocker is superseded.
