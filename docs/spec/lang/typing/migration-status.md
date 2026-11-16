# Type-form migration and unresolved proof rules

Status: **non-normative implementation/design residue**, audited 2026-11-16.

The accepted current vocabulary and relationships are owned by
[Type values](type-values.md). This page preserves the still-relevant future
rules of the older [type-forms proposal](../../../buildwork/ratified/type-forms.md)
without turning them into accepted current semantics.

## Type-form classification versus runtime class tower

The old proposal has already supplied the canonical `TypeForm<K>`,
`AnyForm`, `SubtypeOf<B>`, `TestOf<B>`, `Meta<C>`,
`Never` and `Narrow<B>` vocabulary. Do **not** revive
`Testable<B>` or `TypeTest<B>`, fabricate a `Dynamic` type or
reinterpret type-form classifiers as data products.

**Open declaration reconciliation:** currently inspected Universe source
contains both:

```telos
// packages/universe/src/any.telos
export primitive abstract base class Any { ... }

// packages/universe/src/type/type.telos
intrinsic type Any
```

The accepted [class tower](../objects/class-tower.md) specifies `Any` as
root class, whereas the canonical [type-values](type-values.md) declaration
block shows `intrinsic type Any`. These source declarations are in distinct
modules and should not be declared an operational collision without inspecting
module/export resolution, canonical type identity, and aliasing. Equally,
their coexistence is **not** proof that the class and classifier are distinct
top semantic types. The correct canonical public representation and
documentation reconciliation require an explicit semantic/type-identity audit.
Do not edit either authority by simply matching one source spelling.

## Future `Never` proof law

The old `NEVER-*` rules propose:

- `Never` is intrinsic bottom, not an alias or data inhabitant. A subtype
  proof `Never <: T` takes the primitive bottom path before ordinary
  surface/route decomposition.
- Bottom subtyping does **not** synthesize `Responds`, `Understands`,
  `Accepts`, `Applies`, member entries, `Never::Surface`, or
  `Never::Associated`.
- Source `impl Never` and `impl Tr for Never` are forbidden; users cannot
  install behavior on an uninhabited type.
- A *compiler-derived*, vacuous `Never |= Tr` proof is proposed only if the
  completely elaborated `Tr` and supertraits need **no** associated type,
  class-side/static value, or other non-instance witness. Instance-side
  requirements are vacuous, but this creates neither runtime methods nor
  a user implementation.
- Under this proposed filter, instance-only `Hash` can be eligible for a
  `Map<Never,V>` key constraint, whereas `Zero`, `Default`, or a
  trait with required associated `Output` cannot be satisfied vacuously.

The current owner guarantees `Never` is proper bottom and uninhabited;
it does **not** claim the additional vacuous-conformance proof algorithm is
implemented. Do not promote the stronger rules until solver proof behavior,
trait elaboration and compiler-derived witness handling are verified.

## Future `TestOf`/Narrow capabilities

The proposal gives `SubtypeOf<B>.asTest -> Option<TestOf<B>>`,
compiler-derived `Narrow<B>` for testable type values, and an ordinary
existential `any Narrow<B>`. A `Narrow<B>` library object performs
ordinary typed `admits`/`narrow` sends, but it never overrides the
compiler's `is` or pattern-membership kernel.

The inspected `packages/universe/src/type/type.telos` explicitly notes
the proposed compiler-owned `impl<B> Narrow<B> for TestOf<B>` is absent:
the checker has no synthesized witness yet. The accepted public type name
does not imply the witness is implemented. The proposal also reserves
`asTest` rather than `test` for compatibility with class-side names;
the current public method-availability/ownership still requires source
verification.

The proposed variance of trait-parameter existentials, for example
`any Narrow<Circle> <: any Narrow<Shape>`, is unresolved. Likewise,
stronger future total reification could change whether `TestOf<B>`
remains distinct from `SubtypeOf<B>`; it cannot be collapsed based on
an unimplemented reification promise.

## Additional retained rules

Compiler-derived type-form refinement, the specific `Meta<C> <: Behavior`
relation, the `Never` type-value membership facade, and precise
`asTest`/binder witness behavior must be reconciled against the
checker and the accepted [reflection](../reflection/runtime-typing.md)
before promoting further rules. The accepted single semantic relation
continues to govern; no parallel type algebra is introduced.

## Closure gate

Keep `docs/buildwork/ratified/type-forms.md` for now. Its still-useful
future proof contract has been classified here, but the `Any` class/type
representation, `Meta` behavioral refinement, `Never` proof synthesis
and `TestOf` witness are not certified. No compiler or Universe tests
were run by this docs-only audit.
