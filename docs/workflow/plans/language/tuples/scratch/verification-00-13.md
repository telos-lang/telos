# Stable Tuples 00–13 verification audit

**Status:** Source-grounded verification record  
**Scope:** `docs/workflow/plans/language/tuples/spec/00` through `13`  
**Worktree:** `feat/const-data`

## Result

The architectural direction survives verification: the current implementation does not establish a fundamental semantic need for a separate first-class Pack ordered product, and the proposed Stable Tuples split between one public Tuple semantic identity and specialized unobservable invocation/static representations is technically coherent.

The verification did, however, find several places where the first draft was too loose or assumed a simpler implementation boundary than the current source actually provides. Those specifications were corrected in place.

This audit records the source facts, corrections, and remaining implementation choices so later work can distinguish verified current behavior from intentional target behavior.

## Source areas reviewed

The pass checked, among other files:

- `packages/universe/src/tuple.telos`;
- `packages/universe/src/pack.telos`;
- `packages/universe/src/unit.telos`;
- `packages/universe/src/collection/range.telos`;
- `telos-ast/src/lexer.rs`;
- `telos-ast/src/parser.rs`;
- `telos-ast/src/ast.rs`;
- `telos-semantic/src/types/store.rs`;
- `telos-semantic/src/types/type_member.rs`;
- `telos-semantic/src/types/projection.rs`;
- `telos-semantic/src/types/annotation.rs`;
- `telos-semantic/src/checker/expression.rs`;
- `telos-semantic/src/runtime_intrinsic.rs`;
- `telos-semantic/src/signature.rs`;
- `telos-core/src/product/view.rs`;
- `telos-core/src/primitive/tuple.rs`;
- `telos-core/src/primitive/index.rs`;
- `telos-core/src/value/mod.rs`;
- `telos-core/src/vm/data.rs`;
- `telos-core/src/vm/runtime_intrinsic.rs`;
- `telos-core/src/compiler/lib/associated.rs`;
- `telos-core/src/compiler/lib/expr.rs`;
- `telos-common/src/runtime_intrinsic.rs`;
- `telos-native-meta/src/types.rs`;
- `telos-native-meta/src/primitive.rs`;
- `telos-native-surface/src/generated.rs`;
- `telos-compiler-artifact/src/executable/instruction.rs`;
- normative Tuple laws under `docs/spec/lang/typing/type/type.tuple.md`;
- recognized-product and Pack/binder decisions/specifications already identified by `raw/report-1.md`.

## Verified semantic foundation

### Tuple/Pack proper-type duplication

The current semantic store gives Tuple and Pack the same structural element representation and the same positional/labeled remainder representation. `PackTypeElement` aliases `TupleTypeElement`.

The split therefore remains nominal at the proper ordered-product layer rather than being forced by incompatible shape semantics.

### Tuple open lanes are already normative

The canonical Tuple laws already specify independently open positional and labeled lanes, typed/unconstrained remainders, ordered labels, and lane-wise subtyping.

Stable Tuples is not inventing open Tuple semantics to replace Pack. It is making the existing Tuple algebra the sole first-class ordered-product algebra.

### Negative compile-time Tuple indexing already exists

`type.tuple` law T0663 requires end-relative negative indexing for `Tuple::At<I>`.

The initial Stable Tuples draft incorrectly treated negative `At<I>` as conditional. `05-tuple-type-member-algebra.md` now preserves the existing normative rule explicitly.

### Empty Tuple is already Unit throughout core machinery

The following were verified:

- source declares `Unit = Tuple<>`;
- `Value::class` maps the Unit immediate to `tuple_class`;
- `VM::tuple_view_value` treats Unit as an empty Tuple view;
- static `intern_tuple([])` returns static Unit;
- runtime type/reflection code already maps Unit into Tuple semantics.

The Stable Tuples rule removing EmptyPack therefore aligns with the existing Tuple nullary identity rather than requiring a new Unit/Tuple bridge.

## Type-member corrections

### Current `Positionals`, `Labeled`, and `Entries` are pack-domain operations

Current intrinsic signatures are:

```text
TuplePositionals -> TypePack
TupleLabeled     -> LabeledTypePack
TupleEntries     -> CompleteTypePack
```

and current projection normalization returns internal pack-domain terms for those operations.

Stable Tuples intentionally changes `Positionals` and `Labeled` into proper Tuple-type projections.

### `Entries` is redundant after unification

If the complete Tuple entry shape becomes a proper Tuple type, the natural replacement is:

```text
T::Entries = T
```

No production Telos source was found relying on `Tuple::Entries` beyond the Tuple/type-member infrastructure and tests.

The verified specification therefore retires `Entries` rather than preserving a permanent identity type member. A compatibility projection may normalize directly to `Self` during migration.

### Unconstrained `Element`

Current `TupleElement` normalization leaves an unconstrained remainder symbolic.

Semantically, however, an unconstrained remainder can contain any proper value type, so its least upper element bound is `Any`.

The target spec now makes `Element = Any` normative for a Tuple containing an unconstrained remainder and records the current symbolic result as an implementation gap.

## Ordinal syntax correction

### Current lexer consumes `.5` as a Float

The lexer has an explicit leading-dot Float rule:

```rust
b'.' if next_is_digit => scan_number()
```

and numeric scanning explicitly recognizes the leading-dot Float form.

Therefore `t.0` currently does not reach `parse_property_name` as `Dot + Int`. It is not enough to modify the property parser.

### Required lexical context

`06-structural-ordinal-access.md` now requires lexical disambiguation:

- postfix `expression.0` is ordinal access;
- expression-start `.5` remains a Float;
- `x + .5` remains a Float after an expression-requiring operator;
- a statement-terminating newline ends postfix eligibility.

The current lexer already tracks significant-token/newline state, so this is implementable without making the lexer aware of Tuple types.

### Current AST is named-property-only

`GetPropertyExpr` currently stores:

```rust
property: String
```

The verified spec now requires either a property-key enum or a dedicated ordinal-access AST node. Ordinals must not become numeric getter selector strings.

The parser also has downstream assumptions that `Expr::GetProperty` always names behavior: assignment rewriting turns it into `SetPropertyExpr`, record-construction target extraction turns it into a path segment, and trailing-closure attachment turns it into a method call. Those consumers must branch on named versus ordinal property kind. In particular, `t.0 = value` must be rejected as immutable/non-assignable structural access rather than manufactured into a numeric setter.

## Structural projection correction: lane-relative identity

This was the most important correction in the pass.

### Total logical index is insufficient

The first draft used one total `logical_index` as canonical structural projection identity.

That fails for a valid open Tuple type such as:

```telos
(*: Int, name: String)
```

The fixed label `name` is guaranteed and has fixed labeled-lane index zero, but its total runtime offset depends on how many positional values inhabit the open positional remainder.

### Canonical coordinate

The corrected model is:

```text
Positional(i)
Labeled(i)
```

with zero-based lane-relative indexes.

For a closed value:

```telos
("a", "b", other: "c")
```

`t.2` and `t.other` both canonicalize to:

```text
Labeled(0)
```

Source spelling remains source/diagnostic metadata and is not part of semantic projection identity.

### Current implementation explains the old limitation

Current closed-Pack structural property resolution publishes `DataExpansionField { logical_index, ... }` and is guarded by `pack.is_closed()`.

Stable Tuples removes that closed-only restriction for fixed Tuple labels by publishing a lane-relative structural projection instead.

### Runtime lowering

A root-backed `Labeled(i)` projection computes:

```text
runtime positional length + i
```

only at the representation boundary.

A slice/view uses its labeled backing range. A virtual Tuple maps the lane slot directly to its scalar slot. A metadata-backed Tuple maps the same lane slot to metadata.

No fixed label search is required.

## Projection fingerprint correction

The first draft included source coordinate kind (ordinal versus label) in canonical projection identity.

That was incorrect.

When `.2` and `.other` address the same component of the same owner shape, they must have the same canonical semantic projection/fingerprint.

The source form remains available through AST/source-index metadata but does not create distinct artifact or optimizer identity.

## Current structural-property precedence verified

`synthesize_get_property` currently attempts structural Record and closed-Pack fields before class fields/getters.

Therefore the Stable Tuples rule:

```text
fixed structural Tuple label
before
ordinary getter/member lookup
```

matches existing structural-property precedence.

The target expands the rule to Tuple and to fixed labels whose lane-relative slot remains known under open tails.

## Executable probe: current open Tuple label access

The scratch package `/tmp/telos-tuple-pack-verify` was checked with the current release Archon against this worktree.

These type forms both check successfully:

```telos
type D = (*: Int, name: String)
type E = (Int, *: String, name: Symbol)
```

and this accessor also checks without a diagnostic:

```telos
fn readName(_ value: D) -> String {
  return value.name
}
```

That success does **not** mean the desired structural projection already exists. `synthesize_get_property` has no Tuple structural branch; after ordinary getter resolution misses, it reaches `analyze_unresolved_application(... DispatchMissing)`, which records unknown `DynamicMessageSend` knowledge with no exact callable target. The runtime Tuple-specific `doesNotUnderstand` implementation is then what makes an unknown getter label meaningful at execution.

This verifies the exact defect Stable Tuples is correcting: current source can work, but it is accepted through the dynamic-message fallback rather than a statically typed product-slot projection.

## DNU compatibility break made explicit

Current Tuple source uses `doesNotUnderstand` plus `findLabel` to turn unknown getter sends into runtime Tuple label lookup.

Stable Tuples removes this bridge.

The verified spec now explicitly states that a receiver typed only as `Any`/`Dynamic` does not gain `.label` merely because the runtime object is a Tuple. A caller must have static Tuple shape evidence or use an explicit runtime Symbol lookup path.

## Lowering and bytecode correction

### Current generic product slot path

Current Pack/Record/Data structural access can lower through:

```text
DataExpansionField
→ GetDataProductSlot
```

The VM's current `read_data_product_slot_or_represented` handles Pack, Record, and Data, not Tuple.

### Proposed Tuple path

The verified target is conceptually:

```text
GetTupleSlot { lane, index }
```

rather than a total logical index.

The exact opcode encoding is deferred to the artifact specification.

### Existing narrowing defect discovered

Semantic `GetDataProductSlot` lowering carries `logical_index: u32`, but current compiler emission uses an unchecked `as u16` conversion for the bytecode operand.

Stable Tuples must not copy this pattern. The Tuple opcode must either carry a sufficiently wide index or prove/check a schema limit before narrowing.

This is an existing implementation defect/constraint discovered by the spec verification; it is not caused by Tuple unification.

## Public Tuple API verification

### `Self::AssociatedType` syntax is valid

Repository source uses `Self::Item`, `Self::Output`, and many other associated type references extensively.

Therefore target signatures such as:

```telos
positionals -> Self::Positionals
at(_ index: Int) -> Option<Self::Element>
```

are syntactically credible Telos rather than placeholder syntax.

### Current Dynamic API is genuinely present

Current Tuple source has Dynamic multiplexing for subscript/get/default/fallback behavior and a private `access` helper.

The Stable Tuples target intentionally replaces primitive access with typed Int/Symbol/Range routes.

### Existing convenience overloads must not disappear accidentally

The first draft omitted current default-value and lazy-fallback forms.

`10-typed-tuple-public-api.md` now records that migration must either:

- replace them with honest key-specific typed conveniences; or
- deprecate/remove them explicitly in favor of Option composition.

They may not silently survive as Dynamic multiplexors.

### `rawFromList` still has callers

Current `TupleZipIter` and Bytes code call `Tuple.rawFromList`.

The verified spec now states that this selector cannot simply be deleted when raw wrappers are cleaned up; callers must first move to an internal construction facility or an honest typed conversion.

## `labelAt` stabilization

Current Tuple documentation describes `labelAt` as zero-based labeled-lane access.

However the current host primitive reuses the generic end-relative index normalizer, so negative indexes happen to work.

The target now deliberately defines `labelAt` as non-negative zero-based shape introspection and treats current negative acceptance as an implementation accident.

This distinguishes:

- element indexing, where end-relative negative indexes are normative;
- label-lane shape indexing, where they are not required.

## Native metadata correction

The first draft required native metadata itself to carry every exact dependent Tuple signature.

Current `TypeExprSpec` cannot express arbitrary associated type projections such as `Tuple::Element` or `Self::Positionals`.

Existing raw Tuple primitives use `Unknown` metadata for dependent positions, while the source declaration supplies the more precise contract.

The corrected rule is:

> The Universe source declaration must remain fully typed. Native binding must be authenticated and must not weaken that source contract.

Two implementation choices remain valid:

1. extend native metadata with canonical type-member projection terms; or
2. retain source-owned dependent typing with explicitly erased/unknown host ABI slots under authenticated native binding.

Removing raw wrappers does not need to block on option 1.

## Runtime intrinsic correction

### Current shape vocabulary

Current `RuntimeIntrinsicFastShape` contains unary `TupleValue`.

It does **not** contain a binary Tuple-plus-immediate-Int shape.

Therefore adding fast `TupleAt`/`TupleLabelAt` lanes requires a real schema extension such as:

```text
TupleValueImmediateInt
```

and possibly `TupleValueSymbol` if dynamic Symbol lookup is later intrinsified.

This affects common runtime-intrinsic metadata, native-surface shape specifications, portable artifact encoding, semantic export/materialization, validation, guards, and VM execution.

The spec now records that dependency explicitly.

### Current `TupleSize`

`TupleSize` already exists, is bound to the current internal `rawSize`, and executes through the Tuple raw-size kernel. The semantic layer contains special wrapper certification for the public source `size` forwarding getter.

Stable Tuples can therefore move intrinsic authority directly to a public native `size` and remove the Tuple-specific wrapper proof.

## Dynamic access verification

### Integer indexing

Current Tuple indexing already uses total order and end-relative negative indexes.

The target preserves that.

The internal raw helper accepts integral Float values because Dynamic-era callers can reach it. The final typed public route is intentionally `Int` only.

### Range semantics

Current Tuple slicing obtains bounds through `Range.rawSliceBounds(size)`, which implements:

- end-relative negative bounds;
- clamping to sequence limits;
- inclusive-to-half-open upper-bound normalization.

Tuple then treats normalized `start > end` as empty.

`13-dynamic-tuple-access.md` now records those semantics explicitly while changing the physical result to an O(1) Tuple view.

### Dynamic label lookup

Current materialized Tuple shape already stores labels separately from values. The target shape-level lookup cache is therefore compatible with existing descriptor ownership and avoids per-value maps.

The exact small-shape/hash threshold remains an implementation tuning choice.

## Mechanical validation

After corrections:

- all 14 specification files are present;
- code fences are balanced;
- internal cross-references among `00`–`13` resolve;
- no stale target `Tuple::Entries: Type` declaration remains;
- no stale `TupleElementAt` name remains;
- no target spec retains Pack as a positive first-class semantic authority;
- lane-relative projection terminology is used by the accessor/lowering specifications.

The files remain untracked in the worktree. Git's ordinary diff check does not validate untracked contents by itself, so direct content validation was used rather than relying on that command alone.

## Verified current facts versus target changes

| Area | Current fact | Stable Tuples target |
| --- | --- | --- |
| Empty Tuple | Unit | Preserve |
| Unit runtime class | Tuple class | Preserve |
| Open Tuple tails | Supported/normative | Preserve and make canonical |
| `At<I>` negative | Normative | Preserve |
| Tuple labels | Ordered/unique | Preserve |
| Tuple property fast path | Missing | Add structural projection |
| Pack property fast path | Closed Pack only | Migrate/generalize to Tuple |
| Projection coordinate | total `logical_index` in current expansion-field path | lane-relative Tuple slot |
| Tuple DNU labels | Runtime fallback exists | Remove |
| Tuple raw wrappers | Present | Remove |
| Native dependent metadata | Incomplete/Unknown slots | Typed source + authenticated host binding |
| TupleSize intrinsic | Exists | Rebind to public `size` |
| Indexed Tuple intrinsic shape | Missing | Add explicitly |
| Tuple slicing | Copies | O(1) view target |
| Pack slicing | O(1) | Migrate useful machinery to Tuple |
| Static empty Tuple | Unit | Preserve |
| `Entries` | CompleteTypePack projection | Retire |
| Public Pack | First-class | Fully retire |
| Call argument windows | Already specialized | Preserve, rename Pack-derived internals later |

## Remaining deliberate decisions

The following are not defects in `00`–`13`; they are intentionally left for later atomic specs or implementation selection:

1. whether native metadata gains first-class associated-type projection terms or keeps source-owned dependent signatures with erased host slots;
2. exact bytecode encoding and operand width for lane-relative Tuple slots;
3. whether default/fallback Tuple convenience APIs receive new typed forms or are deprecated;
4. exact runtime representation of Tuple root versus slice/view objects;
5. exact shape-level dynamic-label lookup threshold and cache placement;
6. whether view-producing Tuple operations themselves receive runtime-intrinsic operations after the view representation lands;
7. final renaming of internal `TypePack`/variadic-lane compiler IR;
8. artifact version/cutover policy for old Pack identities;
9. reflection metadata-backed Tuple representation and projection fusion;
10. rest-window virtualization and escape-triggered materialization.

Those decisions belong to the subsequent Stable Tuples specification tranche rather than being guessed inside the semantic/API foundation.
