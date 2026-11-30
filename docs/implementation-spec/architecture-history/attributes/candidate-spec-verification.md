# Attribute specification verification report

> Historical candidate-spec planning or audit evidence; not current implementation architecture.

Status: **verification companion for the candidate attribute specification**, revised 2026-11-20.

Audit baseline: branch `next` with the first attribute-spec commit
`2b8d20679c3b23a9ff823d404c10c757145b4297`, plus the current parser,
compiler, Universe sources and authoritative `docs/spec/` owners inspected
during this revision.

This report separates three categories:

1. current Telos syntax/semantics reused unchanged;
2. existing syntax whose semantics this candidate deliberately extends;
3. entirely new intrinsic attribute capabilities proposed by this subtree.

## 1. Repository sources checked

| Source | Verified concern |
|---|---|
| `telos-ast/src/parser.rs` | class/data/trait/impl identifiers, derivation grammar, member bodies, attribute argument grammar, component attribute parsing |
| `packages/universe/src/attribute.telos` | existing `Attribute` marker trait |
| `docs/spec/lang/callables/arguments.md` | labels, Packs, `Unit`, closure/call conventions |
| `docs/spec/lang/dispatch/typed-dispatch.md` | `CallSite<S>`, `Call<S>`, `ArmOf<S>`, `Intercepted<S>`, Pack/result projections |
| `docs/spec/lang/dispatch/interception.md` | `Invocation<S,Site,Arm>`, opaque target authority, repeatable proceed |
| `docs/spec/lang/dispatch/surfaces.md` | viewer-relative protocol/surface semantics |
| `docs/spec/lang/traits/derivation.md` | accepted Eq/Hash derivation laws/ownership |
| `docs/spec/lang/traits/equality.md` | Eq evidence/law over existing equality |
| `docs/spec/lang/traits/hashing.md` | Hash/key-equivalence evidence obligations |
| `docs/spec/lang/product/model.md` | complete data-component semantic state and representation independence |
| `docs/decisions/accepted/0105-bounded-syntax-and-construction-model.md` | current `deriving` placement and bounded implemented derivation scope |
| `telos-core/src/compiler/attributes.rs` | current attribute expansion and implemented `deriving Init` path |
| concrete-class compiler diagnostics | declaration-only concrete member implementation requirement |

## 2. Current syntax confirmed

### Attribute applications

Current outer attribute syntax is:

```telos
@signal
@retry(every: 13s, maximum: 5)
@rpc(httpMethod.Get, "/users")
```

The outer argument list is the ordinary call-argument Pack
(ATTR-ARGS-CALL-PACK): positional and labeled items, ordinary line breaking
and a trailing comma:

```telos
@retry(every: 13s, maximum: 5)
@config("DATABASE_URL")
@cache(
  capacity: 128,
  expiresAfter: 5m,
)
```

Rich configuration may equally be one ordinary labeled construction:

```telos
@route(routeOptions(verb: httpVerb.Get, path: "/users/:id"))
```

### Lowercase attribute nominal names

Class/data/trait declarations consume ordinary identifiers rather than a
capitalization-specific token category. Lowercase source-facing types such as
`signal`, `retry`, `computed`, and `route` are grammar-compatible.

### Trait/conformance syntax

Current forms used by this proposal include:

```telos
trait A<T> |= B {
  ...
}

impl<T> B<T> for X<T>
  where T |= C
{
  ...
}
```

### Declaration modifier order

The parser's modifier validation permits the forms used by the proposed
Universe API:

```telos
const native selector -> Selector
native primitive class LayoutSlot<R, T> is Object { ... }
intrinsic data CallableTarget<...> internal()
```

In particular, `const` precedes implementation modifiers such as `native`,
and `native` precedes `primitive`; the candidate examples follow that
order.

### Unit

The current no-result type is `Unit`, with `()` as the value. Revised
examples use `Unit`, not `Void`.

### No typed `raises E` clause

The current callable grammar has no source-level typed raises/effect row. The
candidate therefore preserves ordinary result typing and runtime error
semantics. APIs that want explicit typed failure use `Result<T,E>`.

### Derivation clause grammar

`deriving` is a trailing clause after the class/data body (user decision,
2026-11-20). The current parser still reads the header position, so trailing
placement is candidate syntax until the parser changes.

A single derivation can be bare:

```telos
class service {
  ...
} deriving Init

data point (
  x: Int,
  y: Int,
) deriving Eq
```

Multiple derivation names use the parenthesized grammar:

```telos
data key (
  id: Int,
) deriving (Eq, Hash)
```

`deriving` has no header position; the trailing clause is the only grammar.
Bare multi-item `deriving Eq, Hash` is not a spelling.

## 3. Current derivation implementation versus candidate semantics

The parser can represent general derivation names, but the accepted bounded
syntax/construction decision explicitly says the implemented source derivation
program adds only the bounded class `Init` derivation and does not itself add
general `Eq`, `Hash`, or user-defined derivation hooks.

The accepted trait derivation owner separately specifies the semantic/lawful
conditions under which Eq/Hash evidence may be compiler-derived.

Therefore the candidate's source policy:

```telos
data point (
  x: Int,
  y: Int,
) deriving (Eq, Hash)
```

is **candidate semantics**, not a claim that current `next` already accepts
and executes explicit Eq/Hash derivation requests end-to-end.

Promotion requires reconciling those owners and implementing the explicit
request path. The candidate chooses:

- explicit Eq opt-in;
- explicit Hash opt-in;
- Hash does not imply Eq;
- a parenthesized multi-derivation clause is an unordered duplicate-free
  request set.

## 4. Data-component attribute placement is not fully current

Parser/AST inspection found an asymmetry:

- class members/fields/properties retain attached attributes;
- data declaration headers retain attributes;
- sum cases retain attributes;
- braced data-product parsing can consume pending attributes before a component
  but the current record-component path does not preserve them;
- tuple-shaped data-product components do not currently accept the same prefix.

The candidate therefore marks component attributes such as:

```telos
data packet (
  @bits(3)
  flags: Int,
) deriving (Eq, Hash)
```

as one explicit parser/AST completion, not current executable syntax.

Required completion: tuple and record data components accept/retain the same
typed attribute prefix in canonical component metadata.

## 5. Concrete declaration-only members: syntax current, provider semantics new

A declaration-only member parses:

```telos
databaseUrl -> String
```

An ordinary concrete class currently requires an implementation and diagnoses a
missing one.

The candidate adds only this narrow extension:

```telos
class settings {
  @config("DATABASE_URL")
  databaseUrl -> String
}
```

The attached uniquely applicable `ImplementationDerive` causes the ordinary
missing-body diagnostic to be deferred. The declaration is formed first, then
exactly one provider must satisfy it in the same publication transaction.

No provider may create a method that was absent from source/independently
authorized derivation.

## 6. Important dispatch/type-system correction: nominal declaration versus surface

The first draft modeled an attribute target roughly as
`CallableTarget<S,C> where C |= ArmOf<S>`.

That is wrong for declaration attributes.

Accepted dispatch uses `S` as the surface against which caller/arm evidence is
formed:

```telos
intrinsic trait CallSite<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Arguments: CompletePack<Type>
  type Result
}

intrinsic trait ArmOf<S> |= CallSite<S> {}
intrinsic trait Intercepted<S> |= ArmOf<S> {}
```

A physical class layout or source method declaration is nominal and exists
before any particular caller surface/selected runtime arm exists.

The revised API therefore uses declaration targets such as:

```telos
CallableTarget<R, A: CompletePack<Type>, Out>
GetterTarget<R, T>
MutablePropertyTarget<R, T>
```

where `R` is the nominal host and `A/Out` are the source declaration
contract.

Runtime `S, Site, Arm` evidence appears only during a real mediated call.

This fixes:

- physical layout accidentally being indexed by a structural surface;
- one method called through several compatible surfaces;
- generic method declarations existing before fixed runtime route generics;
- declaration identity being reconstructed from selected-arm evidence.

## 7. Pack-level correction

The first draft used associated-Pack equality to recognize getters/setters:

```telos
// removed
where C::Arguments == Pack<>
```

That conflated Pack/value/type levels and was unnecessary.

The revised API instead carries declaration shape directly:

```telos
GetterTarget<R, T>
SetterTarget<R, T>
NullaryMethodTarget<R, Out>
UnaryMethodTarget<R, A, Out>
```

and retains a general complete Pack only where a general method actually needs
one:

```telos
CallableTarget<R, A: CompletePack<Type>, Out>
```

No `GetterArm`, `SetterArm`, or `NullaryArm` shim is needed.

## 8. Capability split correction

The first draft let layout planning transform/provide executable bodies.

The revised authority model is:

```text
LayoutDerive / LayoutContext
    hidden/physical representation only

ImplementationDerive / ImplementationContext
    existing-body transform + pending-body provision

DynamicBehavior / DynamicContext
    declaration runtime mediation binding

RegistrationDerive / RegistrationContext
    typed framework registration
```

No context grants all metaobject powers.

## 9. Runtime mediation correction

Directly implementing proxy `Intercept<S>` for a declaration attribute would
freeze one promised surface onto a declaration that may be called through many
surfaces.

The revised runtime protocol is:

```telos
trait DeclarationIntercept<R> {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
}
```

`DeclarationInvocation<R,S,Site,Arm>` retains the accepted call evidence
(`Site`, selected `Arm`, selector, fixed route generics, Arm-typed arguments)
but intentionally owns a different continuation from proxy
`Invocation<S,Site,Arm>`.

Declaration mediation therefore:

- retains real caller surface S;
- retains actual Site/selected Arm evidence;
- performs route selection once before the mediation chain;
- gives each mediator a repeatable hidden next-cursor;
- makes `proceed()` resume at the next mediator/effective implementation;
- keeps `forward(to:)` as the explicit fresh ordinary-send operation;
- does not create a second route kernel;
- does not build an untyped Message.

This prevents a retrying interceptor from recursively rediscovering itself and
makes the specified outer-to-inner wrapper order executable rather than merely
descriptive. The wrapper also proves that the activation belongs to the nominal
declaration host and authorizes access to that attribute application's hidden
layout state.

## 10. Receiver-state correction

An earlier draft used a pre-bound receiver slot in the dynamic plan. That is
invalid because binding runs before a runtime receiver exists and would require
ambient dynamic state.

The revised model freezes only:

```telos
DynamicLayoutSlot<R, T>
```

At runtime the VM-created
`DeclarationInvocation<R,S,Site,Arm>` resolves the opaque slot against its
hidden receiver:

```telos
invocation.layoutGetOrInit(
  slot,
  || { State() },
)
```

This is explicit, re-entrant, and does not disclose the receiver.

## 11. Data-model correction

A mutable class property and a data component are distinct targets.

The revised API has:

```telos
MutablePropertyTarget<R, T>
DataComponentTarget<D, T>
```

Stateful attributes such as signals/locks/breakers use identity-bearing class
targets with `StatefulLayoutTarget<R>`.

Representation-only attributes such as `@bits` can implement a separate
`LayoutDerive<D,DataComponentTarget<D,T>>` and must preserve data's complete
logical component state.

## 12. Registration correction

Registration no longer assumes every framework target is a general
`CallableTarget`.

The compiler derives:

```telos
intrinsic trait RegistrationTarget {}
```

for legal canonical registration targets. A framework can therefore express
shape in the target type:

```telos
NullaryMethodTarget<R, Unit>
UnaryMethodTarget<R, E, Unit>
CallableTarget<R, A, Out>
```

without Pack equality or runtime signature guessing.

## 13. Target-view and privilege-evidence corrections

A canonical callable may expose both a general target and a more-specific
compiler view. Privileged applicability is not selected by source declaration
order:

```text
GetterTarget<R,T>
    refines
CallableTarget<R,Pack<>,T>
```

For each attribute/protocol phase the compiler must choose one unique
most-specific applicable target view. Incomparable matches are a compile-time
`attribute.target-ambiguous` error. This is what allows generic cross-cutting
attributes and property-specific attributes to coexist without inventing
string-based target categories.

The audit also checked Telos supertrait semantics. Because `A |= B` is real
conformance inheritance, defining every privileged protocol as
`... |= Attribute` would manufacture parent `Attribute` evidence through
each privileged path and become coherence-sensitive for an attribute that
implements several powers.

The revised design therefore keeps evidence orthogonal:

```text
exact attribute type |= Attribute
    attachment eligibility

exact attribute type |= LayoutDerive<...>
exact attribute type |= ImplementationDerive<...>
exact attribute type |= DynamicBehavior<...>
exact attribute type |= RegistrationDerive<...>
    independent privileged capabilities
```

A privileged protocol conformance never substitutes for the required
`Attribute` attachment proof.

## 13. Current-language-safe example conventions

| Concern | Revised treatment |
|---|---|
| no-result | `Unit` |
| duration | `30s` |
| outer attribute args | ordinary call-argument Pack (labels, line breaking) |
| rich config | nested ordinary labeled value/call expression |
| typed recoverable failure | `Result<T,E>` when desired |
| closed sum | `data X { A B }` |
| multi derivation grammar | `deriving (Eq, Hash)` |
| data component attrs | symmetric tuple/record component prefix (parser/AST landed) |
| concrete body provider | source declaration + provider preflight |
| physical state owner | nominal host R |
| runtime dispatch surface | per-call S |
| runtime declaration mediation | `DeclarationIntercept<R>` wrapping accepted Invocation |

## 15. Deliberate new implementation surface

Current compiler attribute expansion already recognizes/retains user attributes
for runtime instantiation/attachment. The candidate does **not** replace that
baseline.

The following are **not** claimed to exist on current `next`:

- general privileged-protocol discovery/execution for user `Attribute` types,
  including static materialization of publication-affecting configuration;
- component-attribute retention on both tuple/record data products;
- `LayoutDerive` / `LayoutContext`;
- `ImplementationDerive` / `ImplementationContext`;
- hidden attribute-owned layout slots and storage adapters;
- pending-provider deferral for concrete declaration-only members;
- canonical declaration target intrinsic types;
- `DeclarationIntercept<R>` / `DeclarationInvocation`;
- declaration-owned dynamic mediation plans;
- typed registration plans/targets;
- explicit Eq/Hash request semantics chosen by [deriving.md](../../../spec/next/attributes/deriving.md).

These are the actual language/compiler implementation delta.

Implementation status (feat-attributes, Lane B):

- **implemented:** privileged-protocol head discovery, target-view
  applicability with most-specific selection, and static reduction of
  privileged configuration (`telos-semantic/src/attribute_staging.rs`,
  snapshot `privileged_attributes`); the protocol heads and canonical target
  view types in `universe.attribute`; the declaration transaction, conflict
  validation and frozen tiered plan (`telos-core/src/compiler/attribute_plan.rs`)
  and the phase-ordered atomic elaboration driver
  (`telos-core/src/compiler/attribute_elaboration.rs`);
- **pending:** static execution of hook bodies with compiler-issued contexts
  (the `HookExecutor` binding), hook requirements on the protocol heads,
  hidden-slot VM layout, chain lowering, provider preflight, and
  `DeclarationIntercept<R>` / `DeclarationInvocation`.

## 16. Rejected/changed assumptions from the first draft

| First-draft assumption | Resolution |
|---|---|
| all user attributes assumed compile-time materialized | corrected: only privileged/static-consumed applications require static materialization; passive runtime metadata remains allowed |
| labeled outer attribute args | kept: outer arguments use the ordinary call-argument Pack (ATTR-ARGS-CALL-PACK); compiler-builtin contracts can require positional-only items |
| multiline outer attribute list | kept where the ordinary call-argument parser permits line breaks |
| `Void` | replaced by `Unit` |
| typed `raises E` | removed; no current source clause |
| postfix derivation | superseded: trailing placement is the syntax (user decision 2026-11-20) |
| bare `deriving Eq, Hash` | corrected to `deriving (Eq, Hash)` |
| component attributes already fully work | corrected: the parser retains symmetric tuple/record data-component prefixes; semantic publication remains implementation work |
| bodyless concrete member already means provider slot | provider deferral explicitly new |
| `LayoutContext` also mutates implementations | split into `ImplementationDerive` |
| attribute target = `ArmOf<S>` | corrected to nominal declaration target |
| physical layout indexed by surface S | corrected to nominal host R |
| direct declaration use of proxy `Intercept<S>` | replaced by surface-polymorphic `DeclarationIntercept<R>` |
| declaration `underlying.proceed()` reused proxy fresh-target semantics | replaced by repeatable declaration `proceed()` with a frozen next-mediator cursor; explicit `forward` remains the fresh-send operation |
| pre-bound receiver state | replaced by VM-validated runtime `DeclarationInvocation` host proof |
| getter/setter recognized by Pack equality | replaced by specialized declaration target types |
| target-view applicability left implicit | unique most-specific view required; incomparable matches are an error |
| privileged protocols modeled as `Attribute` supertraits | made orthogonal to `Attribute` attachment evidence to avoid implied-parent/coherence ambiguity |
| one global source-order wrapper chain across layout/implementation/dynamic phases | corrected to fixed tier precedence; source order is outer-to-inner only within the implementation or dynamic tier |
| data component treated as mutable property | distinct `DataComponentTarget` |
| `30.seconds` | not a spelling; durations use the binding-backed suffix `30s ≡ s(30)` |

## 17. Remaining design decisions before promotion

1. ~~exact static-evaluator admissibility, termination/budget and diagnostic
   rules for privileged attribute protocol execution~~ — **decided**, see
   [§17.1](#171-decided-static-admissibility-budget-and-diagnostics);
2. artifact/fingerprint encoding for canonical target handles and normalized
   plans;
3. exact publication closure for class-wide mediation when inherited/external
   impl declarations contribute behavior;
4. ~~reflection descriptor names/types for applied attributes, hidden slot
   provenance and mediation provenance~~ — **decided**, see
   [§17.2](#172-decided-reflection-provenance-names);
5. ~~aggregate layout protocol~~ — **dropped** with `@bits` (out of scope); whether aggregate layout (for example several `@bits` components sharing
   one physical word) gets its own narrow protocol;
6. ~~detailed conflict/provenance diagnostics for multiple legal
   transforms~~ — **decided**, see
   [§17.3](#173-decided-multiple-transform-composition-and-conflicts);
7. ~~reserved attribute-name policy~~ — **dropped**: Telos is a new
   language; there is no migration lane. Removed built-in expanders are
   simply absent, and their names resolve as ordinary user attributes (or fail
   ordinary name resolution);
8. exact semantic-product representation of data-component attributes. The
   parser representation is `DataComponentSyntax::attributes`;
9. whether a declaration-site diagnostic should report a closed component
   (such as `Float`) that leaves a requested `Eq`/`Hash` conformance
   unsatisfied. The conformance does not hold, and use sites report the unmet
   bound. Product data currently supports derived `Hash`; sum declarations
   require an explicit `Hash` implementation.

### 17.1 Decided: static admissibility, budget and diagnostics

Configuration reduction (ATTR-STATIC-CONFIG):

- **Selection.** An application is *privileged* exactly when its checked
  constructed type has at least one source conformance whose trait head is a
  privileged protocol (`LayoutDerive`, `ImplementationDerive`,
  `DynamicBehavior`, `DynamicClassBehavior`, `RegistrationDerive`). Head
  discovery is independent of the target arguments; target-view applicability
  (ATTR-TARGET-MOST-SPECIFIC) is decided afterwards from the same conformance
  index. Selection never depends on source order or on whether reduction
  later succeeds (no static fallback).
- **Admissibility.** The complete construction `A(args...)` is checked as an
  ordinary static expression in the attribute's module scope, with exactly the
  binding catalog, cross-package `const` contract, `const native` registry
  and static intrinsic registry of a module `const` initializer. No
  attribute-specific evaluator, value domain or suffix resolver exists.
- **Closed result.** Only `Reduced(value)` is accepted. `Symbolic`,
  `Recursive`, `Invalid`, unresolved checking, and budget exhaustion are all
  `attribute.non-static-configuration`. A class-instance configuration is
  therefore rejected by construction (class instances are not static values);
  privileged attribute types are effectively `data`/enum value types.
- **Budget and termination.** Each application is one static evaluation with
  its own fresh per-declaration `QueryBudget` — the same allowance as one
  `const` initializer — so one application's cost cannot starve another and
  the outcome is independent of evaluation order. Termination is guaranteed
  by deterministic fuel, not by a termination proof; budget exhaustion is a
  deterministic, reproducible diagnostic. Cancellation is not a diagnostic: it
  aborts the semantic update.
- **Hooks.** Each privileged hook invocation is one further static
  application under its own fresh budget, keyed by (application, protocol
  phase). Hooks may call only static-eligible callees; compiler-issued
  context operations are the only effectful calls.
- **Diagnostics.** `attribute.non-static-configuration` is reported at the
  attribute application's source span, names the attribute and the privileged
  protocols that required reduction, and appends the underlying static
  failure (for a suffix such as `13s` the failure of `s(13)`) without
  dropping the written suffix location. Applications are processed in
  canonical (owner, occurrence) order so diagnostic order is deterministic.

### 17.2 Decided: reflection provenance names

Observation only (no authority, no live state):

| Descriptor | Fields |
|---|---|
| `AttributeApplicationDescriptor` | `value: Any` (the materialized attribute value), `protocols: PositionalPack<TypeConstructor>` (privileged protocol heads, empty for passive metadata), `declaration: DeclarationDescriptor` (canonical target) |
| `HiddenSlotDescriptor` | `application: AttributeApplicationDescriptor`, `key: Symbol`, `logicalType: TypeDescriptor` — never an offset, slot index or receiver value |
| `StorageRepresentationDescriptor` | `application`, `storage: DeclarationDescriptor`, `representation: TypeDescriptor` |
| `MediationDescriptor` | `application`, `tier: MediationTier` (`dynamic` or `implementation`), `ordinal: Int` (outer-to-inner position within the tier) |

`MethodDescriptor.attributes` remains the canonical value list; these
descriptors are reached from the declaration's descriptive metadata and are
excluded from surface/route/signature identity.

### 17.3 Decided: multiple-transform composition and conflicts

- Several `transform`s on one target within one tier are **legal** and compose
  outer-to-inner in source order; several `intercept`s likewise. No
  diagnostic.
- Two `provide`s for one pending target: `attribute.pending-provider-ambiguous`.
- A pending target with no `provide` after implementation derivation:
  `attribute.pending-provider-unsatisfied`.
- Two `represent`s for one storage target, or a `represent` on a target
  that cannot host it: `attribute.storage-illegal`.
- A duplicate `reserve` key within one application, or a `layout(key)` lookup
  of a key not reserved by the same application: `attribute.implementation-conflict`.
- Every conflict diagnostic has its primary span at the *later* application
  (canonical order) and one secondary note per earlier conflicting
  application ("first claimed here"), so provenance is complete and order is
  deterministic. Any conflict aborts the whole declaration transaction
  (ATTR-ATOMIC-PUBLICATION); no partial plan publishes.

### Executable tier ordering

The audit also corrected an execution-layer inconsistency. An implementation
transform and a runtime declaration interceptor do not occupy interchangeable
positions in one wrapper list.

The normative order is:

```text
dynamic declaration mediation
  ↓
implementation transforms
  ↓
provided/source/derived body
```

Source order determines outer-to-inner order only among attributes in the same
executable tier. This matches the phase model and prevents source ordering from
pretending that an implementation transform can wrap the dispatch mediation
that invokes it.

## 18. Verification conclusion

After this audit, the candidate is no longer relying on known-invalid Telos
source spellings or conflating declaration identity with runtime dispatch
evidence.

The remaining non-current pieces are explicitly named as proposed intrinsics or
semantic extensions.

The central safety property is unchanged:

> attributes may derive representation, implementation, runtime policy,
> metadata and framework registration behind declarations already formed by the
> compiler; they cannot dynamically manufacture the declarations or nominal
> conformance evidence on which static typing depends.


## 12. 2026-11-20 consolidation and cross-spec alignment

The accidental singular `docs/spec/next/attribute/` subtree has been merged
into this single `attributes/` subtree.

The consolidation resolves these cross-spec mismatches:

1. **Numeric suffixes.** Non-`i/j/k` numeric suffixes are binding-backed
   ordinary-call sugar. Attribute examples use values such as `13s` and
   `5m`, with the same lexical resolution, aliasing, shadowing, call
   checking, and static-call requirements as `s(13)` and `m(5)`.
2. **Callable reflection.** The proposal no longer assumes a canonical
   `method.attributes<A>()` primitive. The accepted
   `MethodDescriptor.attributes: PositionalPack<Any>` field remains the
   canonical callable metadata surface.
3. **Structural reflection.** Attribute metadata is excluded from
   `SurfaceDescriptor`, `RouteDescriptor`, `CallableSignature`,
   `ProductShape`, and `Variant` identity. Descriptive declaration/component
   metadata carries attribute values and effect provenance.
4. **Authority.** Attribute reflection is observational and cannot acquire
   `DynamicMethod`, selected-arm evidence, target/context capabilities, or
   hidden receiver state.
5. **Static evaluation.** Privileged configuration uses the ordinary static
   evaluator and cross-package `const` contract. Compiler-issued attribute
   context operations are staged effects, not ordinary `const native` calls.

See [reflection.md](../../../spec/next/attributes/reflection.md),
[construction-and-constants.md](../../../spec/next/attributes/construction-and-constants.md), and
[staging-and-const.md](../../../spec/next/attributes/staging-and-const.md).

## 19. Live branch status (`feat-attributes`)

As of 2026-11-21 on `feat-attributes`:

- **Reconciled Universe API (`attribute.telos`):** `PendingCallableTarget<R, A, Out>`,
  `PendingGetterTarget<R, T>`, `LayoutSlot<R, T>` (`primitive class`),
  `StorageCell<P>`, `StorageRepresentation<T>` (`initialize`/`read`/`write`),
  and the five VM-owned implementation/provider frame classes are declared in
  `packages/universe/src/attribute.telos`.
- **Static configuration:** `Token::NumericSuffix` disambiguates coefficient vs.
  suffix spans and `static_eval` admits pure module functions (`13s` / `s(13)`).
- **Phase order:** Compiler `PHASE_ORDER` aligns with `Layout → Implementation → Registration → Dynamic → DynamicClass`.
- **Remaining barriers:** `AttributeChainLoweringUnimplemented` (non-fixed-shape
  callables), `AttributeRepresentationLoweringUnimplemented` (physical storage
  lowering), `LayoutSlot` runtime capability recipes, dynamic Slice 3 review
  fixes (`codex/attributes-dynamic-slice-3`), reflection provenance descriptors,
  and executable/semantic artifact closure remain in progress.
