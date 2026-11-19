# Attribute semantic model

Status: **candidate normative specification for Telos NEXT**, 2026-11-19.

Semantic ownership: source attribute values, target formation, applicability, privilege separation, and the distinction between static installation and runtime behavior.

## 1. Attribute values

`Attribute` is an ordinary marker trait:

```telos
trait Attribute {}
```

Conformance to `Attribute` authorizes attachment and reflection only. It does not grant representation, member, dispatch, conformance, visibility, or reflection authority.

An application:

```telos
@retry(maximum: 3)
fetch(_ request: Request) -> Response { ... }
```

elaborates the ordinary attribute constructor call `retry(maximum: 3)` in the declaration attribute evaluator. The resulting value must conform to `Attribute`.

Nullary shorthand:

```telos
@signal
```

is equivalent to the nullary attribute construction `signal()` after name resolution.

### Static configuration

Values that determine declaration layout, implementation installation, derivation participation, target selection, or registration must reduce during declaration elaboration. Runtime state is not smuggled into the compiler through attribute constructor arguments.

This does **not** make runtime behavior static. For example, `@retry(maximum: 3)` fixes only the policy configuration and installation. Its interceptor executes at runtime and may observe runtime failures, clocks and services.

**ATTR-STATIC-CONFIG.** Any attribute input that affects a published semantic/compiler product is statically reduced and included in the declaration dependency fingerprint.

## 2. No special definition syntax

Attributes are ordinary nominal types and ordinary trait implementations:

```telos
data timed()
impl Attribute for timed {}

impl<S, C> DynamicBehavior<S, C> for timed
  where C |= ArmOf<S>
{
  bind(_ target: CallableTarget<S, C>, _ context: DynamicContext<S, C>)
    -> DynamicPlan<S, C>
  {
    context.intercept(self)
  }
}
```

There is no `decorator`, `layout`, `macro`, or `compiletime` declaration keyword. The compiler recognizes exact protocol identity (`LayoutDerive`, `DynamicBehavior`, `RegistrationDerive`) and supplies restricted capability objects while executing those protocol requirements.

The hook requirements are not source-level `const` requirements. Accepted static evaluation currently treats `const` as the ordinary static-call contract and does not provide general `const` trait requirements. Attribute elaboration is a separate compiler-owned execution context with deterministic static-value rules plus the capability operations defined in [developer-api.md](developer-api.md).

## 3. Target identity

Attributes never operate on a string method name. The compiler first forms canonical declarations and callable arms, then projects typed target values.

Representative targets are:

```telos
DeclarationTarget<T>
ClassTarget<T>
DataTarget<T>
CallableTarget<S, C>       where C |= ArmOf<S>
GetterTarget<S, C, T>
MutablePropertyTarget<S, G, W, T>
StorageTarget<S, T>
PendingCallableTarget<S, C>
```

A `CallableTarget<S, C>` denotes one declared instantiated arm contract. Its identity includes the canonical declaration/arm identity already owned by dispatch. It is not reconstructed from selector spelling.

**ATTR-CANONICAL-TARGET.** Attribute target identity is canonical semantic identity, not a source string, AST address, runtime `MethodDescriptor`, or mutable method-table entry.

## 4. Target categories

### Declaration metadata

Any declaration target may carry passive metadata if the attribute's target policy admits it.

### Class layout

An identity-bearing class target may reserve hidden physical state. That state is owned by the exact attribute application and is not a normal field.

### Data layout

A `data` declaration may use attributes that choose a representation for an existing component, provided the logical component type/value semantics remain unchanged. A data attribute cannot reserve mutable identity-sensitive side state, because data values have no observable allocation identity and their declared components are their complete semantic state.

### Callable implementation

An attribute may transform the implementation of an existing callable arm without changing its signature. A bodyless callable explicitly declared as pending may receive an implementation body from an attribute.

### Dynamic interception

An attribute may install typed interception around an existing callable or, for a class-level dynamic attribute, around the existing interceptable surface. Installation occurs before publication and is frozen thereafter.

### Registration

An attribute may emit immutable registration data that points to an existing declaration/callable. Registration does not insert a method into the receiver.

## 5. Applicability is a type-system question

An attribute is legal on a target when an applicable compiler protocol conformance exists for the exact target type.

For example, `@signal` can be defined only for mutable class properties:

```telos
impl<S, G, W, T>
  LayoutDerive<S, MutablePropertyTarget<S, G, W, T>>
  for signal
  where G |= ArmOf<S>, W |= ArmOf<S>
{ ... }
```

Applying it to a method or immutable data component has no matching `LayoutDerive` conformance and is rejected.

Generic constraints remain ordinary Telos constraints. An atomic storage attribute can restrict itself to `T |= AtomicRepresentable`; a memoizing attribute can require a hashable key pack; a serialization metadata attribute can be unrestricted.

**ATTR-APPLICABILITY-TYPED.** Attribute target legality is resolved through ordinary generic/conformance applicability plus compiler target evidence, not a stringly target whitelist embedded in each library.

## 6. Surface preservation

Let `D` be the declaration product before attribute effects and `A(D)` the product after attribute elaboration. Except for an independently authorized derivation that owns surface synthesis, attributes obey:

```text
Surface(A(D)) = Surface(D)
```

More specifically, attributes cannot:

- add a selector;
- add another arm to a route set;
- add a getter or setter;
- add a data component;
- add an associated type;
- add a nominal trait conformance;
- change a generic binder or constraint;
- widen/narrow parameter or result types;
- change visibility/finality/const metadata;
- change the superclass or data shape.

An implementation provider therefore requires a bodyless declaration such as:

```telos
class settings {
  @config(key: "DATABASE_URL")
  databaseUrl -> String
}
```

The selector and result type exist before `@config` runs. The attribute fills an implementation obligation; it does not create `databaseUrl`.

## 7. Logical state versus physical state

Hidden layout state is implementation state owned by the attribute/runtime mechanism. It is not source-visible semantic state.

For classes this distinction allows caches, locks, dependency nodes and circuit-breaker state without adding public fields.

For data, physical representation may change but logical components remain authoritative. Consequently:

- hidden implementation bytes are excluded from `===`, `Eq`, `Hash`, pattern decomposition and structural reflection;
- data representation attributes must preserve component reads exactly;
- no data attribute may make equality depend on allocation identity or mutable hidden state;
- no attribute may cause two otherwise identical exact data values to become distinguishable solely by representation.

## 8. Authority

`LayoutContext`, `DynamicContext`, storage handles, implementation invocation objects, and registration contexts are compiler-created capabilities. Constructors are not public.

A context is scoped to one exact attribute application and target closure. It cannot mutate unrelated declarations even if user code obtains a reflected descriptor for them.

**ATTR-CONTEXT-AUTHORITY.** Possessing reflection metadata is not sufficient to mutate a declaration; only the compiler-issued elaboration capability for the current application authorizes effects.

## 9. Reflection

Reflection may expose:

- the frozen applied attribute values;
- target provenance;
- reserved-slot descriptors without raw offsets;
- wrapper/interception provenance;
- registration records;
- whether an implementation was provided/transformed by an attribute.

Reflection must not expose mutable builder state, compiler contexts, continuation captures, private target capabilities, storage addresses, or a post-publication mutation API.

## 10. Errors

At minimum the language should distinguish:

| Diagnostic | Condition |
|---|---|
| `attribute.not-attribute` | applied value does not conform to `Attribute` |
| `attribute.non-static-configuration` | installation/layout-affecting argument cannot reduce statically |
| `attribute.illegal-target` | no applicable attribute protocol for the target |
| `attribute.surface-mutation` | an attempted plan would add/change declared surface |
| `attribute.storage-illegal` | target cannot own the requested physical state |
| `attribute.implementation-missing-declaration` | provider has no existing pending callable |
| `attribute.implementation-conflict` | two providers claim the same pending body or incompatible transform |
| `attribute.dynamic-not-interceptable` | target is not eligible for typed interception |
| `attribute.derivation-unauthorized` | attribute attempts to create derivation/conformance without a derivation request |
| `attribute.publication-conflict` | composed plans cannot be committed atomically |

## 11. Model invariants

| ID | Rule |
|---|---|
| ATTR-TYPED-VALUE | every applied attribute value conforms to `Attribute` |
| ATTR-CANONICAL-TARGET | targets are canonical semantic products |
| ATTR-APPLICABILITY-TYPED | target applicability uses typed conformance/constraints |
| ATTR-SURFACE-PRESERVED | attribute effects do not change declared callable/member surface |
| ATTR-CONTEXT-AUTHORITY | elaboration effects require scoped compiler capability objects |
| ATTR-LOGICAL-PHYSICAL | logical declaration state remains distinct from hidden physical state |
| ATTR-DATA-STATE-CLOSED | data attributes preserve complete component-defined semantic state |
| ATTR-REFLECTION-FROZEN | reflection exposes frozen products, never mutation builders |
