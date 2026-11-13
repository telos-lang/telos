# Class subclassability in Telos

Telos class declarations define nominal class identities. A class's declaration
also defines whether another class may name it as a direct superclass. These
are separate from the class's name binding: the subclassability policy belongs
to the declaration identity and remains attached to that class when source
names are rebound or imported elsewhere. An `is` clause establishes one direct
superclass edge, and the chain of those edges defines a class's ancestry.

An ordinary class is non-inheritable unless its declaration uses `base`:

```telos
class LocalValue {}                    // no subclasses
base class ExtensibleValue {}           // may be subclassed
sealed base class ModuleValue {}        // direct subclasses stay in this module
```

The `base` modifier marks a class as eligible to be a direct superclass. A
class without `base` may still inherit from an eligible parent; it simply
cannot itself be selected as a parent. This policy is independent of
declaration closure. Closure describes whether an existing declaration can be
reopened or changed, while `base` describes whether new subclass relationships
can be added beneath it.

## Class modifiers

`base` is a contextual, class-only modifier. It has modifier meaning in a class
declaration prefix and remains available as a name elsewhere in Telos.

`sealed` is valid only with `base` and limits direct subclasses to the module
that declares the sealed class. The check compares module identities and
applies to the immediate superclass relationship; importing a sealed class
elsewhere does not change which module owns its declaration. A same-module
child may itself be `base`; that child can then have direct subclasses in other
modules. Each class therefore carries the policy for its own place in the
ancestry chain.

`abstract` governs instance creation. It does not make a class subclassable or
sealed. An abstract class can be non-inheritable, `base`, or `sealed base`;
explicit abstractness prevents direct instances even when no abstract member
requirements remain. Explicit abstractness does not pass to a subclass, while
unresolved abstract member requirements remain relevant to whether that
subclass can be instantiated.

## Class hierarchy and runtime

Every direct superclass edge is checked against the selected parent's policy.
The source semantic checker, bootstrap, runtime class creation, and executable
artifact loading apply the same rule before publishing a class. This keeps the
class hierarchy consistent across source declarations and runtime-created
classes.

Each class object has a generated metaclass in the parallel class-side
hierarchy. That metaclass carries the source class's `base` and `sealed`
properties, so class-side inheritance follows the same subclass rules. The
source class's `abstract` property stays with that source class because it
governs instances of the source class.

An `object` declaration has an attached singleton class, which is intrinsically
non-inheritable. It may inherit from an ordinary superclass, but another class
cannot use the attached class as its superclass.

For the full language rules, see the [Class Model](../../specs/objects/class-model.md)
and [Source Declarations](../../specs/source-declarations.md).
