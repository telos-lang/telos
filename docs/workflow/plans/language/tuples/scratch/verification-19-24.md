# Stable Tuples 19–24 verification audit

**Status:** Source-grounded verification record  
**Scope:** static Tuple representation/evaluation, reflection shape/laziness/fusion, runtime type representation  
**Also corrected:** `02-tuple-type-shape-and-open-lanes.md`

## Result

The `19`–`24` tranche remains architecturally sound after a second source audit, but the verification found several implementation defects and over-specified assumptions that required corrections.

The central unification still holds:

- current static Pack owns backing/slice/labeled capabilities that static Tuple lacks;
- current Pack reflection owns ordered labels and independent open-lane tails that Tuple reflection lacks;
- runtime Tuple and Pack proper-type nodes reuse essentially the same ordered-product element/remainder machinery;
- those capabilities can move under Tuple without preserving a second public Pack identity.

The corrections are significant because they establish where compatibility canonicalization, validation, and lazy representation must be stricter than the current implementation.

## Static representation: capability migration is valid

Current `StaticValueData::Tuple` points to a flat `Box<[StaticValueRef]>`.

Current Pack uses:

```text
StaticPackBacking
    positionals
    labels
    labeled_values

StaticPackData
    backing
    positional_start / positional_len
    labeled_start / labeled_len
```

and already supports O(1) slice composition over shared backing.

This continues to validate migrating the backing/view technique into Tuple.

### Correction: compact static roots

The first draft of spec `19` made every Tuple ID identify a full range descriptor, effectively making even ordinary roots pay four slice-range fields.

That was unnecessary.

Spec `19` now requires:

```text
ordinary static Tuple root
    → complete backing, no per-slice range tax

proper static Tuple view
    → backing + positional/labeled ranges
```

The exact Rust layout remains open; the root may itself be the backing.

## Static semantic children versus representation dependencies

Current Pack `value_edges` walks the **entire backing**, including hidden values outside a visible slice.

This initially looked like a semantic graph defect, but deeper tracing showed that `value_edges` is also used as a physical dependency-closure mechanism:

- `StaticValueStore::copy_value_from`;
- metadata reachability checks;
- artifact/static graph export.

Current Pack copying reconstructs the complete backing and then reconstructs the slice.

Therefore spec `19` was corrected to distinguish:

### Semantic visible children

Only visible entries participate in:

- Tuple ordinary equality;
- Tuple exactness when evaluated;
- Tuple semantic/content hashing;
- ordinary type derivation;
- iteration/indexing.

### Physical backing dependencies

If an export/copy operation preserves shared backing, hidden backing children remain required representation dependencies.

A later artifact format may either:

1. preserve shared backing and encode those hidden physical dependencies; or
2. compact a view at the boundary and serialize only its visible Tuple.

The existing `value_edges` API must not simply be redefined to visible-only without migrating all dependency-closure consumers.

## Static equality, exactness, and hashing

The current static store exposes `semantic_eq`, which is Telos ordinary equality. It is not a generic static `===` implementation.

Spec `19` now distinguishes the two.

For Tuple ordinary equality:

```text
visible positional count
ordered visible labels
visible child ordinary equality
```

are semantic; backing identity is not.

If static evaluation handles `===`, it follows the language Tuple exactness law separately.

Current static hashing exposes another migration requirement:

- static Tuple hash/fingerprint currently sees only its flat positional children;
- static Pack hash includes visible lane lengths, ordered labels, and labeled child hashes;
- Tuple and Pack use different family discriminator tags.

The unified Tuple hash must migrate the label-aware Pack behavior, and old Pack values must canonicalize to Tuple before new Stable Tuple fingerprints are computed. A historical Pack family tag cannot survive as hidden semantic identity.

## Static evaluator: verified functionality gap

Current static evaluation rejects:

```rust
TupleLiteralEntry::Labeled { .. }
TupleLiteralEntry::Expand { .. }
```

with `UnsupportedExpression`.

Current runtime compilation already supports both through static Tuple construction or the private argument builder.

Spec `20` correctly requires static evaluation parity for statically knowable Tuple constructions.

## Computed Tuple label checker defect

The deeper audit found a current ordinary typing defect, not merely a static-evaluator omission.

`synthesize_tuple_literal` uses `product_label_name`.

For `ProductLabel::Computed`, that helper returns `None`, and the composed Tuple type can feed that `None` into:

```rust
TupleTypeElement { label: None, ty }
```

which means “positional entry”.

Runtime construction, however, sends the same entry through:

```text
PackReserveComputedLabel
→ require Symbol
→ labeled lane
```

### Executable confirmation

The current release checker was probed with:

```telos
fn computedLabelAsPositional(_ label: Symbol) -> (Int,) {
  return ([label]: 1)
}

fn computedLabelAsLabeledOpen(_ label: Symbol) -> (**: Int) {
  return ([label]: 1)
}
```

The checker rejected only the second function and reported:

```text
required (**: Int)
proven   (Int)
```

An isolated probe containing only `computedLabelAsPositional` also checks with:

```text
checked tuple-pack-verify 0.1.0: no errors
```

Thus the dynamically labeled runtime value is currently accepted as positional `(Int)`.

This confirms a soundness-facing lane-classification defect.

### Correct target rule

Spec `02` now states:

- exact known Symbol → fixed labeled entry;
- runtime Symbol whose exact identity is unknown → conservatively widen the **labeled** lane;
- invalid non-Symbol → reject according to computed-label semantics;
- never represent an unknown computed label as positional.

A conservative current-algebra result such as:

```telos
(**: V)
```

is sound for one unknown label of value type `V`, even though it loses exact cardinality.

A dynamic label cannot prove a required fixed target label.

## Static label canonicalization defect

The same audit found lossy handling of statically spelled Symbol labels.

Current checker `product_label_name` behaves approximately as:

```text
Name(name)
    → name

Selector { name, labels }
    → name              // slots discarded

Subscript
    → None
```

This is wrong for an ordered product whose labels are exact Symbols.

The runtime/compiler's `canonical_symbol` and the static evaluator's `canonical_symbol_spelling` already encode selector/subscript Symbols correctly.

Current anonymous-product lowering is narrower still: `static_product_label` accepts only `SymbolLiteralKind::Name`, so other exact Symbol labels miss the static-product path.

Specs `02` and `20` now require one canonical exact-Symbol normalization authority across checker, lowering, static evaluation, compiler, reflection, and artifact identity.

Selector patterns are not exact Symbol labels and must be rejected rather than converted to an unknown/positional label.

## Static residual Pack is first-class value state

The residual audit verified that `StaticResidualData::Pack` is not private call assembly.

It is created specifically for the intrinsic Pack data constructor, carries a proper Pack `result_type`, has `StaticValueDomain::ValueType`, and specializes back into `intern_pack_static_values`.

Current residual forms are:

```text
Tuple {
    elements,
    result_type
}

Pack {
    positionals,
    labels,
    labeled_values,
    result_type
}
```

Spec `20` therefore correctly migrates them into one lane-capable Tuple value residual.

Private call-shape/argument IR remains separate and is not converted into a first-class Tuple residual merely because it has positional/labeled lanes.

## Reflection shape: Pack carries information Tuple lacks

Current public reflection has:

```text
TypeDescriptor::Tuple(PositionalPack<TypeDescriptor>)
TypeDescriptor::Pack(PackShapeDescriptor)
```

The Pack shape retains:

- positional/labeled fixed entries;
- labels;
- positional tail;
- labeled tail.

The Tuple case does not.

The runtime descriptor materializer explicitly rejects labeled runtime Tuple descriptors, and open Tuple forms have no current canonical Tuple descriptor case.

This validates moving the richer shape algebra to `TypeDescriptor::Tuple`.

## Tuple fixed-entry presence

Durable metadata `TupleElementRef` carries a generic `StructuralMemberPresenceRef`, but Tuple semantic elements themselves do not have optional presence.

Normative Tuple specs/tests explicitly reject optional Tuple entries.

The metadata validator already rejects `Optional` for closed/open Tuple nodes.

Spec `21` now makes this explicit:

- Tuple fixed entries are always required;
- `TupleElementDescriptor` needs no presence field;
- forged optional Tuple metadata fails closed rather than being silently converted to required.

## Complete remainder reflection

The audit verified complete remainder semantics are lane-wise.

Spec `21` now states precisely:

```text
(***: Any)
    → positionalTail = Typed(Any)
      labeledTail    = Typed(Any)

(***: ...)
(...)
    → positionalTail = Unconstrained
      labeledTail    = Unconstrained
```

A complete remainder cannot coexist with separate `*`/`**` remainder declarations after canonical normalization.

## Symbolic variadic Tuple reflection boundary

The first draft of spec `21` overclaimed that fixed entries plus tails could reflect every Tuple type.

Current semantic/metadata types can retain:

```text
TupleFromPacks { positionals, labeled }
```

where a variadic lane such as `*Ts` is still heterogeneous and unresolved.

That cannot be represented exactly by a homogeneous `*: Any` or `**: Any` tail.

Spec `21` now distinguishes:

- canonical fixed/open-remainder Tuple shapes → reflected exactly by `TupleShapeDescriptor`;
- unresolved symbolic variadic lane compositions → fail closed until specialized, unless a future public symbolic-lane descriptor algebra is added.

No approximation to an unconstrained/Any tail is permitted.

Current `DescriptorPlan` already blocks `TupleFromPacks`, so this preserves existing fail-closed behavior rather than hiding the limitation.

## Lazy reflection: current eager path confirmed

Current descriptor materialization does:

```text
plan child descriptors
→ recursively reify every child
→ collect Vec<Value>
→ positional_pack
→ finish_pack_value
```

and route/declaration reflection uses `positional_pack` broadly.

This validates specs `22` and `23`.

## Existing reflection view precedent

Current route reflection already implements:

```rust
RouteView {
    backing: Arc<[Value]>,
    start,
    len,
}
```

with O(1):

- count;
- index;
- sub-window.

Its source explicitly describes payloads as frozen at acquisition.

It is not currently Tuple, but it directly validates the immutable shared-backing/view technique.

## Metadata lifetime constraints

`RuntimeTypingRegistry` owns loaded pools as:

```rust
Vec<Arc<LoadedSemanticMetadata>>
```

and pool registration is append-only.

These are suitable stable metadata authorities.

However, not every descriptor path is pool-keyed:

- `reify_published_slot` accepts a borrowed `&SemanticMetadataBundle`;
- direct `reify_descriptor_plan` may consume a transient plan.

Spec `22` now requires such producers to:

- promote to owned stable backing;
- reference registered pool identity;
- or fall back to dense Tuple materialization.

A borrowed planner slice cannot escape.

## Runtime-overlay lifetime constraint

The installed runtime type overlay is append-only, but its transaction layer creates **provisional IDs**.

Dropping an uncommitted transaction discards those nodes.

Therefore a lazy reflection Tuple may use:

- committed overlay identity;
- or owned immutable overlay backing;

but never a provisional transaction-local overlay ID.

Spec `22` now records that explicitly.

## Reflection snapshot semantics

Lazy reflection must not turn snapshot reflection into a live query.

Dynamic route reflection currently captures:

- immutable route payload;
- captured methods;
- reflected descriptor state;
- `world_version`.

Specs `22` and `23` now require lazy/fused reflection over mutable runtime domains to retain equivalent acquisition snapshot/viewer authority.

Later Tuple element access may not rescan the current dispatch world and produce different elements after mutation.

## Runtime proper-type duplication

Current runtime overlay has:

```text
Tuple
OpenTuple
Pack
OpenPack
```

using the same `RuntimeTupleElement` and remainder concept.

Current semantic store likewise has:

```text
Tuple / TupleFromPacks
Pack / PackFromPacks
```

with `PackTypeElement = TupleTypeElement`.

This still validates spec `24`'s one-proper-Tuple runtime target.

## RuntimeTypeRecipe boundary

Current:

```rust
enum RuntimeTypeRecipe {
    Closed(RuntimeTypeRef),
    Template(RuntimeTypeRef),
}
```

does not encode Tuple-versus-Pack itself.

The distinction is inside the referenced type graph.

Therefore `Closed/Template` does not need redesign solely for Stable Tuples.

## Unit type representation correction

The first draft risked implying that every zero Tuple type should physically become `Tuple([])`.

Current semantic behavior is better:

```text
TypeStore::open_tuple([], Closed, Closed)
    → TypeData::Unit
```

and durable metadata has `TypeNode::Unit`.

Spec `24` now preserves a dedicated canonical Unit type node/handle as the zero-entry representation.

The invariant is:

```text
Unit == Tuple<>
```

semantically, not “there may never be a specialized zero-entry type node”.

Reflection still maps Unit to the closed empty Tuple descriptor and maps that descriptor back to canonical Unit.

## Runtime-overlay Pack order defect

A major existing defect was found in:

`telos-core/src/typing/overlay.rs`.

Current Pack/OpenPack interning runs:

```rust
elements.sort_by(|left, right| left.label.cmp(&right.label))
```

This conflicts with normative semantics:

- Tuple and Pack are ordered products;
- labeled order is semantic;
- semantic Pack fingerprints iterate ordered elements;
- ordered-product subtyping compares labeled fixed entries by lane position and label.

Stable Tuples must not inherit this sorter.

Compatibility Pack input must preserve original ordered lanes while canonicalizing directly to Tuple.

Spec `24` now requires a regression test proving:

```text
(a: A, b: B) != (b: B, a: A)
```

through runtime type-recipe materialization.

## Durable metadata validation gap

Current closed `TypeNode::Tuple` validation rejects optional presence and validates topological child indices, but does not itself validate:

- Tuple node kind is `Type`;
- child type nodes have kind `Type`;
- labels are unique;
- positional entries do not appear after labeled entries.

`OpenTuple` already checks node/child kind but still lacks duplicate/order validation.

The semantic importer later calls `TypeStore::tuple/open_tuple`, whose canonicalizer enforces these facts with assertions.

That is too late for hostile/corrupt artifact input.

Spec `24` now requires all canonical Tuple topology checks to happen in metadata/artifact validation before semantic interning, including compatibility-decoded old Pack shapes.

## Portable recipe boundary

Current executable artifact materialization still has separate portable forms such as:

```text
Tuple
TupleLabeled
Pack
```

that produce different runtime nodes.

This is intentionally deferred to the next versioned artifact tranche.

The semantic/runtime target is now precise enough to design that cutover.

## Verified invariants after correction

| ID | Invariant |
| --- | --- |
| `ST-M01` | Static Tuple gains positional/labeled backing plus O(1) views. |
| `ST-M02` | Ordinary static Tuple roots do not pay per-slice range metadata. |
| `ST-M03` | Empty static Tuple/view canonicalizes to Unit. |
| `ST-M04` | Static semantic equality/hash observe visible Tuple shape, not backing identity. |
| `ST-M05` | Physical dependency closure may include hidden backing values when backing sharing is preserved. |
| `ST-M06` | Labeled/expanded Tuple static evaluation requires checker-authenticated construction evidence. |
| `ST-M07` | Runtime-computed labels remain labeled-lane contributions; they never become positional. |
| `ST-M08` | Fixed labels use exact canonical Symbol identity, including selector/subscript shape. |
| `ST-M09` | Proper Pack value residuals migrate into one lane-capable Tuple residual. |
| `ST-M10` | Tuple reflection shape preserves fixed labels and independent lane tails. |
| `ST-M11` | Tuple fixed entries are always required. |
| `ST-M12` | Symbolic heterogeneous variadic lanes are never approximated as open homogeneous tails. |
| `ST-M13` | Reflection ordered sequences are semantic Tuple values. |
| `ST-M14` | Metadata-backed reflection Tuples require durable owned/registered authority. |
| `ST-M15` | Lazy/fused reflection preserves acquisition snapshot semantics. |
| `ST-M16` | Reflection size/index/slice cost scales with the observed subset. |
| `ST-M17` | Runtime overlay converges to one proper Tuple family. |
| `ST-M18` | Historical Pack label order must be preserved during compatibility canonicalization. |
| `ST-M19` | Canonical Unit may remain a specialized zero-Tuple type node. |
| `ST-M20` | `RuntimeTypeRecipe::{Closed,Template}` may remain unchanged. |
| `ST-M21` | Type-level variadic lane IR may remain specialized without restoring proper Pack identity. |
| `ST-M22` | Malformed Tuple metadata must fail in validation, not downstream assertions. |
| `ST-M23` | Artifact compatibility canonicalizes old Pack identity before downstream runtime semantics/fingerprints. |

## Next dependency

The next specification tranche remains the versioned artifact cutover, but the verification adds explicit requirements for it:

1. semantic Tuple schema must validate kind/order/duplicate-label invariants before interning;
2. old Pack wire forms must preserve ordered labels during canonicalization;
3. static graph schema must distinguish semantic visible content from backing-preservation dependencies;
4. Pack static family discriminator/fingerprint identity must disappear after compatibility import;
5. portable `Tuple`/`TupleLabeled`/`Pack` recipes must converge on one Tuple recipe family;
6. compatibility readers must normalize before relation, membership, reflection, and new fingerprint computation;
7. old unsupported symbolic variadic reflection must remain fail-closed rather than approximated.

No compiler/runtime implementation was changed during this verification pass.
