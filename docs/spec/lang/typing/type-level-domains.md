# Type-Level and Static Domains

> **Migration scope:** existing semantic contract retained; not a fresh implementation certification. Newer accepted product, callable, type-form, reflection and diagnostic owners take precedence where their contracts overlap.

**Status:** Normative  
**Semantic ownership:** classifiers of static entities, the `Kind` language, arrow
parameters and binder modes, bound telescope references, classifier elaboration,
generic/static parameter classifiers and telescopes, pack binder classifiers, static
arguments, canonical type/static terms, and the `Dynamic` boundary term.

**Decisions:** [TDR-0095](../../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md),
[TDR-0096](../../../decisions/accepted/0096-types-are-lazily-reified-runtime-values.md),
[TDR-0098](../../../decisions/accepted/0098-static-data-is-decided-per-value.md),
[TDR-0101](../../../decisions/accepted/0101-classifiers-are-proper-types.md),
amended by [TDR-0111](../../../decisions/accepted/0111-stable-tuples-single-ordered-product.md) (proper `Pack` retired; public ordered products and variadic value captures use `Tuple`/`Unit`, while internal kinded lanes remain private representations).

Structural Pack/Product formation and remainder details are owned by
[Structural Products](../product/recognized-products.md). Executable static computation is owned by
[Static Evaluation](static-evaluation.md). Reified type values are owned by
[Type Values](type-values.md).

## 1. Classifiers are proper types

Telos distinguishes:

- **values**: runtime or static values, including reified types such as `Int` and
  `List<Int>`;
- **type-level entities**: proper types (`Int`, `Any`, `Never`, `Int | String`), type
  functions (`List`, `IsSubtype`), and rows;
- **classifiers**: the proper types that classify static entities.

A classifier is a proper type. The judgment `e ⦂ T` reads "`e` is a static inhabitant
of `T`":

```text
e ⦂ T   iff   static(e) and e ∈ T
```

Type-level entities are the static inhabitants of `TypeForm<k>`
([Type Values](type-values.md)). Examples:

```text
42                    ⦂ Int
Direction::North      ⦂ Direction
#name                 ⦂ Symbol
Int                   ⦂ Type                      (Type = TypeForm<Kind::Type>)
Type                  ⦂ Type
Kind::Type            ⦂ Kind
List                  ⦂ TypeForm<Arrow([Single Type], Type)>
(Int, String)         ⦂ (*: Type)                 // proper Tuple; historical Pack(...) retired per TDR-0111
```

Every well-formed static entity has exactly one canonical classifier (DOM-CLASSIFY):

```text
classifier(e) = TypeForm<kind(e)>    if e is a type-level entity
                canonicalType(e)     otherwise
```

`canonicalType(v)` is the nominal or structural proper type a static value is built at,
not its exact singleton. A proper type is not a kind, and a static value is never "a
kind because it is compile-time". The **static domain** of a classifier `T`, written
`Values(T)` in prose and registry notation, is the set of static inhabitants of `T`; it
is notation, not a constructor.

`TypeForm` is canonical in its `Kind` argument. For every canonical `Kind` value `k`,
exactly one semantic proper type `TypeForm<k>` exists. If `k₁ ≡ k₂` by canonical kind
equality, then `TypeForm<k₁> ≡ TypeForm<k₂>`. An implementation must not assign distinct
semantic type identities to alternative encodings of the same form. This is an identity
rule, not a runtime allocation rule: a class object, interned immediate, cached
descriptor, or other permitted representation may denote the same canonical proper type.

The compiler's internal split between type-level entities and ordinary static values is
derived from the classifier. It is not a source-level data type.

## 2. Universe declarations

The kind language is intrinsic data declared by `universe.type.domain`:

```telos
intrinsic data Kind {
    Type
    Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)
    Row(_ field: Type)
    Bound(_ level: Int)      // an earlier Arrow parameter classified by Kind
}

intrinsic data Parameter(_ mode: BinderMode, _ element: Type)

intrinsic data BinderMode {
    Single       // T
    Positional   // *Ts
    Labeled      // **Ls in ordered Pack/Tuple grammar
    Complete     // ***Es
    Fields       // **Fs in Record grammar
}

intrinsic type BoundType<L: Int>   // an earlier Arrow parameter classified by Type

intrinsic data Boundary { Dynamic }
```

A bodyless top-level `intrinsic type` declaration contributes a compiler-owned
nominal classifier with its declared identity and kind. It has no runtime class,
components, constructor, or executable static body. The declaration's generic
parameters and result classifier determine its kind; an omitted result
classifier defaults to `Type`. An ordinary bodyless `type` declaration is
invalid. Declarations with cases or components remain `intrinsic data`.

The declarations form a mutually recursive Tier-0 knot (`Kind`, `Type`, `TypeForm`).
The compiler seeds their identities primordially; reflection holds references and never
unrolls the knot ([Static Evaluation §11](static-evaluation.md)).

## 3. Reification and `Type : Type`

```text
DOM-REIFY   e ⦂ T   ⟹   reify(e) ∈ T
```

A proper type reifies to a value of `Type`, a type function of kind `k` to a value of
`TypeForm<k>`, and a static value of classifier `T` to a value of `T`.

`Type`, `Kind`, and `Any` are proper types; in particular `Type ⦂ Type`. Nothing stands
above them. Telos claims neither normalization nor logical consistency for static
computation; a computation that exploits `Type : Type` to diverge ends as
`BudgetExceeded` ([Static Evaluation §10](static-evaluation.md)).

## 4. Canonical binders

Every data constructor is transparent, including the intrinsic `Kind` constructors.

A classifier strictly below some `TypeForm<k>` (`SubtypeOf<B>`, `TestOf<B>`,
`exact(_)`) is rejected in binder-classifier position (`domain.refined-carrier-binder`),
with a fix-it to the canonical `where` form, so one generic contract never has two
canonical signatures:

```telos
<T: SubtypeOf<Number>>          // error: domain.refined-carrier-binder
<T> where T <: Number           // canonical
```

## 5. Kinds

### 5.1 Proper types

`Kind::Type` classifies proper types, which classify runtime values. Nominal classes and
data types, structural Tuple/Record types, callable types, unions, intersections, exact
types, `Any`, `Never`, and the type-value types are proper types.

### 5.2 Arrows over classifiers

Arrow parameters and results are classifiers, so value parameters and non-`Type` results
are ordinary arrow components:

```text
kind(Option)    = Arrow([Single Type], Type)
kind(Vector)    = Arrow([Single Type, Single Int], Type)
kind(IsSubtype) = Arrow([Single Type, Single Type], Bool)
kind(Tuple)     = Arrow([Complete Type], Type)
kind(Record)    = Arrow([Fields Type], Type)
```

A type constructor is not a proper type until fully applied. `Map<F>` takes `F` of kind
`Type -> Type`. The classifier of `F<A₁, …, Aₙ>` is the arrow's result after the
substitution of §5.4.

### 5.3 Rows

`Kind::Row(_ field: Type)` classifies unordered Record field rows. Row polymorphism,
presence, and open tails are owned by the row solver ([`type.record-row`](type/type.record-row.md)).
Public unordered reflection uses `UnorderedShape`, `FieldKey`, `FieldInfo`, and
`UnorderedTail` ([Structural Products](../product/recognized-products.md)).

A row value classified by `TypeForm<Kind::Row(T)>` is a type-formation and solver term,
not an automatically reified public structural-reflection object. A source declaration
must not expose a compiler `RecordRow` representation merely to make row structure
inspectable. Public inspection uses the `Product` / `UnorderedProduct` capability surface
and `UnorderedShape`.

Ordered labeled packs and Record rows remain distinct: label order is semantic in packs and
not in rows.

### 5.4 Bound telescope references

A kind-polymorphic or dependent declaration has an arrow whose later parameters mention
earlier ones. Two closed reference forms express this:

- `Kind::Bound(level)` stands for an earlier parameter whose classifier is `Kind`;
- `BoundType<level>` stands for an earlier parameter whose classifier is `Type`.

Levels count from the first parameter of the declaration's outermost arrow. Nested
parameter arrows never bind, because higher-rank kinds are excluded (§8). A parameter
may mention only lower levels; the result may mention any level. A bound reference is
closed, so a kind value containing one is a closed runtime value (DOM-BOUND-CLOSED).

```text
kind(Proxy) = Arrow([Single Kind, Single TypeForm<Kind::Bound(0)>], Type)
kind(Const) = Arrow([Single Kind, Single Type, Single TypeForm<Kind::Bound(0)>], Type)
kind(Apply) = Arrow([Single Type, Single Type,
                     Single TypeForm<Arrow([Single BoundType<0>], BoundType<1>)>,
                     Single BoundType<0>], BoundType<1>)
```

Application substitutes the supplied arguments for the bound levels, in parameter order.
`Kind::Bound` and `BoundType` are legal only inside an arrow's parameters and result;
anywhere else they are `domain.unbound-reference`.

## 6. Classifier positions and elaboration

A **classifier position** is the right side of `:` on a generic binder, a `where X: …`
kind constraint, or the result annotation of a `type` declaration. Its operand is a
**classifier expression**: a source expression from the admitted static/type-level
expression grammar, evaluated in the current static environment. Its semantic result must
be either a value classified by `Kind` or a proper `Type` value.

The grammar of classifier expressions in classifier position is:

```text
Classifier
    := ClassifierParams "->" Classifier
     | ClassifierAtom

ClassifierParams
    := "(" [ClassifierParam ("," ClassifierParam)* [","]] ")"
     | ClassifierParam

ClassifierParam
    := [ExpansionMode] Classifier

ExpansionMode
    := "*" | "**" | "***"

ClassifierAtom
    := "(" Classifier ")"
     | ClassifierStaticForm
```

This grammar describes admitted source syntax; it does not define classifier expressions
as a synonym for the compiler's current `TypeAnnotation` AST node. The parser may reuse
type-annotation machinery for a static form, but classifier elaboration follows the
evaluated `Kind` or `Type` result. Aliases, qualified references, bound static parameters,
and other admitted forms that reduce to the same canonical result elaborate to the same
classifier.

The compiler statically evaluates the classifier expression and lifts it by its static type:

```text
elab(e) = TypeForm<e>   if e : Kind
          e             if e : Type
          error         otherwise   (domain.invalid-classifier)
```

In classifier position `->` builds `Kind::Arrow` over classifiers; it is not a runtime
call to a `Kind::Arrow` constructor. Each parameter and result component is elaborated as
a classifier before the canonical arrow kind is formed. Everywhere else `->` builds a
callable type. A classifier with provably no static inhabitants, such as a class type
(`<xs: List<Int>>`) or a callable type, is `domain.no-static-inhabitants`.

```telos
<K: Kind, T: K>                    // K evaluates to Kind; T's classifier is TypeForm<K>
<T: Type, V: T>                    // T evaluates to Type; V's classifier is T
<R: Kind::Row(Type)>               // kind-valued expression -> TypeForm<Kind::Row(Type)>
<F: Type -> Type>                  // TypeForm<Kind::Arrow(...)>
```

If `Kind::Row(Type)` is not admitted by the current source grammar, it is semantic
notation for this rule and does not add syntax by itself.

| Surface | Canonical classifier |
|---|---|
| `<T>`, `<T: Type>` | `Type` |
| `<N: Int>` | `Int` |
| `<d: Direction>` | `Direction` |
| `<F: Type -> Type>` | `TypeForm<Arrow([Single Type], Type)>` |
| `<F: (Type, Int) -> Type>` | `TypeForm<Arrow([Single Type, Single Int], Type)>` |
| `<F: (*Type) -> Type>` | `TypeForm<Arrow([Positional Type], Type)>` |
| `<K: Kind, T: K>` | `Kind`, then `TypeForm<K>` |
| `<T: Type, v: T>` | `Type`, then `T` |

Binder `:` states a classifier. It never states trait conformance, which is `|=`
([Generic Constraints](generic-constraints.md)).

## 7. Pack binders

A prefixed binder captures a static pack **value**. Its classifier is the element
classifier:

| Binder | Element classifier | Binder classifier |
|---|---|---|
| `*Ts` / `*Ts: Type` | `Type` | `PositionalPack<Type>` |
| `*Ns: Int` | `Int` | `PositionalPack<Int>` |
| `*Fs: Type -> Type` | `TypeForm<Type -> Type>` | `PositionalPack<TypeForm<Type -> Type>>` |
| `**Ls: Type` (ordered) | `Type` | `LabeledPack<Type>` |
| `***Es` | `Type` | `CompletePack<Type>` |
| `**Fs` in `Record<…>` | `Type` | `TypeForm<Row(Type)>` |

In general `*Ts: e` gives `Ts ⦂ PositionalPack<elab(e)>`, and likewise for the labeled
and complete lanes.

`BinderMode` records how application arguments are collected. `F<*Ts>` collects variadic
arguments; `F<P>` passes one argument that happens to be a pack value. In Record contexts,
`Record<**Fs>` denotes unordered field structure, not an ordered labeled pack.

The proper type `Tuple<Int, String>` (whose inhabitants are ordered value tuples; historical proper `Pack` is retired per TDR-0111) is distinct from
the static pack value whose classifier is `PositionalPack<Type>`.

## 8. Telescopes and kind polymorphism

A generic binder list is a **telescope** `⟨x₁ ⦂ T₁, …, xₙ ⦂ Tₙ⟩`. Each `Tᵢ` must
elaborate, in the scope of `x₁ … xᵢ₋₁`, to a well-formed classifier. A later classifier
may mention only binders classified by `Kind` or `Type` (DOM-FIRST-ORDER); these are
exactly the references `Kind::Bound` and `BoundType` represent (§5.4).

```telos
type Const<K: Kind, A: Type, B: K>: Type = A
type Apply<D: Type, R: Type, F: (D) -> R, X: D>: R = F<X>
data Proxy<K: Kind, T: K>

type Arity<K: Kind>: Int = match K {
    Kind::Arrow(parameters, _) => parameters.size
    _ => 0
}
```

Kind polymorphism is explicit and rank-1. An unannotated binder defaults to `Type`; there
is no implicit kind generalization. Kind inference is first-order unification over
canonical `Kind` data terms and classifier types.

## 9. Argument checking

```text
fits(a, T)  iff  a ∈ T      (static membership)
```

For an arrow-kinded classifier this is canonical kind equality, because `TypeForm` is
invariant in its kind: `a ∈ TypeForm<k>` iff `kind(a) ≡ k`. There is no subkinding
(DOM-NO-SUBKIND), and arrow kinds compare by canonical equality.

Because `TypeForm` is canonical in `k`, equality and membership do not depend on how a
classifier was constructed internally. There is no second applied-type identity for
`TypeForm<k>`.

A generic/static argument may be any semantically valid argument for its parameter's
classifier: a type value, a primitive static value, a static data value, a pack value, a
structural reflection value, `Boundary::Dynamic` where the parameter admits a dynamic
argument, or a normalized symbolic residual where the generic computation permits it. A
value is not accepted because a different classifier has an isomorphic representation.

## 10. The `Dynamic` boundary

`Dynamic` is the prelude export of `Boundary::Dynamic` (via `const Dynamic = Boundary::Dynamic` in `universe.type.boundary`). Type-position grammar admits it as
a checking boundary, and generic application admits it as an argument
(`Argument::Dynamic`). It is never a `Type` value; `let t = Dynamic` binds a `Boundary`
value, and `x is t` is then ill-typed.

## 11. Canonical identity

Builtin classifiers (`Any`, `Never`, `Type`, `Kind`, `Dynamic`) resolve through ordinary
linked lookup of their canonical Universe declarations, never by spelling
([Universe §18](../../universe/README.md)).

Canonical semantic identities never rely on AST pointer identity, runtime object
identity, VM Symbol numeric IDs, arena allocation order in exported metadata, or
pretty-printed source text.

## 12. Symbolic terms and result classifiers

A static expression may remain symbolic when generic/static parameters prevent reduction.
Symbolic terms use the normalized residual model of [Static Evaluation](static-evaluation.md)
and retain their declared result classifier.

A `type` declaration's result classifier is the result component of its arrow kind:

```telos
type IsSubtype<A: Type, B: Type>: Bool = Subtype<A, B>
type Count<*P>: Int { … }
type ShapeOf<T: Product>: ProductShape = …
```

An omitted result annotation on a `type` declaration defaults to `Type`.

## 13. Invariants

| Invariant | Rule |
| --- | --- |
| **DOM-CLASSIFY** | Every well-formed static entity has exactly one canonical classifier, a proper type. |
| **DOM-REIFY** | `e ⦂ T` implies `reify(e) ∈ T`. |
| **DOM-TYPE-FORM** | `a ⦂ TypeForm<k>` iff `a` is a type-level entity and `kind(a) ≡ k`. |
| **DOM-TYPEFORM-UNIQUE** | For each canonical `Kind` value `k`, `TypeForm<k>` denotes exactly one canonical proper type; equivalent `Kind` values cannot produce distinct `TypeForm` identities. |
| **DOM-CLASSIFIER-BY-VALUE** | Classifier elaboration is determined by the statically evaluated `Kind` or `Type` result, not by source spelling or one compiler AST representation. |
| **DOM-BOUND-CLOSED** | `Kind::Bound` and `BoundType` occur only inside an arrow and refer to a lower parameter level; kind values are closed. |
| **DOM-FIRST-ORDER** | Classifiers mention only binders classified by `Kind` or `Type`. |
| **DOM-NO-SUBKIND** | Arrow-kinded classifiers accept by canonical kind equality only; arrows are invariant. |
| **DOM-CANONICAL-BINDER** | Classifiers strictly below a `TypeForm<k>` are rejected in binder-classifier position. |
| **TL-PROPER-TYPE** | Proper types remain distinct from ordinary static values. |
| **TL-STATIC-TYPED** | Compile-time values are classified by the proper type they inhabit; they are not kinds. |
| **TL-TYPE-VALUE-SEPARATION** | A proper ordered product type (`Tuple<…>`) and an internal static pack value (`PositionalPack<T>`, `LabeledPack<T>`, `CompletePack<T>`; proper `Pack` retired per TDR-0111) are distinct; packs of types are values, not kinds. |
| **TL-ROW-PUBLIC** | Public unordered reflection uses `Product` / `UnorderedProduct` / `UnorderedShape`; internal `RecordRow` representations and `TypeForm<Kind::Row(T)>` formation terms do not automatically become public reflection members. |
| **TL-CANONICAL** | Canonical static/type identity is independent of source spelling and runtime object identity. |
| **TL-RESULT-DOMAIN** | Static/type definitions and members preserve explicit non-`Type` result classifiers. |
| **TL-SYMBOLIC-DOMAIN** | Residual symbolic terms retain their declared result classifier. |

## 14. Boundaries

This specification does not prescribe TypeStore node layout, interning tables, solver
algorithms, metadata pool layout, or VM representation. Implementations may keep
optimized TypePack and RecordRow nodes as representations of static pack values and rows,
and may keep an internal type-level-entity/static-value split, provided every
source-visible semantic conforms to this model.

## Diagnostics

| Code | Condition |
|---|---|
| `domain.invalid-classifier` | Static expression in classifier position is not a classifier (`Kind` or `Type`) |
| `domain.refined-carrier-binder` | Classifier strictly below a `TypeForm<k>` in binder position (DOM-CANONICAL-BINDER) |
| `domain.no-static-inhabitants` | Classifier with provably no static inhabitants in binder position |
| `domain.non-first-order-classifier` | Classifier mentions a binder not classified by `Kind` or `Type` (DOM-FIRST-ORDER) |
| `domain.unbound-reference` | `Kind::Bound` or `BoundType` outside an arrow kind |
| `domain.retired-pack-kind` | Resolved name matches retired pack kind spelling (`TypePack`, `LabeledTypePack`, `CompleteTypePack`, `PositionalTypePack`) |
| `domain.retired-row-kind` | Resolved name matches retired row kind spelling (`RecordFields`, `RecordRow`) |
| `domain.retired-domain` | Resolved name matches retired `Domain` spelling |
