# Selectors and declaration routes

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

A selector is the exact identity of one operation sent by a caller. Parameter
types, route arms, rest binding and implementation identity are not parts of a
selector. They belong to the surface and route layers.

This document owns exact selector values, selector patterns and the symbolic
shape of rest-capable declarations.

## Exact selector identity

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

The structural identity of a selector is exactly:

```text
(base, kind, ordered slots)
```

No type information appears in that identity.

Examples:

```telos
#name
#name=(_)
#render(_, debug)
#[_]
#[_]=(_)
```

The assigned value of a setter or subscript setter is not a selector slot. It
is carried as the final argument of the call pack.

### Canonical operations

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

- **SEL-STRUCTURAL-IDENTITY.** Selector equality and hashing are derived from
  `base`, `kind` and `slots`.
- **SEL-SYMBOL-CANONICAL.** `selector.symbol` is the canonical interned
  dictionary symbol for the selector and decoding that symbol yields the same
  selector.
- **SEL-TEXT-ROUNDTRIP.** Canonical `toString` text is accepted by `parse`
  and round-trips to the same selector.
- **SEL-SLOT-ORDER.** Positional slots precede labeled slots. Labels preserve
  canonical declaration/call order.
- **SEL-SETTER-VALUE-EXTERNAL.** A setter's assigned value does not appear in
  `Selector.slots`.
- **SEL-BASE-NAME.** A subscript selector has no fabricated base name.

## Exact calls and rest declarations

Rest syntax describes a declaration that can accept many exact call selectors.
It does not create a wildcard selector.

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

A declaration such as:

```telos
sum(*numbers: Int) -> Int
```

has one symbolic declaration route:

```text
RestMethod(sum, positional prefix 0, positional tail open)
```

Calls to it still use exact selectors:

```text
#sum()
#sum(_)
#sum(_,_)
...
```

The declaration is not expanded into an unbounded method dictionary.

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

- **SEL-EXACT-NO-REST.** `*`, `**` and `***` never occur inside
  `Selector.slots`.
- **SEL-REST-DECL-ROUTE.** A rest-capable Method has one symbolic declaration
  route.
- **SEL-REST-EXACT-CALL.** Resolving a rest declaration consumes an exact
  selector and returns a route specialized to that exact call shape.
- **SEL-REST-SHAPE-ONLY.** Rest acceptance examines selector shape, never
  runtime value types. Type admission belongs to route selection.
- **SEL-REST-BINDING-SEPARATE.** Two source parameter forms may have the same
  `ParameterShape` while differing in binding semantics. Callable signature
  reflection preserves those source-level parameter details separately.

## Selector patterns

A selector pattern is a predicate over exact selectors.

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

Representative source forms:

```telos
#render(_)
#render(_, ...)
#render(...)
#render...
#name=
#[...]=
```

Patterns select families or row fragments. They never alter the identity of a
send.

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

- **SEL-PATTERN-EXACT-DOMAIN.** A selector pattern ranges over exact selectors.
- **SEL-PATTERN-NOT-DECLARATION.** A pattern that matches a selector accepted by
  a rest declaration does not imply that the declaration itself is exact.
- **SEL-PATTERN-SYMBOLIC-INTERSECTION.** Matching a pattern against an
  admitted symbolic rest declaration is a constraint on exact-selector base,
  kind and slot shape. Existence is decided by a satisfiable nonempty shape
  intersection, not by enumerating an unbounded family of exact selectors.
  Whether that intersection yields a *required effective* surface witness is
  governed by [surfaces](surfaces.md), including exact precedence, viewer
  visibility and conditional applicability.
- **SEL-BASE-EXACT.** Named bases match exactly; there are no spelling-prefix
  selector patterns.
- **SEL-LITERAL-LIFT.** An exact selector literal where a
  `SelectorPattern` is expected lifts to
  `SelectorPattern.exactly(selector)`.
- **SEL-GETTER-LITERAL.** `#move` denotes the getter selector. It does not
  denote the whole `move` family.
- **SEL-WILDCARD-BASE.** Wildcard-base selector patterns (`#_`, `#_=(_)`,
  `#_=`, `#_()`, `#_(_)`, `#_(...)`, `#_...`, `#...`) match selectors across
  any base; write `#"..."` for a literal `"..."` symbol. See
  [../matching/selectors-and-interception.md](../matching/selectors-and-interception.md)
  for selector-pattern matching and coverage rules.

## Compiler-owned `understands` operator

`understands` is a compiler-owned behavioral predicate, not a routed member
selector. Its right-hand side is parsed in selector-designator context, so the
ordinary `#` selector-literal introducer is omitted:

```telos
value understands render(_)
value understands render(...)
value understands render(_, ...)
```

The right-hand designator may denote either one exact `Selector` or a
`SelectorPattern`. The surrounding `understands` grammar disambiguates the
designator from an ordinary call/member expression.

For an exact selector `Sel`:

```text
x understands Sel
```

is true exactly when the viewer-relative effective surface of `x` resolves
`Sel` by ordinary exact-then-rest resolution in the captured dispatch world.
It yields compiler-owned `Understands<Sel>` refinement evidence when the
predicate dominates a branch.

For a pattern `P`:

```text
x understands P
```

is true when the effective viewer-relative surface contains at least one
**required effective** operation in the pattern domain, including operations
supplied through a nonempty admitted symbolic rest intersection after exact
entry precedence, viewer visibility and applicable conditional guards.
Optional entries and unknown open-row tails do not establish existence.
A static pattern may yield `UnderstandsPattern<P>` refinement
evidence describing that matching fragment. Pattern evidence proves existence
of the matching fragment; it does not prove that an arbitrary selector chosen
later from the pattern is callable.

- **SEL-UNDERSTANDS-INTRINSIC.** `understands` is compiler-owned syntax and
  cannot be overridden, intercepted, forwarded or represented as an `Any`
  surface entry.
- **SEL-UNDERSTANDS-NO-HASH.** Selector/pattern designators on the RHS omit
  `#`; ordinary first-class selector literals elsewhere retain their existing
  `#selector` syntax.
- **SEL-UNDERSTANDS-EXACT.** Exact RHS semantics are ordinary exact-then-rest
  surface resolution.
- **SEL-UNDERSTANDS-PATTERN.** Pattern RHS semantics are existence of a
  required matching surface fragment, not universal callability of the
  pattern.
- **SEL-UNDERSTANDS-VIEWER.** The predicate observes only behavior visible to
  the lexical viewer of the expression.
- **SEL-UNDERSTANDS-WORLD.** Runtime refinement evidence is tied to the
  dispatch world in which the predicate was evaluated; world-stability rules
  are specified by the dispatch-world authority.
- **SEL-FAMILY-PATTERN.** `#move...` denotes a pattern over every operation
  kind/shape whose named base is `move`.
- **SEL-ACCESSOR-PATTERN.** `#name=` is the accessor pattern over getter and
  setter forms of `name`; the exact setter is `#name=(_)`.
- **SEL-SUBSCRIPT-PATTERN.** `#[...]=` is the subscript accessor pattern.

## Static selectors

Selectors and selector patterns are static structural data.

```telos
lookup<Sel: Selector>() -> ...
select<P: SelectorPattern>() -> ...
```

A selector literal in a type position denotes the singleton type of that static
selector value.

- **SEL-STATIC.** `Selector` and `SelectorPattern` may be used as static
  parameters and in const evaluation.
- **SEL-SINGLETON.** `Responds<#render(_)>` binds a singleton selector value,
  not a textual name.
- **SEL-STATIC-POSITION.** A static selector parameter or projection (`Sel`,
  `Site::Sel`) denotes the singleton type of its value in a type position and
  reifies that static value in a value position. `const selector -> Site::Sel
  { Site::Sel }` therefore returns the exact selector at its singleton type,
  which subsumes to `Selector`.
- **SEL-MATCH-REFINES.** Matching a static selector parameter against an exact
  literal adds an equality equation for that match arm. Dependent route/call
  projections may reduce under that equation.
- **SEL-NO-NAME-DISPATCH.** Dispatch never compares source spelling after
  canonical selector formation. Runtime dictionaries and inline caches use the
  canonical encoded selector symbol.

## Resolution order

Surfaces own the entries that selectors address, but selector-level resolution
has one fixed order:

1. exact entry lookup for the exact selector;
2. if absent, ordered symbolic rest declarations whose
   `DispatchRoute.accepts(selector)` is true;
3. otherwise selector miss.

Argument type checks and route-arm selection occur only after an effective
entry/declaration has been found.

- **SEL-EXACT-FIRST.** Exact lookup always precedes rest resolution.
- **SEL-REST-ORDERED.** If more than one symbolic rest declaration can accept
  an exact selector, their order/coherence is established when the containing
  surface is admitted. Runtime lookup does not invent a new precedence rule.
- **SEL-MISS-BEFORE-ARGUMENTS.** No argument-type mismatch can turn an existing
  selector entry into a selector miss. If an entry exists but no arm admits the
  values, the result is the route-mismatch error defined by
  [route-sets.md](route-sets.md).

## Reflection

Reflection exposes exact selector data and declaration-route provenance
separately.

A reflected method may therefore report:

```text
call selector:        #sum(_,_)
declaration route:    RestMethod(sum, ...)
```

without conflating the two.

- **SEL-REFLECT-EXACT.** A reflected exact call key always carries the exact
  selector.
- **SEL-REFLECT-REST-PROVENANCE.** A reflected method declaration preserves
  whether it was exact or rest-capable.
- **SEL-ENCODING-ONE.** Compiler, VM, artifacts and reflection share one
  selector encoder/decoder. No subsystem owns an alternate selector identity.

## Invariants

| ID | Statement |
|---|---|
| SEL-STRUCTURAL-IDENTITY | selector identity is base + kind + ordered slots |
| SEL-SYMBOL-CANONICAL | dictionary symbol and selector data round-trip |
| SEL-TEXT-ROUNDTRIP | canonical selector text round-trips |
| SEL-SLOT-ORDER | positional slots precede labeled slots |
| SEL-SETTER-VALUE-EXTERNAL | assigned setter values are call arguments, not selector slots |
| SEL-EXACT-NO-REST | rest markers never occur in exact selectors |
| SEL-REST-DECL-ROUTE | a rest declaration has one symbolic route |
| SEL-REST-EXACT-CALL | rest resolution preserves the incoming exact selector |
| SEL-PATTERN-EXACT-DOMAIN | patterns predicate over exact selectors |
| SEL-LITERAL-LIFT | exact selector literals lift to exact patterns when required |
| SEL-STATIC | selectors and patterns are static structural data |
| SEL-SINGLETON | selector literals can denote singleton static values |
| SEL-STATIC-POSITION | static selector parameters are singleton types in type position, values in value position |
| SEL-MATCH-REFINES | exact selector matching contributes type equations |
| SEL-EXACT-FIRST | exact lookup precedes rest lookup |
| SEL-MISS-BEFORE-ARGUMENTS | argument mismatch is not selector miss |
| SEL-ENCODING-ONE | compiler, VM, artifact and reflection selector identity agree |
