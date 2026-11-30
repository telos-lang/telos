# Name Resolution and Binding Authority

> **Migration scope:** existing semantic contract retained; not a fresh implementation certification. Newer accepted product, callable, type-form, reflection and diagnostic owners take precedence where their contracts overlap.

**Status:** Normative  
**Semantic ownership:** source-name denotation, lexical and module binding lookup, binding shadowing and collision behavior, implicit-receiver fallback for unresolved ordinary bare names, unresolved-name states, and final name-resolution certification  
**Related decisions:** [TDR-0054](../../../decisions/accepted/0054-class-declarations-join-the-binding-namespace.md), [TDR-0076](../../../decisions/accepted/0076-transition-1-language-surface-convergence.md), [TDR-0099](../../../decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md), [TDR-0102](../../../decisions/accepted/0102-module-function-exports-are-selector-aware-routes.md)  
**Related specifications:** [Bindings and Fields](../objects/bindings-and-fields.md), [Source Declarations](../objects/source-declarations.md), [Module Functions](../callables/functions.md), [Bottom Intrinsics](../intrinsics/README.md), [Dispatch](../dispatch/README.md), [Execution Contexts](../callables/execution-contexts.md), [Callable References](../callables/references.md), [Generic Constraints](generic-constraints.md), [Type-Level and Static Domains](type-level-domains.md), [Inference and Annotations](../../next/typing/inference-and-annotations.md), [Static Evaluation](static-evaluation.md), [Telosc](../../compiler/telosc.md)

---

## 1. Purpose and authority

This specification defines how a source name acquires a semantic denotation in Telos and when that denotation is sufficiently resolved for certified compilation.

It owns:

- ordinary lexical binding lookup;
- module-scope binding lookup;
- the relationship between imports and canonical declaration identity;
- nested shadowing and same-scope collision behavior;
- the boundary between ordinary name lookup and implicit-`self` dispatch fallback;
- name-resolution behavior for unqualified calls and callable references where it composes with the callable specifications;
- the distinction among **resolved**, **unresolved**, **ambiguous**, **inaccessible**, **invalid**, and **blocked** states;
- the rule that provisional unresolved names may exist during analysis but may not become executable semantics;
- final resolution requirements for module interfaces, static bodies, compiler artifacts, and executable products.

This specification does **not** redefine:

- selector identity or runtime method lookup, owned by [Dispatch](../dispatch/README.md) and [Selectors](../dispatch/selectors.md);
- module-function selector resolution and export routes, owned by [Module Functions](../callables/functions.md);
- declaration visibility/access domains, owned by [Source Declarations](../objects/source-declarations.md);
- generic proof search or conformance, owned by [Generic Constraints](generic-constraints.md), [Traits](../objects/traits.md), and [Implementation Declarations](../objects/impl.md);
- type formation or classifier elaboration, owned by [Type-Level and Static Domains](type-level-domains.md) and the type specifications;
- runtime initialization state, owned by [Bindings and Fields](../objects/bindings-and-fields.md);
- artifact encoding, owned by [Telosc](../../compiler/telosc.md).

When another specification defines an operation-specific resolution stage, this document supplies the name-binding rules used by that stage. It does not replace the operation-specific specification.

The central law is:

> **A source name must resolve to semantic authority before that authority may be typed, dispatched, lowered, statically executed, or published. Lack of resolution is not a dynamic-language feature.**

A second law is equally important:

> **A binding that exists but is inaccessible, invalid, uninitialized, blocked, or otherwise unusable does not disappear from name resolution merely so that another declaration or implicit receiver operation can take its place.**

---

## 2. Semantic model

Name resolution is a semantic judgment over a source occurrence, its lexical environment, its module environment, and the operation in which the name appears.

Conceptually:

```text
Γ ; M ; C ; p ⊢ name ⇓ R
```

where:

- `Γ` is the lexical binding environment;
- `M` is the canonical module/import environment;
- `C` is the callable and receiver lexical context;
- `p` is the source program point;
- `name` is the authored identifier or namespace-directed name;
- `R` is a resolution result.

The implementation need not expose this exact notation.

### 2.1 Resolution results

A complete semantic model distinguishes at least:

```text
Resolved(target)
Unresolved(name)
Ambiguous(candidates)
Inaccessible(target, access_reason)
Invalid(target, cause)
Blocked(reason)
```

These categories must not be collapsed merely because a particular checker API uses a smaller internal enum.

`Resolved(target)` means the source occurrence has one semantic denotation.

`Unresolved(name)` means no legal denotation was established.

`Ambiguous(candidates)` means more than one candidate remains semantically viable at a point where the language requires one.

`Inaccessible(target, reason)` means a target was found but the current caller lacks the required access authority.

`Invalid(target, cause)` means a target exists but the use is semantically invalid for another established reason.

`Blocked(reason)` means analysis cannot yet establish the required resolution because an upstream semantic dependency is unresolved, cancelled, budget-limited, unavailable, or otherwise non-final.

### 2.2 Resolution is not typing

Resolution answers:

```text
what does this source name denote?
```

Typing answers:

```text
what semantic type/domain does that denotation have here?
```

The two operations compose but are not interchangeable.

A name may resolve successfully to a declaration whose type is temporarily unknown.

Conversely, a type-like spelling does not become resolved merely because the checker could guess a plausible type from context.

### 2.3 Resolution is not dispatch

A bare lexical name may resolve to a value binding.

A member selector such as:

```telos
receiver.render
receiver.render(_)
```

is interpreted by member/selector semantics after the receiver expression is resolved and typed.

Name resolution must not preselect a runtime method merely because a source identifier resembles a selector.

### 2.4 Resolution is not initialization

A module or local binding can have known declaration identity while its runtime storage is uninitialized.

Therefore:

```text
known binding
    !=
initialized runtime value
```

Reading uninitialized storage follows [Bindings and Fields](../objects/bindings-and-fields.md); it does not reopen name lookup.

---

## 3. Namespaces and semantic categories

Telos has several structurally distinct naming domains. They must not be flattened into one string table.

### 3.1 Ordinary lexical names

An ordinary identifier such as:

```telos
value
Point
math
item
T
```

may participate in lexical or module binding resolution according to its grammatical position.

### 3.2 Source-field names

A source field spelling:

```telos
_name
```

belongs to the field namespace established by the language surface.

When used as a bare field operation in a receiver-bearing context, it is receiver-directed; it is not first searched as an ordinary lexical identifier.

Field declaration and assignment semantics are owned by the class/field specifications.

### 3.3 Implementation fields

A spelling:

```telos
__name
```

belongs to the implementation-field namespace.

Its legality and access authority are restricted by [Source Declarations](../objects/source-declarations.md) and the accepted language-surface decisions.

It is not an ordinary lexical fallback spelling.

### 3.4 Implementation selectors

A spelling in the implementation-selector namespace:

```telos
_$name
```

is receiver-directed where the namespace is legal.

It is not resolved through ordinary local/module name lookup.

### 3.5 Selectors are not lexical identifiers

These selector shapes remain distinct semantic identities:

```text
value
value()
value(_)
value=(_)
```

A lexical binding named `value` does not itself define all of those selectors.

Likewise, selector lookup does not manufacture a lexical binding.

### 3.6 Contextual language terms

Terms such as:

```text
self
super
module
Self
```

where admitted by their owning grammar/specification, are contextual semantic forms.

They are not ordinary user bindings found by the lexical name algorithm.

A local declaration cannot gain those semantics merely by using the same source spelling where the grammar reserves the term.

---

## 4. Binding identity

A binding occurrence denotes a semantic binding/declaration identity, not merely a string.

Two source occurrences with the same spelling may denote different bindings because of:

- nested lexical scopes;
- module boundaries;
- import aliases;
- generic binder ownership;
- attached declaration ownership.

Two occurrences with different spelling may denote the same external semantic declaration through:

- an import alias;
- a re-export route;
- a qualified module path;
- a source rename that preserves the declaration identity in the current compilation.

### 4.1 Canonical target

Once resolution establishes a declaration-backed target, downstream semantic products should retain the canonical target identity.

They should not repeatedly resolve the source spelling independently.

This applies to:

- type checking;
- callable resolution;
- static evaluation;
- source indexing/navigation;
- artifact projection;
- lowering.

### 4.2 Alias identity

An import alias introduces a local binding identity that points to a canonical imported target.

The local alias and the foreign declaration are not the same lexical declaration, but semantic consumers that need the imported declaration must retain the canonical foreign target.

For example:

```telos
from .geometry import Point as P
```

creates a local imported binding `P`.

Uses of `P` resolve through that binding to the canonical imported `Point` declaration.

The compiler must not later reconstruct the imported target from the text `"P"`.

---

## 5. Scope and declaration rules

### 5.1 One declaration per ordinary name per lexical scope

A lexical scope may not contain two ordinary bindings with the same name where the declaration categories participate in the same binding namespace.

Same-scope redeclaration is invalid.

Representative invalid shape:

```telos
let value = 1
let value = 2
```

The diagnostic is a declaration/binding collision, not a shadowing event.

### 5.2 Nested shadowing is legal

A nested lexical scope may declare a binding with the same spelling as an outer scope:

```telos
let value = 1

if condition {
    let value = 2
    use(value)      // inner value
}

use(value)          // outer value
```

Nearest lexical scope wins.

This is deterministic shadowing, not ambiguity.

### 5.3 Parameters are lexical bindings

Callable parameters introduce bindings in the callable body scope.

This includes the internal/local names associated with positional, labeled, and rest parameters.

Selector labels do not themselves create additional body bindings unless the parameter grammar defines the same spelling as the local name.

### 5.4 Pattern bindings

A pattern may introduce lexical bindings according to the pattern specification.

Those bindings are visible only in the scope established by that pattern form.

Pattern case names, variant names, and other constructor-like pattern components are resolved as semantic pattern targets; they are not implicitly converted into local bindings.

### 5.5 Generic parameters are bindings in the type/static environment

A declared generic parameter such as:

```telos
<T: Type>
<I: Int>
```

has stable binder identity owned by its declaration.

References to `T` or `I` inside the declaration contract/body resolve to that binder.

A `where` clause constrains already-bound or otherwise-resolvable names. It never introduces an implicit generic parameter.

This preserves [Generic Constraints](generic-constraints.md):

```text
where T |= Trait
```

requires `T` to have been bound elsewhere.

### 5.6 Declaration invalidity does not create a new winner

When a same-scope redeclaration is diagnosed, recovery may retain the first valid binding as the lexical target so that later analysis remains stable.

The invalid duplicate must not silently replace the original binding.

This recovery rule must not make the invalid program certifiable.

---

## 6. Module binding namespace

A module has a closed semantic declaration/interface environment for the declarations and import bindings that participate in its ordinary module namespace.

The exact declaration forms are owned by their respective specifications.

At minimum, ordinary module binding identity includes applicable forms such as:

- module `let` / `let mut` / `const`;
- import aliases and selective-import bindings;
- class declarations;
- data and enum declarations;
- trait declarations;
- object declarations and any explicitly named attached class from the object declaration model;
- other declaration categories whose owning specification states that they introduce a module binding.

Module functions participate through the function-family/selector model specified by [Module Functions](../callables/functions.md).

### 6.1 Cross-kind collision

When two declaration forms participate in the same module binding namespace, different declaration kinds do not permit the same name to overwrite one another.

For example, an import alias and a class declaration cannot silently replace each other merely because one is an import and one is a class.

The conflict is diagnosed.

### 6.2 Module function family collision

A module function family and a non-function module binding with the same base name conflict according to [Module Functions](../callables/functions.md).

Function overloading remains by exact selector, not by parameter type.

### 6.3 Declaration collection and forward knowledge

Module-level name existence is established from the module's semantic declaration/interface collection, not from runtime initializer progress.

Therefore a later module declaration that is already part of the closed module interface is a **known module name** during semantic resolution.

This rule prevents source order from incorrectly turning a legitimate module declaration reference into an implicit-`self` send.

For example, if the module declaration model admits the following reference:

```telos
fn usePoint(_ p: Point) -> Point { p }

class Point { ... }
```

the name `Point` is resolved as the module declaration rather than being offered to implicit receiver dispatch merely because the class text occurs later.

Whether a runtime value associated with a module binding is initialized at a particular execution point is a separate [Bindings and Fields](../objects/bindings-and-fields.md) concern.

### 6.4 Local declarations are not globally hoisted

The preceding rule is a module-interface rule.

It does not introduce blanket hoisting for ordinary nested local bindings.

Local visibility follows the lexical scope and declaration-point rules of the binding form.

---

## 7. Imports

Imports introduce semantic bindings or module routes according to the module system and export surface.

This specification owns only their effect on name resolution.

### 7.1 Canonical imported identity

An imported binding must resolve to the canonical declaration/module/callable route exported by the provider.

The compiler must not treat an imported source spelling as an unrelated local declaration after the import has been resolved.

### 7.2 Import aliases

For:

```telos
import some.module as util
```

`util` is a local module binding whose target is the canonical imported module.

For:

```telos
from some.module import Thing as LocalThing
```

`LocalThing` is a local imported binding whose target is the canonical exported `Thing`.

### 7.3 Export authority

A source import may bind only what the provider exposes through its module interface.

For module functions, the provider exposes selector-aware callable routes as specified by [Module Functions](../callables/functions.md).

An import does not gain unexported sibling selectors merely because they share a base name.

### 7.4 Import failure is not ordinary absence

If an import declaration names a provider/module/export that cannot be resolved, the import itself is invalid or blocked.

Downstream uses must not reinterpret the missing import as permission to:

- bind an unrelated local/global declaration of the same source spelling;
- perform implicit-`self` fallback;
- fabricate a dynamic global.

### 7.5 Qualified imports preserve module identity

Qualified access through a module alias resolves through the canonical imported module identity.

It must not be implemented as textual concatenation such as:

```text
"alias" + "." + "member"
```

followed by an unrelated global lookup.

---

## 8. Ordinary bare-name lookup

An ordinary bare source name is resolved by lexical/module authority before implicit receiver fallback.

For a receiver-bearing lexical context, the conceptual precedence is:

```text
nearest local lexical binding
    ↓
captured/enclosing lexical binding
    ↓
known module/import/declaration binding
    ↓
operation-specific module-function stage, where applicable
    ↓
implicit `self` operation, where applicable
    ↓
unresolved
```

The operation-specific callable specifications refine the exact placement of module-function resolution for calls and references.

The essential invariant is:

> **Implicit `self` is a fallback after ordinary lexical/module authority; it is not a peer candidate that competes with an existing binding.**

### 8.1 Nearest lexical binding wins

Given:

```telos
let value = outer

{
    let value = inner
    use(value)
}
```

the inner binding wins without ambiguity.

### 8.2 Known module binding wins over implicit `self`

Inside a method:

```telos
class Example {
    show -> Result {
        helper
    }
}
```

if `helper` is a known module binding, the bare name resolves to that binding.

The compiler must not choose `self.helper` merely because a getter with that selector also exists.

### 8.3 Existing but unusable binding still wins name resolution

Suppose `helper` resolves to a known declaration but later fails access or type checking.

That does not cause name resolution to retry as:

```telos
self.helper
```

The program reports the error attached to the resolved binding/use.

### 8.4 Missing name may reach implicit `self`

Only after ordinary lexical/module resolution has genuinely found no name may a receiver-bearing context interpret the ordinary bare name as the allowed implicit receiver operation.

The exact selector formed by that operation is owned by the callable/selector specifications.

---

## 9. Implicit receiver fallback

Implicit receiver behavior is a dispatch fallback, not a lexical binding.

### 9.1 Receiver-bearing context required

Implicit `self` is available only in a lexical context whose execution semantics provide a receiver.

Ordinary Method bodies have such a context.

A module function does not.

### 9.2 Module functions have no implicit receiver

[Execution Contexts](../callables/execution-contexts.md) and [Module Functions](../callables/functions.md) specify that module functions have no `self`.

Therefore a bare call in a module function that resolves neither lexically nor to a module function/module value cannot become an implicit receiver send.

The canonical diagnostic condition is:

```text
call.no-implicit-receiver
```

### 9.3 Closures preserve lexical receiver context where specified

A closure may capture an existing `self` according to [Execution Contexts](../callables/execution-contexts.md).

A bare name inside such a closure may therefore use the same receiver-relative fallback only when the closure's lexical context legitimately carries that receiver authority.

The closure does not invent a receiver if none existed in its defining context.

### 9.4 Implicit receiver is selector-shaped

When fallback occurs, the source operation determines the selector shape.

Examples:

```telos
name          // Getter-shaped implicit receiver operation
name(args)    // Method-shaped implicit receiver operation
name = value  // Setter-shaped only where the grammar denotes receiver assignment
```

These are distinct selectors.

No arity/type inference may collapse them into one operation.

### 9.5 Access is checked after selection

If implicit receiver fallback selects a member that exists but is inaccessible, that is an access violation.

It is not a lookup miss and does not continue to another member or `doesNotUnderstand`.

This composes with `DSP-ACCESS-NOT-MISS`.

---

## 10. Namespace-directed receiver names

The namespace-directed forms from TDR-0076 do not use ordinary bare-name fallback.

Conceptually:

```text
_field
__field
_$selector
```

mean receiver-relative field/implementation operations where legal.

They do not mean:

```text
try local binding named "_field"
then module binding
then self
```

This structural distinction is part of the language surface and must survive:

- parser normalization;
- semantic indexing;
- LSP navigation;
- lowering;
- runtime access checks.

Implementation-field and implementation-selector legality remains restricted by [Source Declarations](../objects/source-declarations.md).

---

## 11. Unqualified calls

An unqualified call combines name resolution with callable semantics.

The exact module-function rule is owned by [Module Functions](../callables/functions.md).
Before the ordinary resolution order below, the exact zero-argument bare call
forms `unimplemented()`, `unsupported()`, and `unreachable()` are recognized as
reserved intrinsics. They do not enter lexical or module callable lookup and
cannot be shadowed; [Bottom Intrinsics](../intrinsics/README.md) owns their
recognition and diagnostics.

For an unqualified call:

```telos
name(args)
```

with exact selector `σ`, the canonical resolution order is:

1. a lexical local value binding named `name` — value application;
2. a function of the lexically enclosing module whose exact selector is `σ` — module-function call;
3. an ordinary module value binding named `name` — value application according to that value's callable/constructor semantics;
4. an implicit-receiver send of `σ`, where a receiver is available;
5. otherwise unresolved/no implicit receiver.

The more specific module-function wording in `callables/functions.md` remains authoritative if a declaration category requires a narrower step 3.

### 11.1 Exact selector at the function stage

The module-function stage is exact-selector-based.

A module function:

```telos
fn size(_ value: T) -> Int
```

does not capture an implicit getter operation:

```telos
size
```

because those are different selectors.

### 11.2 Lexical value beats module function

If a local lexical binding named `name` exists, `name(args)` applies that value.

It does not call a same-named module function.

### 11.3 Module-function / implicit-method ambiguity

When a module function exact selector matches and the lexically enclosing class statically declares or inherits the same selector, [Module Functions](../callables/functions.md) requires the ambiguity diagnostic:

```text
call.ambiguous-implicit-receiver
```

The source must disambiguate with an explicit receiver such as:

```telos
self.name(...)
module.name(...)
```

This is a defined operation-specific ambiguity, not a reason to choose whichever candidate the implementation discovers first.

---

## 12. Unqualified callable references

Callable-reference expressions use the binding/callable authority specified by [Callable References](../callables/references.md).

For:

```telos
&name(_)
&name(...)
&name...
```

resolution must preserve:

- lexical shadowing;
- module-function ownership;
- provider export filtering for imported references;
- exact selector or selector-pattern meaning.

Constructing a reference must not re-resolve the name later from source spelling.

An imported or module-function reference retains the canonical callable family/route identity selected at construction.

---

## 13. Qualified names and member expressions

A qualified expression is resolved in stages.

For:

```telos
base.member
```

the compiler first resolves/evaluates `base` according to ordinary expression semantics.

The `member` component is then interpreted by the semantic category of the base:

- module export/member lookup;
- type member lookup;
- runtime/member selector dispatch;
- static data/variant lookup;
- other explicitly specified qualified namespace.

### 13.1 No global dotted-name lookup

The compiler must not treat:

```text
base.member
```

as one global textual key unless an owning specification explicitly defines such a namespace form.

### 13.2 Failure is stage-specific

If `base` is unresolved, `member` lookup does not proceed as though a different global named `member` had been written.

If `base` resolves but `member` is missing, the error is a qualified-member/export/dispatch error owned by that stage.

### 13.3 Qualification can disambiguate authority

Explicit qualification is the normal way to select among otherwise competing semantic domains.

Examples include:

```telos
module.parse(...)
self.parse(...)
SomeModule.Value
<T as Trait>::Item
```

The exact grammar and semantics remain owned by their relevant specifications.

---

## 14. Type and classifier positions

A source identifier in a type or classifier position is still resolved to semantic binding/declaration authority before type/classifier elaboration.

The compiler must not maintain a second textual resolver that can disagree with value/static name resolution about declaration identity.

### 14.1 Position constrains admissible denotation

After a name resolves, the owning type-level specification checks whether the target is valid in that position.

For example, resolving:

```telos
T
```

to a generic type parameter is valid where its classifier permits it.

Resolving an ordinary runtime local value to a type position does not make it a type merely because its source spelling begins with a capital letter.

### 14.2 Classifier elaboration is separate

[Type-Level and Static Domains](type-level-domains.md) decides whether a resolved static/type-level expression elaborates as:

```text
TypeForm<k>
```

or another classifier.

Name resolution supplies the target; classifier elaboration supplies the semantic domain.

### 14.3 `Self`

Where the type system admits contextual `Self`, it resolves through the owning declaration/impl/trait context.

It is not a free global lookup.

A missing legal `Self` context is an invalid-context error, not an unresolved user declaration that can fall back to another source name.

### 14.4 Symbolic is not unresolved

A well-scoped generic parameter or associated projection may remain symbolic in a certified contract.

That is valid because its names/owners are resolved.

For example:

```text
T
T::Item
```

may be symbolic while still having complete semantic identity.

This is distinct from:

```text
Unknown(UnresolvedName("T"))
```

---

## 15. Generic constraints and implementation applicability

Name resolution precedes generic proof solving.

### 15.1 Bound names required

A constraint:

```telos
where T |= Printable
```

requires `T` and `Printable` to resolve to their semantic binders/declarations.

The solver is never asked to compensate for an unresolved identifier.

### 15.2 Missing name is not failed proof

If the trait name is unresolved, the result is a name-resolution defect.

It must not be represented as:

```text
T does not conform to <unknown trait>
```

### 15.3 Proof uncertainty does not reopen name lookup

If a selected generic/conditional candidate is blocked because proof is `Unknown` or `Blocked`, the already-resolved callable/member name does not become absent.

This composes with the generic/dispatch rule:

```text
not proven
    !=
not applicable
```

and prevents unresolved proof states from becoming message misses or alternate name targets.

---

## 16. Access and name resolution

Resolution and access are separate semantic phases.

### 16.1 Found but inaccessible

If lookup finds declaration `D` but the caller lacks access:

```text
Resolved(D)
    +
access denied
```

the use is invalid.

It is not equivalent to:

```text
Unresolved(name)
```

### 16.2 No access-avoidance search

The compiler must not continue looking for a same-spelled declaration merely because the nearest/selected target is inaccessible.

This mirrors `DSP-ACCESS-NOT-MISS`.

### 16.3 Import/export access

A provider export surface determines whether a declaration/callable route is externally bindable.

Once an import has selected an exported target, the imported binding retains that target.

A later access failure does not cause lookup to probe an unexported sibling.

---

## 17. Initialization and validity

A resolved binding may still be unusable because of initialization or semantic validity.

These states do not erase its denotation.

### 17.1 Uninitialized local

```telos
let mut value: T
use(value)
```

`value` resolves to the declared local binding.

The read is then checked under the definite-initialization rules.

The compiler does not search for an outer/module/self `value`.

### 17.2 Invalid initializer

If a declaration exists but its initializer is semantically invalid, references still denote that declaration for recovery/provenance.

They may carry invalid/blocked type knowledge.

They do not retarget to another same-spelled declaration.

### 17.3 Failed imported dependency

A binding created by an import whose provider failed semantic certification is blocked/invalid.

Uses preserve that dependency cause.

They do not become implicit-self sends.

---

## 18. Ambiguity and shadowing

Shadowing and ambiguity are different.

### 18.1 Shadowing

Shadowing has a deterministic lexical winner:

```text
inner scope binding
    shadows
outer scope binding
```

No ambiguity diagnostic is required.

### 18.2 Same-scope duplicates

Two declarations that illegally claim the same ordinary name in one namespace do not form an overload set unless an owning specification explicitly defines such a set.

They are a declaration error.

### 18.3 Selector overloads

Methods/module functions may coexist when they have distinct exact selector identity.

This is selector overloading, not lexical-name ambiguity.

### 18.4 Operation-specific ambiguity

Some operations define ambiguity between otherwise legitimate domains, such as the module-function versus implicit-receiver exact-selector case in [Module Functions](../callables/functions.md).

Such ambiguity must be preserved until the user disambiguates.

The compiler must not use:

- declaration order;
- source file order;
- hash-map iteration;
- candidate discovery order;
- type-checker convenience;

as an unrecorded tie-breaker.

---

## 19. Unresolved names

An unresolved ordinary name means the compiler has not established a legal semantic denotation after all applicable resolution stages.

### 19.1 Unresolved is not `Dynamic`

This is invalid reasoning:

```text
name not resolved
    therefore
name: Dynamic
```

`Dynamic` is an explicit semantic boundary with its own language rules.

It is not a recovery value for missing names.

### 19.2 Unresolved is not `Any`

`Any` is a real proper type.

It is not the type of a missing declaration.

### 19.3 Unresolved is not `Never`

`Never` is the empty bottom type.

It is not a marker for resolution failure.

### 19.4 Unresolved is not an implicit global

The compiler must not lower an unresolved bare name to a generic runtime global lookup merely because the VM has a global-read instruction.

A runtime lookup instruction is an implementation mechanism for already-authorized semantic bindings.

### 19.5 Unresolved is not message miss

An unresolved lexical name is not a failed selector send.

It must not reach `doesNotUnderstand`.

Only an actual send whose dispatch reaches a genuine terminal miss follows the dispatch miss rules.

### 19.6 Unresolved is not candidate absence

If name resolution is part of a larger candidate operation, an unresolved required name must not be converted into “no candidate”.

Doing so could let lower-precedence behavior win unsoundly.

---

## 20. Provisional analysis states

Interactive, incremental, or incomplete analysis may retain an unresolved-name state temporarily.

This is necessary for:

- editors;
- partially typed files;
- syntax recovery;
- incremental dependency updates;
- bounded semantic queries.

### 20.1 Canonical provisional representation

A checker may represent the state as a form such as:

```text
Unknown(UnresolvedName(name))
```

The exact internal enum is not normative.

The semantic requirement is that the reason remains distinguishable from:

```text
Dynamic
NoTypeEvidence
Blocked proof
Cancelled
BudgetExceeded
SyntaxError
SuppressedByInvalidCause
```

where those categories matter.

### 20.2 Unknown carries no positive evidence

From an unresolved name the compiler may not conclude:

```text
subtype relation proven
conformance proven
candidate applicable
candidate not applicable
value is static
expression is callable
```

### 20.3 Unknown carries no negative evidence

Likewise it may not conclude:

```text
subtype disproven
conformance disproven
candidate absent
selector missing
```

merely because the name could not yet be resolved.

### 20.4 Cause preservation

When an unresolved root causes secondary invalidity, diagnostics may suppress cascades.

The semantic analysis should nevertheless retain enough causal provenance to distinguish:

```text
root unresolved name
```

from:

```text
secondary expression suppressed because its dependency was invalid
```

### 20.5 Incremental recovery

Adding, removing, renaming, importing, or exporting a declaration may change a prior unresolved result.

Incremental systems must invalidate/recompute affected resolution products.

Query cache history is not semantic authority.

---

## 21. Final certification boundary

A provisional unresolved state may not cross a boundary that promises a valid executable or published semantic contract.

This specification specializes the general certification rules from [Inference and Annotations](../../next/typing/inference-and-annotations.md).

### 21.1 Parser / AST

May contain source names without semantic targets.

### 21.2 IDE/LSP semantic snapshot

May contain unresolved names.

It must mark them unresolved rather than inventing a declaration identity.

### 21.3 Active semantic query

May contain unresolved or blocked resolution while analysis is incomplete.

### 21.4 Provisional callable/declaration product

May retain unresolved name facts if explicitly marked uncertified.

### 21.5 Certified declaration contract

Every source name required to form the contract must resolve to:

- a stable declaration/binder identity;
- an explicitly modeled contextual identity such as legal `Self`;
- or another completed semantic target defined by its owning specification.

It may not contain a required unresolved user name.

### 21.6 Certified module/package interface

Every published declaration/export/import route required by the interface must have stable semantic identity.

The interface must not depend on:

```text
Unknown(UnresolvedName(...))
```

for a safety-critical or identity-forming fact.

### 21.7 Static callable program

Before static lowering publishes an executable `CanonicalStaticProgram`, every ordinary name required by that program must already have been resolved by ordinary semantic analysis.

Static lowering does not perform late name lookup.

### 21.8 Successfully certified executable artifact

A successful executable artifact contains no unresolved required name whose eventual runtime interpretation could change typing, access, dispatch, storage, or control semantics.

### 21.9 Runtime reflection metadata

Reflection may report that optional metadata is unavailable.

Unavailable reflection data is not an unresolved compile-time source name and must not be conflated with one.

---

## 22. Static evaluation

Static evaluation operates only after name resolution.

### 22.1 No unresolved static execution

An unresolved name cannot become:

- a `StaticValue`;
- a static constant read;
- a static callable target;
- a const-native operation;
- a static data constructor;
- a symbolic residual call.

### 22.2 Residual calls have resolved callees

An opaque residual call under [Static Evaluation](static-evaluation.md) has:

```text
exact resolved callee
+
canonical symbolic arguments
```

It is not a wrapper around an unresolved callable name.

### 22.3 Imported static execution

A cross-package static call resolves through the imported canonical callable identity.

Artifact-backed execution consumes that stable identity.

It does not re-resolve the provider's source spelling.

### 22.4 Static eligibility cannot repair missing names

A callable containing an unresolved required name is not rendered static-eligible by treating the operation as unreachable, dynamic, or absent unless ordinary semantic analysis has independently established that the unresolved source is not part of the certified body semantics.

Source recovery state itself is not static eligibility evidence.

---

## 23. Lowering

Lowering consumes certified semantic resolution.

### 23.1 No spelling-based target reconstruction

Lowering must not receive:

```text
"name"
```

and independently decide which local/global/module/member the source author meant if the semantic checker has already produced a canonical target.

### 23.2 Direct operations retain target identity

Where lowering emits a direct:

- local read;
- module read;
- static constant read;
- callable edge;
- constructor;
- type value;
- import slot;

the emitted product derives from the resolved semantic identity.

### 23.3 Dynamic dispatch is explicit

A dynamic member send may defer **method selection** to runtime when the language permits.

It does not defer the lexical resolution of the receiver or an unrelated bare source name.

---

## 24. Compiler artifacts

Compiler artifacts preserve resolved authority, not unresolved source lookup work.

### 24.1 Stable identities

Persistent semantic products use stable identities or relocatable artifact-local ordinals qualified by stable owners.

They do not persist source spelling as the sole authority for a resolved declaration.

### 24.2 No source re-resolution

A `.telosc` consumer loads completed canonical products.

It must not require provider source merely to resolve names that were already certified during provider compilation.

### 24.3 Rejection of unresolved authority

An artifact payload that claims a certified semantic product while containing a required unresolved declaration/callable/binding authority is malformed or semantically invalid.

The loader fails closed.

### 24.4 Source maps are presentation

Source name spelling and ranges may be retained in presentation/source-map data for diagnostics and tooling.

They do not replace canonical semantic identity.

---

## 25. Module functions and bare getters

Module functions have selector identity and are not ordinary local variables.

The function specification remains authoritative for exact call/reference behavior.

### 25.1 Getter-form module functions

A getter-form function such as:

```telos
fn pi -> Float { ... }
```

has Getter selector `pi`.

A bare use that the function specification recognizes as the module-function getter route denotes that exact module-function selector.

It is not an implicit callable reference.

### 25.2 Function names are not generic global fallback

The compiler must consult the closed module-function set according to the function resolution rules.

It must not treat every unresolved ordinary name as a possible function family.

### 25.3 Explicit `module`

The contextual expression:

```telos
module
```

denotes the current module value where legal.

A qualified call:

```telos
module.f(...)
```

uses ordinary module-value member/send semantics and the module export/lexical authorization rules.

---

## 26. Member names after explicit receivers

For:

```telos
receiver.name
receiver.name(...)
receiver[index]
```

the source identifier `name` is a selector/member component.

It is not looked up as an ordinary lexical name.

Only the receiver expression undergoes ordinary name resolution.

This prevents local variables from accidentally intercepting explicit member syntax.

Example:

```telos
let render = someClosure
obj.render(value)
```

the local `render` binding has no effect on the selector in `obj.render(value)`.

---

## 27. Contextual variant and constructor names

Enum/data case resolution is owned by the relevant algebraic specifications.

Name resolution provides the surrounding declaration/import/type authority.

The compiler must not globally search every case in the program merely because a short case name matches.

Contextual variant inference, where permitted, uses the independently established expected sum/domain.

A missing owner/domain is not repaired by a global case-name scan. The prelude case names `Some` and `None` (§29.1) are fixed prelude identities, not a scan.

---

## 28. Generated declarations

Compiler-generated declarations may participate in name resolution only when an owning language specification defines them as real semantic declarations/bindings.

Implementation convenience does not authorize hidden generated global names.

### 28.1 Stable semantic owner required

A generated binding that is source-addressable must have:

- a canonical semantic owner;
- stable category/identity;
- defined scope;
- defined access rules.

### 28.2 No accidental namespace leakage

Internal compiler helpers, artifact ordinals, temporary locals, or lowering symbols do not enter the source binding namespace.

---

## 29. Prelude and Universe names

Prelude availability is a module-environment fact defined by the Universe/module platform contract.

A prelude name behaves as a known imported/module binding with canonical Universe identity.

It is not a magical fallback performed after unresolved-name failure.

This distinction matters for shadowing:

```telos
let Int = something
```

where legal, the local binding's ordinary shadowing semantics apply; the compiler must not bypass it merely because `universe.Int` is canonical.

Whether such a particular shadowing declaration is legal may be constrained by other declaration/specification rules.

### 29.1 Prelude case names

`Some` and `None` are prelude names for the canonical `universe.option.Option` cases. In expression position (a bare name or a call), an occurrence of either spelling resolves, in order, to:

1. a local, module, or imported binding of that spelling;
2. a case of an independently established expected owner (§27);
3. an implicit receiver getter of that spelling;
4. otherwise, the `Option` case, elaborated exactly as `Option::Some(..)` / `Option::None`.

Steps 1–3 shadow the prelude case; the prelude never overrides them. Generic arguments of the elaborated case are solved as for the qualified form. Patterns keep their scrutinee-driven case resolution.

Current deviation: the checker realizes step 4 as the last resolution step after steps 1–3 miss, rather than as a module-environment binding. The observable precedence is the same as for a lowest-precedence prelude binding.

---

## 30. Determinism

For a fixed certified program and module graph, name resolution is deterministic.

It must not depend on:

- hash-map iteration;
- parallel query completion order;
- filesystem enumeration order;
- runtime module initialization order;
- VM heap identity;
- previous editor query history.

### 30.1 Source order where semantic

Source order matters only where the owning scope/declaration rule makes it semantic.

For example, local declaration-point visibility may be source-order-sensitive.

Module interface declaration existence is not allowed to vary merely because semantic queries visited later declarations earlier or later.

### 30.2 Incremental equivalence

A cold analysis and a warm incremental analysis of the same final source/module graph must resolve each certified occurrence to the same semantic target or the same diagnostic outcome.

---

## 31. Rename and occurrence identity

Tooling is not the primary semantic owner, but correct tooling follows from canonical resolution.

A source occurrence that resolves to declaration `D` should be indexed as an occurrence of `D`.

A rename operation must use that semantic identity rather than matching source text globally.

### 31.1 Imported aliases

Renaming a local import alias and renaming the provider declaration are distinct operations.

The alias occurrence points through to the provider target for navigation while retaining its local binding identity.

### 31.2 Unresolved occurrences

An unresolved occurrence may be indexed as an unresolved textual hint for editor features.

It must not be assigned a fabricated declaration identity.

---

## 32. Diagnostics

A conforming implementation must distinguish the following semantic conditions even if exact diagnostic code spelling varies.

| Condition | Required interpretation |
|---|---|
| no legal target after all applicable name stages | unresolved name |
| more than one semantic target remains where one is required | ambiguous name/operation |
| target exists but access is denied | access violation, not unresolved |
| target exists but use is invalid | target-specific semantic error |
| target analysis is blocked by unresolved dependency/budget/cancellation | blocked/incomplete analysis, not absence |
| same-scope duplicate declaration | redeclaration/collision |
| bare call in a no-receiver context after lexical/module stages fail | `call.no-implicit-receiver` |
| module function and enclosing implicit receiver method share exact selector | `call.ambiguous-implicit-receiver` |

### 32.1 Unresolved-name diagnostic content

The diagnostic should identify:

- the unresolved spelling;
- the source occurrence;
- the lexical/module context;
- useful nearby/import candidates when available;
- whether the unresolved state originates from a failed import/dependency rather than a genuinely absent local name.

### 32.2 No misleading type error

When the root cause is unresolved name, the compiler should not make the primary diagnostic:

```text
expected T, got Dynamic
```

or:

```text
does not conform to Trait
```

if no real expression denotation was ever established.

### 32.3 Ambiguity diagnostics

An ambiguity diagnostic should identify the competing semantic authorities and offer explicit qualification where the language provides it.

---

## 33. Formal resolution laws

The following laws summarize the normative model.

### NR-LEXICAL-NEAREST

If an ordinary name is bound in multiple nested lexical scopes, the nearest enclosing legal binding shadows outer bindings.

### NR-SAME-SCOPE-UNIQUE

Two declarations that claim the same ordinary binding name in one scope are invalid unless an owning specification explicitly defines a multi-declaration family for that category.

### NR-MODULE-KNOWN-BEFORE-IMPLICIT-SELF

A known module/import/declaration binding is resolved before implicit-receiver fallback.

### NR-IMPLICIT-SELF-LAST

For ordinary receiver-eligible bare names, implicit `self` is attempted only after ordinary lexical/module resolution has genuinely failed.

### NR-NAMESPACE-DIRECTED

Field and implementation namespace spellings defined as receiver-directed do not participate in ordinary lexical fallback.

### NR-EXISTENCE-NOT-USABILITY

A found declaration remains the name-resolution target even when access, initialization, typing, proof, or other semantic validation later rejects its use.

### NR-ACCESS-NOT-ABSENCE

An inaccessible resolved declaration is not treated as absent and does not permit fallback to another same-spelled target.

### NR-BLOCKED-NOT-ABSENCE

A blocked or unknown resolution/proof state is not candidate absence.

### NR-UNRESOLVED-NOT-DYNAMIC

An unresolved source name does not imply `Dynamic`, `Any`, `Never`, runtime-global lookup, or message miss.

### NR-CANONICAL-TARGET

Once a name is resolved, downstream semantic and lowering stages consume the canonical resolved identity rather than independently re-resolving its source spelling.

### NR-IMPORT-CANONICALITY

An imported name retains the provider's canonical declaration/module/callable identity through its local import binding.

### NR-QUALIFIED-STAGED

Qualified expressions resolve their base first and then apply the owning member/module/type lookup semantics; they are not textual dotted-global lookup.

### NR-SYMBOLIC-IS-RESOLVED

A rigid generic binder or well-formed associated projection may remain symbolic in a certified contract because its semantic owner is resolved. Symbolic is not unresolved.

### NR-REFERENCE-CLOSURE

A successfully certified semantic/executable product contains no unresolved required source name.

### NR-STATIC-RESOLVED

Static execution and static-call lowering consume only already-resolved semantic targets.

### NR-ARTIFACT-RESOLVED

Portable compiler artifacts preserve certified stable semantic identities and never rely on provider-source name re-resolution for completed authority.

### NR-COLD-WARM-EQUIVALENCE

Cold and incremental analysis of the same final program resolve certified name occurrences identically.

---

## 34. Resolution examples

### 34.1 Local shadows module binding

```telos
const value = 1

fn example(_ value: Int) -> Int {
    value
}
```

The body occurrence resolves to the parameter.

The module constant is shadowed.

### 34.2 Nested local shadows outer local

```telos
let x = 1

if condition {
    let x = 2
    consume(x)   // inner
}

consume(x)       // outer
```

No ambiguity exists.

### 34.3 Known module declaration beats implicit getter

```telos
const status = #module

class Worker {
    status -> Symbol { #instance }

    readStatus -> Symbol {
        status
    }
}
```

The bare `status` denotes the known module binding.

To request the getter explicitly:

```telos
self.status
```

### 34.4 Genuine miss may use implicit getter

```telos
class Worker {
    status -> Symbol { #instance }

    readStatus -> Symbol {
        status
    }
}
```

If there is no lexical/module binding `status`, the bare getter-shaped occurrence may resolve through implicit `self` according to the receiver-context rules.

### 34.5 Invalid local does not reveal outer declaration

```telos
let value = 1

{
    let mut value: String
    consume(value)
}
```

`value` resolves to the inner binding.

If the read is uninitialized, the initialization diagnostic applies.

The compiler does not use the outer Int binding instead.

### 34.6 Import alias retains canonical target

```telos
from .geometry import Point as P

let p: P = ...
```

`P` is a local import binding whose semantic target is the provider's canonical `Point` declaration.

### 34.7 Failed import does not become self

```telos
from .missing import helper

class C {
    run -> Result {
        helper()
    }
}
```

If the import cannot be resolved, `helper()` is not silently reinterpreted as `self.helper()`.

The failed import is the owning cause.

### 34.8 Module function beats implicit receiver only under exact selector rules

```telos
fn parse(_ text: String) -> Result { ... }

class C {
    parse -> Result { ... }

    run(_ text: String) -> Result {
        parse(text)
    }
}
```

The module function has selector `parse(_)`.

The getter has selector `parse`.

There is no exact-selector ambiguity between those two operations.

### 34.9 Exact selector ambiguity requires qualification

```telos
fn parse(_ text: String) -> Result { ... }

class C {
    parse(_ text: String) -> Result { ... }

    run(_ text: String) -> Result {
        parse(text)
    }
}
```

The module function and implicit receiver method share the exact selector.

The source must write one of:

```telos
module.parse(text)
self.parse(text)
```

as specified by [Module Functions](../callables/functions.md).

### 34.10 Module function body has no implicit receiver

```telos
fn run -> Result {
    helper()
}
```

If `helper()` resolves neither to a lexical value/module function/module binding nor another legal explicit callable route, it is `call.no-implicit-receiver`.

There is no hidden `self`.

### 34.11 Resolved symbolic generic name

```telos
fn id<T>(_ value: T) -> T {
    value
}
```

`T` is symbolic but resolved to the function's generic binder.

It is valid in a certified signature.

### 34.12 Unresolved generic name

```telos
fn bad(_ value: Missing) -> Missing {
    value
}
```

`Missing` is unresolved.

The callable cannot publish a certified signature by treating it as `Any`, `Dynamic`, or a new implicit type parameter.

### 34.13 Qualified member failure stays qualified

```telos
math.missing
```

If `math` resolves to a module and that module has no exported `missing`, the compiler reports the module/member/export failure.

It does not search the current lexical scope for another `missing`.

### 34.14 Explicit receiver ignores local same-name binding

```telos
let render = closure

obj.render(value)
```

The local `render` does not affect the explicit `render(_)` selector on `obj`.

---

## 35. Certification examples

### 35.1 IDE snapshot may be incomplete

During editing:

```telos
let result = miss
```

a semantic snapshot may record:

```text
result initializer:
    Unknown(UnresolvedName("miss"))
```

and still provide completions/navigation for the rest of the file.

That snapshot is not a certified executable product.

### 35.2 Final compile must reject

If the source remains unchanged at final certification, compilation fails.

The compiler must not lower `miss` as a runtime global lookup.

### 35.3 Later declaration resolves incrementally

If the user edits the module to add an eligible declaration:

```telos
const miss = 1
```

the incremental analyzer recomputes the affected occurrence.

The prior unresolved result is not sticky semantic state.

### 35.4 Static body requires closure

```telos
const fn f(_ x: Int) -> Int {
    missing(x)
}
```

The body cannot be published as static IR while `missing` is unresolved.

It is not an opaque residual call because opaque residuals require an exact resolved callee.

---

## 36. Interaction with conditional dispatch

Resolution of the source operation must preserve the distinction among:

```text
name exists
candidate exists
candidate applicable
candidate proven
```

These are different questions.

For a conditional inherent member or trait-bound call:

1. name/selector lookup identifies candidate semantic authorities;
2. generic/proof analysis determines applicability;
3. dispatch selects an exact callable only when the applicable semantics permit it.

A proof result such as:

```text
Unknown
Blocked
Dynamic
Cancelled
BudgetExceeded
InternalFailure
```

must not be converted into:

```text
candidate absent
```

and then into:

```text
unresolved name
implicit self fallback
doesNotUnderstand
different lower-precedence candidate
```

Only a proven non-applicability/refutation may remove a conditional candidate where the owning dispatch specification says candidate search should continue.

---

## 37. Interaction with runtime `Dynamic`

`Dynamic` may defer member behavior selection to runtime when the source operation already has a valid dynamic receiver boundary.

For example, conceptually:

```telos
let x: Dynamic = ...
x.render()
```

is a resolved read of `x` followed by a dynamic member send.

By contrast:

```telos
missing.render()
```

does not become a dynamic send merely because `missing` is unresolved.

The receiver itself lacks a denotation.

This separation is fundamental:

```text
resolved Dynamic receiver
    -> runtime dispatch may be legal

unresolved receiver name
    -> compile-time name error
```

---

## 38. Interaction with reflection

Reflection may discover declarations/methods dynamically at runtime under its own capability rules.

That does not change lexical source-name resolution.

A program that wants runtime lookup must use an explicit reflection/dynamic API.

The compiler does not interpret an unresolved source identifier as an implicit reflection query.

---

## 39. Implementation freedom

A conforming compiler may implement these rules using:

- precomputed scope trees;
- persistent lexical environments;
- symbol tables;
- canonical binding IDs;
- source indexes;
- module interface tables;
- incremental queries;
- SSA/flow products;
- direct resolver caches.

The representation is non-normative.

The observable/semantic requirements are:

- the correct target is selected;
- invalid fallback does not occur;
- ambiguity is preserved where required;
- unresolved required names fail certification;
- canonical identity survives into downstream semantic products.

---

## 40. Required conformance tests

A conforming implementation should maintain focused tests for at least the following groups.

### 40.1 Lexical scope

- parameter shadows module binding;
- nested local shadows outer local;
- same-scope redeclaration rejected;
- destructuring/pattern binding scope;
- closure capture resolves outer binding;
- sibling scope does not leak binding.

### 40.2 Module namespace

- class and import alias collision;
- class/data/const collision where categories share namespace;
- function-family/base-name collision with value binding;
- forward-known module declaration is not stolen by implicit `self`;
- module declaration identity independent of query order.

### 40.3 Imports

- whole-module alias canonical target;
- selective import canonical target;
- renamed selective import;
- missing provider;
- missing export;
- unexported callable sibling not imported;
- transitive/re-export identity where supported.

### 40.4 Implicit receiver

- genuine bare getter fallback;
- genuine bare method-call fallback;
- local binding beats implicit getter;
- module binding beats implicit getter;
- failed/inaccessible binding does not fall through;
- module function has no implicit receiver;
- closure with captured receiver behaves according to lexical receiver context.

### 40.5 Module functions

- lexical value application beats module function;
- exact module function beats implicit method when no ambiguity exists;
- exact-selector module-function/method ambiguity diagnosed;
- distinct selector shapes do not create false ambiguity;
- imported module function retains exact exported route.

### 40.6 Type/static names

- generic binder resolution;
- associated projection owner resolution;
- unresolved annotation rejected;
- unresolved classifier rejected;
- symbolic resolved binder accepted;
- `Self` outside valid context rejected as contextual misuse.

### 40.7 Provisional/final boundary

- IDE snapshot can retain unresolved name;
- final executable certification rejects it;
- unresolved does not become Dynamic;
- unresolved does not become Any/Never;
- unresolved does not become runtime global lookup;
- unresolved static call does not become residual.

### 40.8 Incremental parity

For each representative case:

```text
cold analysis
warm analysis
edit to introduce target
edit to remove target
edit to shadow target
```

must produce resolution outcomes equivalent to a fresh cold analysis of the final source.

### 40.9 Artifact parity

- imported canonical target survives artifact round trip;
- source-free consumer resolves imported declaration without provider source;
- stable callable target survives static body import;
- malformed artifact with missing required target is rejected.

---

## 41. Invariant table

| Invariant | Rule |
|---|---|
| **NR-LEXICAL-NEAREST** | Nearest valid lexical binding shadows outer bindings. |
| **NR-SAME-SCOPE-UNIQUE** | Same-scope duplicate ordinary bindings are invalid unless an owning spec defines a family. |
| **NR-MODULE-KNOWN-BEFORE-IMPLICIT-SELF** | Known module/import/declaration authority precedes implicit receiver fallback. |
| **NR-IMPLICIT-SELF-LAST** | Implicit receiver lookup is a fallback, not a peer lexical candidate. |
| **NR-NAMESPACE-DIRECTED** | Field/implementation namespaces do not use ordinary lexical fallback. |
| **NR-EXISTENCE-NOT-USABILITY** | A found binding remains the denotation even if later semantic validation fails. |
| **NR-ACCESS-NOT-ABSENCE** | Inaccessible is not unresolved. |
| **NR-BLOCKED-NOT-ABSENCE** | Unknown/blocked semantic authority is not proven absence. |
| **NR-UNRESOLVED-NOT-DYNAMIC** | Missing names do not become `Dynamic`, `Any`, `Never`, runtime globals, or message misses. |
| **NR-CANONICAL-TARGET** | Downstream stages consume the resolved semantic identity, not source spelling. |
| **NR-IMPORT-CANONICALITY** | Import aliases retain canonical provider target identity. |
| **NR-QUALIFIED-STAGED** | Qualified names resolve base then member/domain; no textual dotted-global lookup. |
| **NR-SYMBOLIC-IS-RESOLVED** | Rigid/symbolic semantic terms may be certified when their owners are resolved. |
| **NR-REFERENCE-CLOSURE** | Certified contracts/interfaces/executables contain no unresolved required source names. |
| **NR-STATIC-RESOLVED** | Static evaluation consumes only resolved semantic authorities. |
| **NR-ARTIFACT-RESOLVED** | Artifacts transport stable resolved identities and never require source re-resolution for completed authority. |
| **NR-COLD-WARM-EQUIVALENCE** | Cold and incremental analysis agree for the same final program. |

---

## 42. Specification boundaries and deferred details

This document intentionally does not define:

- the complete import/export grammar;
- package resolver search paths;
- registry/package discovery;
- module runtime initialization ordering;
- selector-pattern matching;
- trait/coherence candidate ranking;
- type-member lookup rules;
- contextual enum-case inference beyond the requirement that it use an independently established owner/domain;
- reflection APIs;
- namespace completion ranking in editors;
- fuzzy typo correction;
- speculative IDE candidate presentation;
- bytecode opcodes for local/global reads;
- incremental invalidation algorithms.

Those belong to their owning specifications or implementation architecture.

The following principle constrains all future extensions:

> **New dynamic, reflective, macro, namespace, or module features must not make an ordinary unresolved source name executable by accident. If runtime name discovery is desired, it must have explicit source semantics and an explicit authority boundary.**

---

## 43. Summary

Telos name resolution follows one coherent semantic authority model:

```text
source occurrence
    ↓
structural namespace classification
    ↓
nearest lexical binding
    ↓
canonical module/import/declaration authority
    ↓
operation-specific callable resolution
    ↓
implicit receiver fallback only where legal
    ↓
resolved target or explicit unresolved/ambiguous/blocked result
```

A resolved name may later fail typing, access, initialization, generic proof, or dispatch. Those failures do not erase the name's denotation.

An unresolved name may exist provisionally while the compiler is editing, recovering, incrementally recomputing, or waiting on dependencies. It may not cross final certification as if it were `Dynamic`, `Any`, a missing dispatch candidate, a runtime global, or an opaque static residual.

The final publication rule is therefore:

```text
provisional analysis may know that it does not yet know

certified execution must know what every required source name denotes
```
