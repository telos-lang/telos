# Spec API excerpts (generated review aid)

Only relevant fenced blocks; prose requirements remain normative.


## docs/spec/lang/callables/INDEX.md


## docs/spec/lang/callables/arguments.md


Lines 757–759:

```telos
Closure *rest -> positional Pack
```

## docs/spec/lang/callables/callable-values.md


Lines 81–91:

```telos
class Counter {
  call(_ amount) {
    _value = _value + amount
    _value
  }
}

const counter = Counter()
const result = counter(2)
```

Lines 139–147:

```telos
Closure
BoundMethod
Family
AssociatedFamily
DynamicFamily
FrozenFamily
Proceed
```

Lines 151–169:

```telos
Closure
    executable code + lexical environment

BoundMethod
    exact Method + stored receiver

Family
    selector capability + bound receiver

AssociatedFamily
    associated owner + associated selector capability

FrozenFamily
    immutable UnboundFrozenFamily snapshot + stored receiver

Proceed
    opaque interception continuation + selected call-arm contract
```

Lines 179–191:

```telos
Object
├── Method
├── UnboundFrozenFamily
└── Function
    ├── Closure
    ├── BoundMethod
    ├── Family
    ├── AssociatedFamily
    ├── DynamicFamily
    ├── FrozenFamily
    └── Proceed
```

Lines 209–213:

```telos
Method
    exact behavior
    + no bound receiver
```

Lines 249–257:

```telos
Method
    + receiver
    → BoundMethod

UnboundFrozenFamily
    + receiver
    → FrozenFamily
```

Lines 283–286:

```telos
one exact Method
one receiver
```

Lines 618–626:

```telos
Closure
BoundMethod
Family
AssociatedFamily
DynamicFamily
FrozenFamily
Proceed
```

Lines 640–646:

```telos
Function representation hierarchy
    closed

call message protocol
    open
```

Lines 675–680:

```telos
value application through call
complete-shape Function gateway
complete forwarding through `call(with:)`
concrete Function acceptance
```

## docs/spec/lang/callables/closure-labels.md


Lines 26–32:

```telos
**rest
***rest
multiple *rest parameters
positional fixed parameters after *rest
generic Closure parameter binders
```

Lines 338–350:

```telos
// Closure: positional
|doc: Document| { ... }

// Closure: labeled, external debug, local flag
|debug flag: Bool| { ... }

// Closure: labeled, external debug, local debug
|_ debug: Bool| { ... }

// Closure: labeled, external debug, local binding discarded
|debug _: Bool| { ... }
```

## docs/spec/lang/callables/closures.md


Lines 279–281:

```telos
Closure *rest -> positional Pack
```

Lines 325–331:

```telos
class Box {
  callback() {
    || { self }
  }
}
```

## docs/spec/lang/callables/execution-contexts.md


Lines 11–18:

```telos
current callable
dynamic self, where applicable
lexical environment
lexical Method holder / super anchor, where applicable
callee access authority
local return destination
```

Lines 92–104:

```telos
entry Method
    Base's exact Method

self
    supplied Derived receiver

ordinary sends
    dynamic on Derived

super sends
    begin above lexical Base
```

Lines 114–120:

```telos
caller authority
    may the initiating caller enter this Method?

callee authority
    what private/protected/internal behavior may this Method body access?
```

Lines 134–140:

```telos
referenced lexical bindings
shared mutable binding cells
module/lexical context
captured self
the lexical super context inherited from the defining Method scope
```

## docs/spec/lang/callables/functions.md


Lines 326–332:

```telos
class Parser {}

fn Parser=(_ config: Config) -> Unit {
  ...
}
```

Lines 338–344:

```telos
class Parser {}

fn Parser -> Type {
  ...
}
```

Lines 968–977:

```telos
intrinsic data ModuleProjectionKind {
  BindingGetter
  BindingSetter
  StaticConstantGetter
  DeclarationGetter
  ChildModuleGetter
  RouteAlias
}
```

Lines 1117–1128:

```telos
intrinsic data BehaviorOrigin {
  Type(_ declaration: TypeConstructor)
  Module(_ module: ModuleIdentity)
}

intrinsic data RouteDescriptor(
  signature: CallableSignature,
  /// `None` only for structural protocol forms with no source declaration owner.
  origin: Option<BehaviorOrigin>,
)
```

Lines 1153–1173:

```telos
intrinsic data ModuleProjectionKind {
  BindingGetter
  BindingSetter
  StaticConstantGetter
  DeclarationGetter
  ChildModuleGetter
  RouteAlias
}

intrinsic data ImplementationKind {
  Source
  Native
  Intrinsic
  Primitive
  ForwardStub(_ target: Selector)
  ProxyStub
  TraitProvided(_ trait: TypeConstructor)
  ModuleProjection(_ kind: ModuleProjectionKind)
}
```

Lines 1203–1232:

```telos
native data ModuleExportKind {
  Behavior
  Binding
  StaticConstant
  Declaration
  Module
}

native data ModuleExport(
  /// Selector exposed by this module.
  selector: Selector,
  /// Canonical provider of the underlying behavior/value.
  provider: ModuleIdentity,
  /// Canonical provider selector before remapping; equal to `selector` when not aliased.
  targetSelector: Selector,
  kind: ModuleExportKind,
)

native primitive class Module {
  // Existing live-handle metadata members stand.

  /// Immutable selector-aware descriptors for public module behavior once linked.
  native exports -> Map<Selector, ModuleExport>

  /// Convenience live read of an exported Getter `#name`.
  /// This is value access, not the behavioral export authority.
  native export(_ name: Symbol) -> Option<Any>
}
```

Lines 1451–1456:

```telos
Module object
    -> exact behavior holder/world anchor
        -> Method implementations
            -> source closures / native metadata / projection references
```

Lines 1485–1490:

```telos
Family
BoundMethod
closure wrapper
name-keyed export forwarding object
```

Lines 1589–1595:

```telos
class Parser {}

fn Parser -> Type {
  ...
}
```

Lines 1893–1910:

```telos
canonical ModuleIdentity
        │
        ├── exact live Module object
        │       │
        │       └── source-unnameable synthetic <module-behavior> type/holder
        │
        └── selector-keyed module behavior
                │
                ├── Getter/projection entries
                ├── Setter/projection entries
                └── Method entries
                       │
                       └── admitted route sets
                              ├── authored arm
                              ├── authored arm
                              └── ...
```

## docs/spec/lang/callables/references.md


Lines 125–130:

```telos
value       Getter
value()     Method
value=(_)   Setter
value(_)    Method
```

Lines 451–453:

```telos
snapshot every currently installed route Method
```

Lines 467–471:

```telos
Getter
Setter
Method
```

Lines 477–480:

```telos
&object.value...       // complete named base family
&object.value(...)     // Method selectors only
```

Lines 668–672:

```telos
data Option<T> {
  Some(_ value: T)
}
```

Lines 821–827:

```telos
reference construction
    establish receiver/owner + selector specification

Family activation
    route the capability and perform behavior
```

Lines 833–835:

```telos
look up a Method object now
```

## docs/spec/lang/diagnostic/method-acquisition-errors.md


Lines 11–20:

```telos
data MethodAcquisitionError {
  Unavailable
  NoApplicableArm
  AmbiguousArm
  IncompatibleHolder
  IncompatibleWorld
  ExactSelectorRequired
}
```

## docs/spec/lang/dispatch/README.md


Lines 67–90:

```telos
Selector / DispatchRoute
        ↓
Surface / Protocol
        ↓
Route set admission and selection
        ↓
CallSite / Call / Message
        ↓
checked boundaries
        ↓
Callable reflection ── authority
        ↓                 │
Typed callable capabilities
        ↓                 │
interception → proxies → transformers / capabilities / forwarding
        ↑                 │
type-map recipes ─────────┘
        ↓
representation
        ↓
soundness closure
        └────────── worlds / proof lifetime
```

## docs/spec/lang/dispatch/associated-family.md


Lines 30–37:

```telos
native primitive class AssociatedFamily<+P> is Function
  where P |= Protocol
{
  native spec -> FamilySpec
  native owner -> TypeDescriptor
}
```

Lines 62–67:

```telos
type AssociatedSurfaceOf<T> = T::Associated

type PickAssociatedOf<T, P: SelectorPattern> =
  AssociatedSurfaceOf<T>::Pick<P>
```

## docs/spec/lang/dispatch/authority.md


## docs/spec/lang/dispatch/bilateral-operators.md


## docs/spec/lang/dispatch/callable-reflection.md


Lines 22–34:

```telos
intrinsic data MethodDescriptor internal(
  route: DispatchRoute,
  selector: Option<Selector>,
  holder: TypeDescriptor,
  signature: CallableSignature,
  kind: ImplementationKind,
  isConditional: Bool,
  isFinal: Bool,
  isConst: Bool,
  attributes: PositionalPack<Any>,
)
```

Lines 61–77:

```telos
intrinsic data MethodTable internal(
  entries: PositionalPack<MethodDescriptor>,
)

intrinsic data MethodSelectionDescriptor(
  method: MethodDescriptor,
  selector: Selector,
  typeArguments: PositionalPack<TypeDescriptor>,
  signature: CallableSignature,
)

intrinsic data MethodResolution(
  selection: MethodSelectionDescriptor,
  inferredTypeArguments: PositionalPack<TypeDescriptor>,
)
```

Lines 79–96:

```telos
impl MethodTable {
  native lookup(
    _ selector: Selector
  ) -> PositionalPack<MethodDescriptor>

  native resolve(
    _ selector: Selector,
    typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodSelectionDescriptor>

  native resolveDynamic(
    _ selector: Selector,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodResolution>
}
```

Lines 119–121:

```telos
methodFor(_ selector: Selector) -> Option<MethodDescriptor>
```

Lines 145–162:

```telos
native primitive class DynamicMethod is Object {
  native descriptor -> MethodDescriptor

  native typed<H, Sel: Selector, F>()
    -> Result<Method<H, Sel, F>, TypeError>
    where H |= Understands<Sel>

  native invoke<
    TSel <: Selector,
    A <: Pack<***: Any>,
    R,
  >(
    _ message: Message<TSel, A, R>,
    on receiver: Any,
  ) -> R
}
```

Lines 253–272:

```telos
native primitive abstract base class Behavior is Object {
  native methods -> MethodTable
  native effectiveMethods -> MethodTable
  native surface -> SurfaceDescriptor

  native frozenFamily(
    _ pattern: SelectorPattern
  ) -> AnyFrozenFamily

  native acquire(
    _ descriptor: MethodDescriptor
  ) -> Result<DynamicMethod, MethodAcquisitionError>

  native acquire(
    _ descriptor: MethodDescriptor,
    for selector: Selector,
  ) -> Result<DynamicMethod, MethodAcquisitionError>
}
```

Lines 293–296:

```telos
Behavior.method<S,...>(...)
Behavior.frozenFamily<S,...>(...)
```

Lines 364–371:

```telos
methodFor<
  A: CompletePack<Type>,
  Sel: Selector,
>(
  _ selector: Sel
) -> Result<DynamicMethod, MethodAcquisitionError>
```

## docs/spec/lang/dispatch/capabilities.md


Lines 14–22:

```telos
native class Capability {
  native Self.attenuate<S, T>(
    _ value: T
  ) -> S::Closed
    where S |= Protocol,
          T <: S
}
```

## docs/spec/lang/dispatch/checked-boundaries.md


## docs/spec/lang/dispatch/formal-core.md


## docs/spec/lang/dispatch/forwarding.md


Lines 15–20:

```telos
class LoggingRenderer {
  private let target: Renderer
  forward Renderer to target
}
```

## docs/spec/lang/dispatch/interception.md


Lines 60–100:

```telos
primitive class Invocation<S, Site, Arm> is Object
  where Site |= CallSite<S>,
        Arm |= Intercepted<S>
{
  native arguments -> Arm::Arguments

  const selector -> Site::Sel { Site::Sel }

  const typeArguments
    -> PositionalPack<TypeDescriptor>
  { reifyTypes(Site::Generics) }

  native message
    -> Message<
         Site::Sel,
         Site::Arguments,
         Site::Result
       >

  native proceed() -> Arm::Result

  native proceed(
    with arguments: Arm::Arguments
  ) -> Arm::Result

  native continuation
    -> Proceed<S, Arm>

  /// Explicit redirect. Unlike proceed, this does not borrow the hidden
  /// target's creator authority.
  native forward(
    to target: S
  ) -> Arm::Result

  native forward(
    to target: S,
    with arguments: Arm::Arguments
  ) -> Arm::Result
}
```

Lines 167–175:

```telos
primitive class Proceed<S, Arm> is Function
  where Arm |= ArmOf<S>
{
  native call(
    with arguments: Arm::Arguments
  ) -> Arm::Result
}
```

Lines 227–235:

```telos
trait Intercept<S> {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
}
```

## docs/spec/lang/dispatch/proxies.md


Lines 16–26:

```telos
native class Proxy {
  native Self<S, T, I>(
    of target: T,
    via interceptor: I,
  ) -> S
    where S |= Protocol,
          T <: S,
          I |= Intercept<S>
}
```

Lines 171–174:

```telos
let inner = Proxy<Renderer>(of: renderer, via: audit)
let outer = Proxy<Renderer>(of: inner, via: timing)
```

## docs/spec/lang/dispatch/representation.md


## docs/spec/lang/dispatch/route-sets.md


Lines 66–72:

```telos
class Formatter {
  format(_ value: Int) -> String { ... }
  format(_ value: Float) -> String { ... }
  format(_ value: Number) -> String { ... }
}
```

Lines 276–297:

```telos
class Base {
  f(_ x: Circle) -> Shape { ... }
}

class Wider is Base {
  f(_ x: Shape) -> Circle { ... }
}

class Specific is Base {
  f(_ x: Disc) -> Circle { ... }
}

class PairBase {
  f(_ x: Circle) -> Shape { ... }
  f(_ x: Text) -> Shape { ... }
}

class Mixed is PairBase {
  f(_ x: Shape) -> Circle { ... }
}
```

Lines 377–399:

```telos
intrinsic trait Applies<
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>
> {
  type Route |= CallShape
}

type RouteFor<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>
> = <S as Applies<Sel, G, A>>::Route

type ResultFor<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>
> = RouteFor<S, Sel, G, A>::Result
```

Lines 521–545:

```telos
intrinsic data RouteDescriptor(
  signature: CallableSignature,
  origin: Option<BehaviorOrigin>,
)

intrinsic data RouteSetDescriptor(
  arms: PositionalPack<RouteDescriptor>,
)

primitive class DynamicRoute {
  native selector -> Selector
  native descriptor -> RouteSetDescriptor
  native methods -> PositionalPack<MethodDescriptor>

  native resolve(
    typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodSelectionDescriptor>

  native resolveDynamic(
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodResolution>
}
```

## docs/spec/lang/dispatch/selectors.md


Lines 14–38:

```telos
intrinsic data SelectorBase {
  Named(_ name: Symbol)
  Subscript
}

intrinsic data SelectorKind {
  Getter
  Setter
  Method
  SubscriptGet
  SubscriptSet
}

intrinsic data SelectorSlot {
  Positional
  Label(_ name: Symbol)
}

intrinsic data Selector internal(
  base: SelectorBase,
  kind: SelectorKind,
  slots: PositionalPack<SelectorSlot>,
)
```

Lines 63–88:

```telos
impl Selector {
  native Self.parse(_ text: String)
    -> Result<Selector, SelectorSyntaxError>

  native Self.make(
    base: SelectorBase,
    kind: SelectorKind,
    slots: PositionalPack<SelectorSlot>,
  ) -> Result<Selector, SelectorFormationError>

  native toString -> String
  native symbol -> Symbol

  const baseName -> Option<Symbol> {
    match base {
      SelectorBase::Named(name) => Some(name)
      SelectorBase::Subscript => None
    }
  }

  const arity -> Int { slots.count }
  const native positionalCount -> Int
  const native labels -> PositionalPack<Symbol>
}
```

Lines 108–125:

```telos
intrinsic data LaneTail {
  Closed
  Open
}

intrinsic data ParameterShape(
  positionalCount: Int,
  positionalTail: LaneTail,
  labels: PositionalPack<Symbol>,
  labeledTail: LaneTail,
)

intrinsic data DispatchRoute {
  Exact(_ selector: Selector)
  RestMethod(_ base: Symbol, _ shape: ParameterShape)
}
```

Lines 150–165:

```telos
impl ParameterShape {
  const accepts(_ selector: Selector) -> Bool { ... }
}

impl DispatchRoute {
  const exact -> Option<Selector> {
    match self {
      DispatchRoute::Exact(selector) => Some(selector)
      DispatchRoute::RestMethod(_, _) => None
    }
  }

  const accepts(_ selector: Selector) -> Bool { ... }
}
```

Lines 183–200:

```telos
intrinsic data BasePattern {
  Exact(_ base: SelectorBase)
  Any
}

intrinsic data SlotPattern {
  Exact(_ slots: PositionalPack<SelectorSlot>)
  Prefix(_ slots: PositionalPack<SelectorSlot>)
  Any
}

intrinsic data SelectorPattern internal(
  base: BasePattern,
  kinds: PositionalPack<SelectorKind>,
  slots: SlotPattern,
)
```

Lines 216–229:

```telos
impl SelectorPattern {
  const matches(_ selector: Selector) -> Bool { ... }

  native Self.parse(_ text: String)
    -> Result<SelectorPattern, SelectorSyntaxError>

  const Self.exactly(_ selector: Selector) -> SelectorPattern { ... }

  const Self.setters -> SelectorPattern { ... }
  const Self.subscriptSetters -> SelectorPattern { ... }
  const Self.everything -> SelectorPattern { ... }
}
```

Lines 318–321:

```telos
lookup<Sel: Selector>() -> ...
select<P: SelectorPattern>() -> ...
```

## docs/spec/lang/dispatch/soundness.md


Lines 264–266:

```telos
methodFor(_ selector: Selector) -> Option<MethodDescriptor>
```

## docs/spec/lang/dispatch/surfaces.md


Lines 62–69:

```telos
/// Compiler-derived for every monomorphic callable type, including an exact
/// specialization of a rest-capable declaration.
intrinsic trait CallShape {
  type Arguments: CompletePack<Type>
  type Result
}
```

Lines 78–82:

```telos
/// Closed protocol form whose only extension entry is required Sel with arm
/// contract F, plus the implicit universal root base.
intrinsic type OneEntry<Sel: Selector, F>: Protocol
```

Lines 97–102:

```telos
intrinsic trait Behavioral {
  type Surface |= Protocol
  type Associated |= Protocol
}
```

Lines 231–237:

```telos
intrinsic trait Protocol {
  intrinsic type Lookup<Sel: Selector>: FieldLookup
  intrinsic type Resolve<Sel: Selector>: FieldLookup
  ...
}
```

Lines 258–274:

```telos
intrinsic trait Protocol {
  intrinsic type Lookup<Sel: Selector>: FieldLookup
  intrinsic type Resolve<Sel: Selector>: FieldLookup

  intrinsic type Pick<P: SelectorPattern>: Type
  intrinsic type Omit<P: SelectorPattern>: Type
  intrinsic type Merge<Other>: Type where Other |= Protocol
  intrinsic type Override<Other>: Type where Other |= Protocol
  intrinsic type Optional<P: SelectorPattern>: Type
  intrinsic type AllOptional: Type
  intrinsic type Closed: Type

  intrinsic type MapResults<F: Type -> Type>: Type
  intrinsic type MapArguments<F: Type -> Type>: Type
}
```

Lines 353–385:

```telos
type SurfaceOf<T> = T::Surface

type AssociatedSurfaceOf<T> = T::Associated

type PickSurface<S, P: SelectorPattern> = S::Pick<P>
type OmitSurface<S, P: SelectorPattern> = S::Omit<P>
type ClosedSurface<S> = S::Closed

type MapResultsSurface<S, F: Type -> Type> =
  S::MapResults<F>

type MapArgumentsSurface<S, F: Type -> Type> =
  S::MapArguments<F>

type TransformedSurface<S, FA: Type -> Type, FR: Type -> Type> =
  S::MapArguments<FA>::MapResults<FR>

type PickOf<T, P: SelectorPattern> =
  SurfaceOf<T>::Pick<P>

type PickAssociatedOf<T, P: SelectorPattern> =
  AssociatedSurfaceOf<T>::Pick<P>

type OmitOf<T, P: SelectorPattern> =
  SurfaceOf<T>::Omit<P>

type ClosedOf<T> =
  SurfaceOf<T>::Closed

type TransformedOf<T, FA: Type -> Type, FR: Type -> Type> =
  TransformedSurface<SurfaceOf<T>, FA, FR>
```

Lines 480–507:

```telos
intrinsic trait Responds<Sel: Selector> {
  type Route
}

intrinsic trait Understands<Sel: Selector> {
  type Route
}

intrinsic trait UnderstandsPattern<P: SelectorPattern> {
  type Surface |= Protocol
}

intrinsic trait Accepts<
  Sel: Selector,
  G: PositionalPack<Type>
> {
  type Route |= CallShape
}

intrinsic trait Applies<
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>
> {
  type Route |= CallShape
}
```

Lines 588–604:

```telos
intrinsic data SurfaceEntry(
  selector: Selector,
  presence: Presence,
  routes: PositionalPack<RouteDescriptor>,
  routable: Bool,
  isFinal: Bool,
)

intrinsic data RestSurfaceEntry(
  route: DispatchRoute,
  presence: Presence,
  declaration: RouteDescriptor,
  routable: Bool,
  isFinal: Bool,
)
```

Lines 616–621:

```telos
impl SurfaceDescriptor {
  native resolves(_ selector: Selector) -> Bool
  native matches(_ pattern: SelectorPattern) -> Bool
}
```

## docs/spec/lang/dispatch/transformers.md


Lines 41–47:

```telos
type TransformedSurface<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
> = S::MapArguments<FA>::MapResults<FR>
```

Lines 74–79:

```telos
intrinsic type MapPack<
  P: CompletePack<Type>,
  F: Type -> Type,
>: CompletePack<Type>
```

Lines 100–142:

```telos
primitive class Transformation<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
  Site,
  ExposedArm,
> is Object
  where Site |= CallSite<TransformedSurface<S, FA, FR>>,
        ExposedArm |= Intercepted<TransformedSurface<S, FA, FR>>,
        ExposedArm |= MappedArmOf<S, FA, FR>
{
  native arguments
    -> ExposedArm::Arguments

  const selector -> Site::Sel { Site::Sel }

  const typeArguments
    -> PositionalPack<TypeDescriptor>
  { reifyTypes(Site::Generics) }

  native message
    -> Message<
         Site::Sel,
         Site::Arguments,
         Site::Result
       >

  native continuation
    -> Proceed<S, ExposedArm::Source>

  native proceed(
    with arguments: ExposedArm::Source::Arguments
  ) -> ExposedArm::Source::Result

  /// Explicit redirect; uses authority legitimate for this explicit target,
  /// not the proxy creator's hidden-target authority.
  native forward(
    to target: S,
    with arguments: ExposedArm::Source::Arguments
  ) -> ExposedArm::Source::Result
}
```

Lines 192–196:

```telos
trait LowerArguments<FA: Type -> Type> {
  lower<T>(_ value: FA<T>) -> T
}
```

Lines 247–261:

```telos
trait TransformSend<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
> {
  transformSend<Site, ExposedArm>(
    around transformation:
      Transformation<S, FA, FR, Site, ExposedArm>
  ) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, FA, FR>>,
          ExposedArm |= Intercepted<TransformedSurface<S, FA, FR>>,
          ExposedArm |= MappedArmOf<S, FA, FR>
}
```

Lines 290–307:

```telos
native class Proxy {
  native Self.transforming<
    S,
    T,
    FA: Type -> Type,
    FR: Type -> Type,
    X,
  >(
    of target: T,
    via transformer: X,
  ) -> TransformedSurface<S, FA, FR>
    where S |= Protocol,
          T <: S,
          X |= TransformSend<S, FA, FR>,
          TransformedSurface<S, FA, FR> |= Protocol
}
```

Lines 367–376:

```telos
fn wrap<S, X>(_ target: S, via transformer: X)
  -> TransformedSurface<S, Same, Attempted>
  where S |= Protocol,
        X |= TransformSend<S, Same, Attempted>,
        TransformedSurface<S, Same, Attempted> |= Protocol
{
  Proxy.transforming<S, S, Same, Attempted, X>(of: target, via: transformer)
}
```

Lines 419–438:

```telos
type Same<T> = T
type Attempted<T> = Result<T, AnyError>

data Catching()

impl<S> TransformSend<S, Same, Attempted> for Catching {
  transformSend<Site, ExposedArm>(
    around t: Transformation<S, Same, Attempted, Site, ExposedArm>
  ) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Attempted>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Attempted>>,
          ExposedArm |= MappedArmOf<S, Same, Attempted>
  {
    || {
      t.proceed(with: t.arguments)
    }.attempt()
  }
}
```

Lines 442–464:

```telos
type Lazy<T> = () -> T
type AsyncResult<T> = Task<T>

data LazyAsync()

impl LowerArguments<Lazy> for LazyAsync {
  lower<T>(_ thunk: () -> T) -> T { thunk() }
}

impl<S> TransformSend<S, Lazy, AsyncResult> for LazyAsync {
  transformSend<Site, ExposedArm>(
    around t: Transformation<S, Lazy, AsyncResult, Site, ExposedArm>
  ) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Lazy, AsyncResult>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Lazy, AsyncResult>>,
          ExposedArm |= MappedArmOf<S, Lazy, AsyncResult>
  {
    let args = t.lowered(using: self)
    Task.start(|| { t.proceed(with: args) })
  }
}
```

## docs/spec/lang/dispatch/type-map-recipes.md


Lines 40–42:

```telos
type Attempted<E><T> = Result<T, E>
```

## docs/spec/lang/dispatch/typed-callables.md


Lines 48–54:

```telos
Family<+P>
UnboundFamily<-S, +P>
AssociatedFamily<+P>
UnboundFrozenFamily<-S, +P>
FrozenFamily<+P>
```

Lines 64–68:

```telos
Method<H,Sel,F>
BoundMethod<H,Sel,F>
DynamicMethod
```

Lines 94–99:

```telos
intrinsic data FamilySpec(
  pattern: SelectorPattern,
  side: DispatchSide,
)
```

Lines 123–129:

```telos
native primitive class Family<+P> is Function
  where P |= Protocol
{
  native spec -> FamilySpec
}
```

Lines 167–174:

```telos
native primitive class UnboundFamily<-S, +P> is Object
  where P |= Protocol
{
  native spec -> FamilySpec
  native bind(_ receiver: S) -> Family<P>
}
```

Lines 256–264:

```telos
native primitive class DynamicFamily is Function {
  native spec -> FamilySpec

  native typed<P>()
    -> Result<Family<P>, TypeError>
    where P |= Protocol
}
```

Lines 294–302:

```telos
Family<P>.erase() -> AnyFamily

AnyFamily.function -> Function

AnyFamily.typed<P>()
    -> Result<Family<P>, TypeError>
    where P |= Protocol
```

Lines 316–329:

```telos
UnboundFrozenFamily<S, P>.erase() -> AnyFrozenFamily

AnyFrozenFamily.spec -> FamilySpec
AnyFrozenFamily.owner -> TypeDescriptor
AnyFrozenFamily.methods -> PositionalPack<MethodDescriptor>

AnyFrozenFamily.typed<S, P>()
    -> Result<UnboundFrozenFamily<S, P>, TypeError>
    where P |= Protocol

AnyFrozenFamily.bind(_ receiver: Any)
    -> Result<Function, TypeError>
```

Lines 359–365:

```telos
type Instantiated<
  Sel: Selector,
  F,
  G: PositionalPack<Type>,
> = <OneEntry<Sel, F> as Accepts<Sel, G>>::Route
```

Lines 374–400:

```telos
native primitive class Method<
  H,
  Sel: Selector,
  F,
> is Object
  where H |= Understands<Sel>
{
  const selector -> Sel { Sel }

  native declarationRoute -> DispatchRoute
  native holder -> TypeDescriptor
  native signature -> CallableSignature
  native kind -> ImplementationKind
  native isFinal -> Bool
  native isConst -> Bool
  native attributes<T>() -> PositionalPack<T>

  native invokeOn<G: PositionalPack<Type>>(
    _ receiver: H,
    with arguments: Instantiated<Sel, F, G>::Arguments,
  ) -> Instantiated<Sel, F, G>::Result

  native bind(_ receiver: H)
    -> BoundMethod<H, Sel, F>
}
```

Lines 440–446:

```telos
native primitive class BoundMethod<
  H,
  Sel: Selector,
  F,
> is Function
```

Lines 464–482:

```telos
native primitive class UnboundFrozenFamily<-S, +P>
  where P |= Protocol
{
  native spec -> FamilySpec
  native owner -> TypeDescriptor
  native methods -> PositionalPack<MethodDescriptor>

  native methodFor<
    A: CompletePack<Type>,
    Sel: Selector,
  >(_ selector: Sel)
    -> Result<DynamicMethod, MethodAcquisitionError>
    where P |= Understands<Sel>

  native bind(_ receiver: S)
    -> FrozenFamily<P>
}
```

Lines 514–520:

```telos
native primitive class FrozenFamily<+P> is Function
  where P |= Protocol
{
  native spec -> FamilySpec
}
```

Lines 620–637:

```telos
native primitive class DynamicMethod is Object {
  native descriptor -> MethodDescriptor

  native typed<H, Sel: Selector, F>()
    -> Result<Method<H, Sel, F>, TypeError>
    where H |= Understands<Sel>

  native invoke<
    TSel <: Selector,
    A <: Pack<***: Any>,
    R,
  >(
    _ message: Message<TSel, A, R>,
    on receiver: Any,
  ) -> R
}
```

Lines 726–728:

```telos
methodFor(_ selector: Selector) -> Option<MethodDescriptor>
```

Lines 748–753:

```telos
Family / AssociatedFamily / Proxy / Proceed    operation authority
UnboundFrozenFamily                            frozen-family authority
Method / DynamicMethod         exact implementation authority
MethodDescriptor               no execution authority
```

## docs/spec/lang/dispatch/typed-dispatch.md


Lines 27–34:

```telos
intrinsic trait CallSite<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Arguments: CompletePack<Type>
  type Result
}
```

Lines 53–60:

```telos
intrinsic type CallKey<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>,
>
```

Lines 77–79:

```telos
intrinsic trait Call<S> |= CallSite<S> {}
```

Lines 135–141:

```telos
/// Canonical instantiated declared-arm evidence.
intrinsic trait ArmOf<S> |= CallSite<S> {}

/// Refinement proving that this declared arm was actually selected.
intrinsic trait Intercepted<S> |= ArmOf<S> {}
```

Lines 174–183:

```telos
intrinsic trait MappedArmOf<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
> |= ArmOf<TransformedSurface<S, FA, FR>>
{
  type Source |= ArmOf<S>
}
```

Lines 375–388:

```telos
intrinsic data Message<
  +TSel <: Selector,
  +A <: Pack<***: Any>,
  +R,
> internal(
  selector: TSel,
  typeArguments: PositionalPack<TypeDescriptor>,
  arguments: A,
)

type AnyMessage =
  Message<Selector, Pack<***: Any>, Any>
```

Lines 418–423:

```telos
Message(
  for selector: TSel,
  with arguments: A,
) -> Result<Message<TSel, A, R>, ArgumentError>
```

Lines 440–447:

```telos
impl Message {
  native argumentTypes -> PositionalPack<TypeDescriptor>
  native expects -> TypeDescriptor
  native assigned -> Option<Any>
  native decode<B: Pack<***: Any>>() -> Result<B, ArgumentError>
}
```

Lines 522–530:

```telos
doesNotUnderstand<
  TSel <: Selector,
  A <: Pack<***: Any>,
  R,
>(
  _ message: Message<TSel, A, R>
) -> R
```

## docs/spec/lang/dispatch/typed-interception.md


## docs/spec/lang/dispatch/worlds.md


## docs/spec/lang/objects/source-declarations.md


Lines 87–95:

```telos
export fn parse(_ text: String) -> Result {}
export class Parser {}
export data Signal()
export trait Printable {}
export type UserId = Int
export let answer = 42
export const version = 1
```

Lines 210–232:

```telos
native class Buffer {
  private mut _storage: Bytes
  module mut _cursor: Int
  package mut _scratch: ScratchState

  internal native rawCapacity -> Int
  package normalizeIndex(_ index: Int) -> Int { ... }
  at(_ index: Int) -> Byte { ... }
}

intrinsic data Pack<***Es>(***Es)

primitive abstract class Number is Value {}

primitive class Int is Number {
  internal primitive rawBits -> Int
}

impl<T: Type> PositionalPack<T> {
  intrinsic type View: PositionalPackView<T>
}
```

Lines 339–341:

```telos
intrinsic type Map<F: Type -> Type>: Type
```

## docs/spec/lang/reflection/README.md


## docs/spec/lang/reflection/authority.md


Lines 72–78:

```telos
MethodDescriptor / RouteDescriptor / SurfaceDescriptor
    observation only

DynamicMethod / Method / Family / FrozenFamily
    executable authority
```

## docs/spec/lang/reflection/descriptor-canonicalization.md


## docs/spec/lang/reflection/metadata.md


Lines 33–39:

```telos
native data Uri {
  WithAuthority(...)
  Absolute(...)
  Opaque(...)
}
```

Lines 78–83:

```telos
native data ExportKind {
  Binding
  Module
}
```

Lines 99–105:

```telos
native data ModuleDependency(
  module: Module,
  phase: DependencyPhase,
  reason: DependencyReason,
)
```

Lines 109–117:

```telos
native data DependencyPhase { Runtime }

native data DependencyReason {
  BindingRead
  StaticConstantRead
  ModuleRead
}
```

Lines 161–163:

```telos
trait Attribute {}
```

## docs/spec/lang/reflection/runtime-typing.md


Lines 34–54:

```telos
intrinsic data TypeDescriptor {
  Applied(_ head: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)
  Variant(_ sum: TypeDescriptor, _ selector: Selector)
  Existential(_ traitConstructor: TypeConstructor,
              _ arguments: PositionalPack<TypeDescriptor>)
  Tuple(_ elements: PositionalPack<TypeDescriptor>)
  Record(_ row: RecordRowDescriptor)
  Callable(_ signature: CallableSignature)
  Routes(_ arms: PositionalPack<CallableSignature>)
  Intersection(_ members: PositionalPack<TypeDescriptor>)
  Surface(_ surface: SurfaceDescriptor)
  Generated(_ identity: GeneratedTypeIdentity, _ surface: SurfaceDescriptor)
  Union(_ members: PositionalPack<TypeDescriptor>)
  Singleton(_ value: Any)
  Meta(_ instance: TypeDescriptor)
  Parameter(_ parameter: ParameterIdentity)
  Top
  Bottom
}
```

## docs/spec/lang/reflection/structural.md


Lines 36–44:

```telos
trait Product {
  type Kind: ProductKind
}

trait OrderedProduct {}
trait UnorderedProduct {}
trait Sum {}
```

Lines 52–55:

```telos
type Shape: ProductShape
type Variants: Variants
```

Lines 74–79:

```telos
intrinsic data ProductKind {
  Ordered
  Unordered
}
```

Lines 83–88:

```telos
intrinsic data ProductShape {
  Ordered(_ shape: OrderedShape)
  Unordered(_ shape: UnorderedShape)
}
```

Lines 97–113:

```telos
intrinsic data OrderedTail<Rest> {
  Closed
  Typed(_ valueType: Type)
  Unconstrained
  Captured(_ rest: Rest)
}

type PositionalTail = OrderedTail<PositionalPack<Type>>
type LabeledTail = OrderedTail<LabeledPack<Type>>

intrinsic data OrderedShape(
  _ entries: CompletePack<Type>,
  _ positionalTail: PositionalTail,
  _ labeledTail: LabeledTail,
)
```

Lines 123–153:

```telos
intrinsic data Presence {
  Required
  Optional
}

intrinsic data FieldInfo(
  _ valueType: Type,
  _ presence: Presence,
)

intrinsic data ProductField(
  _ key: FieldKey,
  _ valueType: Type,
  _ presence: Presence,
)

type FixedFields = { **[FieldKey]: FieldInfo }

intrinsic data UnorderedTail {
  Closed
  Typed(_ keyType: Type, _ valueType: Type)
  Unconstrained(_ keyType: Type)
  Captured(_ rest: UnorderedShape)
}

intrinsic data UnorderedShape(
  _ fields: FixedFields,
  _ tail: UnorderedTail,
)
```

Lines 176–185:

```telos
intrinsic data StructuralObservation {
  NonStructural
  Product(_ kind: ProductKind, _ shape: ProductShape)
  Sum(
    _ requirements: StructuralRequirements,
    _ variants: Variants,
  )
}
```

Lines 224–232:

```telos
intrinsic data StructuralRequirement(
  _ name: Symbol,
  _ valueType: Type,
)

type StructuralRequirements =
  PositionalPack<StructuralRequirement>
```

Lines 249–257:

```telos
intrinsic data Variant(
  _ name: Symbol,
  _ shape: ProductShape,
)

type Variants = PositionalPack<Variant>
type VariantNames = PositionalPack<Symbol>
```

Lines 295–299:

```telos
intrinsic data Tuple<***Es>(***Es)
intrinsic data Record<**Fs> { **Fs }
intrinsic data Pack<***Es>(***Es)
```

Lines 329–331:

```telos
type FieldKey = Symbol | String | Int | Bool
```

## docs/spec/lang/typing/static-evaluation.md


Lines 36–50:

```telos
type Optional<T> =
    T | None

type IsSubtype<A: Type, B: Type>: Bool =
    Subtype<A, B>

type Count<*P>: Int {
    let mut count = 0
    for _ in P {
        count += 1
    }
    count
}
```

Lines 66–80:

```telos
Unit
Bool
Int
Float
String
Symbol
Type and other type values (TypeForm<K>)
Kind, Parameter, BinderMode, Boundary, TypeShape, and Argument values
Pack
Tuple
Record
data and Sum values built from static-eligible constructors with static arguments
closed homogeneous Array and Vector sequence values
```

Lines 488–503:

```telos
data Layout { RowMajor  ColumnMajor }

impl Layout {
    const stride(rows: Int, columns: Int) -> Int {
        match self {
            Layout::RowMajor => columns
            Layout::ColumnMajor => rows
        }
    }
}

const fn cells(rows: Int, columns: Int) -> Int { rows * columns }

const total = cells(rows: 16, columns: 4)      // static: 64
```

Lines 556–560:

```telos
class Grid<R: Int, C: Int> {
    cellsBuffer -> Vector<Float, cells(rows: R, columns: C)> { … }
}
```

## docs/spec/lang/typing/type-values.md


Lines 21–34:

```telos
intrinsic type TypeForm<K: Kind>
intrinsic type AnyForm
type Type = TypeForm<Kind::Type>
intrinsic type SubtypeOf<B: Type>
intrinsic type TestOf<B: Type>
trait Narrow<B> {
  admits(_ value: Any) -> Bool = self.narrow(value).isSome
  narrow(_ value: Any) -> Option<B>
}
intrinsic type Meta<C: Type>
intrinsic type Any
intrinsic type Never
```

Lines 40–58:

```telos
impl<K: Kind> TypeForm<K> {
  const native kind -> Kind
  const native shape -> TypeShape
  const native display -> String
  const native ==(_ other: AnyForm) -> Bool
  const native hash -> Int
  const native apply(***arguments: Any) -> Any
}

impl<B: Type> SubtypeOf<B> {
  const native asTest -> Option<TestOf<B>>
}

impl<B: Type> TestOf<B> {
  const native admits(_ value: Any) -> Bool
  const native narrow(_ value: Any) -> Option<B>
}
```

Lines 93–100:

```telos
intrinsic data Kind {
  Type
  Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)
  Row(_ field: Type)
  Bound(_ level: Int)
}
```

Lines 112–115:

```telos
intrinsic data Boundary { Dynamic }
const Dynamic = Boundary::Dynamic
```

Lines 144–149:

```telos
trait Narrow<B> {
  admits(_ value: Any) -> Bool
  narrow(_ value: Any) -> Option<B>
}
```
