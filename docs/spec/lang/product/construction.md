# Product construction and defaults

Status: **authoritative for Telos NEXT**, ratified 2026-11-29.

## 1. Primary structural constructor

Every product `data` owns one compiler-defined primary structural constructor.
It is not an open user-extensible overload family and is not a method named `new`.

Ordinary class-side callable resolution may provide a user-defined callable for a
matching call shape; otherwise the declaration-owned primary constructor is selected
according to the data construction rules.

Constructor shape is semantic and independent of physical storage. Defaulted
keys are represented by one schema, not an exponential set of ordinary
overloads for accepted key subsets.

## 2. Constructor visibility

Primary-constructor authority is written after the data name:

```telos
data PublicValue(...)
data ProjectValue internal(...)
data PackageValue package(...)
data ModuleValue module(...)
data OwnerValue private(...)
```

and equivalently for braced record products.

The modifier controls raw primary construction only. It does not change:

- declaration visibility;
- structural identity;
- getter visibility;
- decomposition authority;
- equality/hash state.

Omitting the modifier uses ordinary public constructor visibility. `protected` is
not applicable because data is non-inheritable.

If an author does not want a caller to choose structural state through the primary
constructor, the author restricts constructor visibility and exposes controlled
factory behavior.

## 3. Ordered constructor schema

For ordered `data D(...)`, the parenthesized header is the constructor input
schema.

Ordinary parameter-lane ordering applies:

1. every positional component precedes every labeled component;
2. within the positional lane, required components precede defaulted components;
3. labeled components may independently be required or defaulted.

Thus:

```telos
data BuildArtifact(
  _ source: Path,
  _ generation: Int,
  _ _representation: Representation = Compact,
  digest: Digest,
  buildId: BuildId = BuildId.current(),
)
```

is well-formed: all positionals precede the labeled `digest:` and `buildId:`
inputs.

A positional component after a labeled component is ill-formed.

## 4. Hidden ordered constructor inputs

Slot-only components in the header remain constructor inputs.

```telos
data Token(
  _ text: String,
  _salt: Bytes,
)
```

requires `salt:` from an authorized caller.

```telos
data Token(
  _ text: String,
  _ _salt: Bytes,
)
```

keeps `salt` positional.

After construction, neither form synthesizes a `salt` getter or decomposition
projection.

## 5. Header defaults are overridable

A header initializer is a constructor default.

```telos
data Token(
  _ text: String,
  _salt: Bytes = randomSalt(),
)
```

An authorized caller may omit `salt:`, selecting the default, or provide
`salt:` explicitly and suppress the default.

Therefore `= expression` on a constructor component means **optional input with an
overridable default**, never protected or intrinsic initialization.

## 6. Ordered body structural initialization

An ordered product may declare additional structural components in its body:

```telos
data Token(
  _ text: String,
) {
  _normalized: String = normalize(_text)
}
```

A body structural component:

- follows the header components in the complete ordered coordinate sequence;
- is not part of the primary constructor input schema;
- must have an initializer;
- cannot be supplied or overridden by the constructor caller.

This is the mechanism for intrinsic ordered structural state.

## 7. Unordered record construction

A record product has no positional input schema.

```telos
data User {
  id: UUID = uuid()
  firstName: String
  lastName: String
  age: Int
  _searchKey: String = makeSearchKey(_firstName, _lastName)
}
```

Every component is addressed by key in construction:

- no initializer -> required key;
- initializer -> optional key with overridable default.

A slot-only record component follows the same rule. Hidden projection does not make
the key unavailable to an authorized constructor caller.

Required and defaulted record components may appear in any declaration order.
A value type such as `Option<T>` does not by itself make an input omissible;
only a declared constructor default does. The same rule applies to ordered
constructor inputs.

## 8. Explicit default selection

A direct constructor argument may explicitly request its declared default with
`_`.

Labeled:

```telos
User {
  id: _
  firstName: "Altun"
  lastName: "Hasanli"
  age: 24
}
```

Positional:

```telos
Coordinate(_, 20, _)
```

In a direct argument slot, `_` means exactly:

> select this constructor component's declared default.

It is not `null`, an ignored value, inference, or an uninitialized placeholder.

Explicit default selection is valid only when the selected component declares a
default. Semantically it is omission: it does not count as explicit supply and its
default executes in the normal default-initialization phase.

## 9. Construction authority versus projection authority

If a caller is authorized to invoke the primary constructor, that caller may supply
every constructor input admitted by the schema, including slot-only or non-publicly
projected components.

Projection restrictions govern observation of completed values, not the caller's
ability to choose an admitted constructor input.

## Normative invariants

| ID | Requirement |
|---|---|
| `DATA-CTOR-ONE` | Each product declaration owns one primary structural constructor schema. |
| `DATA-CTOR-AUTH-INDEPENDENT` | Constructor authority is independent of projection authority. |
| `DATA-ORDERED-POSITIONAL-FIRST` | Ordered positionals precede all labeled inputs. |
| `DATA-ORDERED-POSITIONAL-DEFAULT-SUFFIX` | Required positional inputs precede defaulted positional inputs. |
| `DATA-LABELED-DEFAULT-INDEPENDENT` | Labeled inputs may independently be required/defaulted. |
| `DATA-ROW-DEFAULT-INDEPENDENT` | Record keys independently determine required/defaulted status. |
| `DATA-HEADER-DEFAULT-OVERRIDABLE` | Header/record defaults are suppressed by explicit supply. |
| `DATA-BODY-INIT-INTRINSIC` | Ordered body structural initializers are not constructor inputs. |
| `DATA-EXPLICIT-DEFAULT` | Direct-argument `_` selects the declared default and counts as omission. |
