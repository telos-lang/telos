# TDR-0001 — Classes are closed by default

| Status | Basis | Recorded | Authority |
| --- | --- | --- | --- |
| Accepted | Existing rule | 2026-12-31 | [Class Model §§15–20, 23](../spec/lang/objects/class-model.md#17-subclassability-is-opt-in) and [Source Declarations §§1–2](../spec/lang/objects/source-declarations.md#1-declaration-modifiers) |

## Decision

An ordinary Telos class is closed to subclassing by default. To allow direct
subclasses, the class author writes `base` on the parent declaration.
`sealed base` limits that permission to children declared in the parent's
module.

A class can inherit without granting anyone permission to inherit from it.

## Problem

Suppose a lexer exports a class for each kind of token. A client wants to
specialize one of them. Does making a token visible also promise that the
lexer will support subclasses of it? If it does, even a module that never
intended to offer an extension point can acquire downstream subclasses.
Removing that permission later breaks those clients.

The lexer also needs a finer choice. It may want to control which classes sit
immediately below `Token`, allow clients to specialize `Word`, and know that
`Comma` has no subclasses anywhere. A single distinction between public and
private cannot express all three choices.

## Rules and boundaries

### Direct superclass eligibility

For `class Child is Parent {}`, the checker resolves `Parent` to its
declaration and consults the policy on that declaration.

| Parent declaration | Child in the same module | Child in another module |
| --- | --- | --- |
| `class Parent {}` | Forbidden | Forbidden |
| `base class Parent {}` | Permitted | Permitted |
| `sealed base class Parent {}` | Permitted | Forbidden |

The policy belongs to the [nominal class identity](../spec/lang/objects/class-model.md#5-class-names-are-bindings-not-semantic-identity).
Importing the class under an alias leaves its declaring module unchanged.
If a later REPL binding shadows the name, existing subclasses retain their
original parent.

Each row decides only whether the proposed parent permits the child.
Visibility, acyclicity and constructor obligations still apply. A failed
check prevents the new superclass relationship from taking effect. The
[hierarchy invariant](../spec/lang/objects/class-model.md#23-class-creation-must-preserve-hierarchy-validity)
applies before publication, including during bootstrap, VM class creation
and executable loading.

### What remains independent

Every class declaration is [closed to reopening](../spec/lang/objects/class-model.md#16-class-declarations-are-closed),
including a `base` class. Creating a subclass introduces a fresh identity.
It leaves the parent's members, layout and own superclass intact. The
[`final` modifier](../spec/lang/objects/final-members.md) controls replacement
of individual members.

`abstract base class Shape {}` permits subclasses and forbids direct
instances. A concrete child must satisfy outstanding abstract requirements.
It does not inherit the parent's explicit abstractness. Adding `sealed` to
form `sealed abstract base` also limits direct children to one module.

The public constructor on `class Ticket() {}` lets a caller create a ticket
without granting permission to extend `Ticket`. A
[protected constructor or member](../spec/lang/objects/source-declarations.md#1-declaration-modifiers)
requires `base`.

An [object's attached class](../spec/lang/objects/object-declarations.md#16-the-attached-class-is-non-inheritable)
can inherit from an eligible parent but can never be a parent itself.
Otherwise an instance of a subclass would also belong to the singleton
class's type.

In the [parallel metaclass hierarchy](../spec/lang/objects/class-model.md#10-the-metaclass-hierarchy-is-parallel-to-the-instance-hierarchy),
the generated metaclass mirrors `base` and `sealed` so that the class-side
relationship follows the same policy. Explicit abstractness stays on the
instance side.

## Worked cases

Consider these declarations in module `lexer`. They omit constructors so
that the only question is which superclass relationships are legal.

```telos
export sealed base class Token {}
export base class Word is Token {}
export class Comma is Token {}
```

Both children are legal because `lexer` owns `Token`. Now consider each
addition independently. In `editor`, assume the three names are imported
from `lexer`. These are expected outcomes.

| Module | Proposed declaration | Result and reason |
| --- | --- | --- |
| `lexer` | `class Keyword is Token {}` | Allowed. The direct child belongs to the declaring module. |
| `editor` | `class Keyword is Token {}` | Semantic error `class.sealed_superclass_outside_module`. Importing `Token` leaves ownership with `lexer`. |
| `editor` | `class Keyword is Word {}` | Allowed. The direct parent is `Word`, whose own declaration says `base`. |
| `lexer` | `base class OxfordComma is Comma {}` | Semantic error `class.not_base`. The modifier on `OxfordComma` would govern its own children. `Comma` permits none. |

Remove just `base` from `Word`. Its relationship to `Token` remains legal,
but `class Keyword is Word {}` now fails even inside `lexer`.

An invalid parent declaration fails earlier. Both `sealed class Token {}`
and `abstract class Token {}` fail during parsing. The respective messages
contain `modifier.sealed_requires_base` and `modifier.abstract_requires_base`.
The word `base` is contextual. In `class Child is base.Shape {}` it names
the qualifier of `Shape`.

## Reasons and alternatives

The [original decision](#history) rejected making every class subclassable by
default. That option saves a modifier on every intended parent. It also lets
clients extend `Comma` simply because its author omitted a restriction.
With explicit `base`, a maintainer can see which classes support subclasses
without searching for clients that depend on them.

The [current rule for abstract classes](../spec/lang/objects/class-model.md#191-abstract-classes)
preserves the same convention. Even an abstract parent must say `base`. An
author who wants a class with neither direct instances nor subclasses can
write `class Phantom {}`. Telos [supplies no implicit constructor](../spec/lang/objects/classes.md#no-implicit-default-constructor)
for that declaration.

The lexer example lets us compare another option today. A transitive
`sealed` rule would keep the entire family in one module. It would also
forbid `editor` from extending `Word`. Checking each direct parent lets the
author choose which branches clients can extend.

## Consequences

The HTTP package declares [`ServerDriver`](../../packages/http/src/server/driver.telos)
as an exported `base` class. [`NativeServerDriver`](../../packages/http/src/server/native.telos)
and [`MockServerDriver`](../../packages/http/src/testing/mock_driver.telos)
extend it in other modules. Both are exported and neither permits further
subclasses. Removing `base` from `ServerDriver` would break both declarations.
Adding `sealed` would also break them, even though all three belong to the
same package.

Neither edit changes a method signature. A consumer that caches hierarchy
information must still notice the change in the parent's policy.

For a class without `base`, the absence of proper subclasses follows from the
declaration alone. For a `sealed base` class, listing every direct child
can still miss a descendant such as `Keyword` in another module.

Reconsider the scope of `sealed` if a language feature needs a complete,
module-local set of descendants. Any such proposal must explain what happens
to the legal `editor` subclass. The default for an unmarked class can remain
unchanged.

## Evidence and limits

This reading of the source on 2026-12-31 includes local changes to the
object specifications, parser, semantic checker, runtime and HTTP examples
on top of `201284b75`. No compiler or runtime tests were run for this record.

| Boundary | What the source establishes |
| --- | --- |
| Source syntax | [`is_class_base_modifier_at` and `parse_class`](../../telos-ast/src/parser.rs) recognize contextual `base` and reject `sealed` or `abstract` without it. |
| Semantic hierarchy | [`query_hierarchy_edge`](../../telos-semantic/src/db/query.rs) records the parent's hierarchy dependency and checks its [`ClassInheritancePolicy`](../../telos-semantic/src/types/relation.rs). Rejection produces a [diagnostic](../../telos-semantic/src/diagnostic.rs) with no effective superclass edge. |
| Portable classes | [Semantic export](../../telos-semantic/src/artifact/export.rs) writes both flags in `HierarchyEdgeRecordV2`. [`validate_classes` and `validate_class_policy_authority`](../../telos-core/src/artifact/validate.rs) check superclass relationships, metaclass agreement and current executable recipes against semantic policy. |
| Runtime creation | [`Bytecode::Class`](../../telos-core/src/vm/dispatch.rs) and artifact preallocation call [`validate_declared_superclass`](../../telos-core/src/vm/api.rs) before creating a declared class. [`install_primordial_policy`](../../telos-core/src/artifact/materialize.rs) applies validated policy to existing bootstrap objects. |

### Privileged creation

The ordinary source check compares module identities. The VM exempts
[privileged Universe modules](../../telos-core/src/vm/mod.rs) from its sealing
check when they declare a child. The artifact validator's
`sealed_extension_allowed` permits a cross-module edge when both modules
belong to the built-in Universe. The conditions differ for a privileged child
with a sealed parent outside the Universe. Whether such a pair can reach
the VM check during bootstrap remains unverified. Neither path grants this
privilege to an ordinary importing module.

Generated variants of a data sum follow a [separate rule](../spec/lang/product/sums-and-variants.md).
The validator distinguishes those relationships in `is_sum_variant_edge`.

### Old encodings

[Semantic hierarchy rows before V17](../../telos-compiler-artifact/src/semantic/aggregates.rs)
decode with `is_base = true` and `is_sealed = false`. Conversion of
[executable class recipes from schemas 1–4](../../telos-compiler-artifact/src/executable/module.rs)
supplies `is_base = true` and retains the old seal. Those formats lacked an
explicit `base` field. An old executable still has to pass the loader's
compatibility checks.

### What the fixtures cover

The [inheritance fixture](../../telos-core/tests/fixtures/language/classes/class_inheritance_super.telos)
expects a child to call its base implementation. The
[negative fixture](../../telos-core/tests/fixtures/language/classes/negative/runtime_error_superclass_reparent_rejected.telos)
expects `class.not_base` before the attempted runtime reparenting.
[`explicit_abstractness_crosses_inheritance_modifiers`](../../telos-semantic/tests/semantic/foundations/class_instantiation.rs)
checks the modifier combinations. The [artifact validation tests](../../telos-core/src/artifact/validate.rs)
include `class_policy_authority_rejects_each_independently_mutated_recipe_flag`,
which changes one flag at a time. None of those fixtures establishes the
two-module example end to end.

## History

The [archived registry](../decisions-old/README.md) dates
[archived TDR-0110, Class subclassability is opt-in](../decisions-old/accepted/0110-class-subclassability-is-opt-in.md)
to 2026-11-13. Its earlier text at
`eebb0af7c:docs/decisions/accepted/0110-class-subclassability-is-opt-in.md`,
under "Rejected alternative," preserves the reason for requiring `base`.
[Archived TDR-0053](../decisions-old/accepted/0053-classes-are-closed.md)
addresses reopening, a separate question.

The archived account allowed an abstract class without `base`. The current
[Class Model §19.1](../spec/lang/objects/class-model.md#191-abstract-classes)
and parser require `abstract base`. This record follows the current rule.
The 2026-11-13 date applies only to the original subclassing decision.
