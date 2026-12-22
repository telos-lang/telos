---
ticket_code: T0155
---

# lang.variadic-generic-constructor-correctness — Repair variadic generic construction, inference, and downstream compiler parity

Priority: **P0 correctness**  
State: **OPEN**
Baseline: `c444b3e7670cf6b76e9f4fe9971f90b818411355` (`feat/const-data`, 2026-12-09)

## Objective

Correct compiler implementation defects around variadic generic `data` construction so parsing, generic application, inference, artifact publication, and lowering agree on one source model.

This ticket is about correcting existing compiler semantics and pipeline parity, not adding convenience syntax.

## Canonical semantic invariant

The presence of a generic application is semantically significant:

```telos
data Row<**Fs> where Fs: RecordFields {
  **Fs
}

Row { a: 1 }               // generic application omitted -> infer Fs = { a: Int }
Row<_> { a: 1 }            // explicit inference hole -> infer Fs = { a: Int }
Row<> {}                    // explicit zero contributions -> Fs = {}
Row<> { a: 1 }              // error: empty specialization has no a field
Row<**{ a: Int }> { a: 1 } // explicit row
```

For fixed generics:

```telos
data Box<T> { value: T }

Box { value: 1 }      // omitted generic application -> infer T = Int
Box<_> { value: 1 }   // explicit inference hole -> infer T = Int
Box<> { value: 1 }    // error: fixed T was not supplied
```

For a fixed prefix plus a trailing variadic binder:

```telos
data Mixed<T, **Fs> where Fs: RecordFields {
  tag: T,
  **Fs
}

Mixed<Int> { tag: 1 }             // T = Int, Fs = {}
Mixed<_> { tag: 1 }               // infer T, Fs = {}
Mixed<Int, _> { tag: 1, a: 2 }    // T = Int, infer Fs = { a: Int }
```

A trailing variadic binder consumes zero contributions when no contributions remain. This is not generic inference.

The intrinsic empty aliases remain naturally expressed as:

```telos
Unit        = Tuple<>
EmptyRecord = Record<>
```

## Baseline implementation defects

1. `RecordConstructionExpr` used `Vec<TypeAnnotation>`, collapsing omitted generic syntax and explicit `<>` into the same representation.
2. The record-constructor parser discarded rich `GenericArgumentSyntax`, rejecting `<_>`, `<**Fs>`, inline row expansion, static values, etc.
3. Constructor specialization assumed explicit generic arguments were ordinary `Type` arguments.
4. Because explicit empty syntax was erased on braced constructors, `Row<> { a: 1 }` incorrectly behaved like inferred `Row { a: 1 }`.
5. Fixed-generic construction such as `Box<> { value: 1 }` could retain an under-applied type constructor and fall back into constructor inference rather than failing.
6. Nominal expansion-field reads passed `archon check` but failed canonical artifact publication because `DataExpansionField` authority was hard-coded to closed `Universe::Pack`.
7. Fully explicit variadic constructors could reach lowering without a complete argument-to-product mapping.
8. Runtime `for ... in Fs` over a static `RecordFields` binder passed semantic analysis despite lacking canonical lowering.
9. Some invalid generic/impl forms still produce duplicate or cascading diagnostics.

## Implementation status — corrected 2026-12-10

### A — Lossless constructor generic syntax — COMPLETE

- [x] `RecordConstructionExpr` stores optional full `Vec<GenericArgumentSyntax>`.
- [x] Preserve `None` for no generic application vs `Some([])` for explicit `<>`.
- [x] Preserve inference holes, expansions, values, labeled forms, and remainders.
- [x] Update structural hashing and phase-evidence traversal.
- [x] Fix generic lookahead so `<**{ ... }>` is parsed as a generic argument rather than confused with the constructor body.
- [x] Parser regressions cover bare, `<>`, `<_>`, ordinary explicit, named `**`, and inline `**{...}`.

### B — Constructor application and inference — COMPLETE

- [x] Bare `Name { ... }` keeps the declaration generic telescope open for constructor inference.
- [x] Explicit `Name<...> { ... }`, including `Name<> { ... }`, goes through explicit generic application semantics.
- [x] Explicit `_` is kind-aware; a `RecordFields` binder receives a record-row inference variable.
- [x] `Row<_> { ... }` infers a row.
- [x] `Row<> {}` specializes to the exact empty row.
- [x] `Row<> { a: 1 }` fails shape checking rather than inferring `a`.
- [x] `Box<> { value: 1 }` and `Pair<> { ... }` fail because required fixed generic arguments were not supplied.
- [x] `Pair<_>` fails because another fixed slot remains unsatisfied.
- [x] `Pair<Int, _>` remains valid partial explicit inference.
- [x] `Mixed<Int>` and `Mixed<_>` bind the trailing `RecordFields` row to its empty zero-contribution value.
- [x] `Mixed<Int, _>` leaves the row explicitly open to inference.
- [x] Fully explicit heterogeneous static arguments, including `**Fields` / `**{...}`, use canonical generic application.

### C — Variadic zero-contribution semantics — COMPLETE

- [x] Preserve the existing source/type-formation rule that variadic binders may consume zero contributions.
- [x] `Record<>` remains the empty structural record type.
- [x] `Tuple<>` remains the empty tuple / `Unit`.
- [x] User-defined RecordFields and complete-pack families retain their zero-contribution behavior.
- [x] Fixed-prefix + trailing-variadic applications such as `Mixed<Int>` retain an empty trailing variadic argument.
- [x] Annotation inference is activated by explicit `_`, not by an empty generic argument list.
- [x] Restore/retain Universe:
  - `Unit = Tuple<>`
  - `EmptyRecord = Record<>`
- [x] Preserve internal residual/partial type-lambda machinery; data construction separately requires its fixed generic prefix to be saturated.

### D — Nominal data expansion-field artifact authority — COMPLETE

- [x] Generalize canonical export validation beyond closed `Universe::Pack`.
- [x] Exporter proves exact nominal specialized product shape, expansion provenance, logical index, label, and value type.
- [x] Portable validator independently proves nominal expansion authority from `DataInfoV1`, exact applied type, static arguments, ordered contributions, and closed record-row fields.
- [x] Preserve the original closed-Pack validation path.
- [x] Fix explicit variadic-constructor argument mapping against declaration-template fixed parameters rather than the materialized callable parameter count.
- [x] Same-module and cross-module `check` + `build` publication verified.

### G — Post-repair defect audit: intrinsic structural constructors and generic methods — COMPLETE

A second audit after the original constructor repair found the same semantic invariant being violated in adjacent compiler paths. These defects are now repaired.

- [x] Parenthesized data construction preserves explicit generic syntax before type-form canonicalization.
- [x] `Tuple<>(1)` and `Pack<>(1)` reject nonempty values instead of silently reinferring the pack.
- [x] Explicit `Tuple<***...>` / `Pack<***...>` specializations constrain arity and element types.
- [x] `P<_>(...)` works for user-defined complete-pack data constructors.
- [x] Mixed constructor applications such as `Mixed<_, **{ a: Int }>` preserve the explicit row while inferring only the hole.
- [x] Intrinsic `Record<> {}`, `Record<_> { ... }`, and `Record<**{ ... }> { ... }` use the correct structural specialization semantics.
- [x] Structural `Tuple<_>` and `Record<_>` contextual annotations normalize into structural inference terms rather than opaque generic applications.
- [x] Complete-pack inference holes decompose into positional/labeled inference lanes while retaining one complete-pack hole identity.
- [x] Structural Record row holes are solved from exact Record initializer rows.
- [x] Structural Record property reads publish exact logical-slot authority.
- [x] Artifact export + portable validation accept exact closed structural Record expansion-field authority, including both canonical `Record(row)` and exact applied-Record representations.
- [x] Runtime exact-product slot reads accept structural Record values as well as Data/Pack values.
- [x] Intrinsic Tuple/Pack/Record constructors lower through structural runtime construction rather than unregistered nominal Data allocation.
- [x] Explicit generic Pack method-call syntax reaches the canonical Pack construction bytecode path.
- [x] Exact resolved intrinsic Tuple/Pack constructor calls are intercepted before generic resolved-invocation lowering.

### H — Lossless generic method applications — COMPLETE

Method-call generic syntax now follows the same presence invariant as data construction:

```telos
value.method(...)       // no generic application -> inference policy belongs to the call
value.method<>(...)     // explicit zero arguments/contributions
value.method<_>(...)    // one explicit inference hole
```

Implementation and correctness:

- [x] `MethodCallExpr.type_arguments` is `Option<Vec<GenericArgumentSyntax>>`; `None` and `Some([])` are distinct.
- [x] Parser tests preserve omitted vs explicit-empty method generic applications.
- [x] Method generic syntax is retained losslessly until the selected callable signature is known.
- [x] Explicit `<>` no longer triggers omission-based inference for required fixed method generics.
- [x] Mixed explicit + hole applications preserve explicit constraints; e.g. `pair<String, _>(1, true)` conflicts rather than discarding `String`.
- [x] Explicit positional/labeled/complete pack method arguments are enforced.
- [x] Explicit `RecordFields` method arguments and zero-contribution row tails are first-class fixed static arguments.
- [x] Explicit static-value method arguments are first-class fixed static arguments.
- [x] Static value classifiers are enforced for both literal and non-literal explicit arguments.
- [x] Generic-call fixed bindings are represented heterogeneously as `StaticArgument` rather than `TypeId` only.
- [x] Fixed `Term`, `RecordRow`, `Value`, and `DynamicType` bindings propagate through inference, instantiation, specialization publication, and signature substitution.
- [x] Method generic type references participate in phase-evidence dependency collection.

### E — Static RecordFields iteration — FAIL-CLOSED; LOWERING REMAINS

- [x] Runtime `for ... in Fs` no longer passes semantic checking without lowering authority.
- [x] Emit a targeted semantic error before lowering.
- [x] Regression verifies fail-closed behavior.
- [ ] Implement canonical static RecordFields iteration lowering.
- [ ] Prefer specialization/unrolling for exact rows rather than runtime reflection.
- [ ] Add runtime execution coverage once lowering exists.

### F — Diagnostic cleanup — REMAINS OPEN

- [ ] Deduplicate missing impl-binder diagnostics.
- [ ] Suppress predictable diagnostic cascades after a root generic invalidity.
- [ ] Improve the diagnostic code/name for too-few fixed generic constructor arguments; the current implementation reuses `ApplicationTooManyArguments` even though the message itself is correct.

## Verification evidence

### Compilation

PASS:

```text
cargo check -q -p telos-semantic
cargo build -q -p archon
```

### Focused regressions

PASS:

```text
cargo test -q -p telos-ast record_construction -- --nocapture
cargo test -q -p telos-semantic --test semantic record_row_constructor_distinguishes_omitted_empty_hole_and_explicit_generic_heads -- --nocapture
cargo test -q -p telos-semantic --test semantic explicit_fixed_generic_arguments_allow_an_empty_trailing_record_row -- --nocapture
cargo test -q -p telos-semantic --test semantic explicit_empty_record_row_constructor_rejects_expansion_fields -- --nocapture
cargo test -q -p telos-semantic --test semantic explicit_empty_fixed_generic_application_does_not_trigger_constructor_inference -- --nocapture
cargo test -q -p telos-semantic --test semantic zero_intrinsic_applications_select_complete_pack_and_record_row_domains -- --nocapture
cargo test -q -p telos-semantic --test semantic zero_user_defined_variadic_applications_retain_the_declared_argument_domains -- --nocapture
cargo test -q -p telos-semantic --test semantic scoped_zero_tuple_and_record_applications_select_their_declared_domains -- --nocapture
cargo test -q -p telos-semantic --test semantic intrinsic_record_application_keeps_the_record_row_identity_outside_type_id -- --nocapture
cargo test -q -p telos-semantic --test semantic record_fields_static_iteration_fails_before_lowering_until_canonical_static_lane_exists -- --nocapture
```

### Whole-pipeline positive CLI matrix

The rebuilt Archon passes both `check` and `build` for:

```telos
Row { a: 1 }
Row<_> { a: 1 }
Row<> {}
Row<**{ a: Int }> { a: 1 }

Box { value: 1 }
Box<_> { value: 1 }

Mixed<Int> { tag: 1 }
Mixed<_> { tag: 1 }
Mixed<Int, _> { tag: 1, a: 2 }

Pair { first: 1, second: "x" }
Pair<_, _> { first: 1, second: "x" }
Pair<Int, _> { first: 1, second: "x" }

let structuralEmpty: Record<> = {}
let unitValue: Tuple<> = ()
```

### Negative CLI matrix

Expected semantic failures confirmed:

- `Row<> { a: 1 }`: unknown argument label because the explicit row is empty.
- `Box<> { value: 1 }`: required fixed generic `T` was not supplied.
- `Pair<> { ... }`: both fixed generic arguments are unsupplied.
- `Pair<_> { ... }`: one required fixed slot remains unsupplied.
- `let bad: Row<> = Row { a: 1 }`: inferred non-empty row conflicts with expected explicit empty specialization.
- `Mixed<Int> { tag: 1, a: 2 }`: trailing row is explicitly/semantically empty, so `a:` is not a constructor field.
- `let bad: Box<> = Box { value: 1 }`: under-applied constructor cannot be used as a proper value type.

### Cross-module artifact verification

PASS. A provider exporting `Row<**Fs>` and `Mixed<T, **Fs>`, with a consumer using bare inference, explicit `_`, explicit empty `<>`, explicit `**{...}`, empty mixed tails, inferred mixed rows, and expansion-field projections passed both `archon check` and `archon build`.

### Post-audit verification — 2026-12-10

PASS:

```text
cargo check -q -p telos-semantic -p telos-core
cargo build -q -p archon
cargo test -q -p telos-core --test core intrinsic_structural_generic_constructors_preserve_explicit_and_inferred_specializations -- --nocapture
```

Focused parser/semantic regressions pass for:

- omitted vs explicit-empty method generic syntax,
- fixed-slot inference holes,
- explicit-empty fixed method generic rejection,
- mixed explicit + inferred method constraints,
- complete-pack method arguments,
- heterogeneous `RecordFields` method arguments,
- static-value method arguments and classifier enforcement,
- intrinsic structural empty-specialization rejection,
- explicit Tuple/Pack arity and type constraints,
- fixed-prefix + trailing-empty `RecordFields` construction.

The final Archon CLI matrix passes `check` + `build` for bare/inferred/empty/explicit Row construction, mixed `Mixed<_, **row>` construction, intrinsic Tuple/Pack/Record constructors, contextual `Tuple<_>` / `Record<_>`, Record projection, complete-pack methods, RecordFields methods, and static-value methods.

The following are confirmed semantic failures rather than silent constraint loss:

- `Row<> { a: 1 }`
- `Tuple<>(1)`
- `Tuple<***(Int, String)>(1, 2)`
- `Pack<>(1)`
- `Record<> { a: 1 }`
- fixed-generic method `id<>(1)`
- conflicting `pair<String, _>(1, true)`
- static `N: Int` supplied as `true`
- RecordFields method binder supplied as ordinary `Int`

### Hygiene / safety

- No commits or pushes.
- No reset/clean.
- Pre-existing edits to `packages/telos-parser/src/main.telos` and `packages/telos-parser/src/token.telos` remain untouched.
- Unrelated untracked analysis material remains untouched.

## Remaining work before closing T0155

1. Implement true static `RecordFields` iteration lowering/specialization.
2. Clean up generic/impl diagnostic codes and cascading duplicates.
3. Run broader workspace/package qualification if desired; focused and whole-pipeline feature verification pass.

## Non-goals

Do not add shorthand such as `R<name: String>` or `Tuple<name: String>` in this ticket. Existing explicit `**` / `***` syntax remains the language surface.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. The static RecordFields loop is explicitly rejected before lowering. Constructor and method application repairs are recorded above. Static iteration lowering and runtime coverage remain; inspect generic diagnostic deduplication separately.

Source anchors: `telos-semantic/src/checker/statement.rs:221`; `telos-semantic/tests/semantic/capabilities/iteration.rs::record_fields_static_iteration_fails_before_lowering_until_canonical_static_lane_exists`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Related plan and evidence

[Related tuple construction and variadic specification](../../plans/language/tuples/impl-spec/02-construction-symbols-and-variadics.md). The tuple plan covers checked construction and variadic lanes. T0155 also owns the remaining RecordFields constructor/iteration defects; the tuple plan does not close those gates.
