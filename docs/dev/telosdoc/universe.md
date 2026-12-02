# Universe documentation guidance

`packages/universe` defines the vocabulary developers use to understand Telos itself. Its documentation therefore has stricter requirements than ordinary application code.

## 1. Universe documentation is a developer-facing semantic reference

Foundational Universe declarations MUST be understandable without consulting `docs/spec/lang`.

The language specification remains authoritative for language conformance, but public Telosdoc must restate the semantic facts required for correct API use in ordinary developer language.

Do not write:

```telos
/// Implements TYPE-ONE-MEMBERSHIP through the canonical runtime membership kernel.
```

Write:

```telos
/// Tests whether `value` belongs to the represented type.
```

and explain the observable membership semantics if they are non-obvious.

## 2. Establish the conceptual domain

Universe declarations often cross domains that share similar names. Documentation MUST identify the domain of the declaration.

Important domains include:

- ordinary runtime values;
- proper types that classify values;
- reified type-level forms;
- kinds that classify type-level forms;
- class objects;
- metaclasses and class-side behavior;
- semantic type reflection;
- exact runtime class reflection;
- dynamic/gradual boundaries.

A comment that says only 'represents a type' is inadequate when several of these domains are possible.

## 3. Define public vocabulary locally

Foundational comments SHOULD define essential terms on first use rather than assuming spec knowledge.

Recommended developer-facing definitions:

- **proper type** — a type that classifies Telos values;
- **type-level form** — a reified type-level entity, including proper types and type constructors;
- **kind** — the classifier of a type-level form;
- **class object** — the first-class runtime value associated with a class declaration;
- **metaclass** — the runtime class of a class object;
- **instance type** — the proper nominal type denoted by a class object.

Once established, use these terms consistently throughout Universe.

`Any` has one public identity: the root `primitive abstract base class Any` is also the top proper type, and the `Any` class object is the runtime value denoting that type. Do not document or introduce a separate `intrinsic type Any`.

## 4. Required contrasts

Certain declarations MUST document nearby concepts because confusion would change program meaning.

| Declaration | Required contrast |
| --- | --- |
| `AnyForm` | `AnyForm` vs `Type` vs `Any` |
| `TypeForm<K>` | form classifier vs ordinary value type |
| `Type` | proper type values vs arbitrary type-level forms |
| `Kind` | kind vs proper type |
| `Meta<C>` | `Meta<C>` vs `Class` vs `Metaclass` |
| `Class` | class object vs instance; `Class` vs `Meta<C>` |
| `Metaclass` | class object vs runtime metaclass; `Metaclass` vs `Meta<C>` |
| `SubtypeOf<B>` | static subtype evidence vs runtime testability |
| `TestOf<B>` | runtime membership capability vs ordinary `Type` |
| `Any` | root class and top proper type vs the more specific `AnyForm` type for reified forms |
| `Dynamic` | gradual boundary vs proper type |

## 5. Type-system comments may contain developer-friendly specifications

Type-system documentation should state stable semantic laws directly when developers need them.

For example, `Meta<C>` should say that a class object for a subtype of `C` is accepted. `Kind::Type` should say that it classifies proper types. `TestOf<B>` should explain what successful narrowing guarantees.

These are not forbidden 'spec leakage'. They are the public contract.

What must not leak is the specification's internal presentation: invariant IDs, proof terminology, registry owners, migration gates, solver data structures, or compiler-stage language.

## 6. Reflection must identify what is being observed

Telos has both class reflection and semantic type reflection. Documentation MUST not blur them.

For example:

```telos
let dog = Dog()
dog.class
```

observes the exact runtime class object, while type reification may preserve semantic type information not reducible to runtime class identity.

Any reflection API should state which identity/domain it exposes.

## 7. Class and metaclass documentation

The class model should be teachable from `Class`, `Metaclass`, and `Meta<C>` documentation alone at a basic level.

At minimum, developers should learn:

```text
instance d
  └─ d.class = Dog              exact runtime class object

class object Dog
  ├─ denotes the nominal instance type Dog
  ├─ may inhabit Meta<Animal> when Dog <: Animal
  └─ Dog.class = Dog's metaclass

metaclass Dog.class
  └─ participates in class-side inheritance
```

Do not describe `Meta<C>` as a metaclass. In Telos these are distinct concepts.

## 8. Kind documentation

`Kind` should teach the analogy:

```text
type  : classifies ordinary values
kind  : classifies type-level forms
```

Then show at least one proper type and one unapplied constructor:

```text
Int       : Type
List      : TypeForm<(Type) -> Type>
List<Int> : Type
```

Deep binder/telescope mechanics belong on the relevant advanced declarations (`Parameter`, `BinderMode`, `Bound`, `BoundType`) rather than overwhelming the top-level `Kind` comment.

## 9. Avoid implementation vocabulary in public Universe comments

Public comments SHOULD NOT use the following unless the term itself is a public API concept being documented:

- canonical kernel;
- witness synthesis;
- semantic pool;
- lowering;
- slot/handle representation;
- compiler-owned;
- closedness traversal;
- runtime descriptor internals;
- monomorphization/cache details.

Replace implementation descriptions with the developer-visible guarantee.

## 10. Prefer examples that expose category boundaries

For foundational types, examples should often contrast two nearby concepts instead of demonstrating a trivial call.

For example, `Meta<C>` benefits more from:

```telos
class Animal {}
class Dog is Animal {}

let c: Meta<Animal> = Dog
```

than from a synthetic construction of a `Meta` value.

## 11. Keep advanced details close to the declaration that owns them

Do not turn every foundational comment into the full language manual.

`Kind` should establish what kinds are and when they matter. `Kind::Bound` can explain bound levels. `TypeForm.apply` can explain application. `TestOf.narrow` can explain narrowing guarantees.

The documentation set should be self-sufficient as a network of API docs, not as five enormous comments duplicating the entire specification.