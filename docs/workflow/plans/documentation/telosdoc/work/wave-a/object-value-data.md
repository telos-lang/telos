# WIP — `Object`, `Value`, `Data`, `SumData`

**Targets:**

- `packages/universe/src/object.telos`
- `packages/universe/src/value.telos`
- `packages/universe/src/data.telos`

**Status:** first production-shaped draft

## `Object`

### Module comment

````telos
//! Identity-bearing values in the Telos class tower.
//!
//! [`Object`] is the root of values whose semantic identity belongs to a
//! particular object. Universal behavior is inherited from [`Any`].
````

### Declaration comment

````telos
/// The root class of identity-bearing Telos objects.
///
/// An `Object` has stable semantic identity independent of its visible state.
/// Two distinct objects remain distinct under `===` even when their fields or
/// other observable properties compare equal.
///
/// Ordinary `class` declarations belong to the `Object` stratum unless the
/// language construct explicitly defines value semantics.
///
/// ## Relationship to `Value`
///
/// [`Object`] and [`Value`] are sibling strata beneath [`Any`]. `Object` is
/// therefore not the universal type of all Telos values.
///
/// Use an `Object` bound when an API specifically requires object identity,
/// mutation, identity-based lifecycle, or another facility that does not
/// apply to `Value` values.
export primitive base class Object is Any {
  ...
}
````

### `name`

````telos
/// Returns the reflective name associated with this object's runtime class.
native name -> String
````

### Identity hashing — confirmed source mismatch

The authoritative class-tower contract assigns identity hashing to `Object` as `identityHash` and reserves ordinary `hash` for lawful [`Hash`] conformers. Current source instead exposes:

```telos
primitive hash -> Int
```

That source surface should be reconciled before promotion. The production-oriented documentation after correction should be:

````telos
/// Returns a hash derived from this object's stable identity.
///
/// Identity hashing does not by itself make the object's type a lawful
/// [`Hash`] key. Generic hash-key capability still requires `Hash` evidence.
primitive identityHash -> Int
````

Do not document the current `Object.hash` spelling as canonical API merely because the runtime primitive exists today.

### Internal members

`invariantEnter`, `invariantExit`, raw attribute access, attachment, and freezing should keep implementation-oriented documentation if useful, but as internal API comments. They should not inflate the public `Object` type comment.

---

## `Value`

### Module comment

````telos
//! Immutable value semantics in the Telos class tower.
//!
//! [`Value`] is the root of values whose exact sameness is determined by
//! semantic value rather than object identity.
````

### Declaration comment

````telos
/// The root class of immutable values whose identity does not depend on allocation.
///
/// A `Value` is identified by its exact semantic value, not by which runtime
/// allocation happens to represent it. Copying, sharing, moving, or
/// rematerializing its representation cannot create a new observable identity.
///
/// Values are immutable through aliases. A value may contain references to
/// mutable [`Object`] values, but the value's own semantic state does not
/// change in place.
///
/// Numbers, strings, symbols, structural products, and `data` values are
/// examples of the `Value` stratum.
///
/// ## Relationship to `Object`
///
/// `Value` and [`Object`] are sibling strata beneath [`Any`]. Use `Value`
/// when an API requires immutable value semantics but does not require the
/// complete declared-component structure of [`Data`].
export primitive abstract base class Value is Any {}
````

### Editorial decision

Remove the existing `B2-TOWER-02` and “structural/canonical representation” framing from the public module summary. The observable guarantee is allocation-independent semantic identity; the runtime is free to choose its representation.

---

## `Data`

### Module comment

````telos
//! Roots of nominal product and sum data values.
//!
//! [`Data`] values are immutable values whose complete semantic state comes
//! from their declared components. [`SumData`] adds a closed variant choice.
````

### Declaration comment

````telos
/// The root of immutable data values whose complete state comes from declared components.
///
/// A concrete product `data` value is defined by its declared components
/// after generic substitution. Components remain part of the value's semantic
/// state even when their source access is private.
///
/// `Data` extends [`Value`], so data values do not acquire identity from a
/// particular allocation and cannot be observably mutated in place.
///
/// ## When to use
///
/// Use a `data` declaration when the value's state is exactly its declared
/// components. Use an ordinary `class` under [`Object`] when identity or
/// mutable instance state is part of the abstraction.
export primitive abstract base class Data is Value {}
````

## `SumData`

````telos
/// The root of closed sum data types with distinct variants.
///
/// A sum value belongs to exactly one variant of its declaration. The active
/// variant and that variant's declared components form the value's semantic
/// state.
///
/// `Option`, `Result`, `Bool`, and user-defined sum `data` declarations are
/// representative sum values.
///
/// Like all [`Data`], sum values are immutable values rather than
/// identity-bearing objects.
export primitive abstract base class SumData is Data {}
````

## Cross-file consistency contract

The four comments in this WIP must render as one coherent tower:

```text
Any
├─ Object   identity belongs to the particular object
└─ Value    identity comes from semantic value
   └─ Data  complete semantic state comes from declared components
      └─ SumData  one closed variant + its components
```

Do not add wording elsewhere that implies `Object` is the universal runtime root or that all `Value` values are `Data`.

## Review flags

- `CHECK-HASH`: reconcile the existence of `Object.hash` with capability-gated `Hash` documentation before production migration.
- `CHECK-DATA-PRIVACY`: confirm the statement that private components remain part of semantic state against the final product/data specification.
- `CHECK-LINK`: verify `Any`, `Object`, `Value`, and `Data` links resolve cleanly across modules.
- `NO-EXAMPLE`: these comments benefit more from the compact tower diagram than from source examples.