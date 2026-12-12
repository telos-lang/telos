# Tuple intrinsic type-member algebra

**Status:** Draft normative proposal  
**Depends on:** `02-tuple-type-shape-and-open-lanes.md`, `03-variadic-binders-as-tuple-values.md`
**Owns:** Public type-member contracts, canonical join and structural transformation semantics.

## Purpose

This document defines Tuple's intrinsic type-level projections after public Pack domains are retired.

The current Tuple members `Positionals`, `Labeled`, `Entries`, `Element`, `At<I>`, and `Map<F>` are not all retained unchanged. `Positionals` and `Labeled` become proper Tuple-type projections; `Element`, `At<I>`, and `Map<F>` remain proper-type operations. `Entries` is retired because, once complete ordered structure is itself a proper Tuple type, `T::Entries` would carry no information beyond `T`.

## Verified current implementation delta

Current compiler authority still declares `TuplePositionals -> TypePack`, `TupleLabeled -> LabeledTypePack`, and `TupleEntries -> CompleteTypePack` in `telos-semantic/src/types/type_member.rs`. Current normalization in `types/projection.rs` likewise projects closed lanes into those internal pack-domain nodes. The rules below are therefore an intentional semantic migration, not a description of already-landed behavior.

## Target surface

Conceptually:

```telos
impl<***Es> Tuple<***Es> {
  intrinsic type Positionals: Type
  intrinsic type Labeled: Type
  intrinsic type Element: Type
  intrinsic type At<I: Int>: Type
  intrinsic type Map<F: Type -> Type>: Type
}
```

The exact internal kind machinery may remain more specialized while unresolved. The public result of each member is a proper type.

## `Positionals`

`Positionals` returns the Tuple type containing exactly the positional lane of the receiver shape.

Examples:

```text
(Int, String)::Positionals
    = (Int, String)

(Int, String, name: Symbol)::Positionals
    = (Int, String)

(name: Symbol)::Positionals
    = ()

(Int, *: String)::Positionals
    = (Int, *: String)

(***: Any)::Positionals
    = (*: Any)
```

The labeled lane is removed. Positional openness is preserved.

## `Labeled`

`Labeled` returns the Tuple type containing exactly the labeled lane of the receiver shape.

Examples:

```text
(Int, String)::Labeled
    = ()

(Int, name: String)::Labeled
    = (name: String)

(name: String, **: Any)::Labeled
    = (name: String, **: Any)

(***: Any)::Labeled
    = (**: Any)
```

Labels and labeled ordering are preserved.

## Retirement of `Entries`

The current `Entries: CompleteTypePack` member exists because the pre-unification model needed a separate complete pack-domain term representing Tuple entries.

After Stable Tuples, the complete ordered structural shape is already the Tuple type itself. A proper-type replacement would reduce to the identity:

```text
T::Entries = T
```

An intrinsic member whose only canonical result is its receiver adds no semantic capability. The final Tuple surface therefore removes `Entries`.

During migration, a deprecated compatibility `Entries` projection may remain temporarily. If present, it must normalize directly to the receiver Tuple type and must never construct or expose `CompleteTypePack`/Pack identity.

Internal symbolic complete-lane IR remains available to the compiler where expansion/inference needs it; that IR does not require a public `Entries` member.

## `Element`

`Element` is the canonical join (under the ordinary Telos union algebra) of every payload type that may occur in any successful entry observation.

For closed examples:

```text
(Int, String)::Element
    = Int | String

(name: Symbol)::Element
    = Symbol
```

For typed open remainders, the remainder element type contributes to the union.

For example:

```text
(Int, *: String)::Element
    = Int | String
```

An unconstrained open remainder contributes the canonical top value type `Any`. Therefore any Tuple with an unconstrained positional or labeled remainder has `Element = Any` after normalization, because no narrower type bounds every possible entry. The current implementation leaves this case symbolic; Stable Tuples closes that implementation gap.

For the empty Tuple, `Element` is Bottom/Never because there are no inhabitants of an element position. A proven uninhabited receiver has no successful element observation and its Element is Never; an unresolved inhabitance question must not be treated as a proof of bottom. Lane projections describe structural lanes and may discard an uninhabited component; they are not claims that a value of the original receiver exists.

## `At<I>`

`At<I>` exposes the payload result of the normative lookup relation in specification 25. It is total on valid Tuple subjects and static Int arguments, including Never for a proven absence or uninhabited subject; unresolved subjects/keys retain symbolic dependence.

```text
(Int, String, name: Symbol)::At<0> = Int
(Int, String, name: Symbol)::At<-1> = Symbol
(Int, *: String, ready: Bool)::At<1> = String | Bool
(Int, *: String, ready: Bool)::At<-1> = Bool
()::At<0> = Never
```

Result typing, presence, and fixed-slot identity are independent. Dot ordinal access requires a guaranteed fixed slot; a precise At result alone is insufficient. At(T,I) is bounded by Element(T) and is monotone under sound receiver value-domain inclusion when resolved; this is not a generic covariance rule for other type-member operations. The shape algorithm, union combination, effectively closed bottom tails, symbolic normalization, and impossible-access semantics are defined in `25-tuple-lookup-and-slice-shape-calculus.md`.

The current tuple_linear_index logic is transitional; it must not leave a concrete open shape symbolic solely because the coordinate has multiple possible components.

## `Map<F>`

`Map<F>` applies a type-to-type transform to every possible Tuple entry while preserving structural shape.

It preserves:

- positional entry order;
- labels;
- labeled entry order;
- positional remainder placement;
- labeled remainder placement.

Apply the transformation to declared fixed payloads and typed remainder bounds, then canonicalize the resulting shape under spec 02 (a transformed Never tail closes). Normalize the input first: a closed tail is never mapped into a new nonempty-capable tail merely because F<Never> is nonbottom. Map is a type-shape operation, not a claim about the pointwise image of a runtime callable.

Typed remainder element types are transformed by `F`.

Example:

```text
(Int, name: String)::Map<Option>
    = (Option<Int>, name: Option<String>)
```

An unconstrained remainder is mapped via its Any payload bound when the type-function application is defined, producing a typed remainder and then canonicalizing it. If the application is unresolved, preserve a symbolic Map projection; if invalid, use ordinary type-application diagnostics. Do not silently manufacture a closed lane or use optimization-budget-dependent precision. This is structural transformation of a bound, not a claim that arbitrary F is covariant.

### Map and lookup are not generally interchangeable

The historical TDR-0087 §10 commutation law is safe for a valid fixed coordinate on a single normalized Tuple shape when both input and mapped receiver are inhabited, the mapping is defined and that coordinate still denotes the same declared entry: both sides apply F to the same payload. A common coordinate across a union is not sufficient by itself if the alternatives have different payloads. It is not an unconditional normalization rewrite for total At. For an open subject (Int, *: String, ready: Bool), At<1> joins String and Bool. Map<Option> then At<1> joins Option<String> and Option<Bool>, not automatically Option<String | Bool>. On Unit, At<0> is Never, but Option<Never> is not Never. A transformed bottom entry/tail can change inhabitance or available candidates. Outside the fixed-coordinate case, equivalence requires independent proof of equal successful candidate domains and compatible join/bottom behavior of F; otherwise compute Map and At separately under 25. Do not add a new inference equality rule merely because one concrete transform commutes.

## Symbolic subjects

When the receiver Tuple shape is not yet concrete, these projections may remain symbolic `TypeMemberProjection` nodes.

They must normalize to the same canonical result once sufficient generic evidence is available.

No symbolic projection should introduce a proper Pack type as an intermediate public result.

## Static variadic lanes

The compiler may still use internal TypePack-like nodes to implement `Positionals`, `Labeled`, expansion, and symbolic reconstruction efficiently.

Those nodes are an implementation detail.

The normalization boundary must be:

```text
internal lane IR
    ↓
public proper result
canonical Tuple type
```

## Public type constraints

APIs that currently constrain a type member result using public Pack aliases should migrate to structural Tuple types.

For example:

```text
PositionalPack<Type>
```

becomes:

```telos
(*: Type)
```

where a positional Tuple of type values is intended.

## Reflection

Reflection of a projected type member reports the canonical Tuple type result, including labels and open tails.

A reflected `Positionals` or `Labeled` result must not expose an internal TypePack node as a public Pack value.

## Implementation target

The current `IntrinsicTypeOperation::TuplePositionals`, `TupleLabeled`, `TupleElement`, `TupleAt`, and `TupleMap` normalization machinery should be retained and retargeted to canonical Tuple proper types.

`TupleEntries` is transitional compatibility machinery and is removed after callers/artifacts have migrated. While it exists, its Stable-Tuples normalization is the identity Tuple type rather than `CompleteTypePack`.

Current `TuplePositionals` and `TupleLabeled` normalization only produces concrete internal lane terms for closed corresponding lanes. The target proper-Tuple projections must also preserve typed and unconstrained open remainders rather than becoming stuck merely because the lane is open.

## Conformance tests

The test matrix must include:

- empty Tuple;
- positional-only closed Tuple;
- labeled-only closed Tuple;
- mixed closed Tuple;
- typed positional remainder;
- typed labeled remainder;
- complete remainder;
- unconstrained remainders;
- symbolic generic Tuple shape;
- mapping over fixed and remainder entries;
- `At<I>` before and after open-lane boundaries.

## Canonical join and transformation precision

“Join” in this specification means the canonical Telos union/join operation, including its ordinary normalization (flattening, deduplication, bottom elimination and top absorption). It does not require an exhaustive search for a globally minimal nominal supertype or additional subtype-based absorption merely because an optimizer can discover it. All members, lookup refinements, inferred remainder bounds and slice envelopes use that same operation. Symbolic type applications follow the normal projection/type-function evaluator, with its blocked, failed and exhausted outcomes preserved.

Map transforms the declared shape rather than enumerating possible runtime inhabitants. For example, a typed tail String transforms to Option<String>; an unconstrained tail transforms through Any to a typed Option<Any> tail. A closed lane contributes no tail application at all. Required bottom entries are transformed as declared entries even though the input shape is uninhabited; a transform may produce an inhabited output shape. Element and At instead describe successful observations and return Never on a proven uninhabited receiver. These operations must not share an implementation that incorrectly maps all uninhabited subjects to Never.

## Variance boundary for structural transformations

At and Element describe possible successful observations, and may use ordinary value-domain inclusion. Positionals, Labeled, Map and descriptor reflection instead transform or observe declared topology. Do not derive monotonicity or substitute these results merely from mutual subtyping. In particular (Never, name: String) is bottom-admitted to (Int, ready: Bool), yet their Labeled projections retain different labels and need not subtype one another. Map may transform a required Never to an inhabited component. Generic constraint solving, projection normalization and portable evidence must preserve the operation's own contract and canonical subject; do not transport arbitrary type-member equality through an ordinary subtype proof.
