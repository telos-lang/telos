# Telos — Type Tests and the `is` Operator

> **Migration scope:** existing semantic contract retained; not a fresh implementation certification. Newer accepted product, callable, type-form, reflection and diagnostic owners take precedence where their contracts overlap.

- **Status:** Normative language specification
- **Repository path:** `docs/spec/lang/typing/type-tests.md`
- **Semantic ownership:** source type-test syntax, semantic value-membership testing, runtime testability, type-test flow refinement, type-test diagnostics, and compiler/runtime coherence
- **Scope:** `value is T`, `value is not T`, their static and runtime semantics, and the relationship between type testing, semantic types, runtime classes, reflection, and control-flow refinement

---

## Implementation status

This section is informative implementation tracking only. Deferred implementation does not weaken, postpone, or condition the normative semantics below.

Implemented:

- `value is T` and `value is not T` parse to a dedicated type-test node whose right side is a type form (§3). `is!` (§3.5) and chained tests (§3.3) are rejected at parse time.
- The checker classifies every test as proven true, proven false, or runtime-dependent (§5, §6). Proven-true and proven-false tests are warnings (`type-test.always-true`, `type-test.always-false`); the subject is still evaluated exactly once (§7).
- Proven non-membership uses a local disjointness proof: `Never`, member-wise union decomposition, and two runtime classes where neither inherits from the other (single inheritance). A failed subtype proof never counts as disjointness.
- Runtime plans exist for non-generic nominal classes and unions of them (§9, §13). Compiled code executes `TypeTestClasses`, which walks class ancestry through `typing::membership` and never dispatches a selector (§29.2).
- `Dynamic` subjects are accepted and refined inside the guarded region (§17.1, §25.4). `Dynamic` targets (§17.2), unresolved or unannotated subjects (§4.1), and improper-kind targets (§4.2) are errors.
- Flow refinement comes only from checker-certified type tests (§29). A method named `is` is ordinary dispatch.
- Reified runtime plans cover some applied, structural, and symbolic targets. Focused source and source-free package tests exercise `List<Int>`, tuple, record, and callable membership through a generic type parameter. The package test checks both matching and non-matching values.
- Type-test results travel through the semantic artifact and the incremental fingerprint. The focused package test also checks that its source-free executable retains the type recipes needed for those cases.

Implementation coverage remains incomplete:

- Nonground applied and structural targets can still be rejected when the checker cannot establish a runtime plan.
- The focused package test does not establish full coverage of symbolic projections, exact cases, generic data cases, or all structural forms. Runtime witness availability and source-free parity for those cases remain conformance work.

Type-relation evidence refinement from `Conforms`, `Equivalent`, and `Subtype`
proof conditions is tracked separately under
[TDR-0106](../../../decisions/accepted/0106-proof-predicates-are-proof-refining-conditions.md).
Partial source work is in progress, but end-to-end conformance is not
established. This does not change the type-test flow rules in this document.

Not yet migrated (normatively required by [TDR-0097](../../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md) and [TDR-0103](../../../decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md)):

- Exception `catch` matching still dispatches `is(_)` by selector; §28.2 requires the membership kernel.
- Runtime type-value right sides (§4.4) and `match` type patterns (§28.1) are not implemented.
- The canonical `Object.is` source facade is declared, but its compiler-owned identity must still be connected to semantic checking, lowering, and reflection so it creates no runtime callable. Legacy bootstrap selectors and source `.is(...)` call sites remain implementation migration work, as does the selector-based handler path; P5 must retire them before claiming completion.

---

## 1. Authority, scope, and normative language

This specification defines the Telos language semantics of type tests.

The canonical source forms are:

```telos
value is T
value is not T
```

A type test asks whether the runtime value produced by the left-hand expression **inhabits the semantic proper type** denoted by the right-hand type form. It is a language-level semantic operation. It is **not** an ordinary method call, not a synonym for runtime class comparison, and not a second spelling for the subtype relation.

The parser represents `is` as a dedicated type-test expression and the compiler owns its
classification and lowering. It MUST NOT desugar to `value.is(T)` or any selector send.
The canonical `Any.is<B>(_ target: TestOf<B>) -> Bool` intrinsic declaration is a bodyless
semantic facade owned by `Object`; it publishes the runtime-target contract but is not a
behavioral Method. It has no executable selector identity, dispatch entry, override point,
callable-reference result, or reflective Method/Family. Ordinary `value.is(target)` syntax
is not an alternate spelling of the type-test operator.

In this document, **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** express normative requirements.

This specification extends, but does not replace, the existing semantic owners of:

- kind formation and proper-type well-formedness: [`type/type.kind.md`](type/type.kind.md);
- semantic subtype relations: [`type/type.subtype.md`](type/type.subtype.md);
- `Any`: [`type/type.any.md`](type/type.any.md);
- `Never`: [`type/type.never.md`](type/type.never.md);
- inference and proof-state behavior: [`type/type.inference-solver.md`](type/type.inference-solver.md) and [`inference-and-annotations.md`](../../next/typing/inference-and-annotations.md);
- data, exact cases, and closed algebraic domains: [`type/type.data.md`](type/type.data.md), [`../objects/enums.md`](../objects/enums.md), and [`../objects/data-objects.md`](../product/README.md);
- structural products and sums: [`../structural-products.md`](../product/recognized-products.md) and [`../structural-sums.md`](../product/sums-and-variants.md);
- pattern-space and reflection coherence: [`type/type.reflection-pattern.md`](type/type.reflection-pattern.md);
- runtime typing reflection: [`runtime-reflection.md`](../reflection/runtime-typing.md).

If another specification defines a type-form identity, subtype rule, exact-case identity, row rule, callable subtyping rule, or normalization law, `is` MUST consume that existing semantic relation. It MUST NOT introduce a competing type algebra.

### 1.1 Fundamental rule

For a successfully produced runtime value `v` and a semantic proper type `T`:

```text
v is T
```

is true exactly when:

```text
v ∈ T
```

where `∈` denotes semantic type membership.

The compiler MAY prove that membership statically, MAY prove that membership is impossible, or MAY emit a certified runtime membership test. It MUST reject a test whose result is not statically decidable and cannot be implemented soundly with the available runtime evidence.

### 1.2 Non-goals

This specification does not define:

- the internal bytecode instruction used for type testing;
- a required VM object layout for reified types;
- a mandatory calling convention for generic runtime witnesses;
- a new public type-difference operator;
- ordinary collection membership such as `x in collection`;
- reflection capability policy beyond the coherence requirements stated here;
- a new source spelling for exact-case types unless separately ratified by the type-syntax owner.

---

## 2. Semantic domains and terminology

The following terms are distinct and MUST NOT be conflated.

| Term | Meaning |
| --- | --- |
| **Static type** | The semantic type established for an expression by the checker. It may be nominal, structural, generic, symbolic, a union, or another proper type. |
| **Runtime value** | The value produced when an expression executes. |
| **Runtime class** | The live dispatch class used by the runtime for object behavior and class inheritance. |
| **Semantic type** | A canonical type-system entity governed by the Telos type algebra. |
| **Proper type** | A type-level form whose kind is `Type`. |
| **Runtime type evidence** | Authoritative runtime information sufficient to decide a semantic membership proposition. |
| **Reified type** | A semantic type form for which sufficient metadata has been materialized for some runtime or reflective operation. |
| **Runtime-testable type** | A proper type whose membership can be decided at a particular program point using the available runtime evidence. |
| **Type-test plan** | An implementation-neutral certified procedure for deciding one runtime membership proposition. |
| **Flow refinement** | A path-sensitive fact established after a trusted type test succeeds or fails. |
| **Unknown inference** | Missing or unresolved checker knowledge. It is not a semantic type. |
| **Dynamic boundary** | An explicitly authorized dynamic-typing boundary. It is not `Any` and is not missing inference. |

A runtime class may provide runtime type evidence for a nominal type, but runtime classes and semantic types are not interchangeable.

The following observations are distinct:

```text
value.class       runtime dispatch class
value : T         static/semantic type judgment
t : Type          reified type value of a semantic type form ([Type Values](type-values.md))
```

### 2.1 Membership is not subtyping

These expressions have different domains and meanings:

```telos
Dog <: Animal
```

is a type-level relation between two proper types.

```telos
dog is Animal
```

is a value-membership test.

Subtyping is relevant because:

```text
S <: T
```

proves that every value inhabiting `S` also inhabits `T`. It is therefore a sufficient static proof that an expression of static type `S` will satisfy `is T` whenever it completes normally. Subtyping is not itself the runtime operation.

### 2.2 Membership is not exact runtime class identity

The expression:

```telos
value is Animal
```

tests semantic membership and therefore includes values of compatible derived types.

Exact runtime class identity, where a runtime class exists, is expressed explicitly:

```telos
value.class === Dog
```

The runtime class comparison MUST NOT be used as a general substitute for semantic type membership. In particular, applied generic types, structural types, unions, exact semantic cases, `Any`, and `Never` need not have one-to-one runtime classes.

### 2.3 Static knowledge is not runtime identity

A value may have a completely known static type without the compiler knowing its precise runtime class:

```telos
class Animal {}
class Dog is Animal {}
class Cat is Animal {}

class Example {
  check(_ animal: Animal) -> Bool {
    animal is Dog
  }
}
```

The static type of `animal` is known: `Animal`. The concrete runtime value may still be a `Dog`, `Cat`, or another compatible subtype. This is an ordinary runtime-dependent type test.

Conversely, an unresolved inference variable or missing typing judgment is not permission to defer the entire typing problem to runtime.

---

## 3. Source syntax and parsing

### 3.1 Grammar

The normative grammar is conceptually:

```text
type-test-expression
    ::= comparison-expression `is` type-form
     |  comparison-expression `is` `not` type-form
```

The right operand is a **type form**, not an arbitrary runtime expression.

Consequently, the following are well-formed only when their right side denotes a proper type:

```telos
value is String
value is Option<Int>
value is Int | String
value is not Animal
```

A runtime variable containing a type value is a valid `is` target only when its static type is `TestOf<B>` (§4.4). A value of plain type `Type` is not a target until made testable through `.asTest`.

### 3.2 Precedence

`is` and `is not` occupy the comparison/equality tier. They bind more tightly than Boolean `and` and `or` and less tightly than ordinary primary/call/application syntax.

Thus:

```telos
x is Dog and ready
```

is parsed as:

```telos
(x is Dog) and ready
```

and:

```telos
not (x is Dog)
```

is the ordinary Boolean negation of the completed type test.

### 3.3 Non-chaining

Type tests are non-chaining.

The following is invalid:

```telos
a is B is C
```

because the first type test yields a Boolean result and the second `is` would not express a meaningful chained comparison relation.

A compiler MUST diagnose chained `is` syntax directly rather than interpreting it as a sequence of ordinary method sends.

### 3.4 Negation

`is not` is the canonical negated type-test spelling.

For any well-formed test:

```text
(e is not T) ≡ not (e is T)
```

with identical evaluation of `e` and identical runtime membership semantics.

The two forms MUST induce complementary control-flow facts.

### 3.5 `is!`

`is!` is **not** a semantic type-test operator in the language defined by this specification.

Legacy source using:

```telos
value is! T
```

MUST be diagnosed as deprecated/invalid type-test syntax. The canonical `Object` class MUST
NOT retain a runtime `is!(_)` Method. A user-defined selector named `is!` remains ordinary
behavior if admitted by the selector grammar; it does not create a type-test operator or
trusted flow refinement.

Where exact runtime class identity is intended, use:

```telos
value.class === C
```

Where exact semantic case membership is intended, test against the corresponding exact-case proper type when a source spelling for that type is available.

### 3.6 Other membership operators

`in`, `not in`, `is in`, and related ordinary membership surfaces, where supported elsewhere in the language, are outside the semantic ownership of this specification. They MUST NOT be conflated with semantic type membership merely because they contain the token `is`.

---

## 4. Static well-formedness

A type test is considered for execution only after ordinary static typing of the left expression and ordinary type formation of the right operand succeed.

Conceptually:

```text
Γ ⊢ e : S
Γ ⊢ T : Type
```

are preconditions for:

```text
Γ ⊢ e is T
```

### 4.1 Left operand

The left operand MUST satisfy the normal executable-compilation typing requirements.

An unresolved inference variable, failed expression synthesis, blocked required relation, or missing declaration contract MUST NOT be converted into `Any`, `Never`, or `Dynamic` merely because the expression appears on the left side of `is`.

Invalid:

```telos
unknownExpression is Dog
```

when `unknownExpression` does not otherwise have a completed typing judgment.

A type test is not an inference escape hatch.

### 4.2 Right operand

The right operand MUST denote a well-formed proper type:

```text
kind(T) == Type
```

A type constructor with a function kind is invalid until fully applied.

For example, if:

```text
kind(List) == Type -> Type
```

then:

```telos
value is List
```

is invalid, while:

```telos
value is List<Int>
```

is kind-correct.

`Type` is a proper type: `Type = TypeForm<Kind::Type>`, whose inhabitants are reified proper types ([Type Values](type-values.md)). `AnyForm` and `TypeForm<k>` are proper types too. Kind questions are therefore ordinary type tests:

```telos
value is Type                       // is value a reified proper type?
List is Type                        // statically true: a class object denotes its instances
List.constructor is TypeForm<Type -> Type>   // statically true
Kind::Type is Kind                  // statically true
```

A class name in value position is its class object, which denotes `instances(List)`; the
constructor value is distinct ([Type Values §3.1](type-values.md)). As a right operand, the
static spelling `List` names the constructor, so `value is List` stays the kind error above.

The intrinsic data value `Kind::Type` is not a proper type, so `value is Kind::Type` is invalid (`type-test.invalid-target`).

### 4.3 Result type

A well-formed, supported type test has Boolean result contract:

```text
Γ ⊢ e is T : Bool
Γ ⊢ e is not T : Bool
```

Evaluation may still fail to produce a Boolean if evaluation of `e` does not complete normally, for example because `e` throws or diverges.

### 4.4 Runtime type-value right operand

The right operand may instead be a runtime type value ([TDR-0097](../../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md), [TDR-0101](../../../decisions/accepted/0101-classifiers-are-proper-types.md)). It is well-formed only when its static type is `TestOf<B>` for some proper type `B`:

```telos
let c: Meta<Shape> = config.shapeClass   // Meta<Shape> <: TestOf<Shape>
if item is c {
    item.draw()                  // positive branch: item : A & Shape, where item : A
}

let t: Type = registry.lookup(name)
if let tt = t.asTest {         // tt : TestOf<Any>; on SubtypeOf<B>, TestOf<B>
    if value is tt { … }         // certified and total; refines to Any
}
```

Resolution of the right side is unambiguous because classes share the binding namespace:

- a right side that resolves to a static-evaluable expression is a static type form, subject to §4.2;
- a right side that resolves to a runtime binding whose static type is `TestOf<B>` is a runtime type value;
- any other right side is `type-test.invalid-target`. A runtime value of plain type `Type`, `SubtypeOf<B>`, or `AnyForm` is not implicitly testable; the program must first obtain `TestOf<B>` evidence, for example through `.asTest`, unless its static type already refines to `TestOf<B>`. A `Boundary` value such as `Dynamic` is never a target.

A runtime right side is evaluated after the left operand, exactly once. The test is total: `TestOf<B>` carries complete membership evidence, so §1.1 is preserved. Given a subject of static type `A`, the positive branch refines it to `A & B`. The negative branch generally remains `A`: the runtime value may denote a strict subtype of `B`, so failure proves only that the subject is outside that runtime-denoted type, not outside all of `B`. A runtime type value is never accepted in an annotation.

Narrow<B> is a reusable trait capability. Generic use requires actual
conformance evidence; there is no assumption of blanket
TestOf<B> |= Narrow<B> witness synthesis. The is operator's runtime right
operand remains statically TestOf<B>, and the membership operations share
the canonical semantic relation.

---

## 5. Semantic membership judgment

This specification uses:

```text
v ∈ T
```

as the semantic proposition that runtime value `v` inhabits proper type `T`.

It is the same underlying semantic membership relation used by static typing, pattern-space reasoning, exact-case semantics, and runtime reflection when those systems have sufficient information.

`is` MUST NOT define a second relation that happens to resemble type membership.

Static evaluation must agree with this relation, but it need not execute VM bytecode or a
runtime plan interpreter. When operands are static, the evaluator may discharge
membership through the canonical prover or type algebra. Runtime-executable plans must
still be certified to produce the same semantic answer when executed.

### 5.1 Static subject type

If:

```text
Γ ⊢ e : S
```

then `S` constrains the set of values that `e` may produce. The compiler uses `S`, path-sensitive facts, and the tested type `T` to classify the type test.

### 5.2 Proven membership

If the compiler proves:

```text
S <: T
```

then every successfully produced value of `e` belongs to `T`.

The result is statically known `true`.

Conceptually:

```text
Γ ⊢ e : S
solve(S <: T) == Proven
─────────────────────────
classify(e is T) = ProvenTrue
```

### 5.3 Proven non-membership

A test is statically known `false` only when the compiler proves that no value described by the current subject type/facts can inhabit `T`.

The canonical sufficient condition is semantic disjointness:

```text
solve(S & T == Never) == Proven
```

Conceptually:

```text
Γ ⊢ e : S
solve(S & T == Never) == Proven
────────────────────────────────
classify(e is T) = ProvenFalse
```

A failed subtype proof is not a disjointness proof.

The following implication is invalid:

```text
not proven(S <: T)
⇒
S & T == Never
```

Likewise, a solver result of `Unknown` MUST NOT be interpreted as a Boolean `false` result.

### 5.4 Runtime-dependent membership

When the compiler can prove neither membership nor non-membership, the type test is runtime-dependent if and only if it can construct a sound runtime test plan from the available authoritative evidence.

Conceptually:

```text
membership undecided statically
runtimeTestable(T, evidence)
────────────────────────────────
classify(e is T) = RuntimeDependent(plan)
```

### 5.5 Unsupported membership

When membership is not statically decidable and no sound runtime test plan exists, compilation MUST reject the expression.

Conceptually:

```text
membership undecided statically
not runtimeTestable(T, evidence)
────────────────────────────────
classify(e is T) = Unsupported(reason)
```

The implementation MUST NOT:

- return `false` merely because metadata is missing;
- compare only raw runtime classes when the semantic type is more precise;
- silently drop generic arguments;
- convert the test into a Dynamic operation unless a separately authorized Dynamic rule applies;
- invent a reflective descriptor or witness that was not semantically available.

---

## 6. Classification versus solver proof states

The type solver may expose proof states such as:

```text
Proven
Disproven
Unknown
```

and semantic infrastructure may additionally preserve blocked, dynamic-boundary, cancellation, budget, or internal-failure outcomes.

These are not the Boolean result of an `is` expression.

The type-test classifier MUST distinguish at least:

| Classification | Meaning |
| --- | --- |
| `ProvenTrue` | Membership is statically established. |
| `ProvenFalse` | Non-membership is statically established. |
| `RuntimeDependent(plan)` | Static reasoning is insufficient, but runtime evidence can soundly decide membership. |
| `Unsupported(reason)` | Static reasoning is insufficient and a sound runtime test cannot be produced. |

A solver's inability to prove `S <: T` is not sufficient to select `ProvenFalse`.

A solver's inability to complete a required proof because of cancellation, a resource budget, a blocked dependency, or an internal error is not `Unsupported` in the language-semantic sense; it means successful compilation has not been certified.

### 6.1 Required classification table

| Situation | Required behavior |
| --- | --- |
| Membership statically proven | Result is `true`; runtime membership work MAY be omitted. |
| Non-membership statically proven | Result is `false`; runtime membership work MAY be omitted. |
| Membership undecidable statically, runtime test available | Emit/use the certified runtime test plan. |
| Membership undecidable statically, runtime evidence unavailable | Compile-time error. |
| Left operand lacks required static typing evidence | Compile-time error. |
| Right operand does not have kind `Type` | Kind/type-form diagnostic. |
| Required semantic proof is blocked/cancelled/budget-exceeded | Compilation is not certified; MUST NOT guess. |

---

## 7. Evaluation order and optimization

The left operand is evaluated exactly once before a runtime or constant Boolean result is observed.

This remains true when the result is statically known.

For example:

```telos
sideEffect() is Any
```

must evaluate `sideEffect()` exactly as required by ordinary expression semantics before yielding `true` if evaluation completes normally.

Similarly:

```telos
sideEffect() is Never
```

must evaluate `sideEffect()` before yielding `false` if evaluation completes normally.

An optimizer MAY replace the membership decision with a constant Boolean but MUST preserve:

- evaluation count;
- evaluation order;
- exceptions/throws;
- divergence;
- observable side effects.

Optimized and unoptimized execution MUST be observationally equivalent.

---

## 8. Runtime testability and reification

### 8.1 Proper type does not imply runtime-testable type

A semantic proper type may exist even when no runtime mechanism can decide membership for an arbitrary value.

Therefore:

```text
kind(T) == Type
```

does not imply:

```text
runtimeTestable(T)
```

and neither implies that `T` has a dedicated runtime class.

### 8.2 Runtime evidence

Runtime membership may be decided using any authoritative mechanism whose result is guaranteed to implement the semantic membership relation, including:

- canonical runtime class identity and superclass ancestry;
- exact variant/case tags;
- retained applied-type specialization metadata;
- compiler-generated type-test plans;
- runtime type descriptors;
- generic type witnesses;
- specialization-time constants;
- intrinsic tuple/record/product metadata;
- authoritative callable signature witnesses;
- combinations of the above.

This list is not a representation mandate.

### 8.3 Reification is capability-sensitive

A type may be reified enough for one operation but not another.

For example, a descriptor may preserve that a value is a `List` while lacking authoritative evidence for whether its specialization is `List<Int>` or `List<String>`.

The implementation MUST NOT treat partial reification as complete reification.

### 8.4 No global witness mandate

A generic parameter declared as:

```telos
T: Type
```

is known to denote a proper type. That declaration alone does not require the runtime to carry a descriptor or test witness for `T`.

The language therefore does **not** require every generic parameter to carry a runtime witness by default.

Generic code that needs a runtime test takes an explicit type-value parameter, as in `check(_ t: TestOf<Number>, _ v: Any) -> Bool { v is t }` (§4.4, [Type Values §10](type-values.md)). An implementation MAY pass or specialize such witnesses when needed, but the representation and calling convention are outside this specification.

### 8.5 Evidence must be authoritative

Runtime specialization MUST NOT be reconstructed unsoundly from incidental value contents.

For example, observing that every currently stored element of a list is an `Int` does not prove that the semantic specialization is `List<Int>`:

- the list may be empty;
- the generic argument may be invariant;
- the type may contain phantom generic parameters;
- mutation may later admit other values;
- representation may erase the generic argument completely.

A runtime-dependent applied-generic test therefore requires authoritative specialization evidence, not heuristic inspection.

### 8.6 Trait existentials

`value is any Tr` asks whether the concrete value conforms to `Tr`. The
canonical conformance authority decides it. A method that merely shares a
requirement's selector proves nothing, and a class object does not conform
through the witnesses of its instances.

A runtime-dependent test is available when `Tr` is dispatchable and has no
type arguments or fixed associated types, and `any Tr` is a subtype of the
subject type. `Any` and `Dynamic` subjects satisfy the last condition. Any
other undecided existential test is unsupported, as is an undecided
existential in a pattern.

A positive test narrows the binding but does not change the stored value.
Each read of the narrowed binding MUST therefore open the value: it retains
the witness of an already packed value, or materializes the witness of the
concrete receiver. Dispatch and widening use only that witness.

---

## 9. Nominal types

For a non-generic nominal class type `C`, runtime class ancestry is a valid implementation of membership when the runtime class metadata is canonical and coherent with the semantic class hierarchy.

For example:

```telos
class Animal {}
class Dog is Animal {}

let animal: Animal = Dog()
animal is Dog
animal is Animal
```

The first test may be runtime-dependent. The second is statically true from subtyping.

A nominal runtime membership test MUST agree with the semantic inheritance relation.

For an object-attached class `C` with canonical object `O`, runtime membership
uses this same class-ancestry rule. The singleton/cardinality premise is defined by [Object Declarations](../objects/object-declarations.md). `x is C` accepts exactly `O` because `C` is
non-inheritable and `O` is its sole exact-class instance. This consequence adds
no identity-specific membership operation.

A user override of an ordinary method named `is` MUST NOT alter this result.

---

## 10. Applied generic types

Applied generic types preserve their semantic arguments.

Thus, absent an existing semantic equivalence:

```text
List<Int> != List<String>
```

regardless of whether both specializations share one runtime class.

### 10.1 Static proof needs no runtime specialization evidence

If an expression is already statically known to have type `List<Int>`, then:

```telos
value is List<Int>
```

is statically true and requires no runtime generic witness.

### 10.2 Runtime-dependent generic membership

If the left expression is less precise, for example:

```telos
value: Any
value is List<Int>
```

then a runtime result of `true` is permitted only if the runtime test plan can establish both:

1. membership in the `List` origin/family; and
2. the semantic `Int` specialization according to the generic type's identity and variance rules.

Checking only the runtime `List` class is insufficient.

The specification does not prescribe where authoritative specialization evidence is
stored. It may come from retained runtime type metadata, a generic environment, a
specialized data header, structural metadata, or another canonical source, provided it
denotes the same specialization as the static type system. If the evidence is absent, the
test is unsupported; origin-class membership alone must not be widened into successful
applied-generic membership or reported as ordinary non-membership.

### 10.3 Erasure failure

If the relevant specialization is erased and no equivalent authoritative witness survives, a runtime-dependent test against the applied generic type is unsupported and MUST be rejected.

The compiler SHOULD explain which specialization evidence is missing.

### 10.4 Nested applications

Nested applications are recursive:

```telos
value is Map<String, List<Int>>
```

requires sufficient authoritative evidence for every semantic argument whose identity affects membership and cannot be discharged statically.

---

## 11. Symbolic type parameters

A declared parameter of kind `Type` is a legitimate proper-type operand:

```telos
class Example {
  check<T: Type>(_ value: Any) -> Bool {
    value is T
  }
}
```

The source form is kind-correct.

However, the test is executable only when one of the following holds:

1. static reasoning already determines the answer; or
2. the current generic/runtime environment provides authoritative membership evidence for `T`.

If neither condition holds, compilation MUST reject the runtime-dependent test.

`T: Type` MUST NOT be interpreted as an implicit promise of a runtime descriptor.

### 11.1 Witness semantics

Where an implementation supplies a witness for `T`, that witness MUST denote the same canonical semantic type as the static parameter binding.

A witness MUST NOT:

- be selected by source spelling alone;
- be inferred from a runtime class name;
- lose applied arguments that participate in semantic identity;
- widen a precise type to its origin solely for convenience.

### 11.2 Phantom parameters

Generic arguments remain semantically relevant even when they do not occur in runtime storage.

Therefore phantom-parameter membership cannot be recovered from payload inspection. A runtime-dependent test requiring such a parameter needs explicit authoritative specialization evidence or MUST be rejected.

---

## 12. Associated type and type-member projections

A projection such as:

```text
T::Item
```

may be tested only after ordinary semantic resolution establishes that the projection denotes a proper type.

If the projection normalizes to or is proven equivalent to a concrete type, ordinary rules apply.

If it remains symbolic, a runtime-dependent test requires authoritative runtime evidence for the projected type just as a symbolic parameter does.

A stuck or blocked projection MUST NOT be replaced by `Any`, `Dynamic`, a runtime class guess, or a display-string lookup.

Owner-relative `Self` follows the same principle: it must first resolve to the appropriate semantic type in the current context before runtime-testability is assessed.

---

## 13. Union types

Semantic membership in a union is disjunctive:

```text
v ∈ (A | B)
iff
v ∈ A or v ∈ B
```

Therefore:

```telos
value is Int | String
```

is true exactly when the value belongs to at least one constituent.

### 13.1 Static simplification first

The compiler MUST apply canonical type normalization and available static facts before deciding which runtime checks are required.

For example:

```text
T | Any == Any
T | Never == T
```

must behave according to the canonical type algebra rather than mechanically emitting constituent checks.

Likewise, constituents proven disjoint from the current subject type may be removed from the runtime residual test.

### 13.2 Runtime composition

A runtime union test may short-circuit after the first successful constituent test.

The compiler is not required to make every syntactic constituent independently runtime-testable if static reasoning removes or decides that constituent. It must, however, have a sound test plan for the unresolved residual union.

---

## 14. Intersection types

Semantic membership in an intersection is conjunctive:

```text
v ∈ (A & B)
iff
v ∈ A and v ∈ B
```

The semantics apply even if the implementation does not represent every intersection as a dedicated canonical node.

The compiler MAY reason algebraically using the canonical type/pattern-space relation.

A runtime intersection test requires sound tests for every unresolved constituent after static simplification and may short-circuit on the first failed constituent.

If an unresolved constituent is not runtime-testable, the overall runtime-dependent intersection test is unsupported.

---

## 15. `Any`

`Any` is the semantic top proper type.

For every successfully produced, well-typed runtime value `v`:

```text
v ∈ Any
```

is true.

Therefore:

```telos
value is Any
```

is statically true after ordinary evaluation of `value`.

This rule arises from the semantic top-type law. It does not require an `Any` runtime class and MUST NOT be implemented by inventing one.

A compiler MAY diagnose the test as redundant.

---

## 16. `Never`

`Never` is the empty bottom proper type and has no runtime inhabitants.

For every successfully produced runtime value `v`:

```text
not (v ∈ Never)
```

Therefore:

```telos
value is Never
```

is statically false after ordinary evaluation of `value`.

This rule arises from semantic emptiness. It does not require a `Never` runtime class.

If the left expression itself has normal-result type `Never`, then evaluation of the left expression cannot normally reach the Boolean result. Ordinary non-completion semantics therefore take precedence over observing the constant `false`.

---

## 17. `Dynamic`

`Dynamic` is an explicit checking/runtime boundary, not the semantic top type and not a substitute for unresolved inference.

### 17.1 Dynamic left operand

A value whose static contract crosses an authorized Dynamic boundary may be tested against a proper semantic type:

```telos
value is T
```

provided a sound runtime test plan for `T` exists.

A successful test may establish a path-sensitive checked fact for `T` within the guarded region. It does not retroactively rewrite the persistent Dynamic boundary contract into `T`.

If runtime evidence for `T` is insufficient, the compiler/runtime boundary MUST preserve that insufficiency according to the Dynamic contract; it MUST NOT report membership `false` merely because evidence is unavailable.

### 17.2 Dynamic is not a membership target

This specification does not treat `Dynamic` as a semantic inhabitance set. Therefore `Dynamic` is not a valid `is` target under the proper-type rule unless a separate normative Dynamic specification explicitly defines it as a proper semantic type.

In the language contract defined here:

```telos
value is Dynamic
```

is invalid. `Dynamic` is a `Boundary` value, not a proper `Type` value and not a
`TestOf` value, so it is never a legal membership target.

Use `Any` for universal semantic membership. Use Dynamic APIs/boundaries for dynamic behavior.

### 17.3 No Dynamic fallback

A failed or unresolved ordinary static typing judgment MUST NOT be converted into Dynamic merely so that `is` can be emitted at runtime.

---

## 18. Runtime `data` and closed algebraic sums

A runtime `data` declaration introduces a semantic runtime value domain. Its cases have exact case types governed by the existing data/type algebra.

### 18.1 Root membership

For a runtime data type `D<A...>`:

```telos
value is D<A...>
```

follows the same applied-type rules as other generic proper types.

A runtime case tag may establish membership in the `D` origin, but generic specialization must remain precise when it is part of semantic identity.

### 18.2 Exact case membership

For an exact case type `C = caseType(D<A...>::V)`, membership means:

```text
v ∈ C
```

exactly when the value belongs to case `V` of the corresponding specialized domain `D<A...>`.

A case tag alone is insufficient if it does not also establish the specialization required by `C`.

### 18.3 Distinct cases

Distinct cases of the same closed data domain are disjoint according to the data-type laws.

Therefore a proven exact-case fact may statically disprove membership in a distinct case.

### 18.4 Generic cases

If multiple generic specializations share one runtime case class or tag, the runtime representation MUST NOT cause those exact semantic case types to collapse.

For example, sharing a runtime `Some` support class does not imply:

```text
caseType(Option<Int>::Some)
==
caseType(Option<String>::Some)
```

A runtime-dependent exact-case test needs sufficient specialization evidence.

### 18.5 GADT cases

For GADT-like constructors whose result specializes the enclosing data type, exact-case membership MUST respect the constructor's semantic result specialization and branch equalities.

A runtime tag MUST NOT establish stronger type equalities than the case's canonical semantic evidence supports.

### 18.6 Source spelling of exact-case types

Exact-case types use the ratified exact-selector source spelling (see [Runtime Closed Sums and Cases — Formal exact-case type rules](../objects/enums.md#formal-exact-case-type-rules)):

```telos
Option<Int>::None
Option<Int>::Some(_)
Secret::Item(_, secret: _)
```

`is` and type-pattern arms accept these proper exact-case types under the ordinary membership and disjointness rules: two distinct variants of the same sum are disjoint (`Option<Int>::Some(_) & Option<Int>::None == Never`), and `E::V <: E`.

Internal debug notation such as `ExactCase<Option::Some(_), Option<Int>>` is retired in favor of source syntax (`Option<Int>::Some(_)`).

---

## 19. Product-shaped `data`

Product-shaped `data` remains nominal data identity even when its physical representation resembles a Tuple or Record.

Membership MUST follow the semantic data declaration and specialization, not coincidental physical shape.

Two data types MUST NOT become mutually type-test-compatible solely because an optimizer or runtime represents them with equivalent fields or layouts.

---

## 20. Tuple types

Tuple membership is structural and ordered according to the canonical Tuple type rules.

A runtime-dependent Tuple test is permitted when the runtime/compiler can authoritatively observe the tuple's structural lanes and recursively validate the required element types.

The test plan MUST account for the semantic tuple shape, including as applicable:

- positional arity;
- labels and label positions;
- required element types;
- positional/labeled remainder constraints;
- canonical `Unit = Tuple<>` behavior.

Element membership recursively follows this specification.

A generic runtime container class named `Tuple` is not, by itself, sufficient to prove an arbitrary specialized Tuple type.

Tuple checking MUST NOT execute arbitrary user methods.

---

## 21. Record types

Record membership is structural and uses the canonical Record row semantics.

A runtime-dependent Record test may inspect authoritative intrinsic Record structure. It MUST NOT implement structural membership by invoking arbitrary user-defined getters, `respondsTo`, dynamic property access, or other potentially effectful behavior.

### 21.1 Required fields

For a required field:

```text
key: T
```

membership requires:

1. the field/key is present according to intrinsic Record structure; and
2. its value belongs to `T`.

### 21.2 Optional fields

For an optional field:

```text
key?: T
```

absence satisfies the optional field requirement. If the field is present, its value must belong to `T`.

Optionality is presence semantics, not `Option<T>`.

### 21.3 Extra fields and row tails

Closed records reject extra fields according to the canonical closed-row rules.

An open or typed row tail is runtime-testable only when the runtime structural representation and the tail semantics are sufficiently reified to decide the constraint soundly.

A symbolic or otherwise unresolved row tail may make the runtime-dependent test unsupported.

### 21.4 Deep versus shallow checking

Record membership is semantic membership, not a shallow shape tag check. When field types matter, their membership must be established recursively.

An implementation MAY optimize repeated checks using trusted metadata, cached certificates, specialization, or equivalent mechanisms, but observable results MUST remain identical to semantic recursive validation.

---

## 22. Callable types

A runtime value being callable does not by itself prove membership in a particular callable type such as:

```telos
(Int) -> String
```

A runtime-dependent callable type test requires an authoritative callable signature witness.

Where such a witness exists, membership is determined by the existing callable subtype/compatibility semantics, including parameter and result variance and any other canonical callable-type rules.

A generic `Block`, closure, or callable runtime class without a trustworthy semantic signature witness is insufficient.

The runtime test MUST NOT invoke the callable to infer its signature or result type.

If the signature is erased and the answer cannot be decided statically, the test is unsupported.

---

## 23. Exact singleton types

Where the type system exposes an exact singleton proper type for a static value, membership means equality with that canonical semantic value under the exact-type specification. Exact semantic membership is compiler/runtime semantic identity, not a call to user-overridable `==`; the runtime plan uses the canonical identity mechanism defined for that value family.

Runtime testing is permitted only when exact-value identity can be checked using compiler/runtime-owned, side-effect-free semantics. User-overridable `==` MUST NOT become type-test authority merely because an exact type is involved.

`Unit` and finite built-in exact cases may use intrinsic representation-specific checks provided those checks remain coherent with the semantic exact-type laws.

---

## 24. Type aliases and semantic equivalence

Type testing is defined modulo canonical semantic type identity and normalization.

If:

```text
A == B
```

as semantic types, then for every runtime value `v`:

```text
(v is A) == (v is B)
```

The result MUST NOT depend on:

- alias spelling;
- import path spelling;
- descriptor object identity;
- source qualification differences;
- internal allocation identity of canonical type nodes.

---

## 25. Flow-sensitive refinement

A trusted type test establishes path-sensitive facts about the tested expression when that expression refers to a refinable binding or another expression category for which the flow system can soundly retain identity.

The conceptual refinement rules are:

```text
True branch:
    CurrentType(value) ∩ TestedType

False branch:
    CurrentType(value) \ TestedType
```

These are semantic pattern-space operations.

For a statically known target `T`, these rules use the semantic difference justified by
the type algebra and pattern-space machinery. For a runtime target `t : TestOf<B>`, only
the positive refinement `A & B` is generally available; a failed test does not generally
refine `A` because `t` may denote a strict subtype of `B`.

The language does not require a public `\` type-difference operator.

### 25.1 Positive refinement

Given:

```telos
class Example {
  inspect(_ value: Animal) -> Unit {
    if value is Dog {
      // value is refined here
    }
  }
}
```

then the true branch establishes conceptually:

```text
Animal & Dog
```

which normalizes to `Dog` when `Dog <: Animal`.

The persistent declared contract remains `Animal`.

### 25.2 Negative refinement

The false branch of:

```telos
value is Dog
```

and the true branch of:

```telos
value is not Dog
```

establish the same exclusion fact.

If:

```text
CurrentType(value) == Dog | Cat | Bird
```

then excluding `Dog` may normalize to:

```text
Cat | Bird
```

If the exact difference cannot be represented as a public/canonical type, the compiler MAY retain a separate path proposition rather than widening or fabricating a type.

### 25.3 Proven impossible branches

If the intersection of the current subject space and the tested type is proven `Never`, the positive branch is unreachable.

If the current subject space is proven a subtype of the tested type, the negative branch is unreachable.

Reachability conclusions require proof. Lack of proof is not enough.

### 25.4 Unknown and Dynamic subjects

A positive runtime observation can refine an authorized Dynamic subject to a checked path fact because the runtime test itself establishes the proposition.

An ordinary unresolved inference state is different: the program must first satisfy static typing requirements and cannot rely on `is` to manufacture a subject type.

### 25.5 Type evidence from proof predicates

The refinement described in this section concerns a runtime value and its
semantic membership facts. It remains separate from type-relation evidence
established by compiler-owned `Conforms`, `Equivalent`, and `Subtype`
predicates ([Static Evaluation §7.1](static-evaluation.md#71-proof-refining-conditions),
[Generic Constraints §12](generic-constraints.md#12-lexical-evidence-and-methods),
[TDR-0106](../../../decisions/accepted/0106-proof-predicates-are-proof-refining-conditions.md)).

For example, `value is Dog` may refine the type of `value` in its true region;
it does not prove `Dog |= SomeTrait`. Conversely, `Conforms<T, SomeTrait>`
may make that trait obligation available in a positive proof region, but it
does not refine the runtime value of an expression whose type is `T`.

When conditions combine type tests and proof predicates, each mechanism
contributes only its own kind of fact. The Boolean rules in §26 govern value
refinement from `is`; Static Evaluation §7.1 governs the limited shapes that
refine generic type relations. In particular, the proof-predicate rule that
`or` contributes no positive type evidence does not change the value-refinement
semantics of §26.

---

## 26. Boolean composition and control flow

Type-test predicates participate in short-circuit Boolean reasoning.

### 26.1 `and`

In:

```telos
value is Dog and value.ready
```

analysis of the right operand occurs on the path where `value is Dog` succeeded, so the `Dog` refinement MAY be available while checking the right operand.

### 26.2 `or`

In:

```telos
value is Dog or value is Cat
```

analysis of the second operand occurs on the path where the first test failed. The final true branch joins the successful paths using ordinary flow-join rules.

### 26.3 `not`

The condition:

```telos
not (value is Dog)
```

must induce the same branch facts as:

```telos
value is not Dog
```

subject to ordinary source-range/diagnostic differences.

### 26.4 Nested conditionals and loops

Refinements may propagate through nested control flow only while their supporting facts remain valid.

Loop back-edges, joins, mutation, and captures MUST be handled by the ordinary sound flow fixed-point rules. Type tests do not receive a special exemption from those rules.

---

## 27. Mutation, aliasing, and refinement invalidation

A type test refines **current flow knowledge**, not the persistent declaration contract.

For:

```telos
let mut value: Animal = Dog()

if value is Dog {
  // current value may be known as Dog
  value = Cat()
  // Dog refinement no longer applies here
}
```

assignment invalidates the refinement when the assigned value may not satisfy it.

A compiler MUST likewise invalidate or restrict refinements across any operation that may mutate the refined storage through another path.

This includes, as applicable:

- direct reassignment;
- writes through mutable aliases;
- captured mutable variables;
- instance-field mutation;
- opaque calls that may mutate aliased state;
- foreign/native calls whose effect summary does not preserve the fact;
- concurrency/effect boundaries where the language model permits intervening mutation.

Immutable locals may retain refinements across ordinary pure operations because their value identity cannot change.

The implementation may use effect summaries, borrow/alias facts, escape analysis, or conservative invalidation. It MUST NOT preserve a refinement after an operation that can make the proposition false.

---

## 28. Interaction with pattern matching

`match`, `if let`, variant patterns, and `is` must consume the same canonical semantic type identities and pattern-space algebra.

They remain distinct language constructs:

- `is` produces a Boolean membership predicate;
- a pattern may destructure and bind components;
- `match` performs ordered elimination, reachability, and exhaustiveness analysis.

A type test against an exact case may refine the subject to that exact case type, but it does not implicitly bind the case payload.

Payload bindings require an explicit pattern or ordinary case-specific access defined elsewhere.

Pattern exhaustiveness MUST NOT be reimplemented separately inside `is` semantics.

### 28.1 Type patterns

`match` admits the general type pattern `P is T` and prefix shorthand `is T` (`_ is T`), where `T` is any right side accepted by §4.2 or §4.4 (including runtime `TestOf<B>` carriers). In pattern position, `is` binds a non-union type form (`CallableTypeNoUnion`) so top-level `|` always parses as OR-pattern (`is Int | is String`, `n is Int | Ok(n)`). Parenthesize union targets (`n is (Int | String)`) and chained tests (`(P is T) is U`). See [lang/matching/type-tests-and-or-patterns.md](../matching/type-tests-and-or-patterns.md) and [lang/matching/match-predicate.md](../matching/match-predicate.md) for `matches` / `not matches` flow parity.

```telos
match value {
    n is Int    => n + 1
    s is String => s.size
    c is Circle => c.radius
    _           => 0
}
```

The right side follows the same static-versus-runtime target resolution as the `is`
operator. A static type form must be a proper `Type`; a runtime-selected target must have
static type `TestOf<B>`. The pattern engine admits no broader reflective target
category. The pattern binds `name` at the strongest statically justified refinement: for
a static target `T`, the subject type intersects with `T`; for a runtime target
`t : TestOf<B>`, it intersects with `B`. The exact runtime-denoted subtype remains a
runtime fact. The pattern uses the same certified plan as `is`, and its exhaustiveness
and reachability come from the shared pattern-space algebra. The spelling avoids
colliding with `label: pattern` in record and labeled-pack patterns. In static `match`, a
constant type pattern compares type values by semantic identity, and a membership pattern
such as `t is SubtypeOf<Number>` uses static membership.

### 28.2 Exception handlers

`catch` and `on` handler selection uses the membership kernel against the handler's type ([TDR-0097](../../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md)). Handler selection is semantic membership, not method dispatch. An ordinary method named `is(_)` or `is!(_)` is never consulted, and overriding either method cannot change which handler matches.

---

## 29. Compiler-trusted authority

Flow refinement may be established only from a compiler-trusted semantic type test.

An arbitrary method named `is`, `is!`, `matches`, or any similar selector is not proof authority.

For example, user code may legally define an ordinary method:

```telos
class Shape {
  is(_ other: Dynamic) -> Bool {
    ...
  }
}
```

subject to ordinary method rules. Calling that method explicitly is ordinary dispatch. It MUST NOT create a trusted type predicate solely because of the method name.

The language surface:

```telos
value is T
```

must be resolved and checked as the compiler-owned semantic operation specified here.

### 29.1 Lowering invariant

Executable lowering MUST consume a checker-certified type-test result or equivalent semantic product.

The compiler MUST NOT reconstruct type-test meaning later from:

- the source spelling `is`;
- an ordinary method selector named `is`;
- the runtime class of the RHS;
- a textual type name;
- display strings from reflection metadata.

### 29.2 Override invariant

Overriding or shadowing an ordinary method named `is` MUST NOT change the language-visible result of `value is T`.

This is necessary for flow-refinement soundness.

---

## 30. Runtime class identity

`value.class` is a runtime dispatch observation.

Exact class comparison:

```telos
value.class === Dog
```

answers whether the live dispatch class is exactly the `Dog` runtime class object.

This comparison:

- does not include subclasses;
- does not test generic specialization unless specialization is itself represented by distinct runtime classes and the semantic contract says so;
- does not test structural type membership;
- does not necessarily identify an exact algebraic case specialization;
- does not establish semantic type equality between class objects and arbitrary type forms.

The language therefore uses explicit class comparison for runtime-class identity rather than a second `is!` type-test relation.

---

## 31. Reflection coherence

Runtime typing reflection projects the same canonical semantic type system.

For a fully reified semantic type `T` and runtime value `v`, if both ordinary `is` and reflective runtime matching possess sufficient authoritative evidence, they MUST agree:

```text
ordinaryTypeTest(v, T)
==
reflectiveMatches(v, reflect(T))
```

Reflection may expose richer outcomes such as unavailable, blocked, dynamic boundary, cancellation, or budget exhaustion. Ordinary `is` does not expose those states as user-visible Boolean values.

Instead, executable compilation of `is` MUST establish in advance that the chosen static or runtime path can soundly produce the required Boolean result.

### 31.1 Descriptor identity is not semantic identity

Two type-value objects representing the same semantic type may be distinct runtime objects. Their object identity MUST NOT affect `is`.

### 31.2 Reflection cannot recover erased facts by invention

If reflection cannot recover erased generic arguments, ordinary `is` cannot treat the same missing evidence as known merely for convenience.

### 31.3 Runtime-selected types

When the tested type is selected at runtime, the source `is` operator accepts it as a right side of static type `TestOf<B>` (§4.4). A value of type `SubtypeOf<B>` (including plain `Type`, which is `SubtypeOf<Any>`) becomes testable through `t.asTest`, which returns `Option<TestOf<B>>`. `t.admits(v)`, `t.narrow(v)`, and reflective `matches` answer the same question through the same kernel, without flow refinement.

---

## 32. Runtime representation independence

Language-visible type-test results MUST NOT change because of runtime representation choices that preserve semantic behavior.

In particular, membership MUST remain invariant under choices such as:

- boxed versus unboxed representation;
- shared versus specialized runtime classes;
- immediate versus heap representation;
- scalar replacement;
- descriptor caching or recreation;
- shared variant implementation classes;
- erased generic storage;
- specialized generic storage;
- layout-equivalent but semantically distinct data declarations.

An optimization may change how membership is decided. It MUST NOT change which values are members of which semantic types.

---

## 33. Artifact and executable correctness

A runtime-dependent type test may rely on evidence produced during semantic analysis. Any evidence necessary to preserve sound membership must survive every boundary through which the executable may pass.

This includes as applicable:

```text
source semantic analysis
→ semantic product publication
→ artifact serialization
→ artifact loading/import
→ program linking/lowering
→ runtime execution
```

If an artifact representation erases evidence required by an accepted type test, the artifact is not sufficient to execute that test soundly.

An implementation MUST either:

- preserve the necessary evidence;
- reconstruct it from other authoritative serialized facts; or
- reject executable production/loading before an unsound test can run.

It MUST NOT silently weaken `List<Int>` to `List` or an exact generic case to its unspecialized runtime class.

---

## 34. Incremental-analysis correctness

Type-test classification and flow facts are semantic products and therefore participate in ordinary incremental invalidation.

An edit that changes any dependency relevant to a test MUST invalidate or recompute the affected result, including changes to:

- the subject type;
- the tested type;
- type aliases or normalization;
- superclass relations;
- generic arguments or constraints;
- exact-case declarations;
- reification/testability capabilities;
- runtime evidence requirements;
- flow predecessors and mutation facts;
- imported semantic metadata.

Cold and incremental analysis of the same program state MUST produce equivalent type-test classifications, diagnostics, flow facts, and executable behavior.

---

## 35. Diagnostics

Type-test diagnostics must distinguish malformed types, missing static evidence, unavailable runtime evidence, and merely redundant/impossible conditions.

Diagnostics SHOULD include:

- the static/current type of the tested expression;
- the requested semantic type;
- the relevant proof state when meaningful;
- why runtime testing is or is not available;
- which specialization/witness/structural evidence is missing;
- a targeted correction where one exists.

### 35.1 Invalid right-hand kind

**Diagnostic:** `type-test.invalid-target-kind`

Example:

```text
error[type-test.invalid-target-kind]: type test requires a proper Type
  --> example.telos:4:12
   |
 4 | value is List
   |          ^^^^ has kind Type -> Type
   |
   = expected: Type
   = help: apply the type constructor, for example `List<Int>`
```

This is an error.

A runtime right side that is not statically `TestOf<B>` is diagnosed as
`type-test.invalid-target`. This is an error; the compiler must not turn an unsupported
target into a Boolean result.

### 35.2 Unresolved subject type

**Diagnostic:** `type-test.unresolved-subject-type`

```text
error[type-test.unresolved-subject-type]: tested expression has no completed static type
  --> example.telos:8:5
   |
 8 | candidate() is Dog
   | ^^^^^^^^^^^ cannot be certified for execution
   |
   = note: runtime type testing cannot repair unresolved static inference
```

This is an error.

### 35.3 Unsupported runtime membership

**Diagnostic:** `type-test.runtime-test-unavailable`

Used when static reasoning cannot decide the test and no sound runtime plan exists.

This is an error.

### 35.4 Missing generic witness

**Diagnostic:** `type-test.missing-type-witness`

```text
error[type-test.missing-type-witness]: runtime membership requires a witness for `T`
  --> example.telos:3:14
   |
 3 |     value is T
   |              ^ runtime evidence for `T` is not available here
   |
   = note: `T: Type` proves that `T` is a proper type; it does not by itself reify `T`
```

This is an error when the result is runtime-dependent.

### 35.5 Erased applied specialization

**Diagnostic:** `type-test.erased-specialization`

```text
error[type-test.erased-specialization]: runtime value does not preserve enough type evidence
  --> example.telos:6:12
   |
 6 | value is List<Int>
   |          ^^^^^^^^^ requested specialization
   |
   = static subject type: Any
   = available runtime classifier: List
   = missing evidence: List element specialization `Int`
   = note: the runtime List class alone cannot prove membership in `List<Int>`
```

This is an error when static reasoning cannot otherwise decide the result.

### 35.6 Unsupported structural membership

**Diagnostic:** `type-test.structural-test-unavailable`

Used when a Tuple, Record, Callable, or other structural target needs runtime evidence that the current representation cannot soundly provide.

The diagnostic MUST NOT suggest invoking arbitrary user methods as a substitute.

### 35.7 Invalid exact-case type

**Diagnostic:** `type-test.invalid-exact-case`

Used when the RHS does not denote a valid exact-case proper type, has unresolved owner specialization, or uses pattern syntax in a position where no exact-case type spelling is defined.

### 35.8 Always-true test

**Diagnostic:** `type-test.always-true`

```text
warning[type-test.always-true]: type test is always true
  --> example.telos:5:8
   |
 5 | dog is Animal
   |        ^^^^^^
   |
   = static type: Dog
   = proof: Dog <: Animal
```

This is normally a warning or lint, not an error.

### 35.9 Always-false test

**Diagnostic:** `type-test.always-false`

```text
warning[type-test.always-false]: type test can never succeed
  --> example.telos:5:10
   |
 5 | value is String
   |          ^^^^^^
   |
   = static type: Int
   = proof: Int & String == Never
```

This is normally a warning or lint, not an error.

A compiler MUST emit this diagnostic only when impossibility is actually proven.

### 35.10 Dynamic target

**Diagnostic:** `type-test.dynamic-target`

Used for:

```telos
value is Dynamic
```

under this specification's rule that Dynamic is not a semantic membership target.

### 35.11 Blocked proof/certification

**Diagnostic family:** `type-test.proof-blocked`, `type-test.analysis-incomplete`, or repository-equivalent categories.

A blocked, cancelled, budget-exceeded, or internally failed required proof MUST NOT be rendered as an ordinary negative type-test answer.

### 35.12 Legacy `is!`

**Diagnostic:** `type-test.legacy-is-bang`

```text
error[type-test.legacy-is-bang]: `is!` is not a semantic type-test operator
  --> example.telos:4:7
   |
 4 | value is! Dog
   |       ^^^
   |
   = help: use `value.class === Dog` for exact runtime class identity
```

When the intended operation appears to be exact semantic case membership, the diagnostic MAY instead direct the user to the appropriate exact-case type syntax if one has been ratified.

### 35.13 Chained test

**Diagnostic:** `type-test.chained`

Used for:

```telos
a is B is C
```

and similar invalid chains.

---

## 36. Warnings versus errors

The following are normally **errors**:

- RHS is not a proper type;
- LHS lacks required static typing evidence;
- runtime-dependent test has no sound runtime plan;
- required generic witness is absent;
- applied specialization is erased when precision is necessary;
- structural/callable membership cannot be validated soundly;
- invalid exact-case type form;
- invalid Dynamic target;
- legacy `is!` surface;
- chained `is` syntax.

The following are normally **warnings/lints** rather than errors:

- statically always-true test;
- statically always-false test;
- redundant repeated type test;
- unreachable branch caused by a proven type relation.

A project or lint policy MAY elevate warnings, but the language semantics do not make a proven constant type test ill-formed solely because it is constant.

---

## 37. Compiler and runtime invariants

Every conforming implementation MUST satisfy the following.

### TT-I01 — semantic authority

`is` is compiler/language-owned semantic type membership and is independent of overridable ordinary methods.

### TT-I02 — proper RHS

The RHS of `is` must denote a proper type of kind `Type`.

### TT-I03 — no inference laundering

Missing or unresolved static typing evidence is never converted to `Any`, `Never`, or `Dynamic` to make a type test compile.

### TT-I04 — no false from missing evidence

Unavailable runtime evidence does not mean non-membership.

### TT-I05 — subtype proof is sufficient, not necessary

A proven subtype relation may make a test statically true; absence of such proof does not make it false.

### TT-I06 — disjointness requires proof

A statically false test requires actual proof of non-overlap or an equivalent semantic contradiction.

### TT-I07 — generic precision

Erased generic origins do not prove precise applied-generic membership.

### TT-I08 — symbolic precision

A type parameter or projection may be runtime-tested only with sufficient authoritative evidence when static proof cannot decide the result.

### TT-I09 — `Any`/`Never` semantic handling

`Any` and `Never` membership follows their semantic laws without inventing runtime classes.

### TT-I10 — trusted refinement

Flow refinement is established only by compiler-trusted semantic type tests and other explicitly trusted predicates.

### TT-I11 — mutation safety

Mutation, aliasing, and effects cannot preserve a refinement after its supporting proposition may have become false.

### TT-I12 — semantic equivalence

Semantically equivalent type forms yield identical membership results.

### TT-I13 — representation independence

Runtime representation choices do not change semantic membership answers.

### TT-I14 — lowering certification

Lowering consumes checker-certified type-test semantics rather than reconstructing meaning from source spelling or runtime names.

### TT-I15 — artifact durability

Any evidence required by an accepted runtime-dependent test survives executable artifact boundaries or the artifact is rejected before execution.

### TT-I16 — incremental parity

Cold and incremental analysis produce equivalent test classification, flow facts, diagnostics, and executable semantics.

### TT-I17 — reflection coherence

Reflection and ordinary `is` cannot establish incompatible answers for the same value/type pair when both have sufficient authoritative evidence.

### TT-I18 — optimization parity

Optimized and unoptimized execution are observationally equivalent, including left-operand evaluation effects.

### TT-I19 — exact-case precision

A runtime case tag cannot prove a stronger generic/exact-case specialization than the available semantic evidence supports.

### TT-I20 — structural purity

Structural membership tests do not execute arbitrary user methods or getters to discover shape/type membership.

### TT-I21 — one kernel

**`TT-ONE-MEMBERSHIP-KERNEL`** — Every executable membership surface uses the same certified semantic membership relation and, for runtime-dependent checks, the same plan family. For equivalent `(value, type)` inputs, compiled `is`/`is not`, type patterns, `catch`/`on` handler selection, `TestOf.admits`, `TestOf.narrow`, reflective membership after its capability check, and static evaluation where runtime evidence applies must agree. Static evaluation may discharge a static case through the canonical prover or type algebra; it need not instantiate or execute VM plans. No surface may redefine membership through selector dispatch, raw class equality, ad hoc payload inspection, or an independent descriptor algorithm.

### TT-I22 — testable runtime right side

A runtime right side is accepted only at static type `TestOf<B>`; the test is total, and its positive branch refines a subject of type `A` to `A & B`.

---

## 38. Normative conformance matrix

A conforming implementation MUST cover the following scenarios. Tests SHOULD be focused and fast; full Universe/runtime execution is required only where the behavior genuinely crosses the executable runtime boundary.

### 38.1 Basic type tests

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-B01 | Instance tested against its own nominal class | `true` |
| TT-B02 | Instance tested against semantic superclass | `true` |
| TT-B03 | Instance tested against proven unrelated/disjoint nominal type | `false` |
| TT-B04 | Subject type is already subtype of target | statically `true` |
| TT-B05 | Subject/target intersection is proven `Never` | statically `false` |
| TT-B06 | Subject is superclass, target is subtype, runtime instance matches target | runtime `true` |
| TT-B07 | Subject is superclass, target is subtype, runtime instance does not match | runtime `false` |
| TT-B08 | `is not` positive case | logical negation of `is` |
| TT-B09 | `not (x is T)` | same Boolean/refinement meaning as `x is not T` |
| TT-B10 | Chained `a is B is C` | compile-time syntax error |

### 38.2 Kind and formation

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-K01 | RHS has kind `Type` | eligible for classification |
| TT-K02 | Bare constructor `List : Type -> Type` | kind diagnostic |
| TT-K03 | Kind value `Type` used as membership target | invalid target diagnostic |
| TT-K04 | Type alias to proper type | same semantics as canonical type |
| TT-K05 | RHS type formation is invalid | ordinary type-formation diagnostic; no runtime fallback |
| TT-K06 | LHS typing unresolved | static typing diagnostic; no runtime fallback |

### 38.3 `Any`, `Never`, and Dynamic

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-S01 | `value is Any` | `true` after evaluating `value` |
| TT-S02 | `value is Never` | `false` after evaluating `value` |
| TT-S03 | Side effect on LHS of `is Any` | side effect occurs exactly once |
| TT-S04 | Side effect on LHS of `is Never` | side effect occurs exactly once |
| TT-S05 | Diverging/throwing LHS | no Boolean result is observed before non-completion |
| TT-S06 | Explicit Dynamic subject tested against testable proper type | runtime test allowed |
| TT-S07 | Dynamic subject succeeds test | checked path refinement may be established |
| TT-S08 | `value is Dynamic` | invalid target under this specification |
| TT-S09 | Failed ordinary inference converted to Dynamic | forbidden |

### 38.4 Unions and intersections

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-A01 | Value belongs to first union member | `true` |
| TT-A02 | Value belongs to later union member | `true` |
| TT-A03 | Value belongs to no union member | `false` when all residual checks are decidable |
| TT-A04 | `T | Any` | normalized to `Any` semantics |
| TT-A05 | `T | Never` | normalized to `T` semantics |
| TT-A06 | Intersection value satisfies every constituent | `true` |
| TT-A07 | Intersection value fails one constituent | `false` |
| TT-A08 | Unresolved intersection constituent lacks runtime test | compile-time unsupported-test error |
| TT-A09 | Alias/canonical-equivalent algebra form | same membership answer |

### 38.5 Applied generics and symbolic types

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-G01 | Statically known `List<Int>` tested against `List<Int>` | `true`, no runtime witness required |
| TT-G02 | Precise runtime specialization witness for `List<Int>` | runtime test may succeed |
| TT-G03 | Runtime classifier only says `List`, requested `List<Int>` | insufficient if answer is runtime-dependent |
| TT-G04 | Erased `List<String>` must not satisfy `List<Int>` because both share `List` class | sound rejection/false according to available precise evidence; never class-only success |
| TT-G05 | Generic parameter `T` with runtime witness | runtime test permitted |
| TT-G06 | Generic parameter `T` without witness and unresolved result | compile-time missing-witness error |
| TT-G07 | Generic parameter test statically proven | no runtime witness required |
| TT-G08 | Phantom generic specialization | requires explicit authoritative specialization evidence when runtime-dependent |
| TT-G09 | Nested applied generic membership | recursively precise |
| TT-G10 | Associated projection normalized to concrete type | ordinary concrete rules |
| TT-G11 | Symbolic projection with witness | runtime test permitted |
| TT-G12 | Symbolic projection without witness and undecided result | compile-time error |

### 38.6 Algebraic data and exact cases

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-D01 | Data case value tested against enclosing data type | `true` |
| TT-D02 | Data value tested against its exact case type | `true` |
| TT-D03 | Data value tested against distinct proven-disjoint case | `false` |
| TT-D04 | Generic exact case with preserved specialization | precise result |
| TT-D05 | Shared runtime case class across specializations | MUST NOT collapse semantic case types |
| TT-D06 | Case tag present but generic specialization evidence missing | cannot prove precise generic case membership |
| TT-D07 | GADT case test | respects semantic result specialization and branch equalities |
| TT-D08 | Product-shaped `data` compared only by physical shape | forbidden implementation behavior |
| TT-D09 | Pattern syntax used as RHS without ratified exact-case type spelling | syntax/type-form diagnostic |

### 38.7 Structural products

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-P01 | Tuple arity matches | continue with element tests |
| TT-P02 | Tuple arity mismatches | `false` |
| TT-P03 | Tuple component type fails | `false` |
| TT-P04 | Tuple labels/remainders satisfy target | according to canonical Tuple semantics |
| TT-P05 | Record required field absent | `false` |
| TT-P06 | Record required field present with matching value | succeeds for that field |
| TT-P07 | Optional Record field absent | satisfies optional requirement |
| TT-P08 | Optional Record field present with wrong type | `false` |
| TT-P09 | Closed Record has forbidden extra field | `false` |
| TT-P10 | Open/symbolic row lacks sufficient runtime evidence | unsupported-test error when undecided statically |
| TT-P11 | User-defined getter would be needed to discover structural member | MUST NOT invoke; unsupported/non-member according to intrinsic category rules |
| TT-P12 | Structural membership has side-effecting user methods available | methods are not executed |

### 38.8 Callables

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-C01 | Runtime callable has authoritative compatible signature witness | `true` |
| TT-C02 | Runtime callable has authoritative incompatible signature witness | `false` |
| TT-C03 | Runtime value is callable but signature is erased | not enough for precise callable membership |
| TT-C04 | Callable membership would require invoking callable | forbidden |
| TT-C05 | Callable variance | follows canonical callable subtype rules |

### 38.9 Flow analysis

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-F01 | Positive nominal test | true branch narrowed to intersection |
| TT-F02 | Negative nominal test | false-space/exclusion fact established |
| TT-F03 | Union positive test | matching members retained |
| TT-F04 | Union negative test | excluded members removed where provable |
| TT-F05 | Immutable local | refinement retained while identity remains stable |
| TT-F06 | Mutable local reassigned | stale refinement invalidated |
| TT-F07 | Mutable alias may write | affected refinement invalidated/restricted |
| TT-F08 | Opaque effect may mutate subject | affected refinement invalidated/restricted |
| TT-F09 | `and` RHS | positive facts from LHS available on RHS path |
| TT-F10 | `or` RHS | negative facts from LHS available on RHS path |
| TT-F11 | `not` | branch facts inverted soundly |
| TT-F12 | Impossible positive branch | unreachable only with proof |
| TT-F13 | Always-true test negative branch | unreachable only with proof |
| TT-F14 | Nested conditionals | refinement joins remain sound |
| TT-F15 | Loop back-edge mutation | no stale refinement across fixed point |

### 38.10 Authority and coherence

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-H01 | User-defined method named `is` | does not alter semantic `is` |
| TT-H02 | `Object.is` semantic facade | no runtime Method or reflective callable is created |
| TT-H03 | Ordinary call to user method named `is` | ordinary dispatch, no trusted refinement |
| TT-H04 | Legacy `is!` source | diagnostic |
| TT-H05 | `.class === C` | exact runtime class comparison only |
| TT-H06 | Reflection and ordinary `is` have complete evidence | identical membership answer |
| TT-H07 | Reflection says unavailable | ordinary `is` cannot invent success/false from the same missing evidence |
| TT-H08 | Equivalent descriptor objects for same semantic type | same answer independent of descriptor object identity |

### 38.11 Compiler, artifact, and optimization correctness

| ID | Scenario | Required result |
| --- | --- | --- |
| TT-X01 | Lowering receives certified static-true test | may omit runtime membership decision while preserving LHS evaluation |
| TT-X02 | Lowering receives certified static-false test | may omit runtime membership decision while preserving LHS evaluation |
| TT-X03 | Lowering receives runtime plan | implements that plan without reinterpreting source spelling |
| TT-X04 | Artifact round-trip of runtime-dependent generic test | same result as source compilation |
| TT-X05 | Artifact lacks required witness | artifact/executable rejected before unsound execution |
| TT-X06 | Cold versus incremental analysis | identical classification/refinement/diagnostics |
| TT-X07 | Optimization on/off | observationally equivalent result and effects |
| TT-X08 | Representation specialization/erasure change that preserves required evidence | no semantic result change |
| TT-X09 | Representation erases evidence required by accepted test | build/loading must fail or preserve alternative evidence; never silently weaken test |

---

## 39. Implementation boundary and conformance debt

This section is informative about implementation conformance; it does not weaken the normative rules above.

The source operator is exclusively compiler-owned. A compiler may use internal helper
functions or optimized runtime primitives to execute certified plans, but it may not define
the operator through selector dispatch or a runtime `Object.is` Method. The Object facade is
semantic declaration identity only, not an executable callable.

In particular, a conforming final implementation must ensure that:

1. the source operator resolves to compiler-owned semantic type-test authority;
2. ordinary overridable method dispatch cannot change the Boolean result;
3. the checker and runtime use the same membership meaning;
4. flow refinement is based on the certified semantic operation;
5. precise applied and exact-case tests do not degrade to class-only checks;
6. unsupported runtime evidence is rejected rather than interpreted as false.

No runtime `Object.is` or `Object.is!` Method is part of the final language contract. Any
remaining implementation entries are migration debt and cannot be observed through
dispatch, callable reflection, or artifacts.

---

## 40. Deferred decisions

Central `is` semantics are fully specified by this document. The following representation or syntax questions remain intentionally outside its ownership.

### 40.1 Exact-case source spelling

The semantic ability to test an exact-case proper type is normative. The user-visible source syntax denoting that exact-case type remains owned by the general type-syntax/exact-case specification.

This specification MUST NOT be interpreted as ratifying internal debug notation or pattern syntax as a type spelling.

### 40.2 Generic witness calling convention

The language permits runtime type witnesses where needed but does not prescribe whether an implementation uses hidden parameters, specialization, environment objects, descriptors, or another equivalent mechanism.

### 40.3 Runtime type-test IR/bytecode

The compiler must lower checker-certified semantics, but the specific IR node, bytecode opcode, VM helper, or runtime descriptor layout is implementation-owned.

### 40.4 Public type-difference syntax

Negative flow refinement uses semantic subtraction/remaining-space reasoning. This does not imply a public first-class type-difference operator.

---

## 41. Summary of normative semantics

A Telos type test is governed by the following sequence:

```text
1. Type the subject expression normally.
2. Resolve the RHS as a type form.
3. Require kind(RHS) == Type.
4. Use canonical semantic type relations and current flow facts.
5. If membership is proven, result is true.
6. Else if non-membership is proven, result is false.
7. Else construct a sound runtime membership plan from authoritative evidence.
8. If no sound plan exists, reject compilation.
9. On a trusted result, publish sound branch refinements.
10. Invalidate refinements when mutation/effects can falsify them.
```

The defining principle is:

> **`is` asks whether a runtime value belongs to a semantic Type. Runtime classes, descriptors, tags, witnesses, and structural metadata are implementation evidence for that relation; none of them independently defines it.**

This principle applies uniformly to nominal classes, applied generics, unions, intersections, symbolic parameters, exact algebraic cases, structural products, callables, `Any`, and `Never`.

---

## 42. Cross-reference checklist

A future implementation or specification review SHOULD verify consistency with at least:

- `docs/spec/next/typing/inference-and-annotations.md`
- `docs/spec/lang/reflection/runtime-typing.md`
- `docs/spec/lang/typing/type/type.reflection-pattern.md`
- `docs/spec/lang/typing/type/type.kind.md`
- `docs/spec/lang/typing/type/type.any.md`
- `docs/spec/lang/typing/type/type.never.md`
- `docs/spec/lang/typing/type/type.subtype.md`
- `docs/spec/lang/typing/type/type.inference-solver.md`
- `docs/spec/lang/typing/type/type.data.md`
- `docs/spec/lang/objects/enums.md`
- `docs/spec/lang/product/README.md`
- `docs/spec/lang/typing/type-level-domains.md`
- `docs/spec/lang/product/sums-and-variants.md`
- `docs/spec/lang/product/recognized-products.md`
- the exact-case/type-syntax specification when a source spelling is ratified
- the contextual-variant specification when adopted into the repository

Where a current compiler/runtime implementation disagrees with this specification, the discrepancy is an implementation-conformance requirement. The language semantics defined here MUST NOT be weakened merely to match legacy implementation behavior.
