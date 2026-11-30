# Telos — Type Inference and Annotation Requirements

> **Candidate only.** Relocated from the legacy corpus; not a ratification or implementation certification. Existing accepted owners take precedence.

**Status:** Draft normative language specification — proposed for adoption  
**Proposed repository path:** `docs/spec/next/typing/inference-and-annotations.md`  
**Semantic ownership:** source annotation requirements, bidirectional expression typing, inference boundaries, inference closure, missing-evidence behavior, and compilation acceptance rules  
**Scope:** source-level contracts for runtime values, callables, storage, and type/static declarations; not an independent type algebra or inference-solver implementation

## 1. Authority, scope, and interpretation

This specification defines when Telos source code **must** provide an explicit type or domain annotation, when the language **permits** type inference, and what evidence constitutes a completed typing judgment. It is a normative **proposed change** to the language contract, not a claim that every rule is currently enforced on `main`.

In this document, **MUST**, **MUST NOT**, **SHOULD**, and **MAY** express normative requirements. A *named callable* means a user-declared method, getter, subscript/index accessor, or other stable declaration-backed callable, except where a specific constructor, canonical setter, compiler-derived, or requirement-inheritance rule applies. A *contract* is the source-authored or semantically derived type/domain against which an independently checked declaration is validated. A *completed type* includes proper symbolic types whose parameters and projections have legitimate stable semantic ownership; it does not require a concrete runtime class.

### 1.1 Related normative authority

This file extends, rather than replaces, the existing specifications:

- [Inference and solver laws](../../lang/typing/type/type.inference-solver.md): proof soundness, constraints, kind preservation, and underconstrained inference.
- [Type and static domains](../../lang/typing/type-level-domains.md): proper types, kinded/static domains, generic arguments, symbolic terms, and the existing default result domain for ordinary `type` declarations.
- [Kinds](../../lang/typing/type/type.kind.md), [Any](../../lang/typing/type/type.any.md), and [Never](../../lang/typing/type/type.never.md): well-kindedness and semantic top/bottom laws.
- [Arguments and parameters](../../lang/callables/arguments.md): selector and argument shape, rest lanes, and closure syntax.
- [Closed sums](../../lang/objects/enums.md) and [data objects](../../lang/product/README.md): declaration-derived products, variant constructors, and specialized case semantics.
- [Runtime reflection](../../lang/reflection/runtime-typing.md): observable type metadata and runtime reflection authority; runtime type tests are specified separately.

A rule about kind formation, subtype semantics, static domains, permitted syntax, variance, constructor identity, or dynamic operations remains owned by the relevant linked specification. This document governs whether the resulting contract must appear at the source site and what constitutes sufficient inference evidence. If adopting a rule requires revising another normative specification, those edits MUST be made together rather than allowing contradictory language contracts.

### 1.2 Fundamental language rule

**Telos is statically typed and inference-first.** Every expression that contributes to successfully certified executable code MUST have a valid typing judgment. The compiler MUST establish all safety-critical relations needed to accept and lower that expression. Local inference is preferred where adequate evidence exists; annotation omission is not a request for dynamic typing.

The central separation is:

1. **Named declaration boundary:** the author or a specified declaration-derived mechanism provides the independent contract.
2. **Implementation boundary:** the checker synthesizes and checks expressions against the established contract.
3. **Publication boundary:** the compiler publishes only stable, well-formed, appropriately certified semantic contracts to a valid interface or executable artifact.

A missing annotation and an unresolved inference variable are different defects. A rule that *requires* a source annotation MUST reject its absence even if body inference could guess a type. A site where inference is *permitted* MUST report an inference failure only if its actual constraints cannot establish a valid solution.

## 2. Terms and distinct semantic categories

| Term | Meaning | May appear in a certified static contract? |
| --- | --- | --- |
| **Known semantic type** | A formed and well-kinded type, with appropriate evidence | Yes |
| **Rigid type parameter** | A scoped, declared generic parameter such as `T: Type` | Yes, symbolically |
| **Associated/projection type** | A well-formed symbolic projection whose owner and obligations remain valid | Yes, subject to projection rules |
| **Inference metavariable** | A temporary query-owned unknown, written here as `α` | No, if unresolved |
| **Unknown knowledge** | Checker has not established the necessary type proposition | No, where that knowledge is required for certification |
| **`Any`** | Actual semantic top proper type | Yes |
| **`Never`** | Actual empty bottom proper type | Yes, only when semantically justified |
| **`Dynamic`** | Explicit, separately specified dynamic boundary | Yes, only where dynamic semantics are authorized |
| **Unavailable reflection fact** | Runtime metadata/query cannot provide a fact | Not itself a static typing judgment |

In particular:

```text
unresolved(α)  does not imply  α = Any
unresolved(α)  does not imply  α = Never
failed inference does not imply Dynamic
```

Static imprecision does not imply epistemic ignorance. A variable of declared type `Any`, `Animal`, or `String | Int` is well typed even if the compiler cannot predict its concrete runtime class or exact current case. Likewise, `List<T>` can be fully typed when `T` is a declared rigid parameter.

## 3. Mandatory annotation matrix

The rules below define the **source-language requirement**, not merely whether the current AST represents an annotation as optional.

### 3.1 Runtime bindings, module values, and storage

| Source declaration | Annotation policy | Normative rule |
| --- | --- | --- |
| Local immutable `let` with initializer | **Optional** | Infer from the initializer and any explicit expected contract. |
| Local mutable `let mut` with initializer | **Optional** | Infer one persistent binding type; subsequent writes are checked against it. |
| Local mutable binding without initializer | **Required** | A proper type contract MUST be declared; definite initialization remains separate. |
| Local immutable `let` without initializer | **Not permitted** | An annotation does not eliminate the language's initialization requirement for an immutable binding. |
| Local `const` | **Optional** | Infer from its static initializer and phase-specific domain constraints; `const` requires an initializer. |
| Local irrefutable destructuring | **Optional** | Infer bound components from the typed subject and structural/pattern contracts. |
| Pattern and `match` arm binding | **Derived** | Infer from the scrutinee, pattern, and proven refinements. |
| Private module-level `let`, `let mut`, or `const` | **Optional when initialized** | Infer within the defining module; uninitialized mutable bindings require explicit types. |
| Public/exported module-level runtime value or constant | **Required** | The published value MUST have a source-declared type/domain contract, unless its declaration category itself canonically derives that contract. |
| Instance field | **Required** | Explicit proper type, even when a default initializer exists. |
| Class-side/static field | **Required** | Same as instance storage. |
| Compiler-generated storage or declaration-derived data component | **Derived** | May omit a separately repeated type only when the originating declaration already determines the complete contract. |

**Storage and layout rule.** A declared field type is an independent storage contract. A field initializer is checked against it; it MUST NOT redefine the type of storage. This distinction applies even to private fields and fields whose defaults appear to have a unique type.

**Module export rule.** A plain exported value does not become a stable declaration contract merely because the current initializer infers a type. Public type, static, and algebraic declarations whose semantic forms are already fixed by their declaration grammar are *derived contracts*, not ordinary exported-value exceptions. The exact export/visibility spelling remains owned by the module specification.

**Initialization rule.** A type annotation on an uninitialized mutable binding makes its type known, not its value initialized. Reads before definite assignment remain invalid.

Illustrative Telos:

```telos
let count = 42
let mut total = 0
let mut pending: Int
pending = 5

class Counter {
  mut _value: Int = 0    // valid field contract
  // mut _other = 0      // error: field annotation missing
}
```

The inferred `total: Int` is a **persistent binding contract**. Later assignments MUST satisfy it; later writes MUST NOT retroactively widen its type into a union or silently replace it with `Any`.

### 3.2 Named runtime callables

| Source callable | Parameter contract | Result contract | Exception/derivation |
| --- | --- | --- | --- |
| Ordinary named instance method | **Required** | **Required** | None merely because body evidence exists. |
| Named class-side/static method | **Required** | **Required** | Same as instance methods. |
| Module function (`fn`) | **Required** | **Required** | Same as instance methods; `const` does not relax signature requirements. |
| Private named method | **Required** | **Required** | Visibility does not relax signature requirements. |
| Named recursive/mutually recursive method | **Required** | **Required** | Signature formed before body checking. |
| Getter with no ordinary parameters | N/A | **Required** | May inherit a uniquely identified requirement contract. |
| Ordinary setter | **Required** for its assigned value | **Derived `Unit`** for the canonical setter contract | Value type may be inherited from a uniquely identified storage/requirement contract. |
| Index/subscript getter | **Required** | **Required** | Unless all components are uniquely inherited from a pre-existing contract. |
| Index/subscript setter | **Required**, subject to derived contracts | **Derived if specified by canonical setter semantics** | Do not invent a return type from body analysis. |
| User-declared constructor | **Required** for user-authored parameters | **Derived constructed instance type** | Constructor result preserves the owner specialization. |
| Trait requirement callable | **Required** | **Required** | This is the contract to be implemented. |
| Explicit implementation of an identified trait requirement | **May inherit** complete parameter types | **May inherit** result type | Omission allowed only when a unique requirement match is semantically established. |
| Native/foreign/external callable | **Required** | **Required** | Trusted imported manifest signatures count as explicit externally supplied contracts. |
| Compiler-generated accessor/constructor | **Derived** | **Derived** | Generation rule is the source of authority. |
| Anonymous closure | **Inferred from context or annotated** | **Inferred from body/context** | Missing context can require local parameter annotations. |

Named runtime callables MUST have a closed signature before their bodies are accepted. The compiler MUST NOT deduce the declared type of a named method from a set of callers, the return expressions in its body, or the type of a similarly named method elsewhere.

For an ordinary named callable, an omitted return annotation is **not** shorthand for `Unit` and **not** a request for body-result inference. A callable that returns `Unit` MUST say `-> Unit`, except where a canonical declaration-derived rule, such as the setter result, already supplies it.

```telos
class Calculator {
  add(_ left: Int, _ right: Int) -> Int {
    left + right
  }

  reset -> Unit {
    ()
  }
}
```

A default parameter initializer does not replace the requirement for its declared parameter type. Fixed positional and labeled parameters follow the same rule. A bound rest parameter MUST have an explicit appropriate element or lane contract unless another specified callable contract supplies it. A **discarded** rest parameter such as `*_`, `**_`, or `***_` carries no user-accessible binding and follows the existing [arguments and parameters](../../lang/callables/arguments.md) discarding rule; it is not an opportunity to synthesize an unbounded `Any` input contract.

The setter-specific assigned-value parameter remains distinguished from an ordinary callable selector slot by the argument-shape specification. Derived setter contracts MUST not alter selector identity or dispatch matching.

### 3.3 Trait and inherited contracts

A declaration that explicitly implements a **uniquely resolved** requirement MAY omit type annotations that are supplied completely by that requirement. The checker MUST instantiate the requirement in the implementation's generic/receiver context and verify the body under the instantiated signature.

This exception does **not** apply to a same-named unrelated method, an ambiguous requirement, or an implementation for which the required parameter/result type remains unresolved. A source-authored annotation, if present, MUST be checked for compatibility with the inherited contract; it MUST NOT silently replace the requirement.

### 3.4 Anonymous functions and closures

An anonymous callable has no independently published named declaration signature. It MAY infer parameter types from an expected callable type and MAY infer its result from its body, subject to ordinary type constraints. If contextual typing does not provide sufficient information to establish a required parameter type, the programmer MUST annotate the relevant parameter or supply an expected callable type.

Using an anonymous closure as the initializer of a local binding does **not** make the closure a named callable. Existing closure grammar, capture semantics, and rest restrictions remain owned by [arguments and parameters](../../lang/callables/arguments.md).

Illustrative:

```telos
let double: (Int) -> Int = |x| { x * 2 }
```

The expected callable type determines `x: Int`; the closure body must satisfy the `Int` result. The exact callable type spelling follows the type-annotation grammar.

### 3.5 Generic parameters and type/static declarations

Runtime generic callables MUST explicitly declare their type/static parameters and their parameter/result contracts using well-kinded type-level terms. Concrete type arguments at call sites MAY be inferred where sufficient constraints exist.

Named **type/static declarations** follow the established [type-level and static domains](../../lang/typing/type-level-domains.md) contract rather than blindly importing runtime callable return syntax:

- Their static/generic parameter domains MUST be well formed and declared according to their grammar.
- Their result domain MUST be determined either explicitly or by a normative declaration-category default.
- **Existing exception:** an ordinary `type` definition whose result domain is omitted defaults to `Type`, as the type-level-domain specification already requires. An explicit non-`Type` result domain is required when that is the intended result.
- No inference may replace an unsatisfied kind or domain obligation with `Any`, `Dynamic`, or a guessed proper type.

For example:

```telos
type IsSubtype<A: Type, B: Type>: Bool = ...
type Alias<T: Type> = List<T>   // ordinary `type` result domain defaults to Type
```

The notation in this subsection is illustrative; complete syntax is owned by the type-level specification. This subsection does **not** amend that specification's existing `Type` default.

## 4. The inference boundary model

### 4.1 Independently checked signatures

Signature formation and body checking MUST be distinct logical operations:

```text
source declaration / uniquely inherited requirement
  -> canonical, durable signature
  -> independently checked body
  -> verified result/effect/exit evidence
  -> certified publication
```

For named callables, body inference may establish the type of each return expression and assist diagnostics, but MUST NOT substitute for a missing mandatory return contract. A caller's argument or expected result may instantiate a generic signature; it MUST NOT define or revise that signature.

**Independent interface invariant:** the type of a call to `f` follows the independently established signature of `f` and its legitimate generic instantiation, not the transitive graph of uses of `f`.

### 4.2 Boundary matrix

| Boundary | Inference permitted | Inference prohibited |
| --- | --- | --- |
| Local initialized binding | Initializer synthesis and contextual checking | Unspecified top/dynamic fallback |
| Mutable assignment | Check assignment against persistent contract; refine current flow facts | Retype persistent binding from subsequent writes |
| Named callable declaration | Resolve and form written/derived generic signature | Infer declared input/output types from body/callers |
| Callable body | Infer local expressions; check exits against declared return | Convert a failed return proof into a satisfied contract |
| Generic call site | Solve declared type/static parameters from arguments and expected result | Invent unsound or unconstrained specializations |
| Anonymous closure | Contextual parameter typing and body result inference | Guess unsupported parameter types |
| Trait implementation | Specialize and inherit identified requirement contract | Equate unrelated same-named members |
| Recursive declaration | Check against preformed signatures | Use an unseeded circular result as if solved |
| Public interface publication | Canonical/symbolic durable contracts and evidence | Publish unresolved query-local inference variables |
| Contextual variant | Discover within independently supplied sum owner(s) | Global lookup of matching case names |
| Pattern and `match` | Derive binding types and refinements from scrutinee | Invent a new scrutinee owner/domain |
| Reflection/type test | Use formed types and authorized runtime evidence | Repair a failed static typing judgment by runtime guessing |

### 4.3 Bidirectional typing

The checker MUST support the distinction between **synthesis** and **checking** judgments:

```text
Γ ⊢ e ⇒ T     synthesize a type for e
Γ ⊢ e ⇐ T     check e against expected type T
```

An explicit binding annotation, callable result contract, candidate-specific parameter contract, contextual sum owner, or other established expectation MAY propagate into subexpressions. The checker MUST preserve expected-type provenance and must not weaken a proven contradiction merely because an alternate inference path exists.

**Checking is not assertion.** For `let x: B = e`, the compiler MUST establish that the synthesized or contextually checked value satisfies the declared type B under the applicable acceptance/subtyping relation. Supplying `B` cannot force an unrelated invalid expression to have type `B`.

### 4.4 Named-callable recursion

Direct or mutual recursion is allowed under independently established signatures. If inference of a permitted anonymous/derived expression truly requires a recursive fixpoint with no legitimate seed, the compiler MUST diagnose the unresolved dependency cycle. It MUST NOT represent the cycle as a valid `Unit`, `Never`, `Dynamic`, or arbitrary inferred result.

The checker SHOULD report the smallest useful owner dependency cycle; it MUST distinguish a genuine semantic cycle from a transient ordering/staging artifact of incremental analysis. A missing mandatory named-callable result is diagnosed directly, without first attempting an unconstrained whole-body fixpoint.

### 4.5 Contextual algebraic constructors

Bare closed-sum variant names and calls MAY resolve using an independently established expected sum type. This includes local annotations, callable return contracts, assignment targets, callable argument contracts, and pattern scrutinees. Inference MUST NOT globally enumerate declarations by variant spelling. Ordinary lexical and imported name resolution retains precedence for expressions.

```telos
data Option<T> {
  Some(_ value: T)
  None
}

let x: Option<Int> = Some(42)   // context supplies Option<Int>
let y = Option<Int>::Some(42)   // explicit owner supplies Option<Int>
let z = Some(42)                // prelude case name: elaborates as Option::Some(42)
// let w = Ok(42)              // no owner evidence: not globally guessed
```

`Some` and `None` are prelude case names of `Option` ([name resolution §29.1](../../lang/typing/name-resolution.md#291-prelude-case-names)). With no lexical, imported, receiver, or contextual-owner binding of that spelling, they elaborate exactly as `Option::Some` / `Option::None`. Generic arguments are still solved as for the qualified form, so an unannotated `let n = None` is underconstrained. No other case spelling is resolved without owner evidence.

Owner discovery and generic parameter solution are distinct obligations. `Option<_>` may establish the owner even if a payload-less `None` leaves a generic argument underconstrained. A union expected type may contain multiple candidate owners; only uniquely viable candidates may be selected. The complete resolution, lexical shadowing, and ambiguity rules belong in the contextual-variants specification.

### 4.6 Flow-sensitive typing and mutation

A binding has a **persistent type contract** and may have a more precise **current flow fact**. Branch conditions, successful type tests, GADT pattern matches, and control-flow analysis MAY refine the latter but MUST NOT rewrite the former.

All refinements require sound provenance and MUST be invalidated after writes, captures, aliasing, or effects that may make the established fact false. Inference and flow must not conflate **the current runtime class** with a value's **semantic type**, and must not mistake lack of proof for an empty intersection.

## 5. Inference constraints, defaulting, and closure

### 5.1 Solver-local variables

The compiler MAY create query-local metavariables (here `α`, `β`, …) while solving type, static argument, and row/pack constraints. These identities MUST NOT escape into certified declaration contracts, exported interface metadata, or executable lowering as unresolved placeholders.

A source annotation such as `List<_>` is a **partial annotation**. At an inference-permitted site, its holes MAY be solved from an actual expected type, initializer, or other valid constraint. A partial annotation with unsolved holes MUST fail at the applicable closure boundary. A required named/public/storage annotation MUST be **complete at declaration-signature formation**: holes may be accepted only if they are fully and independently determined from that declaration's own contract (for example, an already resolved inherited requirement), not from downstream implementation or usage.

### 5.2 Soundness and inference outcomes

The solver MUST preserve at least these semantically distinct outcomes:

| Outcome | Meaning | Closure disposition |
| --- | --- | --- |
| Solved | Satisfying, appropriately supported result established | May accept |
| Underconstrained | Necessary variable lacks determining evidence | Error when required to close |
| Conflicting | Constraints cannot be simultaneously satisfied | Error |
| Ambiguous | More than one inequivalent viable interpretation | Error at required selection |
| Blocked/unknown relation | Solver cannot yet establish a required proposition | Must not become proof; retry or fail certification |
| Dynamic boundary | Explicit dynamic operation requires specified check/obligation | Handle only by authorized dynamic rules |
| Cancelled | Analysis interrupted | Incomplete analysis, not successful compilation |
| Budget exceeded | Required proof exhausted resources | Incomplete/failed certification, not arbitrary success |
| Internal failure | Compiler invariant violated | Compiler incident, not a language-level typing success |

The absence of a proof is not a disproof. In an open, symbolic, or unsupported relation fragment, the compiler MUST NOT use `Unknown` as evidence that types are disjoint, equal, assignable, or runtime-testable.

### 5.3 Defaulting is a separate language rule

The compiler MUST NOT choose a concrete type for an underconstrained metavariable without an authorized **defaulting rule**. The canonical numeric-literal defaults and empty-collection defaults remain owned by their literal/collection specifications and the existing inference-solver's explicitly deferred defaulting work. This document does not arbitrarily settle them.

For example, an unconstrained empty collection may require an expected type, especially for mutable/invariant storage. `List<Never>` may be a principled type for some covariant immutable empty collections, but MUST NOT be selected as a blanket fallback. No missing inference evidence may be resolved by choosing `Any`, `Never`, or `Dynamic` purely to continue compilation.

Defaulting rules MUST be deterministic, kind-correct, respect mutability/variance, and publish supported evidence for the chosen type. They SHOULD state whether an inferred result is a principal type, contextual choice, or explicit language default.

### 5.4 Generalization and polymorphism

Generic polymorphism at named callable boundaries is explicit through declared type/static parameters. The compiler MUST NOT infer new universally quantified parameters for named signatures solely from implementation or call-site use.

This specification does not introduce unrestricted Hindley–Milner let-generalization. Local generic values, higher-rank types, closure capture polymorphism, and existential opening remain governed by their respective established specifications; missing policies in those domains MUST NOT be filled by implicitly generalizing every inferred local type.

### 5.5 Persistent bindings and later writes

A mutable binding whose type is inferred from its initializer gains a stable type. Later writes MUST be checked against it. The compiler MUST NOT retrospectively create a union of all assigned types unless another *explicitly specified* inference form defines such a result.

```telos
let mut value = 10            // type Int
// value = "text"            // invalid: String is not accepted by Int
let mut flexible: Int | String = 10
flexible = "text"             // valid when the union contract accepts it
```

This rule does not forbid a binding of declared type `Animal` from holding different runtime subclasses. It forbids unannounced contract mutation during inference.

## 6. Callable verification and normal-return rules

1. The compiler MUST check every **normal return path** against the declared result contract of a named callable.
2. Explicit returns, implicit final-expression results, and body fallthrough MUST be interpreted by the language's existing callable/block-return semantics; if ordinary fallthrough yields `Unit`, it MUST satisfy the declared result type.
3. A missing declared result on an ordinary named callable is a **signature-formation error**, not a prompt to guess a result from observed `return` expressions.
4. Declared `-> Unit` is explicit for ordinary named callables; canonical setter/generated rules may derive it without redundant syntax.
5. A declared `-> Never` is valid only if normal-return semantics justify it; it MUST NOT be used as an inference-error sentinel or treated as a termination proof.
6. An annotation is a required contract, not evidence that an incompatible body is correct. The compiler MUST certify compatibility before valid executable publication.
7. Explicit `Dynamic` and native contracts require their independently specified validation/trust obligations; they do not bypass mandatory annotation locations by virtue of being dynamic.

```telos
class Example {
  compute(_ n: Int) -> Int {
    if n > 0 { return n }
    // This path must be checked against Int, including its fallthrough behavior.
  }
}
```

Effects, raises, termination, and nonlocal control-flow claims remain separate evidence dimensions. A complete return type by itself does not certify them.

## 7. Certification and publication boundaries

The system MUST distinguish partially analyzed products from certified, executable products:

| Product/state | May retain unresolved knowledge? | Required behavior |
| --- | --- | --- |
| AST/parser result | Yes | Preserve source syntax and ranges |
| IDE/LSP semantic snapshot | Yes | Retain reasons/provenance and recovery facts |
| Active inference context | Yes | Keep metavariables query-owned |
| Provisional declaration or callable product | Yes | Mark unvalidated/incomplete, not a certified external contract |
| Certified module/package interface | **No unresolved required contract** | Stable, well-kinded semantic identities; properly modeled explicit dynamic boundaries |
| Successfully certified executable artifact | **No unresolved safety-critical obligation** | All operations have valid typing and lowering evidence |
| Runtime reflection metadata | Optional facts may be unavailable | Never claim unavailable facts are established or disproved |

A compiler may store explicit `Unknown`, `Blocked`, `Unavailable`, or other partial evidence in debug/presentation metadata without thereby certifying the corresponding operation. A *valid package or executable* MUST NOT depend on an unresolved required contract merely because an intermediate snapshot is structurally serializable.

**Canonical contract invariants:**

- Public signatures and field contracts MUST be independent of body-local `InferVarId`/row solver identities and source-display spellings.
- A well-scoped rigid type parameter or symbolic associated type MAY appear in a complete published signature.
- A source annotation must be checked or legitimately inherited/derived before it is considered a certified contract.
- Caller expectations MUST NOT be fed backward into the published provider declaration contract.
- A body-only edit that preserves the authoritative signature MUST NOT change interface type identity solely through return-expression inference.
- Changing a declared public signature MUST invalidate the actual semantic dependents that consume it.
- Diagnostic-only or presentation-only changes SHOULD NOT change canonical signature identity.

This specification does not mandate a particular serialization format, hashing implementation, or incremental dependency graph. It mandates the resulting semantic separation.

## 8. Diagnostics

### 8.1 General diagnostic principles

A diagnostic MUST identify the earliest sound owning cause: **missing required annotation**, **underconstrained but optional inference**, **contradictory type relation**, **ambiguous selection**, **uninitialized read**, **kind error**, or **blocked/failed certification**. The checker MUST NOT relabel a missing mandated signature as generic underconstraint, and MUST NOT report blocked knowledge as if a relation were refuted.

The compiler SHOULD render:

1. A primary source span on the responsible declaration, annotation, or expression.
2. Expected contract and inferred/proven type, where applicable.
3. The concrete relation or constraints that fail, including kinds and substitutions where useful.
4. The declaration or callsite supplying contextual expectations.
5. A smallest actionable annotation or code correction, if sound.
6. One primary root-cause diagnostic with dependent failures linked or suppressed to avoid misleading duplicates.

Diagnostics MUST preserve enough evidence to distinguish a compiler analysis limitation from a user-type error. A budget limit, cancellation, or internal failure is not a type mismatch. A failed or missing proof is not automatically a false proposition.

### 8.2 Proposed diagnostic categories

The identifiers below are **specification-level proposed categories**, not an instruction to replace existing repository `DiagnosticCode` identities when an adequate code already exists.

| Proposed code | Condition | Correct interpretation |
| --- | --- | --- |
| `STYP-001` | Named callable parameter annotation missing | Required contract absent; do not infer from body/callers |
| `STYP-002` | Named callable return annotation missing | Required result contract absent |
| `STYP-003` | Declared field type missing | Storage contract absent |
| `STYP-004` | Exported plain value lacks explicit contract | Public API contract absent |
| `STYP-005` | Uninitialized mutable binding lacks type | No initial type evidence |
| `STYP-006` | Inference variable underconstrained at closure | Optional inference attempted but insufficient |
| `STYP-007` | Generic/type inference constraints inconsistent | Established contradictory obligations |
| `STYP-008` | Multiple viable inequivalent inference results | Candidate ambiguity, not missing name by default |
| `STYP-009` | Binding initializer/assignment incompatible | Concrete failed acceptance relation |
| `STYP-010` | Callable normal return incompatible | Declared result contract violated |
| `STYP-011` | Required type evidence unavailable | Cannot certify; must identify reason |
| `STYP-012` | Unseeded recursive inference dependency | Real unresolved cycle in an inference-permitted context |
| `STYP-013` | Ill-kinded or invalid annotation | Type/domain formation error |
| `STYP-014` | Read before definite initialization | Value-state error independent of type |
| `STYP-015` | Required solver/proof/certification blocked | Not a false subtype relation |
| `STYP-016` | Unauthorized or unmet dynamic-boundary obligation | Explicit dynamic semantics must be followed |
| `STYP-017` | Conflicting inherited/derived signatures | No unique trustworthy callable contract |

Contextual-variant ambiguity/missing-owner diagnostics should use the contextual-variants diagnostic family while sharing the general source-evidence presentation requirements above.

### 8.3 Illustrative source diagnostics

**Required parameter type:**

```text
error[STYP-001]: parameter `value` requires a type annotation
  --> example.telos:2:15
   |
 2 |   process(_ value) -> Int {
   |             ^^^^^ named callable parameter has no type contract
   |
   = callable signatures are checked independently of bodies and callers
   help: write `_ value: Int` or another valid declared type
```

**Required return type:**

```text
error[STYP-002]: named callable `double` requires a result annotation
  --> example.telos:1:1
   |
 1 | double(_ n: Int) {
   | ^^^^^^ missing declaration result contract
   |
   help: add `-> Int` before the body
   note: a return type is required even if the body uniquely infers Int
```

**Underconstrained local inference** (only if the collection specification provides no applicable empty-literal default):

```text
error[STYP-006]: cannot determine the element type of `values`
  --> example.telos:1:14
   |
 1 | let values = []
   |              ^^ no element or expected-type evidence
   |
   = candidate shape: List<T>
   = unresolved parameter: T
   help: write `let values: List<Int> = []`
```

**Return-contract violation:**

```text
error[STYP-010]: callable result is incompatible with its declared type
  --> example.telos:3:5
   |
   = declared result: String
   = inferred normal result: Int
   = required: Int <: String
   = relation: disproven
```

**Real recursive dependency:**

```text
error[STYP-012]: recursive inference has no independent result constraint
   = expression A requires the result of B
   = expression B requires the result of A
   = neither inference-permitted expression has a determining type
   help: supply a type at the recursive inference boundary
```

Messages and graphical styling SHOULD reuse Telos's existing diagnostics/traceback design, but need not render every category in an identical layout. The diagnostic hierarchy and authoritative proof status must remain accurate.

## 9. Required conformance cases

A compiler implementation of this specification MUST provide targeted tests with at least the following outcomes:

| ID | Source situation | Required outcome |
| --- | --- | --- |
| IA-01 | Initialized immutable local without annotation | Accept with inferred type |
| IA-02 | Initialized mutable local without annotation | Infer persistent binding type |
| IA-03 | Later write incompatible with inferred mutable type | Reject, no retroactive widening |
| IA-04 | Mutable local without initializer and type | Missing-type error |
| IA-05 | Mutable local with type but read before assignment | Definite-initialization error |
| IA-06 | Immutable local without initializer | Reject regardless of annotation |
| IA-07 | Structurally destructured local | Infer components from subject |
| IA-08 | Field with type and default | Verify initializer against storage contract |
| IA-09 | Field with default but no annotation | Missing-field-type error |
| IA-10 | Ordinary named method with untyped fixed parameter | Missing-parameter-type error |
| IA-11 | Ordinary named method with untyped result | Missing-return-type error |
| IA-12 | Ordinary named method with explicit `-> Unit` | Accept if normal exits compatible |
| IA-13 | Ordinary named method without `-> Unit` | Missing-result error even if body falls through |
| IA-14 | Constructor with typed params, no redundant result | Derived correctly specialized instance result |
| IA-15 | Canonical setter derived `Unit` and inherited field type | Accept only if derivation unique and valid |
| IA-16 | Explicit implementation with unique inherited requirement | Allow omission; instantiate and verify requirement |
| IA-17 | Same-named unrelated member without annotation | Reject; no accidental inheritance |
| IA-18 | Native callable with missing signature component | Reject unless explicit imported native contract supplies it |
| IA-19 | Exported plain module value lacking contract | Reject |
| IA-20 | Private initialized module binding lacking annotation | Infer |
| IA-21 | Generic named method with rigid `T: Type` | Publish valid symbolic signature |
| IA-22 | Generic call whose constraints solve T | Accept specialized result |
| IA-23 | Generic call whose required T stays unconstrained | Underconstrained error |
| IA-24 | Underconstrained inferred literal with no authorized default | Reject; no Any/Never/Dynamic fallback |
| IA-25 | Contextually typed closure parameters | Infer correctly |
| IA-26 | Uncontextualized closure parameter with no determining evidence | Require annotation or expectation |
| IA-27 | Recursive named callables with explicit contracts | Form signatures independently; type-check bodies |
| IA-28 | Unseeded inference-allowed recursive cycle | Diagnose cycle rather than publish Unknown |
| IA-29 | Binding annotation mismatches initializer | Reject with required semantic relation |
| IA-30 | `Option<Int>`-expected bare `Some(1)` | Accept within expected owner |
| IA-31 | Bare `Some(1)` with no lexical binding/owner | Prelude case: elaborate as `Option::Some(1)`; bare `Ok(1)` still rejected |
| IA-32 | Expected union has multiple viable `Ok` variants | Contextual ambiguity diagnostic |
| IA-33 | `List<T>` with valid rigid `T` | Complete symbolic type, not unknown |
| IA-34 | Explicit `Any` and `Never` valid uses | Preserve their actual semantic meanings |
| IA-35 | Failed inference represented as `Unknown` | Never certify by converting to Any/Never/Dynamic |
| IA-36 | Incomplete IDE analysis | Preserve provenance/reasons; do not claim executable success |
| IA-37 | Certified interface | No unresolved query-local metavariable in required contract |
| IA-38 | Body-only edit with unchanged explicit signature | Interface semantic identity remains unchanged |
| IA-39 | `type Alias<T: Type> = ...` without result domain | Preserve established default result domain `Type` |
| IA-40 | Type-level definition with non-Type result domain | Preserve explicit proper domain such as `Bool` |
| IA-41 | Failed required proof due to budget/cancellation | No valid executable certification |
| IA-42 | Explicit dynamic boundary | Only accepted with language-defined dynamic obligations |

Tests SHOULD be divided into declaration signature checking, statement/expression inference, generic/type-level domains, module-interface publication, and incremental interface identity. They SHOULD test invalid source and expected diagnostic provenance rather than simply asserting a generic failure.

## 10. Ownership, migration, and implementation obligations

This document declares language behavior; it does not prescribe Rust type layouts or specific pass organization. A conforming implementation SHOULD reuse the existing semantic architecture rather than create a second type checker:

- `telos-ast/src/ast.rs`: retains optional parsed annotation syntax and source ranges; syntax optionality is not semantic permission to omit a required contract.
- `telos-semantic/src/checker/declaration_signature.rs`: currently builds missing parameter/return/field facts as unknown; enforce mandatory signature/field contracts and valid compiler-derived exceptions here or at the authoritative declaration-validation boundary.
- `telos-semantic/src/checker/statement.rs`: contextual initializer checking, inference-hole closure, persistent contracts, and definite initialization.
- `telos-semantic/src/checker/expression.rs`: bidirectional expression checks, generic application, contextual variants, and flow-sensitive typing.
- `telos-semantic/src/checker/inference.rs`: constraint satisfaction, underconstrained/conflicting/ambiguous/blocking outcomes; no fabricated defaults.
- `telos-semantic/src/types/evidence.rs`: preserve known/unknown/dynamic and causal status distinctions.
- `telos-semantic/src/signature.rs`: declaration-owned result, body verification, and durable published signature semantics; ordinary named-callable body-derived results are not substitutes for required annotations.
- Semantic snapshot, artifact/interface export, compiler and lowering: accept only certified contracts when the product is declared executable or externally valid.

Relevant current source implementation facts, at the time of this draft, include `DeclaredTypeFact::unknown(missing)` for omitted fixed-parameter annotations, explicit `UnknownReason::UnannotatedDeclaration` for missing field/return facts, separate `declared_return` and `inferred_return` in `CallableSemanticSignature`, and `TypeKnowledge::{Known,Unknown,Dynamic}`. These structures are compatible with the proposed policy, but source acceptance and public signature publication need to be aligned with it. The historical fact that an analyzer can represent an unknown is not permission to certify unknown executable types.

Documentation adoption MUST reconcile the callable, module, field, generic/type-static, and diagnostics specifications. In particular, do not accidentally repeal the existing `type` default result domain or data-derived constructor contracts.

## 11. Out of scope and intentionally unsettled questions

The following are **not** decided by this specification and MUST NOT be implicitly decided by implementation shortcuts:

1. Exact numeric literal default types and polymorphic literal policy.
2. Empty immutable/mutable collection principal types, defaults, and variance-dependent choices.
3. General overload ranking, except that candidate-specific expectations must remain isolated and sound.
4. Higher-rank and existential inference outside already ratified fragments.
5. A general recursive type-inference fixpoint algorithm; real unseeded cycles must still fail at a mandatory boundary.
6. Complete reflective/runtime membership and `is` operator semantics, handled by a separate type-tests specification.
7. Full bare contextual variant owner resolution, handled by the contextual-variants specification.
8. Concrete Rust API, bytecode opcode, type-metadata layout, or artifact schema migration.
9. The language-wide policy for inferred or explicitly declared effects and raises beyond the already declared callable contracts.
10. The complete source grammar of exported annotations, whose concrete spelling remains owned by the module and static-domain syntax specifications.

These deferrals do not weaken the invariants in this document. If an unsupported inference feature becomes necessary for accepting a particular source program, the compiler must issue an accurate incomplete/unsupported/underconstrained diagnostic instead of a successful but unsound inference result.

## 12. Summary of normative rules

**IA-N01 — Boundary:** independently named runtime callables have explicit parameter and result contracts unless a specifically authorized declaration-derived or uniquely inherited rule supplies them.  
**IA-N02 — Storage:** class and instance fields declare complete proper types, regardless of their initializers.  
**IA-N03 — Exports:** ordinary exported module values declare stable contracts; private initialized bindings may infer.  
**IA-N04 — Locals:** initialized local variables and destructuring bindings may infer; uninitialized mutable bindings require types and definite assignment.  
**IA-N05 — Closure:** anonymous callable types may be inferred from context and body, but unsolved parameters must be annotated or constrained.  
**IA-N06 — Generics:** rigid generic/static parameters are legitimate symbolic entities; query-local unresolved metavariables are not durable types.  
**IA-N07 — No fabrication:** failed inference never manufactures `Any`, `Never`, or `Dynamic`.  
**IA-N08 — Contract authority:** declaration contracts are checked against bodies, not inferred from callers or implementation observations.  
**IA-N09 — Flow:** mutable bindings retain a persistent type; temporary refinements require sound evidence and invalidation.  
**IA-N10 — Closure:** a successfully certified interface/executable must have completed, valid required type evidence; incomplete IDE products may retain structured uncertainty.  
**IA-N11 — Diagnostic distinction:** missing mandated annotation, ambiguous/underconstrained inference, contradicted relation, and blocked proof are separately identified.  
**IA-N12 — Existing type-level semantics:** ordinary `type` declarations continue to default an omitted result domain to `Type` under the existing specification; this is not ordinary runtime callable return inference.

**Canonical design maxim:** *Telos infers implementation-local types; it requires independently checkable contracts for named behavior, declared storage, and exported values.*
