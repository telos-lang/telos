# First-wave Telosdoc promotion-readiness review

Status: **content-complete WIP; semantically reviewed; not yet eligible for wholesale production promotion**.

This review closes the first-wave authoring phase. It evaluates the staged documentation as though it were about to move into `packages/universe`, while preserving the current plan-only working rule.

## 1. Scope completed

The staged first wave now covers the developer mental model from language foundations through the most important daily runtime APIs:

### Language model

- `Any`, `Object`, `Value`, `Data`, `SumData`;
- `TypeForm`, `AnyForm`, `Type`, `SubtypeOf`, `TestOf`, `Narrow`, `Meta`, `Never`;
- `Kind`, arrow/binder vocabulary, `Dynamic`;
- `Class`, `Metaclass`, `Behavior`.

### Everyday semantic contracts

- `Option`, `Result`, `Error`, `Unit`, `Bool`;
- `Iter`, `Iterate`;
- `Eq`, `Hash`, `KeyEq`, `PartialOrd`, `Ord`, `Ordering`.

### Dispatch, callable capability, and reflection

- `Selector`, `SelectorPattern`, `Message`;
- `Function`, `Closure`, `Method`, `BoundMethod`;
- `Protocol`, dispatch evidence, `Family`, `UnboundFamily`, `AssociatedFamily`;
- `Invocation`, `Proceed`, interception/transform contexts;
- `TypeDescriptor`, `TypeShape`, `DeclarationRef`, `TypeConstructor`, callable descriptors.

### Structural products and collections

- `Tuple`, `Record`, `Pack`;
- `List`, `Array`, `Vector`, `Buffer`;
- `Map`, `MutMap`, `Set`, `MutSet`.

### Concurrency

- `Future`, `CompletionSource`, `FutureSubscription`, `Fiber`.

## 2. Documentation model is internally coherent

The WIP now teaches one connected model instead of isolated API definitions.

### Value/type/class model

```text
Any
├─ Object       identity belongs to the particular object
└─ Value        exact sameness derives from semantic value
   └─ Data      complete semantic state is declared components

Any class object
  = runtime value denoting the top proper type Any

AnyForm
  = values specifically known to be reified type-level forms

Type
  = TypeForm<Kind::Type>

value.class
  = exact runtime Behavior used by the class/dispatch model

TypeDescriptor.of(value)
  = runtime semantic-type reflection
```

### Equality/key model

```text
==
  ordinary semantic equality

===
  exact sameness

Eq
  law that == is an equivalence relation

Hash / KeyEq
  canonical key-equivalence relation + compatible hash
```

### Callable model

```text
Selector
  exact operation identity

Message
  one caller-visible typed invocation

Method
  frozen exact implementation capability

Family
  live virtual selector-family capability

Invocation
  initiating caller contract + selected arm contract

Proceed
  repeatable continuation that starts fresh live sends
```

### Product/collection model

```text
Tuple
  ordered fixed product

Record
  unordered key-addressed product

Pack
  ordered positional/labeled argument lanes

List / Array
  mutable identity-bearing sequences

Vector
  immutable statically dimensioned value

Map / Set
  persistent immutable keyed values

MutMap / MutSet
  mutable identity-bearing keyed peers
```

### Concurrency model

```text
Future
  consumer-visible settle-once outcome

CompletionSource
  explicit producer-side settlement helper

FutureSubscription
  detachable readiness registration

Fiber
  cooperative, single-threaded, non-preemptive execution primitive
```

## 3. Documentation that is conceptually ready

The following areas no longer have semantic uncertainty in their **entry-point documentation**. They still require mechanical link/example/render checks before production copy.

### Ready foundations

- `Value`, `Data`, `SumData`;
- `TypeForm`, `AnyForm`, `Type`, `SubtypeOf`, `TestOf`, `Narrow`, `Meta`, `Never` after the duplicate `Any` source removal;
- `Kind`, `Parameter`, `BinderMode`, `BoundType`;
- `Dynamic`;
- `Class` and `Metaclass` entry-point concepts;
- `Behavior.hasInstance` versus semantic `is`.

### Ready daily contracts

- `Option`/`Result` selection and propagation model;
- `Error` current `message`/`kind`/`cause`/`displaced` model;
- `Unit` and `Ordering`;
- `Iter` sticky exhaustion/laziness/single-pass model;
- `Iterate` without a blanket repeatability promise;
- `Eq`, `Hash`, `KeyEq`, `PartialOrd`, `Ord` laws.

### Ready reflection/product concepts

- exact selector identity;
- Message caller-contract model;
- Method versus Family distinction;
- Type/TypeShape/TypeDescriptor/runtime-class distinction;
- Tuple/Record/Pack category distinctions;
- Record logical order versus presentation order.

### Ready collection/concurrency concepts

- sequence selection model;
- persistent versus mutable keyed collections;
- canonical key equivalence versus `==`;
- encounter order versus extensional equality;
- mutable keyed fail-fast iteration and `#concurrentMutation` error kind;
- Future settle-once state model;
- Future aggregate behavior currently implemented;
- Fiber cooperative/single-threaded/non-preemptive model;
- Fiber `try` capture semantics;
- `CannotYieldAcrossNativeFrame` restriction.

## 4. Required production source corrections before corresponding docs are promoted

These are not prose problems. Promoting Telosdoc without correcting the declaration would either document an API that does not exist or legitimize a surface already known to contradict accepted semantics.

### P0 — must fix before foundational promotion

#### S1 — remove duplicate `intrinsic type Any`

Current stale source:

```telos
intrinsic type Any
```

Required direction:

- remove it from `universe.type.type`;
- remove it from that module's exports;
- keep root `primitive abstract base class Any` as the sole declaration/Telosdoc owner;
- reconcile stale authoritative inventories that still list the duplicate.

#### S2 — restore identity hashing to `Object` rather than universal ordinary hash

Accepted class-tower model owns:

```text
Object.identityHash
hash only through lawful Hash conformance
```

Current source instead exposes `Object.hash` and lacks `identityHash`.

Production documentation should not bless the stale spelling. The source/hash-conformance model needs reconciliation first.

#### S3 — widen `Behavior.superclass`

Current:

```telos
native superclass -> Option<Class>
```

Parallel metaclass inheritance requires the shared result to represent both class and metaclass superclasses. `Option<Behavior>` is the direct model supported by the audited semantics/artifact validation.

### P1 — source typing/conformance corrections

#### S4 — reconcile inherent `hash` members with actual `Hash` evidence

Several values expose an inherent member named `hash` without current explicit conformance evidence. Member presence must not be confused with `T |= Hash`.

Production cleanup should make conditional/derived hashability line up with the capability model rather than leaving two apparent meanings of “hashable.”

#### S5 — type the Bool branch helpers to their actual callable/Option semantics

Runtime and accepted selector semantics require zero-argument branch callables. One-armed forms lift the taken result into `Some` and return `None` when untaken.

Current broad `Dynamic` signatures/comments are under-typed and misleading.

### P2 — dispatch/reflection corrections

#### S6 — correct Family exact/pattern reflection result types

Native runtime behavior is optional:

```text
Exact family    -> selector = Some, pattern = None
Pattern family  -> selector = None, pattern = Some
```

Current Universe signatures are non-optional. The staged WIP uses `Option<Selector>` / `Option<SelectorPattern>` as the straightforward corrected shape.

#### S7 — preserve `Site::Sel` in `Invocation.message`

Authoritative type:

```telos
Message<Site::Sel, Site::Arguments, Site::Result>
```

Current source erases the selector type to `Selector` despite the Site already carrying it.

#### S8 — correct `MappedArmOf.Source` to declared-arm provenance

Authoritative source provenance is `ArmOf<S>`, not `Intercepted<S>`. A mapped exposed-arm selection must not fabricate source-arm selection evidence.

#### S9 — expose canonical SelectorPattern operations

At minimum reconcile the spec/runtime guidance for:

```telos
SelectorPattern.parse(_)
SelectorPattern.exactly(_)
SelectorPattern.setters
SelectorPattern.subscriptSetters
SelectorPattern.everything
```

`Selector.parse` currently directs pattern input to `SelectorPattern.parse`, which is unavailable from current Universe source.

## 5. Tooling-dependent promotion item

### T1 — compiler-derived dispatch evidence needs a source-level sealed/intrinsic spelling

`Protocol`, `Behavioral`, `CallSite`, `Call`, `ArmOf`, `Intercepted`, and related evidence are compiler-derived/sealed by semantic contract, but current parser limitations force ordinary `trait` syntax.

Two valid promotion paths exist:

1. implement the ratified `intrinsic trait` source spelling first; or
2. temporarily document explicitly that user conformances are not permitted.

The first is preferable because the source form should carry the restriction instead of relying only on prose.

## 6. API choices that do not block the surrounding documentation

These remain genuine policy decisions, but the parent abstractions can still be documented conservatively.

### A1 — List mutation visibility during active iteration

Current implementation appears live under mutation. The List spec guarantees fresh iteration but does not ratify mutation visibility.

**Documentation stance:** promise fresh cursor acquisition and sticky exhaustion; say nothing about mutation visibility until decided.

### A2 — direct `Future.settleValue` / `settleError`

Current source exposes direct settlement while `CompletionSource` provides a cleaner producer-side handle.

**Documentation stance:** document live settlement semantics, but do not claim CompletionSource is exclusive producer authority.

### A3 — public FutureSubscription construction/delivery

`FutureSubscription` conceptually acts as a handle returned by Future machinery, but public constructors and `deliver()` expose lower-level control.

**Documentation stance:** make observation/detachment the entry point; leave manufacture/delivery as low-level pending ownership review.

## 7. Confirmed findings that no longer block promotion

### Sticky iterator exhaustion

`docs/spec/next/iteration/iterator.md` owns the base law: once `next` returns `None`, all later reads on that iterator return `None`.

### Record unordered identity

Runtime product shapes canonicalize logical keys and retain presentation order separately. Equality/hash use canonical logical coordinates, so unordered/key-based Record identity is implemented correctly.

### Structured Error metadata

Current accepted Error semantics explicitly include symbolic `kind`, causal `cause`, and displaced outcome/payload observation. Tests confirm absent properties read as `None`, while present values are exposed raw.

### Bool branch execution

Runtime behavior and accepted selector semantics agree on callable branch activation and one-armed `Some` lifting. The remaining issue is only the stale broad source signature.

### Family exact/pattern runtime behavior

The runtime behavior is known; the problem is only the stale non-optional source typing.

### Future aggregates

Current implementation establishes:

- `all([])` fulfills with an empty list;
- `all` preserves input order and rejects on the first observed rejection;
- `allSettled([])` fulfills with an empty list;
- `allSettled` preserves input order;
- `race([])` returns an already-rejected future containing `ArgumentError`;
- `race` adopts the first observed settlement.

### Fiber protected resume

`try` uses the same resume path as `call` but captures uncaught fiber failure and delivers the `Error` as a value instead of re-raising it into the consumer.

## 8. Remaining comment-level verification

These are mechanical/editorial gates, not unresolved language design:

1. validate all Telosdoc declaration links against the actual resolver;
2. compile/check every nested `telos` example intended for production docs;
3. inspect generated API pages and IDE-hover summaries;
4. verify member names/signatures one final time immediately before migration;
5. trim any WIP review prose that accidentally leaks into production blocks;
6. run Telosdoc parser/example/artifact tests after comments are installed.

Some low-level type projections (`Tuple::Element`, `Record::Value`) deliberately retain conservative wording until their exact computed-type presentation is confirmed. That does not block the parent type documentation.

## 9. Documentation quality assessment

### Readability

The staged comments consistently define the category first, then the nearest important distinction. Foundational comments are rich; routine members are intentionally short.

### Essential information density

The WIP removes large amounts of current source commentary that explains implementation invariants, VM mechanics, or branch-by-branch method bodies while adding semantic details hidden by signatures.

Examples:

- less prose on `Option.map`; more on the Option/Result decision;
- less storage detail on Map/Set; more on key equivalence and encounter order;
- less compiler-evidence machinery at Protocol entry points; more on callable-surface meaning;
- less scheduler plumbing on Future; more on settle-once state and error behavior.

### Developer convenience

The strongest improvement is decision guidance:

```text
Any vs AnyForm vs Type
Class vs Meta vs Metaclass
Object vs Value vs Data
Option vs Result vs raised Error
Iter vs Iterate
Method vs Family
Tuple vs Record vs Pack
List vs Array vs Vector vs Buffer
Map/Set vs MutMap/MutSet
Future vs CompletionSource vs Fiber
```

Those are the places where concise API docs prevent repeated trips to the language specification.

## 10. Promotion recommendation

Do **not** copy the entire first wave into production in one blind documentation-only patch.

Recommended sequence:

1. resolve P0 source mismatches (`Any`, `Object` hashing, `Behavior.superclass`);
2. promote and validate Wave A;
3. resolve Bool/hash-conformance surface issues and promote Wave B;
4. resolve dispatch/reflection S6–S9 plus intrinsic-trait tooling and promote Wave C;
5. promote Wave D while leaving List mutation visibility intentionally unspecified;
6. promote Wave E while keeping Future producer/subscription ownership conservative;
7. run the rendered-documentation quality gate after each wave rather than after one giant migration.

## 11. First-wave WIP conclusion

The documentation content is no longer the primary risk. The WIP has reached the point where most remaining work is **source/API reconciliation and mechanical promotion validation**.

The plan folder now contains enough production-shaped Telosdoc to drive that implementation without returning to broad conceptual drafting.