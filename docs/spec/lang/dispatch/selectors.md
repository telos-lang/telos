# Selectors as data

Status: ratified within the future proposal on 2026-11-04 (G2, layer L1), literal forms
revised 2026-11-06 and rest-route reflection revised 2026-11-07. Proposes replacing the native
`Selector` and `SelectorPattern` classes in
`packages/universe/src/reflection/selector.telos`.

## Selector

```telos
/// Base of a selector: a named member or the subscript base.
intrinsic data SelectorBase {
  Named(_ name: Symbol)
  Subscript
}

/// The five exact selector kinds.
intrinsic data SelectorKind {
  Getter
  Setter
  Method
  SubscriptGet
  SubscriptSet
}

/// One structural slot. Positional slots precede labeled ones (SEL-SLOT-ORDER).
intrinsic data SelectorSlot {
  Positional
  Label(_ name: Symbol)
}

/// Exact selector identity: base + kind + ordered slots (SEL-STRUCTURAL-IDENTITY).
/// A setter's assigned value is not a slot (SEL-SETTER-VALUE-EXTERNAL).
/// The constructor is internal: values come from literals, `parse` or `make`,
/// which enforce slot order and that the kind fits the base.
intrinsic data Selector internal(
  base: SelectorBase,
  kind: SelectorKind,
  slots: PositionalPack<SelectorSlot>,
)

impl Selector {
  /// Canonical text: `render(_,debug)`, `name=(_)`, `[_]=(_)`. Inverse of `parse`.
  native toString -> String
  native Self.parse(_ text: String) -> Result<Selector, SelectorSyntaxError>
  native Self.make(
    base: SelectorBase,
    kind: SelectorKind,
    slots: PositionalPack<SelectorSlot>,
  ) -> Result<Selector, SelectorFormationError>
  /// Canonical interned dictionary symbol for this exact selector.
  native symbol -> Symbol
  /// Named base, or None for subscript selectors.
  const baseName -> Option<Symbol> {
    match base { SelectorBase::Named(name) => Some(name); SelectorBase::Subscript => None }
  }
  const arity -> Int { slots.count }
  /// Number of positional slots in this exact selector.
  const native positionalCount -> Int
  /// Ordered labels in this exact selector.
  const native labels -> PositionalPack<Symbol>
}
```

## Declaration routes and rest acceptance

A `Selector` remains the identity of one exact operation sent by a caller.
Rest markers describe what a declaration can accept; they are not selector
slots and never appear in `Selector.slots`.

```telos
intrinsic data LaneTail { Closed, Open }

/// Structural argument shapes accepted by one declaration. Types and local
/// bindings are deliberately absent: this is dispatch shape only.
intrinsic data ParameterShape(
  positionalCount: Int,
  positionalTail: LaneTail,
  labels: PositionalPack<Symbol>,
  labeledTail: LaneTail,
)

/// Declaration-level dispatch route. Exact declarations have one Selector;
/// a rest Method accepts a symbolic set of exact Method selectors.
intrinsic data DispatchRoute {
  Exact(_ selector: Selector)
  RestMethod(_ base: Symbol, _ shape: ParameterShape)
}

impl ParameterShape {
  /// Structural acceptance only: values and value types are not inspected.
  const accepts(_ selector: Selector) -> Bool { … }
}

impl DispatchRoute {
  const exact -> Option<Selector> {
    match self {
      DispatchRoute::Exact(selector) => Some(selector)
      DispatchRoute::RestMethod(_, _) => None
    }
  }

  const accepts(_ selector: Selector) -> Bool {
    match self {
      DispatchRoute::Exact(exact) => exact == selector
      DispatchRoute::RestMethod(base, shape) =>
        selector.kind == SelectorKind::Method &&
        selector.baseName == Some(base) &&
        shape.accepts(selector)
    }
  }
}
```

For example, `sum(*numbers: Int)` has a rest declaration route whose shape
accepts `#sum()`, `#sum(_)`, `#sum(_,_)`, and wider positional forms.
The call `sum(1, 2)` still has the exact selector `#sum(_,_)`. Split
`*positionals, **labeled` and complete `***arguments` may have the same
`ParameterShape`; their different binding semantics remain in
`CallableSignature` reflection.

## SelectorPattern

```telos
intrinsic data BasePattern {
  Exact(_ base: SelectorBase)
  Any
}

/// Exact slots, or a fixed prefix followed by the `...` gap.
intrinsic data SlotPattern {
  Exact(_ slots: PositionalPack<SelectorSlot>)
  Prefix(_ slots: PositionalPack<SelectorSlot>)    // `render(_, ...)`
  Any                                              // `render(...)`
}

/// Predicate over exact selectors. Source forms: `render(...)`, `render...`,
/// `value=`, `[...]=`.
intrinsic data SelectorPattern internal(
  base: BasePattern,
  kinds: PositionalPack<SelectorKind>,    // non-empty
  slots: SlotPattern,
)

impl BasePattern {
  const admits(_ base: SelectorBase) -> Bool {
    match self { BasePattern::Exact(b) => b == base; BasePattern::Any => true }
  }
}

impl SlotPattern {
  const admits(_ slots: PositionalPack<SelectorSlot>) -> Bool {
    match self {
      SlotPattern::Exact(s) => s == slots
      SlotPattern::Prefix(s) => slots.startsWith(s)
      SlotPattern::Any => true
    }
  }
}

impl SelectorPattern {
  const matches(_ selector: Selector) -> Bool {
    base.admits(selector.base) && kinds.contains(selector.kind) && slots.admits(selector.slots)
  }
  native Self.parse(_ text: String) -> Result<SelectorPattern, SelectorSyntaxError>

  const Self.exactly(_ selector: Selector) -> SelectorPattern {
    SelectorPattern(BasePattern::Exact(selector.base), kinds: (selector.kind,),
                    slots: SlotPattern::Exact(selector.slots))
  }
  const Self.setters -> SelectorPattern {
    SelectorPattern(BasePattern::Any, kinds: (SelectorKind::Setter,), slots: SlotPattern::Any)
  }
  const Self.subscriptSetters -> SelectorPattern {
    SelectorPattern(BasePattern::Any, kinds: (SelectorKind::SubscriptSet,), slots: SlotPattern::Any)
  }
  const Self.everything -> SelectorPattern {
    SelectorPattern(BasePattern::Any,
      kinds: (SelectorKind::Getter, SelectorKind::Setter, SelectorKind::Method,
              SelectorKind::SubscriptGet, SelectorKind::SubscriptSet),
      slots: SlotPattern::Any)
  }
}
```

## Rules

- **SEL-EXACT-NO-REST.** A `Selector` always denotes one exact operation.
  `*`, `**` and `***` never occur in `Selector.slots`; they belong to
  declaration parameter shape and `DispatchRoute::RestMethod`.
- **SEL-PATTERN-EXACT-DOMAIN.** `SelectorPattern` is a predicate over exact
  selectors. Its `...` gap does not mean that the matched declaration has a
  rest parameter, and rest declarations are matched only through the exact
  selectors they accept.
- **SEL-REST-DECL-ROUTE.** A rest-capable named Method has one symbolic
  declaration route rather than an unbounded set of installed exact selectors.
  `DispatchRoute.accepts` is structural and never inspects runtime value types.
- **SEL-RUNTIME-UNCHANGED.** Method dictionaries and inline caches still key
  on interned symbols. A `Selector` value is decoded only when reflected.
  `telos-common::Selector` stays the single encoder, and
  `encode ∘ decode = id`.
- **SEL-SYMBOL-CANONICAL.** `selector.symbol` is exactly that canonical
  encoded dictionary symbol; decoding it yields the same exact selector.
- **SEL-BASE-NAME.** `baseName` returns the named base without conflating
  subscript selectors with a fabricated Symbol.
- **SEL-DERIVED-EQ.** Equality and hashing are derived from `data`. The native
  `==(_ other: Dynamic)` and `hash` are removed.
- **SEL-STATIC.** `Selector` and `SelectorPattern` are structural static data.
  They can be static parameters (`<Sel: Selector>`, `<P: SelectorPattern>`),
  and `const` members such as `matches` can run at the type level.
- **SEL-SINGLETON.** A selector literal in type position, as in
  `Responds<#render(_, debug)>`, elaborates to the singleton type of that
  static value. Inside a body, a static parameter `Sel` is a value of type
  `Selector`. In a type, it is the singleton.
- **SEL-BASE-EXACT.** A pattern matches a base name exactly or not at all:
  `render...` covers every kind of the base `render`. There are no name-prefix
  patterns, so `test...` doesn't match `testParser`. Selecting members by
  naming convention uses an attribute instead ([methods.md](methods.md)).
- **SEL-LITERAL-LIFT.** An exact selector literal used where a
  `SelectorPattern` is expected elaborates to `SelectorPattern.exactly(sel)`.
  This happens statically, as a type-level singleton, as well as for values.
  So `Shape >> #render(_)` and `Pick<S, #render(_)>` need no explicit
  conversion. A literal's type at other sites follows the Symbol rules in
  [conversions.md](conversions.md).
- **SEL-MATCH-REFINES.** `match Sel { #render(_, debug) => … }` adds the
  equation `Sel == #render(_, debug)` in that arm. Projections that mention
  `Sel` reduce under it.
- **SEL-GETTER-LITERAL.** `#move` denotes the getter `move`. It doesn't identify a
  family. `#move...` is the whole family for the base.
- **SEL-ACCESSOR-LITERAL.** `#name=` is a pattern admitting the getter and the setter of
  `name`, matching `&object.name=`. `#[...]=` is likewise a subscript accessor pattern.
- **SEL-SETTER-FORMS.** After `name=`, the only legal continuation is `(_)`, which gives
  the exact setter. Anything else ends the accessor pattern, so `#name=...` is not a form.
- **SEL-ACCESSOR-SPLIT.** In a type-argument list, `=>` and `=>>` after a selector split
  into `=` and the closing brackets, so `Pick<S, #name=>` parses. Elsewhere the token stays
  whole, so a match arm `#name=> x` is the getter pattern and an arrow. An accessor pattern
  in an arm needs a space.

## Implementation

These land with step 4.

| Location | Work |
|---|---|
| `telos-ast/src/parser.rs:10965-10980` | Remove `#name=...`, and accept `#name=` as `NamedAccessors`, sharing the `&object.name=` path. |
| `telos-ast/src/parser.rs:10876` | Accept `#[...]=`, as the reference path does. |
| `telos-ast/src/parser.rs:630` | SEL-ACCESSOR-SPLIT, next to the existing `>>` and `>=` splits. |
| `telos-common/src/selector.rs:340-345` | Remove the `{name}=...` encoding. |
| `telos-ast/tests/lexer.rs:462`, `telos-ast/tests/family_selector_syntax.rs:380`, lexer snapshot | Drop `#name=...`. |
| `telos-ast/src/ast.rs:3362` | Correct the stale comment that says `#move` identifies a family. |

## Proposed amendments if adopted

| Target | Change |
|---|---|
| `docs/specs/callables/selectors.md:747-790` | State SEL-GETTER-LITERAL and SEL-ACCESSOR-LITERAL for `#` literals, which the parser rejects today. |

## To confirm

These come from static reading, and nothing has been run.

| Finding | Source |
|---|---|
| The lexer emits one token for `=>` and one for `=>>` in type lists, as SEL-ACCESSOR-SPLIT assumes. | `telos-ast/src/lexer.rs`, `telos-ast/src/parser.rs:630` |
| `text.strip_suffix('=')` also matches operator text such as `<=` in `SelectorPattern.parse`. | `telos-common/src/selector.rs:510` |
