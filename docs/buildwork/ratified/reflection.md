# Reflection descriptors and typed `Behavior`

Status: ratified within the future proposal, revised 2026-11-07. Closes G3 within the
proposal. Defines the descriptor types used by [reified-types.md](reified-types.md)
and [surfaces.md](surfaces.md) in the proposed model.

Every descriptor is `intrinsic data`:
- structural equality and hashing;
- interned by canonical representation (DESC-INTERN-REPRESENTATION,
  [descriptor-canonicalization.md](descriptor-canonicalization.md));
- usable as static data where its components allow.

In the proposal, descriptors replace the native class hierarchies
(`TypeDescriptor`, `AppliedType` and the others), and the `TypingResult`
wrappers on runtime paths.

## Declarations and parameters

```telos
/// Opaque identity of a source-less generated runtime type.
intrinsic data GeneratedTypeIdentity internal

/// Interned handle of a nominal declaration.
intrinsic data TypeConstructor internal(
  name: Symbol,
  module: Module,
  form: DeclarationForm,
  parameters: PositionalPack<TypeParameterDescriptor>,
)

intrinsic data DeclarationForm {
  Class(inheritable: Bool)
  Data
  Trait(supertraits: PositionalPack<TypeDescriptor>)   // elaborated, as Existential descriptors
}

intrinsic data TypeParameterDescriptor(
  name: Symbol,
  kind: Kind,
  variance: Variance,
  bounds: PositionalPack<BoundDescriptor>,
)

/// Semantic binder used by canonical callable descriptors. Source names live
/// in declaration metadata, not in this identity-bearing form.
intrinsic data GenericParameterDescriptor(
  index: Int,
  kind: Kind,
  variance: Variance,
  bounds: PositionalPack<BoundDescriptor>,
)

/// Identity used by TypeDescriptor::Parameter; it contains no source spelling.
intrinsic data ParameterIdentity {
  Declaration(_ owner: TypeConstructor, _ index: Int)
  Binder(_ depth: Int, _ index: Int)
}

intrinsic data Variance { Covariant, Contravariant, Invariant }

intrinsic data BoundDescriptor {
  Conforms(_ trait: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)   // T |= Tr<…>
  Subtype(_ upper: TypeDescriptor)                                                 // T <: U
}
```

## Callables

```telos
intrinsic data RestKind {
  Positional       // *rest
  Labeled          // **rest
  Complete         // ***rest
}

/// Type contract written on a rest parameter.
intrinsic data RestContractDescriptor {
  Unconstrained
  Element(_ type: TypeDescriptor)
  Lane(_ type: TypeDescriptor)
}

/// A callee's declared shape. Callable descriptors and surface entries use it.
intrinsic data CallableSignature(
  generics: PositionalPack<GenericParameterDescriptor>,
  parameters: PositionalPack<ParameterDescriptor>,
  result: TypeDescriptor,
  isConst: Bool,
)

intrinsic data ParameterDescriptor {
  Positional(_ type: TypeDescriptor)
  Labeled(_ label: Symbol, _ type: TypeDescriptor)
  Rest(_ kind: RestKind, _ contract: RestContractDescriptor)
  Assigned(_ type: TypeDescriptor)                   // setter value (SEL-SETTER-VALUE-EXTERNAL)
}

impl CallableSignature {
  /// Structural acceptance shape, derived from `parameters`; never stored independently.
  const parameterShape -> ParameterShape { … }
}
```

## Rows and surfaces

```telos
intrinsic data RowTail { Closed, Open }

intrinsic data RecordFieldDescriptor(key: FieldKey, type: TypeDescriptor, presence: Presence)
intrinsic data RecordRowDescriptor(fields: PositionalPack<RecordFieldDescriptor>, tail: RowTail)

/// One exact-selector entry of a surface.
intrinsic data SurfaceEntry(
  selector: Selector,
  presence: Presence,
  /// Non-empty, in canonical order (ROUTE-CANONICAL, [route-sets.md](route-sets.md)).
  routes: PositionalPack<RouteDescriptor>,
  /// False for sacred selectors: never stubbed by `forward` or `Proxy.of`.
  routable: Bool,
  /// Visible finality only; target-effective finality governs proxy bypass.
  isFinal: Bool,
)

/// One arm of an admitted exact surface entry (ROUTE-DESC-ADMITTED).
intrinsic data RouteDescriptor(
  signature: CallableSignature,
  /// The declaration the arm comes from. `None` for protocol forms.
  origin: Option<TypeConstructor>,
)

/// One admitted rest-capable Method declaration. Rest declarations are not
/// expanded into infinitely many SurfaceEntry values.
intrinsic data RestSurfaceEntry(
  route: DispatchRoute,                 // always RestMethod
  presence: Presence,
  declaration: RouteDescriptor,         // declared signature, including Rest descriptors
  routable: Bool,
  isFinal: Bool,
)

/// Result of resolving one exact selector.
intrinsic data SurfaceResolution(
  entry: SurfaceEntry,                  // specialized to the requested exact selector
  declarationRoute: DispatchRoute,
)

/// A surface as seen from one viewing module (SURF-ACCESS-RELATIVE).
/// Exact entries are in canonical selector order. Rest entries are in dispatch precedence order.
intrinsic data SurfaceDescriptor(
  entries: PositionalPack<SurfaceEntry>,
  restEntries: PositionalPack<RestSurfaceEntry>,
  tail: RowTail,
)

impl SurfaceDescriptor {
  /// Exact selector lookup only; mirrors Responds/respondsTo.
  const lookup(_ selector: Selector) -> Option<SurfaceEntry> { … }
  /// Exact lookup first, then compatible rest lookup; mirrors Understands.
  const resolve(_ selector: Selector) -> Option<SurfaceResolution> { … }
}
```

`Presence` is defined once in `structural.telos` and reused for record fields
and surface rows.

- **REFL-REST-DECLARATION.** Rest reflection preserves each declaration once:
  `RestSurfaceEntry.route` records symbolic acceptance and the declaration
  signature records `*`, `**`, split-rest or `***` binding semantics.
- **REFL-RESOLVE-EXACT-VIEW.** A successful `SurfaceDescriptor.resolve(sel)`
  always returns an exact `SurfaceEntry` whose selector is `sel`. When a
  rest declaration supplies it, its callable route is specialized to that
  exact selector shape and `declarationRoute` retains the rest provenance.
- **REFL-ROUTE-ADMITTED.** `SurfaceDescriptor` and `RouteDescriptor` expose
  only route entries already admitted for their published semantic/world
  snapshot. Reflection does not bypass route well-formedness or complexity
  admission in order to synthesize metadata. This is what lets REFL-TOTAL
  remain a plain-value contract after ROUTE-ADMISSION-LIMIT.

`isConst` and `isFinal` use an `is` prefix so the component names don't
collide with the `const` and `final` keywords.

- **REFL-PARAMETER-IDENTITY.** Reflection exposes source parameter names, but
  semantic parameter references use the owning `TypeConstructor` plus
  parameter index, or binder scope plus canonical index for callable binders.
  Renaming a type parameter without changing its semantic declaration does not
  alter the represented type (DESC-BINDER-SEMANTIC, DESC-ALPHA).
- **REFL-BOUND-NORMAL.** Bounds exposed by a canonical descriptor are already
  normalized and ordered according to DESC-BOUND-NORMAL. Source-order
  inspection belongs to declaration/source metadata.

## Typed `Behavior`

```telos
native primitive class Behavior is Object {
  native name -> String
  /// Source declaration constructor, absent for source-less generated behavior.
  native constructor -> Option<TypeConstructor>
  native superclass -> Option<Behavior>
  /// Declared implementations (methods.md).
  native methods -> MethodTable
  /// Declared, inherited, trait-provided and forwarded implementations, as seen from here.
  native effectiveMethods -> MethodTable
  /// Total (REFL-TOTAL). Proxies expose only their stubs (REFL-NO-UNWRAP).
  native surface(viewedFrom viewer: Module) -> SurfaceDescriptor
  /// Untyped unless both operands are static (BEH-SHIFT-REFINE, families.md).
  final const intrinsic native >>(_ pattern: SelectorPattern) -> AnyMethodFamily
  /// Typed reflective snapshot for a runtime class or pattern. Checks once, at creation,
  /// that S <: this behavior (FAM-OWNER-BOUND) and that the snapshot's surface <: P.
  native methodFamily<S, P>(matching spec: FamilySpec) -> Result<MethodFamily<S, P>, TypeError>
    where P |= Protocol
  /// Snapshot bound to one receiver. Checks receiver <: this behavior and surface <: P.
  /// This is the usual runtime case, where no static S below the runtime class can be named.
  native boundMethodFamily<P>(matching spec: FamilySpec, on receiver: Any)
    -> Result<BoundMethodFamily<P>, TypeError>
    where P |= Protocol
  /// Typed attribute query (MTH-TYPED-ATTRIBUTES).
  native attributes<A>() -> PositionalPack<A>
  /// Membership against this behavior's exact instance type, including generated types.
  native hasInstance(_ value: Any) -> Bool
}
```

- **PROXY-CLASS-AGREES.** A proxy's `class` is its generated behavior, `TypeDescriptor.of(proxy)` denotes that exact generated type, and `proxy.class.hasInstance(proxy)` is true. Protocol membership follows its safe exposed surface; nominal target membership is false. Reflection exposes only generated identity and stubs, never the target or captures.

- **REFL-NO-SUPERCLASS-SET.** `superclass=(_)` is removed from the public
  surface. Declared classes are closed, and changing a superclass invalidates
  surfaces and caches. Tooling keeps it under debug authority. `Live#setParent`
  changes the superclass of a synthesized proto class, only after its checks
  pass ([proto.md](../proto/proto.md)).
- `Any#class -> Behavior` is universal. `Object#class=(_)` remains
  tooling/debug-only and restricted to the identity-bearing Object stratum
  (REIFY-CLASS-CHANGE).
- `MethodTable` ([methods.md](methods.md)) replaces the `Dynamic` result.
- The overridable `Behavior#>>` becomes `final const intrinsic native`. Static operands
  give a typed constant, and other uses give an inspectable snapshot. Typed results for
  runtime classes come from the checked `methodFamily<S, P>(matching)` and
  `boundMethodFamily<P>(matching,on)` ([families.md](families.md)).
- Typed `Meta<C>#method(_)` returns a `Method<C, Sel, F>`, where `F` is the arm's route (MTH-ROUTE).

## Rules

- **REFL-DATA.** All descriptors are `intrinsic data`. Native descriptor class
  hierarchies are removed.
- **REFL-INTERNED.** Reflection consumes canonical semantic type handles
  (REIFY-INTERNED). Materialized descriptor values may be cached, recreated or
  pre-materialized; their allocation identity is not semantic type identity.
  Implementations should keep common hot materialization allocation-free on a
  cache hit, but permanent strong retention of every descriptor is not a
  language requirement.
- **REFL-TOTAL.** Every member above returns a plain value on ground inputs
  ([reified-types.md](reified-types.md)).
- **REFL-VIEWER.** Surface queries take an explicit viewer.
  - Static sugar defaults the viewer to the calling module.
  - A runtime query that names a viewer it has no authority over sees only
    public members. That is also the fallback SURF-REIFIED-AGREES states.
  - `TypeDescriptor#<:` uses `Public`, and `isSubtype(of,viewedFrom)` names a viewer
    (VIEW-SITES, [surfaces.md](surfaces.md)).
- **REFL-WORLD-SNAPSHOT.** A surface/effective-method observation describes
  one published dispatch world. A returned descriptor/table remains a frozen
  observation after later publication; a later query may return another.
- **REFL-WORLD-CACHE.** Cached observations obey WORLD-CACHE and REFL-VIEWER;
  a cache never turns a more-privileged viewer's result into authority for a
  different viewer.
- **REFL-AUTHORITY.** Reflection authority controls which metadata may be
  observed; it does not change semantic type identity. The shared rules are in
  [reflection-authority.md](reflection-authority.md).
