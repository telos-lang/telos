# Wave A production prerequisites

**Status:** implementation-ready plan; production source remains untouched.

This work package contains the semantic/runtime changes that must land before the
Wave A Telosdoc shadow can be promoted. The documentation itself is staged in
`../work/shadow-universe/wave-a/`; this file owns the implementation changes
needed to make that shadow truthful.

## Goals

Wave A has three prerequisite corrections:

1. make the root `Any` class declaration the sole source declaration of the top
   proper type;
2. restore the accepted split between `Object.identityHash` and capability-gated
   ordinary `Hash.hash`;
3. widen `Behavior.superclass` so the shared Class/Metaclass surface can represent
   parallel metaclass inheritance.

These changes are related by the class/type tower but should be implemented as
separate reviewable commits or patch slices.

---

# A1 — one canonical `Any`

## Accepted model

There must be one public declaration:

```telos
export primitive abstract base class Any { ... }
```

That declaration has two semantic projections:

```text
instance-domain form
  TypeData::Any
  = top proper type

class-object projection
  TypeData::ClassObject { declaration: universe.any.Any }
  = runtime class object Any
```

In type position, `Any` denotes `TypeStore::any()`.

In value position, `Any` denotes the runtime class object whose represented
instance domain is that same top proper type.

The current duplicate:

```telos
intrinsic type Any
```

in `packages/universe/src/type/type.telos` exists only because semantic bootstrap
currently assigns the canonical `TypeData::Any` node to
`universe.type.type.Any`. That indirection must be removed.

## A1.1 Canonical declaration identity

### File

`telos-semantic/src/typing_builtins.rs`

### Current problem

`TypingBuiltins::any` is hard-coded as:

```rust
any: find("type", "Any")?,
```

and its docs name `universe.type.type.Any`.

### Required change

Resolve `TypingBuiltins::any` from the canonical root-class identity:

```rust
crate::core_surface::universe_declaration(UniverseKey::Any)
```

or equivalently from `UniverseKey::Any.source_path() == ["any"]`.

Do not retain a generic leaf-name fallback. Canonical builtin recognition is by
exact source identity.

A clean implementation is to replace the current
`typing_module(leaf) + find(leaf, name)` helper with a path-aware helper:

```rust
find_at(&["any"], "Any")
find_at(&["type", "type"], "Never")
find_at(&["type", "type"], "Type")
...
```

or use `UniverseKey::Any` directly for `Any` and keep the existing typed
submodule helper for the remaining classifiers.

### Snapshot authority

`TypingBuiltins::from_snapshot` must validate the root class declaration as a
normal declaration. No artifact session may reconstruct a removed
`universe.type.type.Any` identity.

### Tests

Extend `typing_builtins.rs` tests to assert:

- `builtins.any == universe_declaration(UniverseKey::Any)`;
- the source catalog contains that declaration;
- classification of the root class declaration returns `TypingBuiltin::Any`;
- no lookup of `universe.type.type.Any` is required.

---

## A1.2 Canonical source-nominal form

### Files

- `telos-semantic/src/declarations.rs`
- `telos-semantic/src/session.rs`

### Architectural rule

Every semantic path that materializes the **instance form** of the root Any
class must produce `store.any()`, never
`store.nominal_form(universe.any.Any, Kind::Type)`.

Do not make generic declaration constructors consult
`TypingBuiltins::shared()`; that would add avoidable bootstrap/global-state
coupling.

Instead add one declaration-layer helper based on core-surface identity:

```rust
pub(crate) fn canonical_source_nominal_form(
    store: &mut TypeStore,
    declaration: &DeclarationId,
    kind: KindId,
) -> TypeId {
    if kind == KindId::TYPE
        && *declaration
            == crate::core_surface::universe_declaration(
                telos_native_meta::UniverseKey::Any,
            )
    {
        store.any()
    } else {
        store.nominal_form(declaration.clone(), kind)
    }
}
```

The exact spelling may differ, but there must be one helper owning this rule.

### Required call sites

Use the helper in all source-nominal construction paths, including:

1. `insert_source_nominal_with_result_kind` in `declarations.rs`;
2. `NominalDeclarationHeader::from_signature_with_result_kind`;
3. the initial class shell in `session.rs` around the
   `Statement::Class` structural-recompute pass;
4. the later zero-parameter shell refresh that currently assigns
   `store.nominal_form(declaration, result_kind)`;
5. the generic-header refresh path that currently assigns
   `store.nominal_form(declaration, kind)`;
6. any retained/incremental reconstruction path that can recreate a class
   declaration form independently of the previous snapshot.

The important invariant is:

```text
declarations.get(universe.any.Any).form == store.any()
```

for cold source bootstrap, fresh workspace analysis, incremental re-analysis,
and artifact-backed reconstruction.

### Class-object projection must remain nominal

Do **not** canonicalize the class-object projection:

```rust
store.class_object_type(universe.any.Any)
```

must remain a `TypeData::ClassObject` projection. This is what distinguishes
the runtime class object `Any` from the top proper instance type it denotes.

---

## A1.3 Value-position versus type-position `Any`

### Files

- `telos-semantic/src/checker/expression.rs`
- `telos-semantic/src/types/annotation.rs`

### Type position

The existing annotation logic is correct in principle:

```rust
TypingBuiltin::Any => store.any()
```

Keep canonical type-position resolution.

### Value position

The expression checker currently special-cases `TypingBuiltin::Any` alongside
`Never` and `Type`:

```rust
TypingBuiltin::Any => Some(ctx.store.any())
```

and then types the expression as a generic reified type form.

That is wrong once `TypingBuiltin::Any` identifies a real class declaration.
The value-position expression must take the ordinary class-declaration path:

```text
expression type
  class_object_type(universe.any.Any)

denotation
  TypeForm(store.any())
```

Therefore remove `TypingBuiltin::Any` from the expression-level
`canonical_form` shortcut. Keep `Never` and `TypeAlias` there because they
remain classless/static forms.

The normal `declaration_info` branch will then provide:

- the class-object value type;
- the canonical `info.form == store.any()` denotation established by A1.2.

### Regression tests

Add source-level semantic tests proving both contexts:

```telos
let t: Type = Any
let c: Class = Any
let m: Meta<Any> = Any
```

and verify:

- `Any` in an annotation means the top type;
- `Any` as an expression is a class object;
- `Any.class` is the root metaclass object;
- type-form reflection of `Any` still produces the top proper type;
- class-object reflection does not collapse to the instance form.

---

## A1.4 Remove the duplicate source declaration

### File

`packages/universe/src/type/type.telos`

Remove:

```telos
intrinsic type Any
```

and remove `Any` from that module's export list.

Do not add a compatibility alias under the same module. A second source
declaration would reintroduce two identities.

### Source imports

Audit imports that explicitly name:

```telos
from universe.type.type import Any
```

They must resolve to the canonical prelude/root-class `Any`, or explicitly
import from `universe.any` when a direct import is required.

A broad `rg` check must leave no source dependency on
`universe.type.type.Any`.

---

## A1.5 Artifacts, API presentation, and stable identity

`TypeData::Any` remains a first-class portable type-form variant. Do not
replace it with a nominal portable type merely because its source owner is now
a class declaration.

The artifact model should continue to encode:

```text
instance type Any
  TypeV1::Any

class object Any
  TypeV1::ClassObject { declaration = universe.any.Any }
```

Review:

- `telos-semantic/src/metadata/export.rs`;
- `telos-semantic/src/artifact/type_import.rs`;
- `telos-semantic/src/api_surface.rs`;
- stable declaration references in `telos-compiler-artifact`.

Existing `TypeData::Any` serialization/import code should remain valid; the
change is declaration ownership, not the portable top-type representation.

### Tests

Add an artifact round-trip fixture that exports/imports both:

- a function using `Any` as a parameter/result type;
- a value containing the class object `Any`.

Assert they remain distinguishable after import.

---

## A1.6 Prelude resolution

### File

`telos-semantic/src/prelude.rs`

The prelude already inserts the identity stored in `builtins.any`.

After A1.1 this must point to `universe.any.Any`.

Add a test that bare `Any` resolves to the root class declaration identity and
that annotation resolution still canonicalizes it to `TypeData::Any`.

---

## A1.7 Runtime identity

The runtime already owns a single root class handle:

```rust
CoreClasses::any_class
```

and `UniverseKey::Any.source_path()` is already `["any"]`.

No new runtime class should be allocated.

The migration is semantic/bootstrap alignment with an already-existing runtime
truth.

---

# A2 — `Object.identityHash` versus ordinary `Hash.hash`

## Accepted model

```text
Object.identityHash
  identity-derived digest for identity-bearing objects

Hash.hash
  canonical hash paired with the type's key-equivalence relation
```

`Object` must not become a universal `Hash` capability merely because every
heap object has an identity.

## A2.1 Split the current overloaded primitive

### File

`telos-core/src/primitive/object.rs`

The current `object_hash` function does two different jobs:

1. identity-digest fallback for object handles/immediates;
2. structural hashing for Data/ADT values.

That implementation is also called directly by
`TypeDescriptor.structuralHash` and several tests.

Do **not** simply rename the existing function to `identityHash`.

Refactor into two layers.

### Internal structural helper

Extract the current structural/value hashing algorithm into an internal helper,
for example:

```rust
pub(crate) fn structural_value_hash(
    vm: &mut VM,
    receiver: &Value,
) -> VmDriveResult<Value>
```

This helper may continue to:

- hash data singleton identity;
- hash Data descriptors plus logical components;
- hash ADT variant identity plus components;
- use existing canonical component `hash` sends.

Update `TypeDescriptor.structuralHash` and direct structural-hash tests to call
this helper.

### Public Object primitive

Add a primitive bound to:

```telos
Object::identityHash
```

with selector `"identityHash"`.

Its semantics should be only the identity-bearing object digest.

For ordinary object/class/module/etc. heap references, hash the stable runtime
handle identity using the same 53-bit `hash_code` folding convention.

The primitive should not silently supply structural hashes for `Value` /
`Data` receivers. Source dispatch should make that impossible; direct native
misuse should fail closed rather than reintroduce universal hashing.

A helper such as:

```rust
fn object_identity_hash(...)
```

should validate that the receiver belongs to the Object stratum (or otherwise
is a runtime object for which identity semantics are defined).

## A2.2 Universe source

### File

`packages/universe/src/object.telos`

Replace:

```telos
primitive hash -> Int
```

with:

```telos
primitive identityHash -> Int
```

using the staged Telosdoc from Wave A.

Do not add an unconditional `impl Hash for Object`.

## A2.3 Native surface

Update the primitive macro registration in
`telos-core/src/primitive/object.rs` from `"hash"` to
`"identityHash"`.

Regenerate:

`telos-native-surface/src/generated.rs`

with the repository's canonical native-surface generator/check.

Also update stale Rust docs that refer to structural hashing as being “behind
`Object#hash`”.

## A2.4 Structural hash callers

Audit every direct `object_hash` call.

Known callers currently include:

- `TypeDescriptor.structuralHash`;
- data-runtime structural hash tests;
- attribute-representation tests;
- object-model identity-hash tests.

Classify each caller:

```text
object identity test
  -> object_identity_hash

Data/descriptor structural test
  -> structural_value_hash
```

Do not preserve the overloaded helper name.

## A2.5 Tests

Add/adjust tests proving:

- the same object has stable `identityHash`;
- two aliases of one object produce the same result;
- `Object` no longer advertises a plain `hash` member through its base
  surface;
- an arbitrary Object does not satisfy `T |= Hash` solely by inheritance;
- lawful `Hash` types still expose `hash`;
- Data/TypeDescriptor structural hashing produces the same values as before
  the refactor;
- generated native-surface check passes.

Do not require distinct objects to have distinct identity hashes; hashes may
collide.

---

# A3 — `Behavior.superclass -> Option<Behavior>`

## Accepted model

`Behavior` is the shared superclass of `Class` and `Metaclass`.

Therefore the shared reflection member must represent:

```text
ordinary class superclass
  Class

metaclass superclass
  Metaclass

root special case
  Any.class.superclass == Class
```

The current `Option<Class>` result is too narrow.

## A3.1 Universe source

### File

`packages/universe/src/behavior.telos`

Change:

```telos
native superclass -> Option<Class>
```

to:

```telos
native superclass -> Option<Behavior>
```

Use the Wave A shadow comment.

## A3.2 Native signature metadata

### File

`telos-core/src/primitive/class.rs`

Change the primitive declaration metadata:

```rust
returns = "Option<Behavior>"
types = "() -> Option<Behavior>"
```

The runtime implementation itself can continue to return the actual superclass
class-object handle; both Class and Metaclass runtime objects are Behaviors.

No hierarchy algorithm change is required.

## A3.3 Generated native surface

Regenerate `telos-native-surface/src/generated.rs`.

The generated portable/native signature must agree with the source declaration.

## A3.4 Typechecker/API compatibility audit

Search source and tests for assumptions that:

```telos
someBehavior.superclass : Option<Class>
```

Callers that only traverse `Behavior` need no conceptual change.

Callers that require an ordinary class must narrow explicitly rather than rely
on an incorrect shared result type.

## A3.5 Tests

Keep existing runtime parallel-rule tests and add source/semantic tests proving:

```telos
let ordinary: Behavior = Dog.superclass.unwrap
let meta: Behavior = Dog.class.superclass.unwrap
```

and:

- `Dog.superclass` points to `Animal`;
- `Dog.class.superclass` points to `Animal.class`;
- `Any.class.superclass` points to `Class`;
- the API artifact/native surface reports `Option<Behavior>`.

---

# Recommended implementation order

## Commit/slice A1 — canonical Any ownership

1. add canonical source-nominal-form helper;
2. route cold/bootstrap + incremental shell/header construction through it;
3. repoint `TypingBuiltins::any` to `UniverseKey::Any`;
4. remove the value-expression shortcut for Any;
5. remove `intrinsic type Any` from Universe source;
6. reconcile stale specs/inventories;
7. run semantic + artifact tests.

Do not mix identityHash changes into this slice. If A1 breaks, the failure should
be attributable to top-type/class-object ownership only.

## Commit/slice A2 — identity hash split

1. extract structural hash helper;
2. add/rename the Object identity primitive;
3. update direct callers;
4. update Universe source;
5. regenerate native surface;
6. run object/data/reflection/hash tests.

## Commit/slice A3 — superclass typing

1. change Universe source result type;
2. change native signature metadata;
3. regenerate native surface;
4. update typechecker/API tests.

## Commit/slice A4 — Telosdoc promotion

Only after A1–A3 are green:

1. refresh `work/shadow-universe/wave-a/` from production;
2. reapply/reconcile the documentation-only portions;
3. regenerate `wave-a.patch`;
4. verify the non-comment diff contains only the now-intended production changes;
5. promote comments;
6. run Telosdoc parser/link/example/render checks.

---

# Verification matrix

| Layer | Required evidence |
| --- | --- |
| Universe source catalog | only root `universe.any.Any` owns public Any |
| Typing builtins | `TypingBuiltin::Any` classifies root class identity |
| TypeStore | declaration instance form for root Any is exactly `store.any()` |
| Class-object typing | value-position Any has class-object type, not generic Type value type |
| Annotation typing | annotation `Any` resolves to top proper type |
| Prelude | bare Any resolves to root class declaration |
| Runtime | existing `CoreClasses::any_class` remains the sole root class handle |
| Artifact | `TypeV1::Any` and root Any class-object projection remain distinct |
| Hash surface | Object has `identityHash`, ordinary `hash` remains capability-gated |
| Structural hash | Data/descriptor structural hashes remain unchanged |
| Superclass | Class and Metaclass parent reflection typechecks as Behavior |
| Native surface | generated source matches all renamed/widened declarations |
| Docs | Wave A links/examples/render clean after promotion |

---

# Failure modes to guard against

## Two semantic Any forms survive

Symptom:

```text
store.any() != declarations[Any].form
```

This invalidates subtype/reflection identity even if source compilation appears
successful.

## Any class object collapses into Type value

Symptom: value-position `Any` is typed like `Type` rather than a class object.

Cause: retaining the expression-level `TypingBuiltin::Any -> store.any()`
shortcut.

## Incremental analysis reintroduces a nominal Any

Symptom: cold analysis passes but an edit/reanalysis changes the declaration form
from `TypeData::Any` to `TypeData::Nominal`.

Cause: one shell refresh path still calls `store.nominal_form` directly.

## identityHash accidentally becomes structural hashing

Symptom: two distinct identity objects with equal state receive a hash derived
from state because the old overloaded `object_hash` body was merely renamed.

## structural descriptor/data hashes change

Symptom: TypeDescriptor/Data hash tests regress after identityHash split.

Cause: structural callers were redirected to the identity primitive instead of
the extracted structural helper.

## metaclass superclass fails typechecking

Symptom: runtime edges remain correct but `Dog.class.superclass` cannot be
assigned to `Behavior`.

Cause: source/native/generated signature disagreement.

---

# Exit criteria

Wave A prerequisites are complete only when:

- there is no `universe.type.type.Any` declaration or semantic dependency;
- root `universe.any.Any` owns both canonical top-type denotation and runtime
  class-object projection;
- value-position and type-position `Any` are both correct;
- `Object.identityHash` exists and Object no longer owns universal ordinary
  `hash`;
- structural hash behavior remains unchanged;
- `Behavior.superclass` is typed as `Option<Behavior>` throughout source,
  native metadata, generated surface, and artifacts;
- focused semantic/runtime/artifact/native-surface tests pass;
- the refreshed Wave A shadow diff is clean and promotion-ready.
