# Unit and nullary Tuple identity

**Status:** Draft normative proposal  
**Depends on:** `01-canonical-tuple-value-semantics.md`
**Owns:** Nullary Tuple/Unit canonical identity and empty observations.

## Purpose

This document fixes the empty ordered-product identity for Stable Tuples.

There is exactly one nullary ordered-product value and type:

```text
Unit = Tuple<> = ()
```

The previous separate `EmptyPack` value and `Pack<>` proper type are retired.

## Semantic identity

The following denote the same semantic nullary Tuple:

```telos
()
Tuple<>
Unit
```

where each spelling is permitted by the relevant source grammar.

There is one inhabitant.

No source-visible origin bit records whether the value arose from:

- a literal `()`;
- empty Tuple construction;
- an empty positional rest capture;
- an empty labeled rest capture;
- an empty complete rest capture;
- an empty Tuple slice;
- reflection metadata with zero entries;
- static evaluation;
- compatibility `Pack()` syntax during migration.

## Runtime representation

The canonical runtime representation remains the Unit immediate.

An empty Tuple does not require a heap allocation, descriptor lookup, Tuple root object, or slice object.

Any operation that computes an empty Tuple result should canonicalize to Unit as early as practical.

Examples include:

```text
empty Tuple literal
empty Tuple slice
empty lane projection
empty rest materialization
empty metadata Tuple
```

## Removed EmptyPack representation

The final VM must not contain a distinct immediate tag for EmptyPack.

Migration removes or folds machinery equivalent to:

```rust
ValueTag::EmptyPack
Value::empty_pack()
Value::is_empty_pack()
ConstantRecipeV1::EmptyPack
```

and any runtime branch that treats Unit and EmptyPack as parallel empty products.

After migration there is only Unit.

## Rest capture

An empty rest capture semantically binds Unit.

For:

```telos
fn f(*rest) { ... }
```

called with no residual positional arguments, `rest` denotes the empty Tuple.

The same rule applies to empty labeled and complete rest captures.

The representation may remain virtual and never materialize a value if the rest binding is unused or only forwarded. If a first-class value is required, the value is Unit.

## Lane provenance is not stored in emptiness

The old EmptyPack representation did not retain whether an empty value came from a positional, labeled, or complete lane. Stable Tuples does not introduce such provenance.

Lane role is supplied by static type/context, not by an alternative empty runtime identity.

Thus an empty value can satisfy whichever empty Tuple lane type the checker proves appropriate.

## Equality and hashing

All nullary Tuple spellings compare equal because they are one value.

Their hash is the canonical Unit/Tuple-empty hash.

No compatibility Pack source spelling may alter equality or hash.

## Reflection

Reflection of the nullary Tuple type reports Tuple shape with:

```text
no fixed entries
closed positional tail
closed labeled tail
```

Reflection of the Unit value reports the same semantic type.

There is no reflected Pack-empty case.

## Static evaluation

The static value store should canonicalize empty Tuple construction to its Unit node rather than interning a separate zero-entry Tuple backing.

A static Tuple slice that becomes empty likewise returns static Unit.

## Artifact representation

Portable semantic and executable artifacts should use the existing Unit representation for the nullary Tuple.

No new artifact format should encode a zero-element Tuple as a special Pack-compatible case.

When compatibility readers ingest an old `EmptyPack` recipe, they may translate it to Unit only through an explicitly authorized migration under spec 31 that preserves the complete dependent authority. Historical `Pack() != Unit` semantics prohibit unconditional reinterpretation of old executable products; reject/rebuild otherwise.

## Construction normalization

Any Tuple constructor/finalizer must obey:

```text
if positional_count == 0 and labeled_count == 0:
    result = Unit
```

This applies regardless of whether construction originated from static known shape, a dynamic builder, slicing, or materialization of a virtual Tuple.

## API behavior

Operations on Unit follow Tuple semantics where the operation is meaningful:

```text
size == 0
positionalSize == 0
labeledSize == 0
positionals == ()
labeled == ()
first == None
last == None
```

The nullary type has Element = Never and At<I> = Never for every static Int I. The safe operations at/get and first/last have Option<Never> results and return None. An impossible static raising integer/Symbol subscript is diagnosed under spec 25; runtime keys retain IndexError/KeyError as specified in 13. No dot projection is legal. Valid range slices and lane projections yield Unit; invalid range coordinates retain their ordinary failure. Unit is inhabited by one value, whereas Never and a shape with a required Never entry are uninhabited. Normalize bottom tails as required by spec 02; do not conflate zero possible extra entries with an impossible fixed component.

## Optimization consequence

Because Unit is immediate, empty rest captures and empty Tuple projections should be allocation free.

This is a verification gate, not merely an implementation preference.

## Migration completion criterion

The nullary identity migration is complete only when:

- Universe source no longer distinguishes Pack empty from Tuple empty;
- semantic proper types have no Pack-empty identity;
- static values have no Pack-empty node;
- VM values have no EmptyPack tag;
- artifact schemas have no EmptyPack recipe;
- tests assert Unit for all empty ordered-product results.
