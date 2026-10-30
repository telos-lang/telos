# A2 — Classifier Syntax and Static-Expression Elaboration

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below, then delete this amendment file.  
**Primary target:** `docs/specs/type-level-domains.md` §6  
**Secondary targets:** `docs/specs/generic-constraints.md`; `docs/implementation-spec/type-system-and-callables/plans/P1-classifiers-kinds-and-packs.md`  
**Related:** `docs/specs/static-evaluation.md`

## 1. Purpose

Clarify that the semantic operand of a classifier position is a **statically evaluated expression whose result is either a `Kind` value or a proper `Type` value**.

The implementation may initially reuse type/static-expression parser machinery, but the normative model must not accidentally define classifier expressions as “whatever `TypeAnnotation` can encode today.”

The governing elaboration remains:

```text
elab(e) =
    TypeForm<e>   if e : Kind
    e             if e : Type
    error         otherwise
```

This amendment does not broaden classifier positions into arbitrary runtime expressions. It separates:

1. the **semantic category** — static expression producing `Kind` or `Type`;
2. the **surface grammar admitted in classifier positions**;
3. the **current AST/parser representation**.

That separation is important because dependent classifiers such as `T: K`, computed kind terms, aliases, and future static expressions must elaborate by value/category rather than by one historical AST node class.

---

## 2. Amend `docs/specs/type-level-domains.md` §6

### 2.1 Replace the opening paragraph of §6

Replace the current opening prose:

```markdown
A **classifier position** is the right side of `:` on a generic binder, a `where X: …`
kind constraint, or the result annotation of a `type` declaration. The compiler statically
evaluates the classifier expression and lifts it by its static type:
```

with:

```markdown
A **classifier position** is the right side of `:` on a generic binder, a `where X: …`
kind constraint, or the result annotation of a `type` declaration.

The operand of a classifier position is a **classifier expression**: a source expression
from the language's admitted static/type-level expression grammar that is evaluated in
the current static environment. Its semantic result must be either:

1. a value classified by `Kind`; or
2. a proper `Type` value.

Classifier elaboration is determined by that evaluated result, not by the AST category
used to parse the source:
```

Retain the existing equation:

```text
elab(e) = TypeForm<e>   if e : Kind
          e             if e : Type
          error         otherwise   (domain.invalid-classifier)
```

### 2.2 Add a grammar/semantic separation paragraph

Immediately after the elaboration equation, insert:

```markdown
The surface grammar for classifier expressions may be a restricted static/type-level
expression grammar; it need not admit arbitrary runtime expressions. That grammar is a
parser concern and may evolve independently of the semantic rule above. In particular,
the specification does not define classifier expressions as a synonym for the current
compiler's `TypeAnnotation` AST node.

Aliases, qualified references, bound static parameters, and other admitted static forms
are elaborated from their evaluated `Kind` or `Type` result. Two source forms that reduce
to the same canonical `Kind` or `Type` therefore elaborate to the same classifier.
```

### 2.3 Clarify classifier `->`

Keep the existing rule:

```markdown
In classifier position `->` builds `Kind::Arrow` over classifiers. Everywhere else it
builds a callable type.
```

Add:

```markdown
`->` is therefore classifier-position syntax with special construction semantics; it is
not a runtime call to a `Kind::Arrow` constructor. Each parameter component and the result
component is itself elaborated as a classifier before the canonical `Kind::Arrow` value
is formed.
```

### 2.4 Add explicit examples

Extend the examples around §6 with:

```telos
<K: Kind, T: K>                    // `K` evaluates to Kind, so T's classifier is TypeForm<K>
<T: Type, V: T>                    // `T` evaluates to Type, so V's classifier is T
<R: Kind::Row(Type)>               // kind-valued expression -> TypeForm<Kind::Row(Type)>
<F: Type -> Type>                  // classifier-arrow syntax -> TypeForm<Kind::Arrow(...)>
```

If `Kind::Row(Type)` is not directly admitted by the current source grammar at the time
the amendment is applied, retain it as semantic/prose notation rather than adding syntax
solely for the example.

### 2.5 Add an invariant

Add to §13:

```markdown
| **DOM-CLASSIFIER-BY-VALUE** | Classifier elaboration is determined by the statically evaluated `Kind` or `Type` result, not by source spelling or one compiler AST representation. |
```

---

## 3. Amend `docs/specs/generic-constraints.md`

The current binder prose already states that classifier expressions are statically
evaluated and elaborated.

Strengthen it with one sentence after that explanation:

```markdown
“Classifier expression” is the semantic/static-expression category defined by
[Type-Level and Static Domains §6]; it is not restricted by definition to the compiler's
current type-annotation AST representation.
```

Do not duplicate the elaboration algorithm in detail. `type-level-domains.md` remains the
normative owner.

---

## 4. Amend P1 classifier AST design

P1 currently proposes an AST concept equivalent to:

```rust
enum ClassifierSyntax {
    Arrow(...),
    Grouped(...),
    Form(Box<TypeAnnotation>),
    Invalid(...),
}
```

Rename the catch-all non-arrow case from `Form` to `StaticForm` or an equivalent name that
does not imply “proper type only”:

```rust
enum ClassifierSyntax {
    Arrow {
        parameters: ...,
        result: Box<ClassifierSyntax>,
    },
    Grouped(Box<ClassifierSyntax>),

    /// A non-arrow static/type-level expression admitted in classifier position.
    StaticForm(StaticFormSyntax),

    Invalid(...),
}
```

`StaticFormSyntax` may initially wrap or reuse `TypeAnnotation` if that is the smallest
parser change. If so, document the dependency explicitly:

```rust
/// Temporary parser representation only.
/// Semantic classifier elaboration is value-based and is not limited to TypeAnnotation.
type StaticFormSyntax = TypeAnnotation;
```

Do **not** name the semantic API:

```rust
elaborate_type_annotation_as_classifier(...)
```

Prefer:

```rust
elaborate_classifier(...)
```

or:

```rust
elaborate_classifier_static_form(...)
```

---

## 5. Required elaboration phases

P1 should describe classifier elaboration in this order:

```text
1. Parse classifier-position syntax.
2. Build classifier syntax structure, treating classifier `->` specially.
3. Resolve/evaluate each non-arrow static form in the current static environment.
4. Inspect the resulting classifier of the expression:
   a. result classified by Kind -> wrap as TypeForm<result>;
   b. result is a proper Type -> use it directly;
   c. otherwise -> domain.invalid-classifier.
5. Form canonical Kind::Arrow for classifier-arrow syntax.
6. Validate binder-specific restrictions:
   - no refined carrier classifier where prohibited;
   - no provably uninhabited static classifier;
   - rank/first-order restrictions;
   - bound-reference legality.
```

The applying agent may combine internal compiler phases if efficient; the observable
semantics must match this ordering.

---

## 6. Diagnostics

The amendment does not rename existing diagnostics.

The following distinctions should remain observable:

```text
domain.invalid-classifier
    expression evaluates successfully but not to a Kind or proper Type classifier

domain.refined-carrier-binder
    expression elaborates to a disallowed refined TypeForm carrier

domain.no-static-inhabitants
    expression elaborates to a proper type that cannot classify static binder values

domain.non-first-order-classifier
    dependent classifier violates the first-order telescope restriction

domain.unbound-reference
    Kind::Bound / BoundType reference is not legal in the current telescope
```

A parser error should be used only when the source form is outside the admitted
classifier-expression grammar. Do not report `domain.invalid-classifier` for text that
never parsed as a classifier expression.

---

## 7. Non-goals

This amendment does not:

- permit arbitrary runtime expressions after `:`;
- add runtime calls to classifier syntax;
- add implicit kind generalization;
- change `:` into trait conformance;
- change the first-order telescope restriction;
- change `where T <: U` or `where T |= Trait`;
- require a new general-purpose AST expression node in P1;
- require dynamic evaluation during classifier elaboration.

The current static evaluator and query system may be reused.

---

## 8. Required tests

Add or preserve tests for:

```text
classifier_explicit_type
classifier_kind_value_lifts_to_type_form
classifier_bound_kind_parameter_lifts_to_type_form
classifier_bound_type_parameter_is_used_directly
classifier_arrow_components_are_elaborated
classifier_alias_reduces_before_identity_comparison
classifier_non_kind_non_type_is_invalid
classifier_runtime_only_form_is_rejected_by_grammar_or_static_evaluation
```

Representative semantic cases:

```telos
data Proxy<K: Kind, T: K>

type Const<K: Kind, A: Type, B: K>: Type = A

type Apply<
    D: Type,
    R: Type,
    F: (D) -> R,
    X: D
>: R = F<X>
```

The tests should prove that `K`, `D`, and `R` are resolved as static values and elaborated
from their semantic results, rather than special-cased solely by identifier spelling.

---

## 9. Completion checklist

- [ ] `type-level-domains.md` defines classifier expressions as statically evaluated static/type-level expressions.
- [ ] The two-case `Kind`/`Type` elaboration remains unchanged.
- [ ] The spec explicitly separates semantic classifier expressions from the current `TypeAnnotation` AST.
- [ ] Classifier `->` is documented as special classifier-position construction syntax.
- [ ] `DOM-CLASSIFIER-BY-VALUE` is added.
- [ ] `generic-constraints.md` points back to the semantic category instead of redefining it.
- [ ] P1 uses `StaticForm` or equivalent terminology rather than a semantically misleading `Form(TypeAnnotation)`.
- [ ] Tests cover aliases, bound parameters, kinds, proper types, arrows, and invalid non-classifiers.
