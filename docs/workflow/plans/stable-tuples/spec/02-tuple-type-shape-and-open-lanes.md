# Tuple type shape and open lanes

**Status:** Draft normative proposal  
**Depends on:** `01-canonical-tuple-value-semantics.md`
**Owns:** Normalized proper shape formation, label classification, ordered admission, prefix/tail bounds and inhabitance.

## Purpose

This document defines Tuple type topology after Pack semantic unification.

Tuple types describe ordered positional and labeled product shapes. Each lane may contain fixed required entries and may independently end in a closed, typed-open, or unconstrained-open remainder.

## Canonical shape model

Conceptually a Tuple type is:

```text
TupleType {
    fixed entries
    positional remainder
    labeled remainder
}
```

Each fixed entry has:

```text
optional label
proper element type
```

The canonical semantic store should retain one such proper ordered-product type node. The current separate `PackType` proper-type node is removed.

## Source forms

Closed examples:

```telos
()
(Int,)
(Int, String)
(name: String)
(Int, name: String)
```

Open positional examples:

```telos
(*: Int)
(Int, *: String)
```

Open labeled examples:

```telos
(**: String)
(name: String, **: Any)
```

Complete open examples:

```telos
(***: Any)
```

Unconstrained-open forms use the literal ellipsis in the remainder position, as in `(*: ...)`, `(**: ...)`, and `(***: ...)`. The explicit bound `Any` is a typed remainder, not an alternate spelling of the Unconstrained declaration state. The complete remainder expands into two independent lane states.

The canonical source spelling of structural Tuple types is the structural parenthesized form. Recognized-family spellings may be accepted where the generic grammar already supports them, but they must normalize to exactly the same Tuple type rather than creating a second application identity.

## Fixed entries are required

A fixed entry denotes a required component.

For:

```telos
(Int, name: String)
```

every inhabitant has:

- positional slot 0 of type Int;
- labeled slot `name` of type String.

Optional structural presence is a Record concept and is not introduced into Tuple fixed entries.

## Independent lane openness

The positional and labeled lanes are independently open or closed.

A typed positional remainder:

```telos
(Int, *: String)
```

means a required Int prefix followed by zero or more positional String entries, followed by the labeled lane as separately described.

A typed labeled remainder:

```telos
(name: String, **: Any)
```

means the fixed label `name` is required at labeled coordinate zero and additional unique labeled entries may follow with values constrained to Any. The tail excludes all fixed labels.

An unconstrained remainder admits the corresponding lane without an element-type bound supplied by the source form; its semantic payload bound is Any. A typed Never remainder canonicalizes to Closed before proper-type interning (including after substitution/import). Typed(Any) and Unconstrained remain distinct reflected declaration states as currently specified, but have equal admission bounds. A fixed Never entry is uninhabited, not an optional entry or a deleted component.

## Complete remainder

A complete remainder is lane-wise shorthand. Conceptually:

```telos
(***: T)
```

opens both positional and labeled lanes with element constraint T.

It does not collapse the lane distinction. Positional and labeled entries retain their different structural roles.

## Canonical static label identity

A fixed Tuple label is the exact canonical `Symbol` identity represented by its source spelling, not merely a base-name string.

Static product-label spellings include at least:

```text
name:
#name:
method(_, to):
[#[_]]:
```

where admitted by the product-label grammar; the last spelling is a computed static Symbol label. Selector/subscript Symbol forms must use the same canonical selector encoding as ordinary Symbol literals and method identities.

The checker, semantic lowering, static evaluator, compiler, reflection, and artifact exporter must share one canonical Symbol-spelling routine or equivalent typed Symbol identity.

### Current implementation defects

Current `product_label_name` in the expression checker is lossy:

- `SymbolLiteralKind::Name(name)` → `name`;
- `SymbolLiteralKind::Selector { name, .. }` → only the base `name`, discarding selector slots;
- `Subscript` and other static Symbol shapes → `None`.

The compiler's `canonical_symbol` and static evaluator's `canonical_symbol_spelling` already demonstrate the correct selector/subscript encoding strategy.

Current anonymous-product lowering is narrower still: `static_product_label` recognizes only `SymbolLiteralKind::Name`, forcing other statically known Symbol labels off the static-product fast path.

Stable Tuples must centralize/fix this before structural label identity, static Tuple typing, product optimization, or artifact fingerprints are considered authoritative.

A selector pattern is not an exact Symbol label and must be rejected as a Tuple label rather than collapsed to an unknown/positional entry.

## Computed labels in Tuple value construction

A runtime-computed Tuple label remains a **labeled-lane** contribution even when its exact Symbol is not known statically.

For:

```telos
([labelExpr]: value)
```

the checker has three cases:

1. if `labelExpr` is proven to one exact Symbol, it may form that fixed labeled entry;
2. if the expression is admitted as a runtime Symbol but its exact identity is unknown, the result type must conservatively widen the labeled lane;
3. if it cannot satisfy the computed-label Symbol contract, checking/runtime construction fails according to the dynamic-label rules.

The second case must never be encoded as an unlabeled positional fixed entry.

With the current Tuple algebra, a sound conservative type for one unknown runtime label with value type `V` is a labeled remainder such as:

```telos
(**: V)
```

possibly combined with a statically fixed labeled prefix that precedes the unknown label. A later known label must not be promoted into that prefix. This loses exact dynamic-label cardinality, which the current type algebra does not express, but preserves lane identity and soundness.

If multiple dynamic labeled contributions have different known value types, the checker must use the canonical join of their payload bounds and all subsequent contributions in that lane. Unresolved joins retain symbolic dependence or a documented sound bound; incidental optimizer/query budget must not choose the expression type.

A computed label cannot satisfy a required fixed target label merely because that runtime label might equal it; exact fixed-label and prefix-coordinate evidence are required. A single unknown computed label contributes exactly one entry to a successful runtime construction; the zero-or-more tail is a conservative proper-type bound, not runtime cardinality.

### Current implementation defect

Current `synthesize_tuple_literal` obtains `None` from `product_label_name` for `ProductLabel::Computed` and can subsequently feed that `None` into `TupleTypeElement` construction. That can misclassify a dynamically labeled runtime entry as a positional fixed type entry.

Stable Tuples must correct this checker path before relying on inferred Tuple shapes for static evaluation, structural optimization, reflection, or artifact typing.

## Prefix-safe construction and expansion inference

The fixed entries of each lane are a required ordered **prefix**, not a set of required members that may occur anywhere. Infer the two lanes independently in encounter order. After an unknown-length contribution or unknown computed label prevents exact prefix formation, all subsequent contributions in that lane must be included in the remainder payload bound, unless exact symbolic concatenation retains their order and can later normalize soundly. An unknown positional contribution does not invalidate the labeled prefix.

For example, with xs: (*: String), fields: (**: Bool), and key: Symbol:

| Construction | Sound proper Tuple bound |
| --- | --- |
| (*xs, 42) | (*: String \| Int) |
| (42, *xs) | (Int, *: String) |
| (**fields, name: "A") | (**: Bool \| String) |
| (name: "A", **fields) | (name: String, **: Bool) |
| ([key]: true, name: "A") | (**: Bool \| String) |

These are conservative bounds on successful construction; duplicates still fail. Never reorder later fixed entries to obtain a convenient prefix. The same requirement applies to literal synthesis, variadic concatenation, rest capture, and imported construction evidence.

## Runtime values remain finite

Open Tuple types do not imply open runtime objects.

Every concrete runtime Tuple has a finite exact shape. An open type denotes a set of such finite shapes.

This distinction is required for predictable layout, reflection, equality, and materialization.

## Subtyping

Tuple subtyping is ordered-product subtyping.

Fixed required entries of the supertype must be established by corresponding entries of the subtype with compatible element types and labels.

A closed concrete Tuple may subtype an open Tuple when its additional entries satisfy the relevant remainder constraint. Proven uninhabited source shapes follow ordinary bottom relation rules; an inhabited source cannot satisfy an uninhabited target. Do not derive executable slot proofs from uninhabitance.

Check each lane independently: the source must establish every target fixed prefix coordinate with a covariant payload and, in the labeled lane, identical canonical Symbol. All additional source fixed entries and possible remainder entries must satisfy the target tail bound; a closed target tail permits no extras. A bottom-payload source remainder is effectively closed for membership reasoning. For example (enabled: Bool, name: String) is not a subtype of (name: String, **: Bool). This prefix-preservation law must hold for compiler and runtime subtype/membership checks; otherwise direct Labeled(i) projection is unsound.

The labeled remainder implicitly excludes every fixed label. No subtype or expansion may insert an entry before a required fixed label or duplicate it. See `25-tuple-lookup-and-slice-shape-calculus.md` for lookup consequences.

Examples:

```text
(Int, String) <: (Int, *: Any)
(Int, String) <: (*: Any)
(name: String) <: (**: Any)
(Int, name: String) <: (***: Any)
```

An open Tuple does not subtype a more specific fixed Tuple merely because one possible inhabitant has that shape.

For example:

```text
(Int, *: String) </: (Int, String)
```

because the open source also admits `(Int,)`, `(Int, String, String)`, and other shapes.

## Label order

Fixed labeled entries remain ordered.

```text
(a: Int, b: String)
```

and:

```text
(b: String, a: Int)
```

are distinct Tuple types.

This is intentionally different from Record row identity.

## Canonicalization

Equivalent structural and recognized-family spellings must intern to one semantic Tuple type before:

- subtype relation;
- impl overlap analysis;
- associated type normalization;
- reflection;
- artifact export;
- optimizer shape reasoning.

No semantic phase may retain a distinction based only on whether the source used a structural Tuple spelling or a recognized-family spelling.

## Compatibility Pack forms

During migration only, legacy forms such as:

```telos
Pack<*: T>
PositionalPack<T>
LabeledPack<T>
CompletePack<T>
```

may be accepted.

Their elaboration is:

```text
Pack<*: T>       → (*: T)
PositionalPack<T> → (*: T)
LabeledPack<T>    → (**: T)
CompletePack<T>   → (***: T)
```

They do not create Pack type nodes.

The compatibility layer is removed at the end of the migration.

## Semantic store target

The proper-type representation should converge on a single Tuple shape structure equivalent to:

```rust
pub struct TupleTypeElement {
    pub label: Option<Box<str>>,
    pub ty: TypeId,
}

pub struct TupleType {
    pub elements: Box<[TupleTypeElement]>,
    pub positional_remainder: AnonymousTupleRemainder,
    pub labeled_remainder: AnonymousTupleRemainder,
}
```

The current duplicate `PackType` structure and `TypeData::Pack` / `TypeData::PackFromPacks` proper-type identities are migration targets for removal.

## Symbolic construction from variadic lanes

The compiler may retain a symbolic `TupleFromPacks`-like internal node while generic lanes are unresolved. Its public semantics are still Tuple.

The eventual name should not imply a surviving Pack value family. A name such as `TupleFromLanes` is preferred once migration stability permits the rename.

When the symbolic lanes become concrete, normalization produces the same canonical Tuple type used by direct structural syntax.

## Reflection requirement

Type reflection must preserve:

- every fixed positional entry;
- every fixed labeled entry and label;
- positional remainder state;
- labeled remainder state.

A descriptor containing only a flat positional sequence is insufficient for the full Tuple type algebra.

## Implementation conformance

The production Rust checker and the self-hosted semantic elaborator must eventually accept the same Tuple remainder algebra. No family spelling may silently create Pack identity, and no self-hosted migration path may reject structural Tuple remainder forms supported by the canonical language specification.

## Abstract arity, canonical identity and inhabitance

The abstract type domain admits every finite lane length satisfying its declared bounds. No fixed machine maximum is part of the language-level Tuple type algebra. Int keys have the language's arbitrary-precision domain. Concrete construction may fail at an implementation resource/capacity boundary; checked count, allocation, encoding and coordinate conversions must fail rather than truncate or wrap. A VM layout limit, artifact operand width, invocation selector limit, or evaluator budget does not change the abstract type denotation or the inferred result of an otherwise valid expression.

Canonical type identity preserves normalized topology and declaration states. Relation equivalence is not necessarily identity: Typed(Any) and Unconstrained have the same admission bound but distinct reflected states. Ordinary subtype equivalence is therefore insufficient for a canonical type-identity assertion. Type identity must not absorb a distinct ordered shape merely because its value domain is empty.

The required initial inhabitance proof recognizes a fixed entry whose normalized proper payload is Never, including after generic substitution. A Tuple with such an entry has an empty value domain, but its canonical descriptor retains the entry. An additional proven bottom payload may be recognized through ordinary authoritative bottom reasoning; unknown, blocked or exhausted relation queries are not such proofs. For relation purposes a proven uninhabited source follows the ordinary bottom rule; for lookup it supplies no executable authority. An inhabited source cannot satisfy an uninhabited target. No global rewriting of the uninhabited Tuple TypeId to Never is required or permitted merely for relation convenience.

For inhabited normalized shapes, the lane relation is fully determined by the following procedure (run independently for positional and labeled lanes):
1. Let the source and target fixed prefixes have lengths s and t. Require s >= t.
2. For every i < t require source.payload[i] <: target.payload[i]. In the labeled lane require exact canonical Symbol equality at i.
3. If target is closed, require s == t and source tail closed.
4. Otherwise, let B be target tail payload (Any for Unconstrained). Require each source fixed payload from t through s-1 to subtype B; if source tail is open require its bound to subtype B as well.
5. Combine the two lane results through the existing relation calculus, retaining unresolved/blocked outcomes. Do not turn an unresolved premise into a successful relation.

Unit is the closed empty shape, so it is admitted by every compatible zero-fixed-prefix open shape, but not by a shape with a required component. This procedure is shared by semantic relation and reified runtime membership; runtime membership observes the visible concrete lanes, not a backing root or a widened annotation.

## Static-label classification and construction evidence

A computed label with a normatively determined exact Symbol is a fixed-label contribution, just as an exact Symbol literal is. A computed label whose value is genuinely runtime is a labeled contribution of unknown identity, never positional. An unresolved static generic label retains its dependency where representable; it must not be guessed from the base spelling. Static key/label demands, exhaustion and error authority follow 20/25. Direct subscript-shaped Symbol labels need not have a special grammar production: the computed-static form ([#[_]]: true) denotes the same label, and preserves its exact identity. An unsupported direct spelling is a syntax matter, not an alternate Symbol encoding.

For contextual checking, a target fixed payload may contextualize a source contribution only when the contribution is proved to occupy that target coordinate, with matching label where required. Establish coordinate/extent independently of payload readiness. A scalar contributes one entry on its normal completion even while its payload knowledge is pending; advance known same-lane extent without inventing a typed prefix element. Unknown label identity still prevents asserting a fixed labeled entry, and unknown expansion extent prevents a fixed coordinate. An incomplete aggregate does not become a successful canonical shape merely because its coordinate is known. Spec 27 retains this distinction in checked construction evidence. Context may not move a post-expansion entry into a required prefix or make a runtime label statically known. Unknown contributions retain their lane and symbolic evidence. If the language cannot retain exact symbolic composition, the deterministic proper-type bound uses the retained fixed prefix plus a remainder whose bound is the canonical join of the first unknown and all subsequent possible payloads in that lane. A failed required semantic computation is not permission to widen to Any.

## Inhabitance evidence and declaration identity

Distinguish proven empty, proven inhabited, and unresolved inhabitance in the existing proof/normalization outcomes. A required normalized Never establishes empty; all required payloads proven inhabited establish a witness with zero tail entries. Tail openness is exact only when the bound admits a payload, not merely when it has not normalized to Never. If a tail's inhabitance is unresolved, its upper cardinality may be conservatively unbounded but not claimed exact. A required unknown payload must not be assumed inhabited or empty. Preserve dependent shape/lookup obligations until substitution or authoritative proof; sound upper bounds may be returned where the particular contract permits, never mislabeled exact Conditional or Impossible. Generic shape proof obligations must hold for all admitted substitutions; an uninhabited specialization supplies no executable slot evidence. Exhaustion, cancellation and unresolved constraints are not bottom proofs.

Retain distinct normalized declaration identity for Unconstrained and Typed(Any) in this initial feature. They have the same admission relation in both directions but are not interchangeable canonical identity keys, and reflection must retain the distinct tail tags. A relation proof of mutual admission cannot replace canonical type identity in interning, type-descriptor construction, substitution, or query keys. Ordinary union and overlap rules remain owned by the existing lattice; do not invent a new absorption rule for Tuple. Any future collapse of these declarations requires an explicit reflection/identity migration decision.
