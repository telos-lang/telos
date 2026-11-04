I now have a thorough understanding of the current Telos type system, dispatch model, reflection, selectors, traits, records/rows, data types, and the gaps. Let me compose the architectural design.

---

# Typed Interception, Behavioral Protocols, and Reified Reflection for Telos

## Architectural Design Document

---

## 1. Situational Analysis: What Telos Has Today

Before designing forward, here is a precise inventory of the relevant machinery already in place and the gaps that must be bridged.

### 1.1 Existing Foundations

| Layer                          | Asset                                                                                                                                                                                                    | Status                                                              |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| **Selectors**                  | 5 exact kinds (Getter, Setter, Method, SubscriptGet, SubscriptSet), structural identity (`SEL-STRUCTURAL-IDENTITY`), selector patterns with `...` gaps, reified `Selector` and `SelectorPattern` classes | Solid. Needs typing, not restructuring.                             |
| **Records & Rows**             | `Kind::Row(field)`, unordered row domain, open/closed records, width subtyping, optional fields via `T?`, remainder `...R`                                                                               | Solid. This is the backbone for behavioral protocol records.        |
| **Traits**                     | Nominal, explicit conformance, associated types with projection, conditional conformance, conformance evidence, behavioral family specs                                                                  | Solid. Traits are the behavioral contract primitive.                |
| **Data types**                 | Immutable, nominal, transparent, sum + product shapes, no allocation identity, structural equality                                                                                                       | Solid. `Message`, `Invocation`, `Selector` should be data.          |
| **Families**                   | Live routing capabilities (`Family`, `BoundMethodFamily`), exact and pattern specs, `FAM-BOUND-LOOKUP-LIVE`                                                                                              | Solid. Families are the existing dynamic capability surface.        |
| **dNU dispatch**               | Terminal miss only (`DSP-DNU-ONLY-ON-MISS`), reifies `Message` object, ordinary overridable method                                                                                                       | Works but untyped. `Message` is `native class` with `Dynamic` args. |
| **`perform`**                  | `receiver.perform(selector, ***arguments)` — dynamic reflective send                                                                                                                                     | Untyped. No static guarantee about selector membership.             |
| **Complete packs**             | `***arguments` preserves both positional and labeled lanes                                                                                                                                               | Critical for forwarding. Already correct.                           |
| **Type-level domains**         | `Kind::Type`, `Kind::Arrow`, `Kind::Row`, classifiers are proper types, `Type : Type`                                                                                                                    | Foundation for type-level selector computation.                     |
| **Associated type projection** | `T::Assoc` via trait-relative projection                                                                                                                                                                 | Needed for `Surface::Args<Sel>`, `Surface::Result<Sel>`.            |

### 1.2 Gaps

| Gap | Description |
|-----|-------------|
| **G1: No behavioral record type** | Traits describe behavior nominally. There is no structural behavioral type that captures a set of method signatures as a record-like row of `selector → (args, result)` entries. |
| **G2: Untyped reflection objects** | `Message` is a `native class` with `Dynamic` fields. `Selector` and `SelectorPattern` are opaque native classes, not parameterized data types. |
| **G3: No typed dNU / interception** | `doesNotUnderstand` accepts `Message` (untyped). There is no way to statically verify that a proxy handles the right set of selectors. |
| **G4: No `Protocol` / behavioral projection** | You cannot project a class's or trait's behavioral surface into a structural type and then compute over it (Pick, Omit, etc.). |
| **G5: Error types are mutable classes** | `Error` is a `native class` with `mut` slots. Not a `data` type. |
| **G6: No type-level selector predicates** | No `Has<S, Sel>`, `Pick<S, Pattern>`, etc. The type system cannot express "the subset of S matching this pattern." |
| **G7: No `Invocation` reification** | dNU gives you a `Message` (data about the missed send) but no `proceed` capability for interception (which would need access to the original dispatch chain). |

---

## 2. Core Design: The Behavioral Surface Type

The central new concept is the **behavioral surface** — a record-kinded row type where each field is keyed by a selector identity and valued by a **route descriptor** (argument types → result type). This is the structural dual of a nominal trait: it describes *what messages an object understands* as a type-level record.

### 2.1 Route Descriptors

A route descriptor captures the callable shape of one selector entry:

```telos
data Route<Args, Result> {
    // Args is a Pack type matching the selector's parameter shape
    // Result is the return type
}
```

But we don't actually need `Route` as a user-visible data type with inhabitants. It serves as a **type-level marker** — a phantom-parameterized entry in a behavioral row. The row machinery already handles `Kind::Row(field)` where the field type classifies each row entry. For behavioral surfaces, the field type is `Route<Args, Result>`.

At the kind level:

```
Kind::Row(Route<Args, Result>)    -- classifies behavioral rows
Kind::Type                        -- classifies behavioral surface types (closed records over behavioral rows)
```

This reuses the existing row/record infrastructure without modification to the kind system. The only new element is `Route` as a type constructor of kind `Arrow((*Args, Result), Type)`.

### 2.2 Surface Type Construction

Every class and trait already has a fully determined set of selectors with known parameter and result types. The compiler can **project** any nominal type into its behavioral surface:

```telos
// Type-level intrinsic: project nominal type to behavioral surface
intrinsic type SurfaceOf<T> : Type
```

For a class like:

```telos
class Renderer {
    render(_ scene: Scene, debug: Bool) -> Image { ... }
    flush() -> () { ... }
    name -> String { ... }
    name = (_ value: String) { ... }
}
```

`SurfaceOf<Renderer>` elaborates to:

```telos
{
    #render(_, debug): Route<(Scene, debug: Bool), Image>,
    #flush():          Route<(), ()>,
    #name:             Route<(), String>,       // getter
    #name=:            Route<(String,), ()>,     // setter
}
```

The keys are **selector literals** (already a Telos concept — `#render(_, debug)` is a `Selector` value). In the type-level record, they serve as field labels. This is a natural extension: record field labels are currently `Symbol`s; selector literals are already interned identity values.

### 2.3 Selector-Keyed Rows

The extension to the row system is modest. Currently, record rows are keyed by `Symbol` labels. Behavioral surface rows are keyed by `Selector` identities. Since selectors already have structural identity (`SEL-STRUCTURAL-IDENTITY`: base name + kind + ordered structural slots), they can serve as row keys with the same uniqueness guarantees as symbol labels.

The implementation adds a new row domain:

```rust
// In telos-semantic/src/types/row.rs, extending RowDomain or adding a parallel domain
pub enum BehavioralRowEntry {
    selector: SelectorId,      // canonical selector identity
    args: TypeId,              // Pack type for arguments
    result: TypeId,            // result type
    optional: bool,            // true if this entry may be absent (for partial protocols)
}
```

This does **not** require changing `Kind::Row`. The existing `Kind::Row(field)` where `field = Route<Args, Result>` already classifies these rows. The row representation just needs to carry selector keys instead of symbol keys in its ordered entries.

### 2.4 Width Subtyping for Behavioral Surfaces

The existing record width subtyping rule extends directly:

> A behavioral surface `S1` is a subtype of `S2` if every entry in `S2` has a matching entry in `S1` with compatible route types (contravariant in arguments, covariant in result).

This gives us structural behavioral subtyping for free. A type that understands more messages is a subtype of one that understands fewer. Optional entries in `S2` match either present or absent entries in `S1`.

---

## 3. The `Protocol` Type: Behavioral Records with Sugar

A **protocol** is a closed behavioral surface type — a record over behavioral rows. The `protocol` keyword is sugar for constructing one:

```telos
protocol Flushable {
    flush() -> ()
}
```

desugars to:

```telos
type Flushable = {
	#flush(): Route<(), ()>
}
```

More precisely, it creates a **named behavioral surface type** — a nominal wrapper around a structural behavioral record, similar to how `data` wraps structural products.

### 3.1 Protocol vs Trait

The distinction is critical and clean:

| Dimension | `trait` | `protocol` |
|-----------|---------|------------|
| Identity | Nominal | Structural (named for convenience, structurally equivalent types are equal) |
| Conformance | Explicit (`is Trait`) | Automatic (width subtyping) |
| Associated types | Yes | No (entries are self-contained routes) |
| Default implementations | Yes | No (describes surface, not implementation) |
| Conditional conformance | Yes | No (structural containment is unconditional) |
| Use case | Behavioral contracts with semantics | Behavioral shape descriptions for interception, proxying, capability restriction |

A trait **implies** a protocol (its required surface), but a protocol carries no semantic contract beyond "these messages exist with these types." This is exactly what you need for typed interception: the interceptor needs to know the message shapes, not the behavioral semantics.

### 3.2 Protocol Syntax

```telos
// Full protocol
protocol Renderable {
    render(_ scene: Scene, debug: Bool) -> Image
    flush() -> ()
}

// Optional entries (the ? on the method means the entry may be absent)
protocol MaybeFlushable {
    flush()? -> ()
}

// Protocol from projection
type RendererProtocol = SurfaceOf<Renderer>

// Protocol arithmetic (see Section 5)
type ReadonlyRenderer = Omit<SurfaceOf<Renderer>, #(...=)>  // remove all setters
```

The `?` on a protocol entry maps directly to the optional-field machinery already present in record types. An optional behavioral entry means "this selector may or may not be present in a conforming surface."

---

## 4. Typed Reflection Objects as `data` Types

### 4.1 `Selector` as a Dependent Type

The existing `Selector` is an opaque native class. For typed interception, selectors must carry type information. The key insight: a selector literal like `#render(_, debug)` already determines a unique identity at compile time. When used in a type-level context, it can be **lifted** to a type-level singleton:

```telos
// Selector literal #render(_, debug) has:
//   - value-level type: Selector
//   - type-level singleton: the type `#render(_, debug)` itself

// In type position, a selector literal is a singleton type
// inhabitable only by that exact selector value
```

This is similar to TypeScript's string literal types or dependent types in Idris. The selector `#render(_, debug)` in type position is a singleton type whose only inhabitant is that selector value. This is already consistent with Telos's `Type : Type` universe and the way selector patterns work.

### 4.2 Typed `Message` and `Invocation`

With behavioral surfaces and selector singletons, we can define:

```telos
/// A reified message — what was sent, not how to proceed.
/// Replaces the current untyped `native class Message`.
data Message<Surface, Sel>
where
    Sel: SelectorIn<Surface>
{
    selector:  Sel
    arguments: ArgsOf<Surface, Sel>
}
```

```telos
/// A reified invocation — a message plus the ability to proceed.
/// This is the interception primitive.
data Invocation<Surface, Sel>
where
    Sel: SelectorIn<Surface>
{
    selector:  Sel
    arguments: ArgsOf<Surface, Sel>
    proceed:   (ArgsOf<Surface, Sel>) -> ResultOf<Surface, Sel>
}
```

The `proceed` field is a closure that, when called, continues the original dispatch chain with (potentially modified) arguments. This is the classic AOP "around advice" proceed mechanism, but fully typed.

The constraint `Sel: SelectorIn<Surface>` means "this selector is a key in the behavioral surface `Surface`." This is a row-membership constraint — the row-type equivalent of `HasField`.

### 4.3 Type-Level Projections

These are type-level functions (associated type projections or intrinsic type operators) that extract information from a behavioral surface:

```telos
/// Extract the argument Pack type for selector Sel in surface S
intrinsic type ArgsOf<S, Sel> : Type
where Sel: SelectorIn<S>

/// Extract the result type for selector Sel in surface S
intrinsic type ResultOf<S, Sel> : Type
where Sel: SelectorIn<S>

/// The full route for a selector
intrinsic type RouteOf<S, Sel> : Type
where Sel: SelectorIn<S>
// RouteOf<S, Sel> = Route<ArgsOf<S, Sel>, ResultOf<S, Sel>>

/// Witness that Sel is a key in surface S
intrinsic trait SelectorIn<S>
// Satisfied when S has an entry keyed by Sel
```

These are **intrinsic** because they are computed by the compiler from the structural content of behavioral surface types, not by user-level code. They parallel how `UnorderedShape.Lookup<K>` already works for record field projection in the structural reflection system.

### 4.4 `SelectorPattern` as a Type-Level Predicate

Selector patterns (`#render(...)`, `#(...)=`, `#value`, etc.) are already structurally defined in the selector spec. In type-level position, a `SelectorPattern` is a **predicate over selectors** — it matches a subset of a surface's entries.

```telos
// #render(...) matches any selector with base "render" regardless of slots
// #(...)=     matches any setter
// #[...]      matches any subscript getter
// #...        matches everything
```

This is the basis for `Pick`, `Omit`, and other surface operators (Section 5).

---

## 5. Surface Algebra: Type-Level Operators

These operators compute new behavioral surfaces from existing ones. They are the behavioral equivalent of TypeScript's `Pick`, `Omit`, `Partial`, `Required`, `Readonly`, etc., but operating on method surfaces rather than property records.

### 5.1 Core Operators

```telos
/// Keep only entries matching Pattern
intrinsic type Pick<S, Pattern> : Type

/// Remove entries matching Pattern
intrinsic type Omit<S, Pattern> : Type

/// Keep only entries where Sel is in S2
intrinsic type Intersect<S1, S2> : Type

/// Merge two surfaces; S2 entries override S1 on conflict
intrinsic type Merge<S1, S2> : Type

/// Override result types for matching entries
intrinsic type Override<S, Overrides> : Type

/// Test whether S has an entry for Sel
intrinsic type Has<S, Sel> : Bool

/// Remove all setter entries
intrinsic type Readonly<S> : Type
// = Omit<S, #(...)=>

/// Make all entries optional
intrinsic type Optional<S> : Type

/// Make entries matching Pattern optional
intrinsic type Optional<S, Pattern> : Type
```

### 5.2 Higher-Order Surface Operators

These are more advanced operators that transform the route types within a surface:

```telos
/// Wrap every result type in a Future
intrinsic type Async<S> : Type
// Each Route<Args, R> becomes Route<Args, Future<R>>

/// Apply a type-level function to all result types
intrinsic type MapResults<S, F> : Type
where F: Kind::Arrow((Type,), Type)

/// Apply a type-level function to all argument types
intrinsic type MapArgs<S, F> : Type
where F: Kind::Arrow((Type,), Type)
```

`Async<S>` is a specialization of `MapResults<S, Future>` where `Future` is used as a type-level function `Type -> Type`.

### 5.3 Implementation Strategy

These operators do not require a general type-level lambda calculus. They are **structural row operations** — they iterate over the entries of a behavioral surface record and apply a fixed transformation. The compiler already has the row-iteration machinery for record types. The surface operators are computed during type elaboration by:

1. Normalizing the surface to its canonical row form.
2. Filtering, mapping, or merging entries.
3. Constructing a new surface record type.

This is analogous to how conditional types and mapped types work in TypeScript, but constrained to the behavioral-row domain. No general type-level evaluation is needed — just structural operations on a known finite set of entries.

---

## 6. Typed `doesNotUnderstand` and Interception

### 6.1 The Interception Trait

The `Interceptor` trait is the typed replacement for raw `doesNotUnderstand` overriding:

```telos
trait Interceptor<Surface> {
    /// Called for every message in Surface that hits this interceptor.
    /// Sel is existentially quantified over the selectors in Surface.
    around<Sel>(
        _ invocation: Invocation<Surface, Sel>,
    ) -> ResultOf<Surface, Sel>
    where
        Sel: SelectorIn<Surface>
}
```

This is a **universally quantified** method over all selectors in the surface. The implementor must handle any selector that is part of `Surface`, and the type system guarantees that:

- `invocation.arguments` has the correct type for that selector.
- The return type matches what the caller expects.
- `invocation.proceed(...)` accepts and returns the right types.

### 6.2 Typed dNU via Surface Restriction

For the common case of "forward everything I don't understand to a delegate," the compiler can generate typed dNU:

```telos
class LoggingRenderer {
    private target: Renderer

    // Explicitly handled
    render(_ scene: Scene, debug: Bool) -> Image {
        print("Rendering...")
        target.render(scene, debug: debug)
    }

    // Typed forwarding for everything else in Renderer's surface
    doesNotUnderstand<Sel>(
        _ message: Message<Omit<SurfaceOf<Renderer>, SurfaceOf<Self>>, Sel>,
    ) -> ResultOf<SurfaceOf<Renderer>, Sel>
    where
        Sel: SelectorIn<Omit<SurfaceOf<Renderer>, SurfaceOf<Self>>>
    {
        target.perform(message.selector, ***message.arguments)
    }
}
```

The surface expression `Omit<SurfaceOf<Renderer>, SurfaceOf<Self>>` computes "the selectors that Renderer has but this class does not explicitly implement." The compiler can verify at class-seal time that this covers exactly the residual selectors, making the forwarding complete and type-safe.

### 6.3 Simplified Sugar: `forwards` Declaration

The above pattern is common enough to warrant sugar:

```telos
class LoggingRenderer forwards Renderer to target {
    private target: Renderer

    render(_ scene: Scene, debug: Bool) -> Image {
        print("Rendering...")
        target.perform(#render(_, debug:), scene, debug: debug)
    }
}
```

`forwards S to expr` desugars to:
1. Computing `Residual = Omit<SurfaceOf<S>, SurfaceOf<Self>>`.
2. Generating a typed `doesNotUnderstand` that forwards `Residual` messages to `expr`.
3. Making the class structurally conform to `SurfaceOf<S>`.

### 6.4 Compiler Changes for Typed dNU

Currently, `doesNotUnderstand` has a fixed signature: `doesNotUnderstand(_ message: Message) -> Dynamic`. The typed version requires:

1. **Polymorphic dNU signature**: The compiler recognizes a typed `doesNotUnderstand` declaration with a surface-parameterized `Message<S, Sel>` parameter.
2. **Dispatch-time specialization**: When the VM hits a miss and falls through to dNU, it must construct a typed `Message` with the correct type arguments. Since selector identity is known at the call site (from the IC miss), the compiler can embed the necessary type information in the dNU forwarding path.
3. **Gradual migration**: Untyped dNU (`doesNotUnderstand(_ msg: Dynamic)`) continues to work as today. Typed dNU is opt-in per class. The runtime representation of `Message` gains optional type tags but remains backward-compatible.

The VM dispatch path changes minimally:

```
IC miss → exact lookup → rest lookup → typed dNU check → untyped dNU fallback → MessageNotUnderstood
```

The new step "typed dNU check" tests whether the class has a typed dNU declaration whose surface covers the missed selector. If yes, it constructs a typed `Message` and dispatches to the typed dNU method. If no, it falls through to the existing untyped path.

---

## 7. Typed Proxies and Capabilities

### 7.1 Proxy as a Generic Class

With the interception machinery, a typed proxy is a straightforward generic class:

```telos
class Proxy<S> is Interceptor<S> {
    private target: S

    init(_ target: S) { self.target = target }

    around<Sel>(
        _ invocation: Invocation<S, Sel>,
    ) -> ResultOf<S, Sel>
    where Sel: SelectorIn<S>
    {
        invocation.proceed(***invocation.arguments)
    }
}
```

This is the identity proxy — it forwards everything unchanged. Subclasses or wrappers can override `around` for specific selectors.

### 7.2 Capability Restriction

Read-only views, logging wrappers, and capability restrictions are type-level surface operations:

```telos
// A read-only view removes all setters and subscript-setters
type ReadonlyView<S> = Omit<S, #(...)=>
type ReadonlyView<S> = Omit<ReadonlyView<S>, #[...]=>>

class ReadonlyProxy<S> is Interceptor<ReadonlyView<S>> {
    private target: S

    around<Sel>(
        _ invocation: Invocation<ReadonlyView<S>, Sel>,
    ) -> ResultOf<ReadonlyView<S>, Sel>
    where Sel: SelectorIn<ReadonlyView<S>>
    {
        // Forward to target — safe because ReadonlyView<S> ⊆ S
        target.perform(invocation.selector, ***invocation.arguments)
    }
}
```

The type system guarantees that `ReadonlyProxy<Renderer>` cannot receive setter messages — they are not in the surface. No runtime check needed.

### 7.3 Prototypical Objects

Prototype-based patterns emerge from merging surfaces:

```telos
type Prototype<Base, Extension> = Merge<SurfaceOf<Base>, SurfaceOf<Extension>>
```

A prototypical object is one whose behavioral surface is the merge of a base surface and extensions. The interception machinery routes messages to the appropriate handler.

---

## 8. Error Types as `data`

### 8.1 Motivation

The current `Error` is a mutable native class with `mut _message, _kind, _cause, _displaced`. Errors should be values, not stateful objects. The Telos `data` type is the right fit: immutable, structurally equal, no allocation identity.

### 8.2 Design

```telos
/// The error trait — behavioral contract for all errors.
trait Error {
    message -> String
    cause -> Error?

    /// Raise this error as an exception.
    raise() -> Never
}

/// Base data error — the simplest concrete error.
data ValueError(
    _ message: String,
    cause: Error? = nil,
)

/// Domain-specific errors are data types conforming to Error.
data MessageNotUnderstood(
    _ message: String,
    selector: Selector,
    receiver: Dynamic,
    cause: Error? = nil,
)

/// Type mismatch at runtime
data TypeError(
    _ message: String,
    expected: TypeDescriptor,
    actual: TypeDescriptor,
    cause: Error? = nil,
)
```

### 8.3 Error Trait Conformance

Each `data` error type conforms to `Error`:

```telos
conform ValueError is Error {
    // message and cause are already fields with matching signatures
    raise() -> Never { ... }
}

conform MessageNotUnderstood is Error {
    raise() -> Never { ... }
}
```

### 8.4 `Result<T, E>` Integration

`Result` is already a data sum type. The constraint on `E` becomes a trait bound:

```telos
data Result<T, E> where E is Error {
    Ok(_ value: T)
    Err(_ error: E)
}
```

This is strictly more useful than the current untyped error — you know statically what error types a function can produce, and pattern matching over error data types is exhaustive.

### 8.5 Abstract Error Bases via Traits

For error hierarchies (e.g., `IOError` with subtypes `FileNotFound`, `PermissionDenied`), Telos uses trait refinement rather than class inheritance:

```telos
trait IOError is Error {
    path -> String
}

data FileNotFound(
    _ message: String,
    path: String,
    cause: Error? = nil,
)

data PermissionDenied(
    _ message: String,
    path: String,
    cause: Error? = nil,
)

conform FileNotFound is IOError {}
conform PermissionDenied is IOError {}
```

This avoids the problems of mutable error class hierarchies while preserving categorization. Pattern matching on `IOError` can use trait-based exhaustiveness checking when the set of conforming data types is sealed.

---

## 9. Implementation Phasing

This design introduces several interconnected but separable pieces. Here is the dependency graph and recommended phasing:

### Phase 0: Foundations (No Language-Visible Changes)

**Behavioral row domain in the semantic layer.**

- Extend `telos-semantic/src/types/row.rs` with a `BehavioralRow` domain parallel to the existing record row domain.
- Behavioral row entries are keyed by `SelectorId` (already available in `telos-common`) and valued by `(ArgsTypeId, ResultTypeId, optional: bool)`.
- Behavioral row kinds use the existing `Kind::Row(Route<Args, Result>)` classification.
- Implement row normalization, canonical ordering (by selector structural identity), and width subtyping for behavioral rows.
- No surface syntax yet — this is purely internal infrastructure.

**Estimated scope**: ~500 lines in `telos-semantic`. No compiler or VM changes.

### Phase 1: Surface Projection and `SurfaceOf<T>`

**Project nominal types to behavioral surfaces.**

- Implement `SurfaceOf<T>` as an intrinsic type operator in the semantic layer.
- For any class or trait `T`, `SurfaceOf<T>` computes the behavioral surface record by walking `T`'s method table (exact selectors + rest-capable selectors) and constructing the corresponding behavioral row.
- Associated type projections `ArgsOf<S, Sel>`, `ResultOf<S, Sel>`, `RouteOf<S, Sel>` reduce by looking up the selector key in the behavioral row.
- `SelectorIn<S>` is a trait-like constraint that the compiler resolves by row membership lookup.
- Test: `SurfaceOf<Renderer>` produces the expected behavioral record; `ArgsOf<SurfaceOf<Renderer>, #render(_, debug:)>` reduces to `(Scene, debug: Bool)`.

**Estimated scope**: ~800 lines in `telos-semantic`, ~200 lines in `telos-type-syntax` for surface-related type expressions.

### Phase 2: Surface Operators

**`Pick`, `Omit`, `Merge`, `Readonly`, etc.**

- Implement as intrinsic type operators that structurally transform behavioral rows.
- `Pick<S, Pattern>` filters rows where the selector key matches the pattern.
- `Omit<S, Pattern>` filters rows where the selector key does NOT match.
- `Merge<S1, S2>` combines rows with S2-wins-on-conflict.
- `Readonly<S>` = `Omit<S, #(...)=> | Omit<S, #[...]=>`
- `Optional<S>` marks all entries as optional.
- `Optional<S, Pattern>` marks matching entries as optional.
- `Intersect<S1, S2>` keeps only entries whose selector key appears in both.
- Test: `Readonly<SurfaceOf<Renderer>>` has no setter entries; `Pick<SurfaceOf<Renderer>, #render(...)>` has exactly the render entries.

**Estimated scope**: ~600 lines in `telos-semantic`.

### Phase 3: `protocol` Syntax and Typed Reflection Data Types

**Surface syntax for protocols; `Message` and `Invocation` as `data`.**

- Add `protocol` as a declaration form in the parser (`telos-ast`). A protocol body contains method signature stubs (no implementations).
- Protocols elaborate to named behavioral surface types.
- Redefine `Message<S, Sel>` and `Invocation<S, Sel>` as generic `data` types in the universe.
- Redefine `Selector` as a `data` type with the existing structural identity fields (base, kind, slots).
- `SelectorPattern` remains a data type with pattern-matching fields.
- Preserve backward compatibility: unparameterized `Message` remains valid as `Message<Dynamic, Dynamic>` or via a type alias.
- Test: `protocol Flushable { flush() -> () }` compiles; `Message<SurfaceOf<Renderer>, #flush()>` has correctly typed `arguments` field.

**Estimated scope**: ~400 lines in `telos-ast`, ~300 lines in `telos-semantic`, ~200 lines in universe `.telos` files.

### Phase 4: Typed dNU and `Interceptor`

**Compiler support for typed `doesNotUnderstand`; the `Interceptor` trait.**

- Recognize typed dNU declarations in the checker. A typed dNU has signature `doesNotUnderstand<Sel>(_ message: Message<S, Sel>) -> ResultOf<S, Sel>` where `S` is a behavioral surface.
- At class-seal time, verify that the typed dNU's surface covers exactly the selectors not explicitly defined on the class (the residual surface).
- In the VM dispatch path, when a miss falls through to dNU, construct a typed `Message` if the class has a typed dNU, or an untyped `Message` otherwise.
- Define `Interceptor<S>` as a trait in the universe with the `around` method.
- Implement `forwards S to expr` sugar as a compiler desugaring.
- Test: A class with `forwards Renderer to target` correctly forwards all non-overridden Renderer methods; type errors are reported for missing return types or argument mismatches.

**Estimated scope**: ~600 lines in `telos-semantic` (checker), ~300 lines in `telos-core` (VM dispatch), ~200 lines in universe.

### Phase 5: Error-as-Data Migration

**Migrate `Error` hierarchy to `data` + `trait`.**

- Define the `Error` trait with `message`, `cause`, `raise()`.
- Redefine core error types (`ValueError`, `MessageNotUnderstood`, `TypeError`, etc.) as `data` types.
- Add conformances.
- Migrate `Result<T, E>` to require `E is Error`.
- Deprecate the old `native class Error`. During migration, the runtime can represent both; the old class becomes an adapter.
- Test: `try { ... } catch e: FileNotFound { e.path }` works with data errors; pattern matching over error traits is exhaustive for sealed conformance sets.

**Estimated scope**: ~400 lines in universe `.telos` files, ~200 lines in `telos-core` for runtime error representation changes.

---

## 10. Key Invariants and Design Constraints

These are the invariants that must hold throughout the design and implementation:

| ID | Invariant | Rationale |
|----|-----------|-----------|
| **SURF-PROJECT-FAITHFUL** | `SurfaceOf<T>` includes exactly the selectors visible in `T`'s public interface, with exact argument and result types. | The surface projection must be lossless for public API. |
| **SURF-WIDTH-SUB** | If `S1` has all entries of `S2` with compatible routes, then `S1 <: S2`. | Standard width subtyping for records. |
| **SURF-ROUTE-VARIANCE** | Routes are contravariant in arguments and covariant in results. | Standard callable variance. |
| **PROT-STRUCTURAL-EQ** | Two protocols with identical behavioral rows are the same type, regardless of name. | Protocols are structural, unlike traits. |
| **PROT-TRAIT-DISTINCT** | A protocol is not a trait. Conforming to a trait does not imply protocol membership; protocol membership does not imply trait conformance. | Separation of structural shape from semantic contract. |
| **DNU-TYPED-RESIDUAL** | A typed dNU's surface must exactly equal the class's residual surface (selectors not explicitly defined). | No silent gaps or overlaps in forwarding. |
| **DNU-PROCEED-SAFE** | `Invocation.proceed` re-enters the dispatch chain with the original receiver and class context. The types of the arguments and result are preserved. | Proceed must not violate type safety. |
| **MSG-IMMUTABLE** | `Message` and `Invocation` are `data` types — immutable, no identity. | Reflection objects are values, not stateful entities. |
| **ERR-DATA-ONLY** | All concrete error types are `data`. Abstract error categories are `trait`s. | Errors are values. No mutable error objects. |
| **SEL-SINGLETON-LIFT** | A selector literal in type position is a singleton type. `#flush()` in value position has type `Selector`; in type position it is the type `#flush()` whose sole inhabitant is the `#flush()` selector value. | Enables dependent typing for selector-parameterized generics. |
| **BACKWARD-COMPAT** | Untyped dNU, unparameterized `Message`, and `Dynamic`-based reflection continue to work. | Gradual adoption; no breaking changes. |

---

## 11. What This Unlocks

With the above design in place, the following patterns become expressible with full static typing:

### 11.1 Typed Proxies

```telos
class CachingProxy<S> is Interceptor<S> {
    private target: S
    private cache: Map<Selector, Dynamic> = Map.empty()

    around<Sel>(_ inv: Invocation<S, Sel>) -> ResultOf<S, Sel>
    where Sel: SelectorIn<S>
    {
        if let cached = cache[inv.selector] as? ResultOf<S, Sel> {
            cached
        } else {
            let result = inv.proceed(***inv.arguments)
            cache[inv.selector] = result
            result
        }
    }
}
```

### 11.2 Capability Restriction

```telos
// Give someone a read-only view of a renderer
let readonlyRenderer: Readonly<SurfaceOf<Renderer>> =
    ReadonlyProxy(renderer)
// readonlyRenderer.name       -- works (getter)
// readonlyRenderer.name = "x" -- compile error: setter not in surface
```

### 11.3 Behavioral Families as Protocol Fragments

```telos
// Select a family of methods from a surface
type RenderFamily = Pick<SurfaceOf<Renderer>, #render(...)>
// RenderFamily = { #render(_, debug:): Route<(Scene, debug: Bool), Image> }

// A component that only needs render capabilities
class RenderConsumer<S> where S is RenderFamily {
    process(_ target: S) -> Image {
        target.render(scene, debug: false)
    }
}
```

### 11.4 Async Wrapping

```telos
// Wrap every method result in a Future
type AsyncRenderer = Async<SurfaceOf<Renderer>>
// Each Route<Args, R> becomes Route<Args, Future<R>>

class AsyncProxy<S> is Interceptor<Async<S>> {
    private target: S
    private executor: Executor

    around<Sel>(_ inv: Invocation<Async<S>, Sel>) -> Future<ResultOf<S, Sel>>
    where Sel: SelectorIn<S>
    {
        executor.submit { target.perform(inv.selector, ***inv.arguments) }
    }
}
```

### 11.5 Typed Method Decoration

```telos
// Log every method call with timing
class TimingDecorator<S> is Interceptor<S> {
    private target: S

    around<Sel>(_ inv: Invocation<S, Sel>) -> ResultOf<S, Sel>
    where Sel: SelectorIn<S>
    {
        let start = Time.now()
        let result = inv.proceed(***inv.arguments)
        let elapsed = Time.now() - start
        print("\(inv.selector) took \(elapsed)ms")
        result
    }
}
```

---

## 12. Open Questions and Decision Points

These are areas where the design admits multiple valid choices. They should be resolved before implementation begins.

### Q1: Protocol Nominality

**Option A (Recommended):** Protocols are purely structural. Two protocols with identical behavioral rows are identical types. Named protocols are type aliases.

**Option B:** Protocols are nominal like `data`. Two separately-declared protocols with identical rows are distinct types.

Recommendation: **Option A**. The entire point of protocols is structural behavioral description. Nominal behavioral contracts are what traits are for. Making protocols structural maximizes composability with the surface algebra.

### Q2: `Interceptor` as Trait vs Language Primitive

**Option A (Recommended):** `Interceptor<S>` is an ordinary trait in the standard library. The compiler recognizes it for typed dNU desugaring but it has no special type-system status.

**Option B:** Interception is a language primitive with dedicated syntax (`intercept { ... }` blocks).

Recommendation: **Option A**. Keeping it as a trait means the pattern is expressible in the type system without special syntax. The `forwards` sugar handles the common case.

### Q3: Selector Singleton Types — Explicit or Implicit Lifting

**Option A (Recommended):** Selector literals are automatically lifted to singleton types when used in type position. `#flush()` in a type context is the singleton type; in a value context it is a `Selector` value. Context resolves ambiguity.

**Option B:** Explicit lifting syntax: `type(#flush())` or `Selector(#flush())` in type position.

Recommendation: **Option A**. Telos already has context-dependent interpretation of literals (e.g., numeric literals infer their type from context). Selector literals in type position are a natural extension.

### Q4: `proceed` Semantics — Chain or Direct

**Option A (Recommended):** `proceed` re-enters the dispatch chain at the point where interception occurred, allowing stacked interceptors.

**Option B:** `proceed` calls the original method directly, bypassing any further interceptors.

Recommendation: **Option A**. Chain semantics compose properly for stacked decorators/proxies. Direct semantics are available via `target.perform(...)` for explicit forwarding.

### Q5: Error Migration Granularity

**Option A (Recommended):** Phased migration. `Error` trait + `data` error types coexist with the old `native class Error` during a deprecation period. Old code continues to work; new code uses data errors.

**Option B:** Hard cut. Replace `native class Error` entirely in one release.

Recommendation: **Option A**. Telos is pre-1.0, but a phased migration avoids breaking existing test fixtures and user code.

---

## 13. Summary of Changes by Crate

| Crate | Changes |
|-------|---------|
| **telos-semantic** | Behavioral row domain; `SurfaceOf<T>` projection; surface operators (`Pick`, `Omit`, etc.); `ArgsOf`, `ResultOf`, `RouteOf` intrinsic type operators; `SelectorIn<S>` constraint; typed dNU checker rules; selector singleton types in the type elaborator |
| **telos-ast** | `protocol` declaration form; `forwards` clause on class declarations; selector literals in type position |
| **telos-core** | Typed `Message` construction in dNU dispatch path; `Invocation` with `proceed` closure; backward-compatible runtime representation |
| **packages/universe** | `Error` trait; `data` error types; `Interceptor<S>` trait; `Proxy<S>` class; `Message<S, Sel>` and `Invocation<S, Sel>` data types; `Route<Args, Result>` phantom data type; updated `Selector` and `SelectorPattern` as data types |
| **telos-type-syntax** | Surface type expressions in native metadata |
| **docs/specs** | New spec: `behavioral-surfaces.md`; amendments to `selectors.md`, `dispatch.md`, `traits.md`, `data-objects.md`; new spec section on error data model |

This design extends Telos's existing record/row, trait, data, and selector infrastructure to create a coherent typed behavioral reflection and interception system. The key architectural insight is that **behavioral surfaces are records keyed by selectors** — this reuses the row-type machinery rather than inventing a parallel system, and it makes all the record-type theorems (width subtyping, optional fields, structural equality) apply to behavioral descriptions for free.