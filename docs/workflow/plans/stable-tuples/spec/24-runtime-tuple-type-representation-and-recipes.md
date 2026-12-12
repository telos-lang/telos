# Runtime Tuple type representation and recipes

**Status:** Draft runtime typing specification  
**Depends on:** `02-tuple-type-shape-and-open-lanes.md`, `21-complete-tuple-type-reflection-shape.md`
**Owns:** Canonical runtime type representation, recipe semantics, membership and visible type authority.

## Purpose

This document defines how runtime type handles, runtime overlay nodes, executable type recipes, and semantic metadata represent Tuple after proper first-class Pack type identity is retired.

The objective is one proper ordered-product type model while preserving specialized type-level variadic lane IR where it remains useful.

## Verified current semantic duplication

The canonical semantic store currently has:

```rust
TypeData::Tuple(TupleType)
TypeData::TupleFromPacks { positionals, labeled }

TypeData::Pack(PackType)
TypeData::PackFromPacks { positionals, labeled }
```

with:

```rust
pub type PackTypeElement = TupleTypeElement;
```

Both proper types retain:

- ordered fixed entries;
- optional labels;
- positional remainder;
- labeled remainder.

Their relation mechanics already share the same ordered-product kernel.

The remaining distinction is proper-type identity.

## Verified current runtime overlay duplication

The runtime overlay currently contains:

```rust
RuntimeOverlayTypeNode::Tuple(Box<[RuntimeTupleElement]>)

RuntimeOverlayTypeNode::OpenTuple {
    elements,
    positional_remainder,
    labeled_remainder,
}

RuntimeOverlayTypeNode::Pack(Box<[RuntimeTupleElement]>)

RuntimeOverlayTypeNode::OpenPack {
    elements,
    positional_remainder,
    labeled_remainder,
}
```

Again, both use `RuntimeTupleElement` and the same remainder concept.

The runtime reflection materializer currently treats these pairs differently, including rejecting labeled Tuple reflection while Pack supports the same shape.

## Verified runtime-overlay ordering defect

The current runtime overlay applies this canonicalization only to Pack/OpenPack nodes:

```rust
elements.sort_by(|left, right| left.label.cmp(&right.label))
```

That is not compatible with the normative ordered-product model. Pack is specified as ordered, semantic `TypeData::Pack` identity/fingerprinting iterates elements in order, and the shared ordered-product relation compares labeled fixed entries lane-positionally.

Therefore Stable Tuples must **not** inherit this sorting behavior.

Historical Pack compatibility input must preserve (reject incompatible old artifacts if ordering has already been irreversibly lost; do not guess original order):

```text
positional order
+
labeled encounter/canonical source order
```

when canonicalizing to Tuple. If the old runtime sorter is retained temporarily for legacy-only code, the Stable Tuple importer must bypass it.

A regression test must demonstrate that two otherwise-identical labeled ordered products with labels `a,b` versus `b,a` remain distinct after runtime recipe materialization.

## Target proper-type model

The completed runtime has one proper Tuple type topology.

A minimal target keeps two physical node forms for efficiency:

```rust
Tuple(Box<[RuntimeTupleElement]>)

OpenTuple {
    elements: Box<[RuntimeTupleElement]>,
    positional_remainder: RuntimeTupleRemainder,
    labeled_remainder: RuntimeTupleRemainder,
}
```

where closed `Tuple` elements may be positional or labeled.

Alternatively a single shape node may represent both closed/open forms.

The exact enum shape is implementation-defined.

The semantic invariant is one Tuple owner identity.

## No proper Runtime Pack node

The completed overlay contains no proper-type nodes equivalent to:

```text
RuntimeOverlayTypeNode::Pack
RuntimeOverlayTypeNode::OpenPack
```

Compatibility decoding may construct canonical Tuple/OpenTuple nodes from historical Pack recipes/artifacts only after spec 31 authorizes the full dependent conversion. Spec 29 owns portable recipe encoding and receiving validation.

Ordinary runtime typing must never observe a separate Pack owner.

## Remainder terminology

Current `RuntimePackRemainder` is used by both open Tuple and open Pack.

Its semantics are not Pack-specific.

It should eventually be renamed to a neutral form such as:

```text
RuntimeTupleRemainder
RuntimeProductRemainder
RuntimeLaneRemainder
```

with cases:

```text
None
Unconstrained
Typed(RuntimeTypeRef)
```

Renaming may be staged after semantic consolidation.

## Closed Tuple labels

A closed runtime Tuple type may contain labeled entries.

This is already structurally representable by `RuntimeTupleElement { label, ty }`.

No separate Pack node is required merely because one element has a label.

## Open Tuple labels

An open Tuple node may contain:

- fixed positionals;
- fixed labeled entries;
- positional remainder;
- labeled remainder.

The fixed entry order is canonical:

```text
positionals first
then labeled fixed entries
```

Duplicate fixed labels are invalid. Fixed entries are lane-relative required prefixes per spec 02. Runtime relation and membership must enforce the same prefix positions and covariant payload bounds, not unordered label presence.

Every fixed Tuple entry is required. If a compatibility/durable metadata element carries a generic presence field, only `Required` is admissible; `Optional` is malformed Tuple metadata and must be rejected before runtime publication.

## Unit

`Unit` is the canonical zero-entry member of the Tuple type family, but it does **not** need to be physically stored as `Tuple([])`.

The current semantic store already implements the right normalization direction:

```text
open_tuple([], Closed, Closed)
    → TypeData::Unit
```

and durable metadata has an explicit `TypeNode::Unit`.

Stable Tuples should preserve one canonical zero-Tuple node/handle rather than permitting both an empty Tuple node and an independent Unit node to coexist as distinct type identities.

At runtime, `RuntimeOverlayTypeNode::Special("Unit")` or a more explicit Unit node may therefore remain as the physical canonical zero case. Reflection still projects it to the closed empty `TypeDescriptor::Tuple(shape)`, and descriptor projection of that empty closed shape canonicalizes back to Unit.

The invariant is semantic `Unit = Tuple<>`, not mandatory erasure of an efficient dedicated Unit type node.

## RuntimeTypeRecipe itself

The current `RuntimeTypeRecipe` enum is:

```rust
enum RuntimeTypeRecipe {
    Closed(RuntimeTypeRef),
    Template(RuntimeTypeRef),
}
```

It does not directly encode Tuple-versus-Pack.

The duplication lives in the `RuntimeTypeRef` graph referenced by the recipe.

Therefore Stable Tuples does **not** require redesigning the Closed/Template wrapper solely for this migration.

It requires canonicalizing the referenced proper type nodes.

## Specialized lookup and type projections

At<I> normalization and substituted lookup/slice evidence must agree with `25-tuple-lookup-and-slice-shape-calculus.md`. Runtime template instantiation and reflection, where they support these projections, must use the same semantics; unresolved semantic projections must not be exported as an invented concrete type. Portable validation must authenticate receiver and operation authority and reject incompatible payload, presence, slot, or slice claims before unchecked execution.

## Template instantiation

Runtime type instantiation currently has separate branches for:

- Tuple;
- OpenTuple;
- Pack;
- OpenPack.

The final instantiator applies one ordered Tuple algorithm:

1. instantiate each fixed element type;
2. preserve each fixed label;
3. instantiate positional remainder if typed;
4. instantiate labeled remainder if typed;
5. normalize bottom tails to Closed, retain required bottom entries as uninhabited, canonicalize closed empty to Unit, then intern the resulting closed/open Tuple node under spec 02.

No Pack branch remains.

## Runtime type equivalence

Runtime canonical type identity compares normalized Tuple shape and declaration state. Mutual admission/subtyping is a separate relation; it need not imply identical descriptor identity.

During compatibility migration:

```text
legacy Pack shape
legacy Tuple shape
```

that normalize to the same final Tuple shape must become equivalent **after** compatibility canonicalization.

The core relation should not permanently carry a “Tuple-or-Pack” cross-family exception.

Canonicalize first, then compare one family.

## Runtime membership

Runtime membership checks for Tuple values consume:

- visible/fixed entry topology;
- element type contracts;
- labels;
- open lane remainders.

They must not branch on a Pack proper-type owner. Validate the source/target prefix relation and remainder exclusion exactly as spec 02; an inhabited concrete value cannot satisfy a required Never component. In particular a labeled field found later than the required prefix coordinate is not sufficient membership evidence.

A Tuple root, Tuple view, metadata-backed Tuple, and Unit are all tested against the same Tuple type family.

## Exact runtime value type

Specs 38/39 require validated visible type authority before publication, not eager interning in every physical representation. Stable deferred derivation is allowed only under the failure-timing and lifetime rules here and in 14/22/29; sinking cannot move a required observable construction-time failure.

When the runtime retains an exact Tuple value type, it should use a canonical closed Tuple shape preserving:

- exact positional count;
- labels;
- exact component types where known.

A view's exact runtime type describes the **visible** shape, not the hidden root backing. A checked expression may have a broader type than the exact concrete value; type recipes and canonical callable result adaptations must not relabel incompatible reified Option or Tuple values. Metadata carriers may defer expensive exact type reconstruction but must answer the same authenticated runtime type/membership observations.

## Type tests

For:

```telos
value is (Int, name: String)
```

runtime testing uses Tuple shape semantics.

There is no separate:

```text
value is Pack<...>
```

in the completed language.

Compatibility source syntax may lower to the equivalent Tuple type before runtime recipe construction.

## Proper metadata TypeNode

Durable type metadata currently has distinct:

```text
TypeNode::Tuple
TypeNode::OpenTuple
TypeNode::Pack
```

plus Pack-from-symbolic-lanes forms.

The final semantic metadata model should encode one proper Tuple topology.

A practical target is:

```text
Tuple(closed entries)
OpenTuple {
    fixed entries,
    positional remainder,
    labeled remainder
}
```

with labels admitted by both.

A single unified Tuple shape record is also acceptable.

## Symbolic variadic lane nodes remain distinct IR

This migration does not require deleting:

```text
TypePack
LabeledTypePack
CompleteTypePack
TypePackConcat
LabeledTypePackConcat
```

merely because their names contain “Pack”.

These nodes are type-level/static-domain variadic sequence IR, not proper first-class Pack value types.

They may remain temporarily or permanently if they are useful and unobservable.

Their terminology can be cleaned up later.

## TupleFromPacks

Current:

```text
TupleFromPacks { positionals, labeled }
```

is semantically compatible with the target because its result is already Tuple.

However, its name exposes old lane terminology.

The final internal name should be neutral, e.g.:

```text
TupleFromLanes
TupleFromVariadics
```

or the node may be normalized directly into a Tuple shape when lane terms become exact.

The node is compiler IR, not a second proper type family.

## PackFromPacks

Current:

```text
PackFromPacks { positionals, labeled }
```

has no final proper-type role.

During migration it canonicalizes to the same Tuple-from-lanes semantics.

After producers and artifact compatibility paths are migrated, it is removed.

## CallableFromPacks

`CallableFromPacks` represents callable parameter-lane composition, not a first-class Pack value.

It may remain as symbolic callable-construction IR while Pack proper types are removed.

It should eventually be renamed to lane/variadic terminology if the architecture no longer uses Pack as a semantic concept.

## Kind-level Pack representations

Compiler kind machinery such as `PackRepr` or TypePack kinds must be audited separately.

The rule is:

- representation kinds for symbolic variadic lanes may survive;
- any kind whose sole purpose is proper first-class Pack identity must disappear.

Do not delete useful variadic compile-time algebra merely for naming purity.

## Reflection planner

The runtime descriptor planner currently converts:

```text
RuntimeOverlayTypeNode::Tuple
    → RuntimePlan::Tuple

RuntimeOverlayTypeNode::Pack/OpenPack
    → RuntimePlan::Pack
```

The final planner converts all proper ordered-product runtime nodes to the one complete Tuple shape from spec `21`.

This eliminates the current labeled-Tuple rejection.

## Descriptor projection

Projecting `TypeDescriptor::Tuple(shape)` produces:

- canonical Unit for closed empty;
- closed runtime Tuple node for other shapes with both tails closed;
- open runtime Tuple node otherwise (after spec 02 canonicalization).

It never produces a Runtime Pack node.

## Portable executable type recipes

Current portable executable type recipes contain both Tuple and Pack-like recipe variants, including historical `Tuple`, `TupleLabeled`, and `Pack`.

Executable schema V39 and ATTRIBUTES V2 already support OpenTuple recipes in the G1e/G1f implementation records. Specs 29 and 31 own the remaining recipe migration and independent schema/ABI admission policy.

The runtime target defined here is:

```text
canonical or explicitly admitted compatible portable recipes
    ↓ validated decode and contextual relocation (29, 31)
canonical Tuple/OpenTuple RuntimeTypeRef (Unit where required)
```

New artifacts should eventually encode one Tuple recipe family.

## Runtime call-key packs

Internal names such as `RuntimeCallKeyPack` describe callable evidence lanes, not first-class Pack values.

These are not automatically removed by Stable Tuples.

They should be evaluated by the same test as symbolic TypePack nodes:

> Does this structure encode private call-shape evidence, or a proper public Pack type/value?

Private call-shape evidence may survive under neutral naming.

## Runtime field names

Fields such as:

```text
rest_arm_pack
arguments: RuntimeTypeRecipe
site_pack
```

must be audited semantically.

If a field denotes the complete argument Tuple type, it should migrate to Tuple/arguments terminology.

If it denotes private call-key lanes, it may remain specialized but should not imply public Pack identity.

## Canonicalization boundary

Historical Pack identity should be eliminated as early as practical when loading or constructing runtime type nodes.

Preferred boundary:

```text
old metadata/artifact form
    ↓ decode, validate, establish compatibility (31)
canonical runtime Tuple type node or reject/rebuild
```

Downstream:

- relation;
- membership;
- reflection;
- specialization;
- type tests;

then operate on one model.

## No permanent dual-mode relation

Avoid a final architecture where every runtime type subsystem contains:

```rust
match node {
    Tuple(..) => ...
    Pack(..) => same_algorithm_but_other_identity(...)
}
```

That preserves the duplication Stable Tuples is intended to remove.

Compatibility belongs at the import/source migration edge.

## Historical metadata-validation gap

At the original specification baseline, durable metadata validation checks Tuple topological references and rejects `Optional` presence, but the closed `TypeNode::Tuple` path does not itself enforce several canonical invariants:

- the Tuple node itself has kind `Type`;
- every element node has proper kind `Type`;
- no duplicate fixed labels;
- no unlabeled positional entry after the labeled phase has begun.

(At that baseline, `OpenTuple` checked element kind but still needed ordering/duplicate checks.)

At that baseline, the downstream semantic importer called `TypeStore::tuple`, which enforced proper element types, label uniqueness, and lane order with assertions. That is too late for hostile/corrupt artifact input. G1b–G1f record checked formation, contextual graph/metadata validation and recipe improvements; this historical gap is retained as rationale, not a claim that those fixes remain unimplemented. See 26/29 for portable validation.

The Stable Tuple artifact/metadata validator must reject these malformed shapes **before** semantic interning so validation fails closed rather than reaching an assertion/panic.

The same validation rule must be applied consistently to closed Tuple, open Tuple, and compatibility-decoded historical Pack shapes.

## Validation

Runtime Tuple node construction validates:

- fixed positional entries precede labeled entries;
- labels are unique exact canonical Symbols;
- fixed entry types are valid proper runtime types;
- typed remainders are valid proper runtime types;
- remainder structure is legal for the Tuple type;
- Unit canonicalization where applicable.

Forged artifact recipes fail closed before publication.

## Cache/interning identity

Runtime overlay interning/hashing uses the complete canonical Tuple shape.

Two equivalent shapes arriving from different historical forms must intern to the same semantic node where the runtime interner permits canonical sharing.

No cache key may include “originated from Pack syntax” after canonicalization.

## Performance

Unification must not make closed fixed Tuple runtime types more expensive merely because open/labeled forms are supported.

A reasonable representation keeps:

- compact closed node for the common fixed case;
- open node only when remainder metadata exists.

Labels are already optional fields on `RuntimeTupleElement`.

## Required tests

Tests must cover:

- closed positional Tuple recipe;
- closed labeled Tuple recipe;
- mixed Tuple recipe;
- open positional Tuple;
- open labeled Tuple;
- both open lanes;
- Unit;
- generic template instantiation through all forms;
- runtime membership for Tuple root/view/metadata-backed Tuple;
- descriptor round trip;
- compatibility Pack recipe canonicalization;
- runtime type equivalence after canonicalization;
- no new Runtime Pack node produced by source compilation;
- no downstream Pack branch required for canonical runtime relation/membership.

## Deletion gate

Runtime proper Pack nodes may be removed when:

- semantic TypeData proper Pack nodes stop being produced;
- runtime overlay constructors canonicalize Pack compatibility input to Tuple;
- template instantiation uses Tuple only;
- reflection uses complete Tuple shape;
- membership/relation use Tuple only;
- portable artifact decoding has a versioned compatibility route.

The artifact schema must follow this semantic target rather than dictate it.

## Capacity and reified authority

The abstract shape/type calculus does not impose the host's coordinate-width limit (02, 25). Physical counts, lane ranges, storage offsets, invocation layouts and serialized operands each have their own checked representability boundary. Validate additions, conversions and referenced table bounds before publishing a concrete object, executable or imported recipe. A resource/capacity failure must not change a successfully established abstract type or allow wraparound to another slot. Legacy metadata with unrecoverable label order, identity or required-entry topology is incompatible and rejected/rebuilt; no best-effort guess is authoritative.

Canonical runtime type identity and descriptor identity preserve canonical declaration topology, including the distinction between Typed(Any) and Unconstrained; runtime membership uses their equivalent admission bounds. A required bottom component is retained in reflected shape, and no actual inhabited value satisfies it. Runtime Option membership must be compatible with the instantiated checked result recipe even through erasure to Any and later type tests (11, 25); the actual concrete payload's narrower type is not a license to construct an incompatible invariant generic instantiation.

Portable recipes are versioned and tied to canonical semantic roots and environment substitution. Validate closed, open, scoped and compatibility-decoded shapes before interning. Revalidate ordered fixed labels, proper payload kinds, remainder legality, required presence and Unit/bottom normalization, then verify result/receiver/callable evidence at its owning site. Reject malformed products before executable publication, including host-side validation of legacy artifacts; do not rely on a trusted constructor assertion to handle corrupt input.
