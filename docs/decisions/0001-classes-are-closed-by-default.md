---
id: TDR-0001
title: "Classes are closed by default"
status: accepted
basis: existing-rule
decided: "2026-11-13"
recorded: "2026-12-31"
updated: "2027-01-01"
summary: "A class admits direct subclasses only when declared base. A sealed base class admits them only in its own module."
topics: ["classes", "inheritance", "module boundaries"]
authority: ["../spec/lang/objects/class-model.md#17-subclassability-is-opt-in", "../spec/lang/objects/source-declarations.md#1-declaration-modifiers"]
related: []
origin: "archived TDR-0110"
evidence_revision: "d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765"
---

# TDR-0001 — Classes are closed by default

## Decision

**Only the author of a class can grant permission to subclass it.** An ordinary `class` admits no subclasses. Writing `base` on the parent opens that class to direct subclasses. Writing `sealed base` limits direct subclasses to the module that declares the parent.

A class can inherit from another class without granting the same permission to its own clients.

## Context

A lexer exports `Token`, `Word` and `Comma`. It needs to know every direct kind of token it defines. An editor should be able to specialize `Word` for syntax highlighting, while all clients should be able to use `Comma` exactly as the lexer defines it.

Exporting the three names answers who can refer to them. The lexer still needs to express three different inheritance policies. A single flag indicating that a type is public or extensible cannot encode all three.

## Rules

### Check the direct parent's declaration

For `class Child is Parent {}`, resolve `Parent` to its [nominal class identity](../spec/lang/objects/class-model.md#5-class-names-are-bindings-not-semantic-identity). Read that declaration's inheritance policy and, if it is sealed, compare its declaring module with the child's declaring module.

| Parent | Child in the same module | Child in another module |
| --- | --- | --- |
| `class Parent {}` | Reject with `class.not_base` | Reject with `class.not_base` |
| `base class Parent {}` | Allow | Allow |
| `sealed base class Parent {}` | Allow | Reject with `class.sealed_superclass_outside_module` |

“Allow” settles only this check. The parent must also be visible, the hierarchy must be acyclic and the child must satisfy construction and member requirements. A failed inheritance check leaves the child without the proposed superclass edge. The [hierarchy invariant](../spec/lang/objects/class-model.md#23-class-creation-must-preserve-hierarchy-validity) applies before the relationship becomes visible to consumers.

Aliases do not move a declaration between modules. A later REPL binding of the same name cannot redirect an existing subclass to a different parent. Two modules in the same package still count as distinct modules.

### A seal stops at the next class

A direct child of a sealed parent chooses its own policy. A child declared `base` can have children in other modules. Knowing all direct children of a sealed class therefore gives no general proof that all descendants live in its module.

### Keep four permissions separate

| Question | What decides it |
| --- | --- |
| Can another declaration add a subclass? | The direct parent's `base` and `sealed` modifiers. |
| Can code reopen the existing class? | [Class declarations are closed](../spec/lang/objects/class-model.md#16-class-declarations-are-closed) even when the author permits subclasses. A subclass has a fresh identity and its own layout. |
| Can code instantiate the class? | Abstractness and [constructor availability](../spec/lang/objects/classes.md#no-implicit-default-constructor). A public constructor on `class Ticket() {}` permits construction. It grants no inheritance permission. |
| Can a subclass replace a particular member? | The [member rules](../spec/lang/objects/final-members.md), including `final`. |

An `abstract base` class cannot be instantiated directly. Explicit abstractness stays on the declaring class. A concrete child must discharge outstanding abstract requirements. A `sealed abstract base` also restricts its direct children to its module. A protected member or constructor requires `base`.

An [object declaration's attached class](../spec/lang/objects/object-declarations.md#16-the-attached-class-is-non-inheritable) may inherit from an eligible parent. It cannot itself admit children, since another instance in that hierarchy would violate the singleton guarantee. The [generated metaclass](../spec/lang/objects/class-model.md#10-the-metaclass-hierarchy-is-parallel-to-the-instance-hierarchy) mirrors its class's `base` and `sealed` policy so the class-side hierarchy remains consistent.

## Examples

### A child can call its parent without becoming a parent

This program follows the [inheritance fixture](../../telos-core/tests/fixtures/language/classes/class_inheritance_super.telos).

```telos
base class Animal {
  speak() -> String {
    return "..."
  }
}

class Dog() is Animal {
  speak() -> String {
    return super.speak() + " Woof"
  }
}

print(Dog().speak())
```

**Expected standard output**

```text
... Woof
```

`Animal` grants permission for the edge from `Dog`. The call to `super.speak()` uses that edge. Now add a third declaration to the same module.

```telos
base class GuideDog is Dog {}
```

**Expected rejection.** The checker reports `class.not_base` at `Dog`. Writing `base` on `GuideDog` only governs potential children of `GuideDog`. To allow this edge, the author of `Dog` would need to change its declaration to `base class Dog() is Animal`.

### A sealed root with an extensible branch

Assume a package named `tokens` with two visible modules. These examples omit constructors to isolate inheritance from initialization.

**Module `tokens.lexer`**

```telos
export sealed base class Token {}
export base class Word is Token {}
export class Comma is Token {}

class EndOfInput is Token {}
```

**Module `tokens.editor`**

```telos
from tokens.lexer import Word

class Keyword is Word {}
```

All four edges are permitted. The lexer declares the three direct children of `Token`. The editor extends `Word`, which admits children outside its module.

Replace the editor module with the following source.

```telos
from tokens.lexer import Token

class Keyword is Token {}
```

**Expected rejection.** The checker reports `class.sealed_superclass_outside_module`. The import makes the name visible. The declaration still belongs to `tokens.lexer`. Moving the same child declaration into the lexer would make it legal.

Removing `base` from `Word` produces a third outcome. The lexer can still declare `Word is Token`, but the original editor example now fails with `class.not_base`, even if `Keyword` moves into the lexer.

### Abstractness and missing permission fail at different points

```telos
abstract base class Shape {}
class Circle() is Shape {}

let circle = Circle()
```

`Shape` is abstract even though it declares no abstract members. `Circle` satisfies all inherited requirements and can be constructed. Compare the following two independent, invalid parent declarations.

```telos
abstract class Shape {}
```

```telos
sealed class Token {}
```

The parser rejects these declarations before any child is checked. The messages contain `modifier.abstract_requires_base` and `modifier.sealed_requires_base`, respectively. The word `base` is contextual. In `class Child is base.Shape {}` it qualifies the name `Shape`.

## Rationale and alternatives

The [original decision](#history) rejected permitting subclasses by default. An open default saves a modifier on each intended parent. It would also let a client derive from `Comma` without any indication in the lexer that its layout or overridable behavior had become a dependency. Requiring `base` makes that commitment visible at the declaration.

The current rule for abstract classes applies the same convention to every parent. A constructorless `class Phantom {}` can express a type with no direct construction path and no permitted descendants. Telos supplies no implicit constructor for it.

A different design could seal every descendant transitively. Applied to the lexer, it would make the complete family locally enumerable and rule out `Keyword is Word` in the editor. The direct-parent rule lets the lexer close one branch and leave another extensible. This comparison explains the scope of the current seal. The historical record does not establish that a transitive seal was formally considered.

## Consequences

The HTTP package exports [`ServerDriver`](../../packages/http/src/server/driver.telos) as a `base` class. Both [`NativeServerDriver`](../../packages/http/src/server/native.telos) and [`MockServerDriver`](../../packages/http/src/testing/mock_driver.telos) extend it from other modules. Each concrete driver is exported and closed to further subclassing.

Removing `base` or adding `sealed` to `ServerDriver` would break both drivers without changing a single method signature. A consumer that caches the hierarchy must notice either change. Keeping only a Boolean such as `canSubclass` would lose the difference between a module-local and a public extension point.

Reconsider the scope of `sealed` if a language feature needs a complete, module-local set of descendants. Any proposal must account for the legal editor subclass. The default for an unmarked class can remain unchanged.

## Evidence and limits

The original review on 2026-12-31 covered local changes on top of `201284b75`. A source review on 2027-01-01 used `d4be6cac8`. Concurrent changes to VM dispatch concern scheduler operations. No compiler or runtime tests were run for this record.

| Boundary | Evidence | What it establishes |
| --- | --- | --- |
| Syntax | [`is_class_base_modifier_at` and `parse_class`](../../telos-ast/src/parser.rs) | The parser recognizes the contextual modifier and rejects invalid combinations. |
| Static hierarchy | [`query_hierarchy_edge`](../../telos-semantic/src/db/query.rs), [`ClassInheritancePolicy`](../../telos-semantic/src/types/relation.rs) and [diagnostic codes](../../telos-semantic/src/diagnostic.rs) | The checker depends on the parent's policy, compares module identities and omits a rejected edge. |
| Portable hierarchy | [Semantic export](../../telos-semantic/src/artifact/export.rs) and [`validate_classes` and `validate_class_policy_authority`](../../telos-core/src/artifact/validate.rs) | `HierarchyEdgeRecordV2` carries both flags. The loader compares class and metaclass recipes with semantic policy. |
| Creation | [Class opcode](../../telos-core/src/vm/dispatch.rs), [`validate_declared_superclass`](../../telos-core/src/vm/api.rs) and [`install_primordial_policy`](../../telos-core/src/artifact/materialize.rs) | The VM checks declared parents during creation and preallocation, and installs validated policy on existing bootstrap objects. |

### Privileged creation and older artifacts

The VM exempts a child declared by a [privileged Universe module](../../telos-core/src/vm/mod.rs) from the usual sealing check. The artifact validator's `sealed_extension_allowed` permits a cross-module edge when **both** modules belong to the built-in Universe. A privileged child with a sealed parent outside the Universe separates those conditions. Whether that pair can reach VM creation during bootstrap remains unverified. Generated variants of a [data sum](../spec/lang/product/sums-and-variants.md) have a separate rule in `is_sum_variant_edge`.

[Semantic rows before V17](../../telos-compiler-artifact/src/semantic/aggregates.rs) decode with `is_base = true` and `is_sealed = false`. [Executable class recipes from schemas 1–4](../../telos-compiler-artifact/src/executable/module.rs) supply `is_base = true` and retain the old seal. These conversions explain how missing fields are interpreted. An old executable must still satisfy loader compatibility checks.

The [negative fixture](../../telos-core/tests/fixtures/language/classes/negative/runtime_error_superclass_reparent_rejected.telos) expects `class.not_base` before a runtime reparenting attempt. The [instantiation tests](../../telos-semantic/tests/semantic/foundations/class_instantiation.rs) cover explicit abstractness. The [artifact tests](../../telos-core/src/artifact/validate.rs) independently change recipe flags. None of those cases establishes the entire two-module example end to end.

## History

The [historical registry](../decisions-old/README.md) dates [archived TDR-0110, Class subclassability is opt-in](../decisions-old/accepted/0110-class-subclassability-is-opt-in.md) to 2026-11-13. That date refers to the opt-in rule. The earlier text at `eebb0af7c:docs/decisions/accepted/0110-class-subclassability-is-opt-in.md` preserves the rejected open default.

The archived account allowed abstract classes without `base`. The current [abstract-class rule](../spec/lang/objects/class-model.md#191-abstract-classes) and parser require it. [Archived TDR-0053](../decisions-old/accepted/0053-classes-are-closed.md) concerned reopening a declaration, a separate decision.

## References

- [Class Model §§15–20 and 23](../spec/lang/objects/class-model.md#17-subclassability-is-opt-in) defines the direct-parent check, sealing and valid hierarchy construction.
- [Source Declarations §1](../spec/lang/objects/source-declarations.md#1-declaration-modifiers) defines which modifiers a class author can combine.
- [Class Instance Fields and Construction](../spec/lang/objects/classes.md) explains initialization and access to parent constructors.
