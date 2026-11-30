# P5.1 inventory: runtime `is` / `is!` surface

Sections 0–10 record the initial inventory; their tree-state observations are
historical. See the implementation state and handoff for subsequent changes.

Read-only inventory (no repo edits, no cargo). Working tree at 2026-10-31; HEAD comparisons via `git show HEAD:`. Authority: TDR-0103 (`docs/decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md`), P5 plan §6/§7, `docs/spec/lang/typing/type-tests.md`.

## 0. Current state (blocks everything)

- The working tree already deletes the Telos bodies `Object.is(_ cls)` and `Object.is!(_ cls)` (HEAD `packages/universe/src/object/object.telos:97-112`) and adds `intrinsic is<B>(_ target: Testable<B>) -> Bool` at `object.telos:96`.
- The compiler rejects that member: `MemberBody::Declaration` with implementation `Intrinsic` reaches `telos-core/src/compiler/lib/impl_decl.rs:237-238`, which only exempts `ImplementationKind::Foreign`. Result: `class.declaration_requires_implementation` (matches the P2 handoff). **The Universe does not compile in this tree.**
- HEAD has the same 243 `.is(` call sites in `packages/**/*.telos` and zero `.is!(` call sites. The working tree has no runtime `is` at all, so every site below currently has no implementation.

## 1. Method and classes

Every `.is(`/`.is!(` occurrence under `packages/**/*.telos` (excluding `.build/`, `doc/`) was extracted (`243` lines, `263` occurrences because some lines hold two). The RHS was matched against declarations found by a per-file scan (`class|trait|data|type|enum|...`, with `native`/`intrinsic`/`primitive` modifiers, generic parameters, and superclass).

- **A-nongeneric**: RHS is a non-generic class (has a superclass edge, explicit or implicit `Object`). Rewrites mechanically to `x is N` (`Expr::TypeTest`).
- **A-generic**: RHS is a bare generic name (`List`, `Option`, `Variable<T>`, ...). **Not rewritable**: `value is List` is a kind error (`type-tests.md` §4.2; `form_target`, `checker/type_test.rs:196-241`, `TypeTestInvalidTargetKind`). `List<Any>` is rejected at runtime when undecided (`runtime_evidence`, `type_test.rs:292`, `ErasedSpecialization`).
- **A-data**: RHS is a non-generic `data` declaration. Checked: `query_hierarchy_edge` (`telos-semantic/src/db/query.rs`, non-class branch) returns `Object` as the superclass for `data`/enum declarations, and `session.rs:4600-4625` processes them, so `is_runtime_class` (`type_test.rs:367`) is true. **Correction to my working assumption:** data targets are mechanically rewritable like classes. Runtime verification still needed (instance class identity of data values).
- **B**: RHS is a runtime variable (`cls`). Needs a `Testable<B>`-typed RHS (`spec §4.4`, `expr.rs` has no runtime-RHS lowering: `TypeTest` lowering reads only static `type_tests`, `expr.rs:2327-2368`). Owned by P5.8.
- **C**: `.is!(N)` / `is!` candidate forms. Packages: 0 sites. Fixtures and Rust: see §4.
- **D**: receiver's own `is` method, not `Object.is`. `Goals.is(a, b)` (class-side, `packages/telogue/src/control.telos:149`, 2 arguments) and `self.is(#sym)` (`packages/hypothesis/archive/legacy-0.1.0/src/reporting/event.telos:121`, private `is(expected: Symbol)`).
- **E**: other. `Bytes` in `scalar/string.telos:38,49` is ambiguous between the class (`collections/bytes.telos:9`) and the associated type (`text/traits.telos:20`).

## 2. Packages: per-file counts

| file | total | A-nongeneric | A-generic | A-data | B | D-multiarg | D-own | D-continued | E |
|---|---|---|---|---|---|---|---|---|---|
| packages/universe/src/scalar/string.telos | 37 | 37 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/text/substring.telos | 32 | 32 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/bytes.telos | 20 | 19 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/tests/runtime/src/numeric-test.telos | 13 | 4 | 0 | 0 | 0 | 5 | 0 | 4 | 0 |
| packages/telogue/src/substitution.telos | 11 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/evaluation/numeric-functions.telos | 11 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/hypothesis/archive/legacy-0.1.0/src/reporting/event.telos | 9 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 0 |
| packages/telogue/src/evaluation/term-identity.telos | 8 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/goals/construction.telos | 7 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/evaluation/term-inspection.telos | 7 | 0 | 5 | 2 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/scalar/string_index.telos | 7 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/tuple.telos | 6 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/term-order.telos | 5 | 0 | 4 | 1 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/evaluation/arithmetic.telos | 5 | 0 | 1 | 4 | 0 | 0 | 0 | 0 | 0 |
| packages/snowflake/tests/src/layout-test.telos | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/list.telos | 5 | 3 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/text/cursor.telos | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/range.telos | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/evaluation/term-copy.telos | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/tests/runtime/src/ergonomics-test.telos | 3 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/mutable_bag.telos | 3 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/map.telos | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/ordered_set.telos | 3 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/indexed_dict.telos | 3 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/iteration/.telos | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/time/calendar/date.telos | 3 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/search.telos | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/goals/comparison.telos | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/evaluation/term-construction.telos | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/functional/chain.telos | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/text/line_map.telos | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/interval.telos | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/time/calendar/datetime.telos | 2 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| packages/snowflake/src/typed.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/src/variable.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/nanoid/src/alphabet.telos | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/option.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/uuid/src/typed.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/telogue/tests/runtime/src/stream-test.telos | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/measure/src/exact/rational.telos | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/numbers/rational.telos | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/functional/journal.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/time/timestamp.telos | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/time/offset.telos | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/time/clock.telos | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/time/timezone.telos | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/concurrency/fiber.telos | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/object/behavior.telos | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| packages/universe/src/text/builder.telos | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/slice.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/bag.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/vector.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/range_map.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/set.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/record.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/bijection.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/array.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/buffer.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/collections/pack.telos | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/callable/method.telos | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| packages/universe/src/time/calendar/month.telos | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| packages/universe/src/time/calendar/time.telos | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |

Totals (packages): 263 occurrences = 152 A-nongeneric + 74 A-generic + 17 A-data + 2 B + 18 D (5 multi-arg + 4 continued telogue `Goals`, 9 hypothesis archive) + 0 C + 0 E. Area split: universe 164 (127 nongeneric, 26 generic, 9 data, 2 B); telogue 81 (19 nongeneric, 46 generic, 7 data, 9 D); hypothesis archive 9 (D, excluded from build); other packages 9.

## 3. RHS names (packages) and how the checker treats them

| RHS name | declaration (file:line) | kind | generic | superclass | class |
|---|---|---|---|---|---|
| Int | packages/universe/src/scalar/int.telos:10 | native primitive class | no | Number | A-nongeneric |
| Number | packages/universe/src/scalar/number.telos:7 | native primitive class | no | Object | A-nongeneric |
| Float | packages/universe/src/scalar/float.telos:10 | native primitive class | no | Number | A-nongeneric |
| String | packages/universe/src/scalar/string.telos:22 | native primitive class | no | Object | A-nongeneric |
| Char / Symbol / Bool | scalar/char.telos:10, symbol.telos:7, bool.telos:10 | native primitive class | no | Object | A-nongeneric |
| Object | packages/universe/src/object/object.telos:11 | native primitive class | no | none (root) | facade target |
| Class / Function / Closure / Family | object/class.telos:10, callable/*.telos | native primitive class | no | Behavior/Function/Object | A-nongeneric |
| Error, ArgumentError, TimeoutError, LogicXError | errors/error.telos:10,84; errors/argument.telos:7; telogue/src/errors.telos | class (native or plain) | no | Error / LogicError | A-nongeneric |
| Range, Bytes (class), Substring, StringIndex, Path, OpenMode, TimeZone, Instant | collections/range.telos:11, bytes.telos:9,267,295, text/substring.telos:10, scalar/string_index.telos:9, time/*.telos | class | no | Collection / Object (implicit) | A-nongeneric |
| Date, DateTime, DateOverflow, Time, Timestamp, Period, UtcOffset, ZonedDateTime, Duration | universe/src/time/**/*.telos | data | no | Object (query.rs non-class branch) | A-data (runtime check) |
| Rational | universe/src/numbers/rational.telos:13 and measure/src/exact/rational.telos:12 | data (two declarations) | no | Object | A-data, ambiguous by package |
| ArithmeticExpr, Structure, ResolvedStructure, LogicList | telogue/src/arithmetic.telos:8, term.telos:13,47,143 | data | no | Object | A-data (runtime check) |
| List, Map, Set, Array, Vector, Slice, Bag, Buffer, RangeMap, OrderedSet, MutableBag, Bijection, IndexedDict | universe/src/collections/*.telos (native class X<T>) | class | yes | Collection | A-generic |
| Option, Record, Tuple, Pack, Chain, Bound, Interval, Journal, NonEmpty, TaggedUUID, TypedSnowflake | universe/src/option.telos:18, collections/record.telos:19, tuple.telos:29, pack.telos:9, functional/chain.telos:6,303, interval.telos:10,107, journal.telos:7; uuid/src/typed.telos:7; snowflake/src/typed.telos:8 | data / intrinsic data | yes | - | A-generic |
| Map (type constructor) | collections/record.telos:16,76; tuple.telos:16..37 | intrinsic type | yes (F: Type -> Type) | - | A-generic / E |
| Variable, Relationship, Rule | telogue/src/variable.telos:6, predicate.telos:48, rule.telos:6 | data | yes | - | A-generic (27 + 18 + 1 sites) |
| Bytes (associated type) | universe/src/text/traits.telos:20,43,48 | type member | - | - | E (ambiguous with class) |
| Some | none at top level (variant case of Option) | variant case | - | - | K (kind error expected) |
| Interval (second declaration) | hypothesis/archive/.../constrained_constructor.telos:10 | class | no | - | archive only |
| Rule (parse / archive declarations) | packages/parse/src/core/rule.telos:45; hypothesis/archive/.../attributes.telos:7 | class | yes / no | - | archive/other only |

Checker facts (verified by reading):
- `form_target` (`telos-semantic/src/checker/type_test.rs:196-241`): RHS must have kind `Type`, else `TypeTestInvalidTargetKind`; `Dynamic` RHS gives `TypeTestDynamicTarget`. Consequence: every A-generic bare name is an error.
- `prove_membership` (`type_test.rs:257-277`): subtype proof gives `ProvenTrue`; disjointness gives `ProvenFalse`; otherwise `Undecided`. Proven results emit warnings `type-test.always-true` / `always-false` (`warn_constant`, `type_test.rs:347`, `warning_in`, non-fatal).
- `runtime_evidence` (`type_test.rs:279-310`): union members split; `Nominal` gives a class (must pass `is_runtime_class`, `type_test.rs:367`, and not be type-only); `Applied` gives `ErasedSpecialization` (line 292); `Parameter`/`SelfType`/projections give `MissingWitness` (line 294-295); `Tuple`/`Record`/`Callable` give `Structural` (line 297); anything else `Other`. The empty class list gives `ProvenFalse`.
- Lowering: `Expr::TypeTest` (`telos-core/src/compiler/lib/expr.rs:2327-2368`) emits `Constant` (True/False) or `NominalAncestry` (`TypeTestClasses`, line 2368). A missing `type_tests` entry is `MissingTypeTestLowering`. No runtime-RHS path exists.
- `is_runtime_class` requires a superclass edge; class superclass edges come from `session.rs:2816-2841` (explicit or Object), data/enum from `db/query.rs` non-class branch (Object).

## 4. Fixtures and Rust tests

| file | sites by class |
|---|---|
| telos-core/src/bytecode.rs | Rust test/src: is call / comment: 1 |
| telos-core/src/vm/control.rs | Rust test/src: is call / comment: 1 |
| telos-core/tests/core/audit_probes/complex.rs | Rust test/src: is call / comment: 1 |
| telos-core/tests/core/language/iteration.rs | Rust test/src: is call / comment: 1 |
| telos-core/tests/core/object_model/invariants.rs | Rust test/src: selector send "is(_)": 9; Rust test/src: is call / comment: 2 |
| telos-core/tests/fixtures/language/absence/absence_nested_some_distinct.telos | A-generic/case RHS: 1 |
| telos-core/tests/fixtures/language/absence/absence_none_isa_object.telos | A-nongeneric RHS: 1 |
| telos-core/tests/fixtures/language/absence/absence_none_isa_type.telos | A-nongeneric RHS: 2 |
| telos-core/tests/fixtures/language/absence/absence_some_call_sugar.telos | A-generic/case RHS: 1 |
| telos-core/tests/fixtures/language/booleans/bool_isa_type.telos | A-nongeneric RHS: 3 |
| telos-core/tests/fixtures/language/classes/is_kind_of_and_exact.telos | C .is!(N) probe: 5; A-nongeneric RHS: 2; non-type literal RHS: 2 |
| telos-core/tests/fixtures/language/classes/is_not_particle.telos | C .is!(N) probe: 5; A-nongeneric RHS: 2; non-type literal RHS: 2 |
| telos-core/tests/fixtures/language/classes/is_override_single_method.telos | A-nongeneric RHS: 4 |
| telos-core/tests/fixtures/language/classes/negative/is_bang_rejected.telos | is! T (parse rejection): 1 |
| telos-core/tests/fixtures/language/collections/eager_operations_d1.telos | A-generic/case RHS: 1 |
| telos-core/tests/fixtures/language/collections/map_wren_type.telos | A-nongeneric RHS: 2; A-generic/case RHS: 1 |
| telos-core/tests/fixtures/language/collections/range_isa_class_hierarchy.telos | A-nongeneric RHS: 3 |
| telos-core/tests/fixtures/language/concurrency/concurrency_future_timeout.telos | A-nongeneric RHS: 2 |
| telos-core/tests/fixtures/language/decorators/decorators_sealed_same_unit_subclass_allowed.telos | A-nongeneric RHS: 1 |
| telos-core/tests/fixtures/language/errors/argument_error_inherited_ctor.telos | A-nongeneric RHS: 2 |
| telos-core/tests/fixtures/language/family/family_any_named_accessor_method_setter.telos | A-nongeneric RHS: 1 |
| telos-core/tests/fixtures/language/functions/functions_block_type.telos | A-nongeneric RHS: 3 |
| telos-core/tests/fixtures/language/functions/functions_callable_surface_classes.telos | A-nongeneric RHS: 1 |
| telos-core/tests/fixtures/language/iteration/family_inheritance_golden.telos | A-nongeneric RHS: 1 |
| telos-core/tests/fixtures/language/iterator/iterator_direct_map_still_eager.telos | A-generic/case RHS: 1 |
| telos-core/tests/fixtures/language/list/list_wren_isa_type_checks.telos | A-nongeneric RHS: 2; A-generic/case RHS: 1 |
| telos-core/tests/fixtures/language/membership/is_bang_in_exact.telos | candidate form (is in / is! in): 2 |
| telos-core/tests/fixtures/language/membership/is_bang_not_in.telos | candidate form (is in / is! in): 2 |
| telos-core/tests/fixtures/language/metaclass/metaclass_is_a.telos | A-nongeneric RHS: 2 |
| telos-core/tests/fixtures/language/metaclass/metaclass_is_a_object_root.telos | A-nongeneric RHS: 1 |
| telos-core/tests/fixtures/language/metaclass/metaclass_isa_deep_chain.telos | A-nongeneric RHS: 2 |
| telos-core/tests/fixtures/language/metaclass/metaclass_metaclass_of_metaclass_is_a_class.telos | A-nongeneric RHS: 2 |
| telos-core/tests/fixtures/language/reflection/reflection_is_respondsto_representative.telos | A-nongeneric RHS: 3 |
| telos-core/tests/fixtures/language/string/string_type.telos | A-nongeneric RHS: 3 |
| telos-core/tests/fixtures/language/time/time_foundation.telos | A-data RHS: 2 |
| telos-core/tests/fixtures/language/time/time_testing.telos | A-nongeneric RHS: 2 |
| telos-core/tests/fixtures/language/time/timezone_now.telos | A-data RHS: 3 |
| telos-core/tests/fixtures/language/time/timezone_resolution.telos | A-generic/case RHS: 1 |
| telos-semantic/tests/semantic/capabilities/flow_branches.rs | Rust test/src: is call / comment: 7 |
| telos-semantic/tests/semantic/foundations/flow_graph.rs | Rust test/src: is call / comment: 3 |
| telos-semantic/tests/semantic/golden/type_diagnostics.rs | Rust test/src: is call / comment: 1 |
| telos-semantic/tests/semantic/integration/phase_evidence.rs | Rust test/src: is call / comment: 2 |

## 5. Rust-side runtime users of the `is` / `is!` selector (task item 2)

| # | site | what it does | depends on it | minimal replacement |
|---|---|---|---|---|
| R1 | `telos-core/src/vm/control.rs:403-436` (`ControlPhase::OnMatch`, send at 416-436) | After an error in `on`, sends `error.is(class)` as a reentrant selector send (`dispatch_selector_window_as`); user `is` overrides on error classes change catch behavior; a raise during the send overrides the original error | every typed `catch`/`on` clause; `Closure.on` (`telos-core/src/primitive/block.rs:341` `block_on_shape`, class check at 347) stores the class in `ControlPhase::OnBody` (`control.rs:75`) | Replace the send with a direct Rust class-ancestry test on `error`'s class chain (same semantics as HEAD `Object.is` body: identity walk over `superclass`). Removes override dependence now. P5.11 later replaces it with certified `Testable<Error>` evidence and a direct evaluator. |
| R2 | `telos-core/src/compiler/lib/expr.rs:2372-2410` (`Expr::IsMembership`, method name at 2390: `if m.strict { "is!" } else { "is" }`) | `subject is in (C1..Cn)`, `is not in`, `is! in`, `is! not in`: builds a block that sends `is`/`is!` to each candidate per element, as ordinary `MethodCall` (so user overrides apply, see §7) | 6 strict and about 10 non-strict fixture lines in `telos-core/tests/fixtures/language/membership/` (`is_bang_in_exact`, `is_bang_not_in`, `is_in_override_immune`, `is_in_kind_of`, `is_not_in`, `is_in_short_circuit_non_class`) | Lower each candidate to a direct op: strict to exact class identity (`x.class === C`), non-strict to class ancestry (R1 helper) or to `TypeTestClasses` for class candidates. No selector. |
| R3 | `telos-semantic/src/checker/context.rs:4591-4604` (builtin injection of `is` and `is!` onto `Object` when absent) | Declares `Object.is/is!` callables with `Unknown` parameter type if the surface has none | `is!` has no Universe declaration (grep: 0 hits), so this is the only `is!` callable; `is` is also declared by the facade | Delete the `is!` entry now (nothing sends it after R2). Delete the `is` entry after the facade is the only declaration (step 8). |
| R4 | `telos-semantic/src/checker/context.rs:175-184` (`is_builtin_type_test_callable`, used at 2996) | Suppresses a semantic dependency on `Object.is/is!` builtin callables | only the dependency test `telos-semantic/tests/semantic/incremental/checker_dependencies.rs:176-188` | Remove with R3; update that test to assert "no dependency on the facade" through the facade declaration instead. |
| R5 | `telos-semantic/tests/semantic/incremental/checker_dependencies.rs:182` | Test resolves `Object.is(_)` through the bootstrap surface | R3/R4 | Rewrite to resolve the facade `is<B>` only as a declaration. |
| R6 | `telos-core/src/bytecode.rs:547` `TypeTestClasses`, consumer `telos-core/src/vm/dispatch.rs:4198`, producer `expr.rs:2368`, validator `artifact/validate.rs`, `artifact/instruction.rs`, `telos-compiler-artifact/src/executable/instruction.rs:500` | Not a selector. The compiler-owned ancestry test for static targets | the migrated A-nongeneric and A-data sites (the rewrite target) | Keep. This is the target of R-step 2 below. P5.14 retires it only after the kernel (P5.6/P5.7) exists. |
| R7 | comments only: `telos-core/src/vm/control.rs:76`, `telos-core/src/bytecode.rs:553` | documentation | none | Update text when R1/R2 land. |
| - | `telos-semantic/src/api_surface.rs:1867`, `telos-repl/src/completer.rs:178`, `telos-core/bin/gen-core-table/main.rs:55` | the `is` keyword in `class X is Y` headers and REPL completion | none | Keep. These are the keyword, not a selector. |
| - | Besides R1-R3, `telos-core/src` has no other `"is"`/`"is!"` literal. `telos-core/src/modules/semantic_lowering.rs:2728`, `telos-core/src/compiler/attributes.rs:150,237,513`, `telos-semantic/src/phase_evidence.rs:861`, `telos-ast/src/bin/c4_migrate.rs:280`: traversal of `Expr::IsMembership` only, no send. | none | Keep; update only if the AST changes. |

Searches: `grep -rn '"is"\|"is!"'` over `telos-core/src`, `telos-semantic/src`, `telos-repl`, and the `bin` tree finds exactly the rows above (`control.rs:416`, `expr.rs:2390`, `context.rs:178`, `context.rs:4591`, plus the keyword/table entries). `telos-core/src/primitive/block.rs` has no selector send. It only validates the class argument and stores it.

## 6. Tests and fixtures (task item 2, continued)

Rust tests (26 sites outside fixtures):
- `telos-core/tests/core/object_model/invariants.rs:1264-1290`: 9 `send1(&mut vm, v, "is(_)", c)` runtime selector sends (plus comment and message text at 1252 and 1268). Asserts ancestry, reflexivity, `None.is(Option)`, etc. **Rewrite** to kernel/infix-level expectations, or delete the selector sends and keep the semantic rows under `TypeTestClasses`.
- `telos-semantic/tests/semantic/capabilities/flow_branches.rs:13-33,252`: 7 sites, `input.is(List)`, `not input.is(List)`, `value.is(Int)`. **`List` is a bare generic**: after migration these are kind errors. Must change the fixture target (`Array<Any>`-style is also erased) or assert the new diagnostic.
- `telos-semantic/tests/semantic/foundations/flow_graph.rs:193,230,241`: `x.is(Int)` and `x.is(String)` as predicate shapes (`extract_predicate_shape`), plus `parse_source("x is! String")` expected to fail (already the parser behavior, `telos-ast/src/parser.rs:7925-7980`). Predicate-shape extraction keys on the `.is` send and must learn the `Expr::TypeTest` form.
- `telos-semantic/tests/semantic/integration/phase_evidence.rs:473,501`: `@requires(self.is(T) and self.is(U))` with **type parameters `T`, `U`** and `self.is(Required)`. Migration to `self is T` hits `MissingWitness` (`type_test.rs:294`) for parameters with no witness. Needs a decision on contracts.
- `telos-semantic/tests/semantic/golden/type_diagnostics.rs:113`: `value.is(Int)`.
- `telos-core/tests/core/audit_probes/complex.rs:441`: `e.is(ArgumentError)` in a catch probe.
- `telos-core/tests/core/language/iteration.rs:758`: `value.is(Box)`. `Box` is not declared in packages; check whether this is an intentional negative probe.

Fixtures (`telos-core/tests/fixtures/`), 33 files, 62 `.is(` probes, 8 `.is!(` probes, 6 strict and about 10 non-strict candidate lines, 1 parse-rejection (`classes/negative/is_bang_rejected.telos:6`):
- A-generic probes (6): `absence/absence_nested_some_distinct.telos:14` (`v.is(Option)`), `absence/absence_some_call_sugar.telos:12` (`Some(42).is(Option)`), `iterator/iterator_direct_map_still_eager.telos:8`, `list/list_wren_isa_type_checks.telos:10` (`l.is(List)`), `collections/map_wren_type.telos:9` (`Map.new().is(Map)`), `collections/eager_operations_d1.telos:13`, `iteration/family_inheritance_golden.telos:5` (`map_ref.is(Family)` is non-generic, so it is A-nongeneric; list it under A-nongeneric).
- A-data probes (5): `time/timezone_now.telos:7-9`, `time/time_foundation.telos:24,33`. Data targets, so mechanical after the check in §3.
- Non-type literal RHS (4): `classes/is_kind_of_and_exact.telos:20-23` (`3.is("str")`, `3.is(4)`). After migration these are type errors. **Rewrite as negative tests or delete.** They probe that a non-class argument gives `false`, which no longer holds.
- `classes/is_override_single_method.telos:4,13,25-26` defines `is(_ cls)` on `Shape` and calls `super.is(cls)`: a user override of the ordinary method, which is the behavior the TDR says must stop affecting `is`.
- `classes/is_kind_of_and_exact.telos` (4 `is!`), `classes/is_not_particle.telos` (4 `is!`): `is!` probes. Exact identity: `3.is!(Number)` false, `3.is!(Int)` true. Replacement: `3.class === Number` and `3.class === Int`.
- `membership/*.telos` (6 files): candidate forms. See R2. `membership/is_in_override_immune.telos` says `is in` is immune to user `is` overrides. The lowering as read (R2) sends an ordinary `MethodCall`, so either it fails today or the authority check I did not find prevents overrides. **Unverified; run the membership corpus once the Universe builds.**
- Reflection/metaclass/time/string/booleans/functions/errors fixtures: A-nongeneric probes (e.g. `string/string_type.telos:9-11`, `booleans/bool_isa_type.telos:9-11`, `metaclass/*.telos`, `errors/argument_error_inherited_ctor.telos:9-10`).

## 7. Universe and telogue sites that depend on migration choices (task item 1 detail)

- **Generic bare names (A-generic), 26 in Universe and 46 in telogue.** Universe: `Record` (3), `List` (3), `Vector`, `Tuple`, `Slice`, `Set`, `RangeMap`, `Pack`, `OrderedSet`, `Option`, `NonEmpty`, `MutableBag`, `Map`, `Journal`, `Interval`, `IndexedDict`, `Chain`, `Buffer`, `Bound`, `Bijection`, `Bag`, `Array`. Telogue: `Variable` (27), `Relationship` (18), `Rule` (1). These keep HEAD semantics only as class ancestry (any specialization shares one class object). Decision D1 below.
- **Ambiguous (E).** `Bytes`: `universe/src/scalar/string.telos:38,49`, `universe/src/collections/bytes.telos` (class, 9 call sites, plus `Bytes` in `bytes.telos` sites that resolve to the class). Check the import scope in `scalar/string.telos`.
- **Runtime variable (B).** `universe/src/object/behavior.telos:37` and `universe/src/callable/method.telos:55`: `attributesOfType(_ cls)` with `a.is(cls)`. `cls` is unannotated. Needs `Testable<Attribute>`-typed parameter (P5.8). Decision D3 below.
- **D (not Object.is).** `telogue/src/control.telos:149` `@class is(_ target: Dynamic, _ expression: ArithmeticExpr)`: its 9 call sites in `telogue/tests/runtime/src/numeric-test.telos` (5 multi-arg, 4 continued) keep working as ordinary methods. Keep.
- **Data (A-data).** Universe 9 (time, `Rational`), telogue 7 (`ArithmeticExpr`, `Structure`, `ResolvedStructure`, `LogicList`). Mechanical after checking that a data value's runtime class identity satisfies `is_runtime_class` (§3).

## 8. Decisions needed before migration (D1-D3)

- **D1, generic class ancestry.** HEAD `is(_ cls)` answered "is some specialization of this class an ancestor of my class" by identity of class objects. The spec forbids `x is List` (kind error) and `x is List<Any>` (erased when undecided). Options: (a) an authorized reflection method `Behavior.inheritsFrom(_ other: Behavior) -> Bool` written in Telos over the native `Behavior.superclass` (`packages/universe/src/object/behavior.telos:11-12`), used at generic sites; it answers class-ancestry, not type membership, so it is outside `value_in_plan`. (b) Rewrite each generic site to a concrete specialization the call site actually needs. Recommended: (a), with its use confined to the 100 generic sites, and reviewed against TDR-0103 §1.
- **D2, data runtime class.** Confirm that `x.class` of a data value is the data declaration, so `x is Date` (NominalAncestry) and `x.class === Date` agree. Needs a test.
- **D3, runtime RHS.** `Testable<B>` for `cls` in `behavior.telos:37`, `method.telos:55`. Blocked on P5.8 unless the parameter is typed now as `Meta<Attribute>`, which the spec allows only if it is a class object (`Meta<C> <: Testable<C>`). Pending P4 evidence.

## 9. Ranked migration order (keeps the Universe bootable at each step)

Step 0 is a precondition, because the tree is broken now.

0. **Restore bootability.** Either (a) restore HEAD's `is(_ cls)` / `is!(_ cls)` bodies (`object.telos:97-112`) until step 8, which keeps the Universe compiling and runtime behavior unchanged; or (b) make `impl_decl.rs:237` accept `ImplementationKind::Intrinsic` with a declaration-only member that emits no callable (no runtime method, no reflection entry). Option (a) is the safer baseline. Verify the Universe builds before any other step.
1. **Make the Rust catch path override-immune (R1).** Replace the reentrant send at `control.rs:416` with a direct ancestry test. Verify `catch` tests (and any fixture with an `is` override on an error class) still pass. Required before step 8, because catch currently sends `is` to error objects.
2. **Make candidate membership direct (R2).** Replace `expr.rs:2390` sends with direct class identity and ancestry ops. Verify the 6 membership fixtures. Required before step 8.
3. **Retire `is!` (R3 partly).** Delete the `is!` injection (`context.rs:4591`). Nothing sends `is!` after step 2. Verify the Universe builds and `is!` fixtures are rewritten to `x.class === N`.
4. **Migrate the A-nongeneric sites (152 packages, plus 46 fixture probes that are non-generic class RHS) to infix `x is N`.** Mechanical, with explicit parentheses everywhere: `not x.is(N)` becomes `not (x is N)`, because `is` sits in the comparison tier (`type-tests.md` §3.2) and `not` precedence is not verified. Each rewrite must classify as `Constant` or `NominalAncestry` (no `TypeTestInvalidTargetKind`). Warnings `type-test.always-true` are expected (`type_test.rs:347`, non-fatal). Verify the Universe builds after each package.
5. **Migrate A-data sites (17 packages, 5 fixtures)** after D2 is confirmed.
6. **Decide and migrate the generic sites (A-generic, 74 packages, 6 fixtures)** with D1 (`inheritsFrom` helper or per-site specialization). Universe generic sites first (collections are depended on by the Universe itself), then telogue (`Variable`, `Relationship`, `Rule`).
7. **Migrate B (2 sites) and D3** after P5.8, or type the parameters as `Meta<Attribute>` if D3 allows.
8. **Remove the facade's runtime form.** Keep only `intrinsic is<B>` (declaration), delete the step-0 Telos bodies if restored, delete `context.rs:175-184` and the `is` injection at `context.rs:4591`, and update `checker_dependencies.rs:176-188`. At this point `rg '\.is!?\('` over packages and fixtures should only find D sites and the migrated fixtures expected to fail.
9. **Rust tests and fixtures.** Rewrite `invariants.rs` (9 sends), `flow_branches.rs` (7), `flow_graph.rs` (3), `phase_evidence.rs` (2), `type_diagnostics.rs` (1), `complex.rs` (1), `iteration.rs` (1), and the 33 fixture files, so their expected outputs reflect the new contract. Non-type literal RHS probes become negative tests.
10. **P5.14 legacy retirement.** Remove `TypeTestClasses` (R6) and the R4/R5 test helpers once the evaluator (P5.6/P5.7) owns static targets.

## 10. Not verified (no cargo, no Universe build)

- Whether data values' runtime class identity matches the declaration (D2).
- Whether `IsMembership` lowering is overridable (the `is_in_override_immune` contradiction).
- Whether `x is N` on a statically `Dynamic` receiver reaches `NominalAncestry` as described (`prove_membership` ends in `Undecided`), since I read the code but did not run the checker.
- Whether `not x is N` binds as `not (x is N)`. The parenthesization in step 4 avoids the question.
- The 2 `Bytes` sites in `scalar/string.telos` (class or associated type).
- `universe/src/collections/iteration/.telos` (file name starts with a dot; included in counts).
- The `invariants.rs`, `flow_graph.rs`, and `phase_evidence.rs` expectations were read, not executed.

## 11. Pattern acceptance paths (2026-10-31)

This is a source inventory, not a runtime parity result. P5.10 remains open.

| Surface | Current path | P5 obligation |
|---|---|---|
| `name is T` type pattern | `Pattern` in `telos-ast/src/ast.rs` has no type-pattern variant; `parse_pattern_atom` and `parse_identifier_or_variant_pattern` do not parse one. | Add the specified static and runtime target forms and consume certified membership plans. |
| Exact variant and variant-family patterns | `PatternResolution::Variant` retains canonical candidate IDs, exact-case types, and field projections. `project_pattern_resolution` projects candidates; `emit_executable_pattern_at_depth` emits `IsVariant` before payload projection. The VM resolves the semantic ID through the ADT registry and calls `value_is_variant`. | Make acceptance agree with the membership plan for exact cases, including generic evidence; keep payload binding separate. |
| `match` | `compile_match_expr` consumes a semantic lowering spec and calls the shared executable-pattern emitter. The virtual-product fast path compares the known `VariantId` directly and then projects fields. | Cover both materialized and virtual paths when enforcing exact-case parity. |
| `if let` and refutable loop patterns | `compile_if_let` and loop lowering use the shared executable-pattern emitter. | Cover these consumers when the acceptance operation changes. |
| Static pattern matching | `static_eval/pattern.rs` selects variant candidates by semantic variant identity and separately matches fields; data values have a separate owner-based path. | Establish static/runtime parity through the canonical relation. |
| Wildcard, binding, character and structural patterns | These have separate wildcard, identity, and structural matching behavior in the pattern emitter. | Preserve their own pattern semantics; do not turn ordinary matching into type membership. |

The type-test specification requires a shared membership relation, but this
inventory does not establish that today's variant identity checks are equivalent
for generic cases. P5.10 and the P5.13 static bridge must prove that property.
