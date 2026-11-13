# TDR-0110 — Class subclassability is opt-in

- Ratified: 2026-11-13
- Status: Accepted
- Amends: [Class Model](../../specs/objects/class-model.md) §§17–21; [Source Declarations](../../specs/source-declarations.md) §§1–2
- Depends on: [TDR-0002](./0002-metaclass-tower-parallel-rule.md), [TDR-0035](./0035-hierarchy-stability-policy.md), [TDR-0053](./0053-classes-are-closed.md), [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md)
- Related: [TDR-0010](./0010-static-instance-slot-layout.md), [TDR-0101](./0101-classifiers-are-proper-types.md)

## Context

The class model distinguishes a class declaration that cannot be reopened from
a class that may be used as a superclass. It also distinguishes a
non-inheritable class from a sealed class whose direct subclasses are restricted
to one module. The source rules did not define the default subclassability of an
ordinary class declaration or provide a positive class modifier for opting into
subclassing.

These policies are separate. Declaration closure controls whether the existing
declaration may be replaced or extended. Subclassability controls whether
another class may name it as a direct superclass. Sealing restricts where that
subclass may be declared. Abstractness controls whether instances of the class
may be created.

## Decision

An ordinary class declaration is non-inheritable by default. The class-only
`base` modifier opts the declaration into subclassability:

```telos
class LocalValue {}                 // no subclasses
base class ExtensibleValue {}        // subclasses may be declared
sealed base class ModuleValue {}    // direct subclasses stay in this module
```

`sealed` is valid only together with `base`. It permits direct subclasses in the
declaring module and rejects direct subclasses in other modules. The restriction
uses module identity and does not propagate to descendants: a same-module child
that is itself `base` can be extended from another module.

`abstract` is independent from subclassability and sealing. It prevents direct
instances of the class, but it neither opts the class into subclassing nor
restricts where an already-base class may be subclassed. An abstract class may
therefore be non-inheritable, open to subclassing, or sealed to its module.

The `base` spelling is contextual and class-only. It does not become a globally
reserved identifier. The class declaration identity owns the subclass policy;
constructor availability, implementation origin, and declaration closure do
not imply it.

Every source, bootstrap, runtime, and executable-artifact path that establishes
a direct superclass edge must enforce the same policy before publishing the
new class. Under TDR-0002's parallel metaclass rule, a generated metaclass
carries its source class's `base` and `sealed` policy so the corresponding
class-side edge remains valid. Abstractness stays on the source class.

Object-attached classes remain non-inheritable under TDR-0104. Semantic-world
and executable-artifact schemas that predate explicit subclass policy retain
their prior open-by-default interpretation when decoded, because those records
cannot carry `base`. Newly analyzed source declarations follow the closed-by-
default rule above.

This decision does not change superclass immutability, single inheritance,
class declaration closure, member replacement policy, data/enum representation,
or allocation policy.

## Consequences

- Every ordinary class intended as a superclass must say `base`.
- `sealed base` limits only direct subclasses to the declaring module; it does
  not mean that no subclass may exist.
- Abstractness and subclassability remain independent facts.
- The runtime hierarchy, semantic snapshots, executable artifacts, and source
  checker must carry one matching policy for each class declaration.
- Generated metaclasses mirror subclassability and sealing so the parallel
  hierarchy does not create an edge that the instance hierarchy forbids.
- TDR-0104's object-attached classes remain non-inheritable regardless of this
  default.

## Rejected alternative

### Ordinary classes are subclassable by default

Rejected. An omitted modifier must not silently authorize a new class edge.
Explicit `base` makes the subclassability contract visible at the declaration
that owns the policy, while `sealed base` adds only the narrower module rule.
