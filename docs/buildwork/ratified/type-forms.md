# Type forms

Status: ratified within the future proposal on 2026-11-06. Builds on
[class-tower.md](../../spec/lang/objects/class-tower.md), [core traits](../../spec/lang/traits/README.md) and
[reified-types.md](reified-types.md). Proposes replacing the declarations and names in
`docs/specs/typing/type-values.md` if adopted by that specification's owners.

Type forms classify type values. They are neither `data` nor classes.

```telos
intrinsic type TypeForm<K: Kind>
intrinsic type AnyForm
type Type = TypeForm<Kind::Type>
intrinsic type SubtypeOf<B: Type>
intrinsic type TestOf<B: Type>
intrinsic type Meta<C: Type>
intrinsic type Never
```

`Any` is not in this list. It becomes `native primitive class Any` (TOWER-ROOT,
[class-tower.md](../../spec/lang/objects/class-tower.md)).

## Forms

- **FORM-INTRINSIC-TYPE.** A bodyless top-level `intrinsic type` declares a nominal
  classifier. It has a declaration identity, and no components, constructor or class.
  `type X` with no body stays a compile error.
- **FORM-NOT-DATA.** A form is never declared `data`. `Object ⊓ Value = Never`, so a `data`
  declaration of `Meta<C>`, whose inhabitants are `Object`s, would have no inhabitants.
- **FORM-NOT-TOWER.** Forms are compiler-derived refinements, not tower nodes. They may cut
  across strata: `Int` as a type value is a class object, and `Int | String` is a descriptor.
  They have no superclass edges, so TOWER-NO-CROSS is unaffected.
- **FORM-TYPE-ALIAS.** `Type` is the alias above. Until `Kind` values are statically
  buildable, it is `intrinsic type Type`.
- **FORM-DATA-STAYS.** `Kind`, `Parameter`, `BinderMode` and `Boundary` stay `intrinsic data`,
  since they have real cases or components. `BoundType<L>` becomes `intrinsic type`.

The compiler derives and seals the lattice:

```text
exact(reify(C)) <: Meta<C> <: TestOf<C> <: SubtypeOf<C> <: Type <: AnyForm <: Any
Meta<C> <: Behavior
```

- **META-REFINEMENT.** `Meta<C>` holds the class objects `k` where `instances(k) <: C`. `C`
  may be any proper type, so `Meta<Error>` covers every class whose instances are `Error`. A
  metaclass covers only the case where `C` is a class.
- **META-BEHAVIOR.** `Meta<C> <: Behavior`. This states that class objects are `Object`s, and
  it supplies the class-side surface in [surfaces.md](surfaces.md).

## `Never`

```telos
intrinsic type Never
```

- **NEVER-INTRINSIC.** `Never` is a primitive of the type system. It has no class, instances
  or members, and `Never <: T` holds for every `T`.
- **NEVER-NOT-ALIAS.** `Never` isn't defined through another term.
  - `TypeDescriptor::Bottom` is a value that describes `Never`, and it arrives after `Never`
    is needed. As a singleton type it would have one inhabitant, not none.
  - An empty union has no source spelling.
  - `Object & Value` needs bottom in order to normalize.
- **NEVER-NO-IMPL.** `impl Never` and `impl Tr for Never` are compile errors.
- **NEVER-TYPE-VALUE.** In value position, `Never` is an intrinsic type value of static type
  `exact(Never) <: TestOf<Never>`, whose `admits` is always `false`.
- **NEVER-BOTTOM-FIRST.** `Never <: T` is decided by the primitive bottom law
  before nominal, protocol, surface or route decomposition. Thus
  `Never <: P` holds for every well-formed protocol `P` without constructing
  a surface for `Never`.
- **NEVER-NO-SURFACE.** `Never` is not behavior-bearing and does not derive
  `Behavioral`; `Never::Surface` and `Never::Associated` are not ordinary
  projections.
- **NEVER-NO-MEMBERS.** Bottom subtyping never derives `Responds`,
  `Understands`, `Accepts`, `Applies`, a route or a runtime member for
  `Never`.

### Vacuous trait conformance

`Never` remains illegal as a user `impl` target. The compiler may derive
vacuous conformance only when the complete elaborated trait contract needs no
type-level/class-side witness.

- **NEVER-VACUOUS-TRAIT.** `Never |= Tr` is compiler-derived exactly when
  `Tr` and every elaborated supertrait have no class-side requirement, no
  associated type requiring a binding, and no associated/static value witness.
  Instance-side requirements do not block derivation because no runtime
  `Never` value exists.
- **NEVER-VACUOUS-EVIDENCE.** This is compiler evidence, not a user impl or
  fabricated runtime method table.
- **NEVER-VACUOUS-NO-MEMBERS.** Vacuous conformance never adds entries to a
  surface or makes a runtime receiver possible.

For example, an instance-only `Hash` contract is eligible; `Zero` and
`Default` are not because they require class-side values, and a trait with an
associated `Output` binding is not eligible.

The link to reflection is a law, not a definition (REIFY-BOTTOM,
[reified-types.md](reified-types.md)).

## `TestOf` and `Narrow`

`TestOf<B>` is a type: a type value with complete runtime membership evidence, bounded by `B`.
`Narrow<B>` is a capability trait. The old names `Testable` and `TypeTest` hid that difference,
and `Testable` breaks NAME-NO-ABLE.

```telos
trait Narrow<B> {
  narrow(_ value: Any) -> Option<B>
  admits(_ value: Any) -> Bool = self.narrow(value).isSome
}

impl<B: Type> SubtypeOf<B> {
  const native asTest -> Option<TestOf<B>>
}

impl<B: Type> TestOf<B> {
  const native admits(_ value: Any) -> Bool
  const native narrow(_ value: Any) -> Option<B>
}

impl<B> Narrow<B> for TestOf<B> {}
```

| Current | Proposed |
|---|---|
| `Testable<B>` | `TestOf<B>` |
| `TypeTest<B>` | `Narrow<B>` |
| `.testable` | `.asTest` |
| TYPETEST-CAPABILITY, TYPETEST-NO-EXISTENTIAL | NARROW-TYPE-VALUE, NARROW-EXISTENTIAL |

- **TESTOF-SELECTOR.** The getter is `asTest`, not `test`. Sealed type-value selectors are
  reserved on the class side of every class, so `test` would forbid `Self.test`.
- **NARROW-EXISTENTIAL.** `any Narrow<B>` is an ordinary existential type. The trait is
  dispatchable: no `Self` in argument position, no associated types and no class-side
  requirements.

  ```telos
  collect<B>(_ test: any Narrow<B>) -> List<B>
  ```

- **NARROW-LAW.** `admits(v)` holds exactly when `narrow(v)` is `Some`. This is a documented
  obligation (CORE-BOUND-ONLY). `narrow`'s result is typed like any method return, so a broken
  `admits` can't produce an ill-typed value.
- **NARROW-TYPE-VALUE.** Every inhabitant of `TestOf<B>` conforms to `Narrow<B>`, by compiler
  derivation. Class objects need this, since they aren't instances of a `TestOf` class. Their
  `admits` and `narrow` are the sealed selectors on `Behavior`.
- **NARROW-NOT-AUTHORITY.** `Narrow` never decides membership for the language.

  | Use | Accepts | Why |
  |---|---|---|
  | `v is t`, `match` type patterns | `TestOf<B>` | They refine the subject in place, so they need compiler-trusted evidence. |
  | `catch` and `on` handlers | A type form or `TestOf<B>` | TDR-0097 requires the membership kernel, and handler selection runs no user code. |
  | `n.narrow(v)`, library APIs | `any Narrow<B>` | It's an ordinary send with a typed result. |

## Proposed amendments if adopted

| Target | Change |
|---|---|
| `docs/specs/typing/type-values.md:40-47`, `docs/specs/universe.md:876-883` | `Testable` becomes `TestOf`. `Any` becomes a class. `Never` and the other forms already read `intrinsic type`. |
| `docs/specs/typing/type-values.md:61-93`, `:203-208`, `:352-353`, `:359` | The new names, and META-BEHAVIOR in the lattice. |
| `docs/specs/typing/type-values.md:246-249` | `testable` becomes `asTest` in the sealed list. |
| `docs/specs/typing/type-values.md:81-83`, `:321-337`, `:360-361`, TDR-0103 §3 | NARROW-EXISTENTIAL replaces the ban on existentials. `is` stays on `TestOf<B>` by NARROW-NOT-AUTHORITY. |
| TDR-0103 §2, `docs/specs/typing/type-tests.md` | The new names. |
| `docs/specs/source-declarations.md:269-278` | Bodyless `intrinsic type` also applies at top level. |
| [class-tower.md](../../spec/lang/objects/class-tower.md) | DATA-MEMBERSHIP no longer needs to exclude forms by name, and probe 06 doesn't place them. |
| [planned catching and raisable semantics](../../spec/lang/diagnostic/planned-raising-and-result.md) | `Block#on(_)(_)` matches through the membership kernel. |

## Implementation

| Stage | Work |
|---|---|
| Before step 1 | Accept bodyless `intrinsic type` at `telos-ast/src/parser.rs:1792`. Redeclare the forms in `packages/universe/src/typing/types.telos` and `BoundType` in `typing/domain.telos`. Review the `is_intrinsic_facade` sites in `telos-semantic/src/session.rs`. Apply the renames, including `telos-semantic/src/typing_builtins.rs:127` and `telos-semantic/src/types/classifier.rs:233`. Regenerate `artifacts/universe.telosc`. |
| Step 1, errors | NARROW-EXISTENTIAL, once `any` lands. |
| Step 2, class tower | `Any` becomes a class. META-BEHAVIOR. |
| After static `Kind` values | FORM-TYPE-ALIAS: `Type` becomes the alias, and `TypeForm` takes its `K: Kind` bound. |

## To confirm

These come from static reading, and nothing has been run.

| Finding | Source |
|---|---|
| `intrinsic data` was a parser workaround. No decision records it, and specs have always said `intrinsic type`. Only `intrinsic data` parses as a bodyless top-level form. | `telos-ast/src/parser.rs:1792-1799`, `:5246`, commit `34271d9db` |
| `TypingBuiltins` keeps working after the change, since it matches `(module, name)`, if the catalog registers type definitions the same way. | `telos-semantic/src/typing_builtins.rs:107-118` |
| `let t = Never` still produces the type value once the `data` declaration is gone. How it materializes today wasn't traced. | `telos-semantic/src/session.rs` |
| `impl` can target an intrinsic type. The spec writes this, but no such `impl` exists in `packages/universe/src`, so `impl<B> TypeTest<B> for Testable<B> {}` may have no witnesses today. | `packages/universe/src/typing/types.telos:28` |
| P2 phase 2b, which unblocks FORM-TYPE-ALIAS, hasn't landed. Only the source comment says so. | `packages/universe/src/typing/types.telos:12` |

## Open

- **Variance on trait parameters.** `any Narrow<Circle> <: any Narrow<Shape>` needs it.
  `TestOf<B>` is already covariant.
- **`TestOf` and probe 06.** If REFL-TOTAL and REIFY-TYPETEST land, every ground type is testable,
  and `TestOf<B>` may collapse into `SubtypeOf<B>`. The rename doesn't prevent that.

## Invariants

| ID | Statement |
|---|---|
| FORM-INTRINSIC-TYPE | a bodyless top-level `intrinsic type` is a nominal classifier |
| FORM-NOT-DATA | a form is never `data` |
| FORM-NOT-TOWER | forms are refinements with no superclass edges |
| FORM-TYPE-ALIAS | `Type` is an alias of `TypeForm<Kind::Type>` |
| FORM-DATA-STAYS | declarations with real cases or components stay `intrinsic data` |
| META-REFINEMENT | `Meta<C>` holds class objects `k` with `instances(k) <: C` |
| META-BEHAVIOR | `Meta<C> <: Behavior` |
| NEVER-BOTTOM-FIRST | bottom subtyping is decided before surface/route decomposition |
| NEVER-NO-SURFACE | Never is not Behavioral and has no Surface/Associated projection |
| NEVER-NO-MEMBERS | bottom subtyping/conformance never fabricates runtime members |
| NEVER-VACUOUS-TRAIT | compiler derives only witness-free vacuous trait conformances |
| NEVER-VACUOUS-EVIDENCE | vacuous conformance is compiler evidence, not a user impl |
| NEVER-VACUOUS-NO-MEMBERS | vacuous evidence never creates surface entries |
| NEVER-INTRINSIC | `Never` is primitive, with no class, instances or members |
| NEVER-NOT-ALIAS | `Never` isn't defined through another term |
| NEVER-NO-IMPL | `Never` can't be an `impl` target |
| NEVER-TYPE-VALUE | `Never` in value position is an intrinsic type value that admits nothing |
| TESTOF-SELECTOR | the getter is `asTest` |
| NARROW-EXISTENTIAL | `any Narrow<B>` is an ordinary existential type |
| NARROW-LAW | `admits` agrees with `narrow` |
| NARROW-TYPE-VALUE | every `TestOf<B>` inhabitant conforms to `Narrow<B>` |
| NARROW-NOT-AUTHORITY | `is`, type patterns and handlers never go through `Narrow` |
