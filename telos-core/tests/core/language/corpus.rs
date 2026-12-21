//! Language acceptance corpus.
//!
//! One `#[test]` per feature label so the suite can be filtered by label with
//! `cargo test -p telos-core --test language-corpus <label>`.

use super::support;

#[test]
fn functional() {
    support::check_pass("functional");
}

#[test]
fn random() {
    support::check_pass("random");
}

#[test]
fn random_syntax() {
    support::check_pass("random-syntax");
}

#[test]
fn lexical() {
    support::check_pass("lexical");
}

#[test]
fn arithmetic() {
    support::check_pass("arithmetic");
}

#[test]
fn booleans() {
    // `and`/`or` are lazy sends over a block argument (control-flow.md
    // §2) — graduated from PENDING.
    support::check_pass("booleans");
}

#[test]
fn bindings() {
    support::check_pass("bindings");
}

#[test]
fn messages() {
    support::check_pass("messages");
}

#[test]
fn dispatch() {
    support::check_pass("dispatch");
}

#[test]
fn typed_dispatch() {
    // Typed routes cover explicit meet selection, runtime
    // specialization under a weaker static caller view, and declaration-order
    // invariance through the production ProgramCompiler + fresh VM corpus path.
    support::check_pass("typed-dispatch");
}

#[test]
fn typed_dispatch_negative() {
    // Route admission is semantic and fail-closed: duplicate domains, missing
    // meets, and non-monotone specialized results never reach runtime.
    support::check_negative_at_phase("typed-dispatch/negative", support::ExpectedFailurePhase::Semantic);
}

#[test]
fn classes() {
    support::check_pass("classes");
}

#[test]
fn fields() {
    support::check_pass("fields");
}

#[test]
fn classes_negative() {
    // Reopening cannot add fields or change the superclass.
    support::check_negative("classes/negative");
}

#[test]
fn control_flow() {
    support::check_pass("control-flow");
}

#[test]
fn control_flow_while_break_continue() {
    support::check_pass("control-flow/while_break_continue");
}

#[test]
fn membership() {
    support::check_pass("membership");
}

#[test]
fn syntax_errors() {
    support::check_negative_at_phase("syntax-errors", support::ExpectedFailurePhase::Parse);
}

#[test]
fn runtime_errors() {
    // This legacy lane intentionally remains mixed: several Wren ports use
    // static argument-mismatch diagnostics while the rest assert runtime
    // errors. Split it into phase-pure lanes as those ports are migrated.
    support::check_negative_at_phase("runtime-errors", support::ExpectedFailurePhase::Any);
}

#[test]
fn absence() {
    // Immediate `Option` (`Some`/`None`) — canonical `Some(_)`, compatibility
    // `Some(_)`, and the `match(some:none:)` eliminator.
    support::check_pass("absence");
}

#[test]
fn absence_negative() {
    // Ported from Wren `test/core/null/{no_constructor,not}.wren`: `None`
    // has no `new()` (it is an immediate variant, ADR-0007/PDR-0033) and no
    // `not` (Telos's `!` is `Bool`-only, ADR-0021 — no truthiness
    // coercion makes `None` an exception) — both plain does-not-understand.
    support::check_negative("absence/negative");
}

#[test]
fn compile_errors() {
    // compile-time diagnostics — surface `nil` is undefined, `let` requires
    // an initializer and rejects reassignment (ADR-0014), and a literal
    // `Option` condition has no truth value.
    // The directory also retains parse and runtime contract cases, so it stays
    // on the explicit mixed-lane oracle until those cases are split out.
    support::check_negative_at_phase("compile-errors", support::ExpectedFailurePhase::Any);
}

#[test]
fn metaclass() {
    support::check_pass("metaclass");
}

#[test]
fn reflection() {
    // kernel reflection — `hash` (stable/distinct/content-based) and
    // `Behavior#name` (a class's own name), all over the ADR-0023 floor.
    support::check_pass("reflection");
}

#[test]
fn blocks() {
    support::check_pass("blocks");
}

#[test]
fn functions() {
    // `Object#methodFor(_)` / `Method#invokeOn(_,***)` / `Method#bind(_)`
    // / `Method#selector` / `Method#holder` — the Method reflection surface,
    // exercised over already-supported syntax (`Symbol(_)`,
    // `List().add(_)`). The remaining pending fixtures below are gated on
    // the `#...`/`[...]`/`::` literals.
    support::check_pass("functions");
}

#[test]
fn functions_negative() {
    // Ported from Wren `test/core/function/{call_extra_arguments,
    // call_missing_arguments,call_runtime_error}.wren`: unlike Wren's
    // pad/truncate call-arity leniency, `Block#call` (`primitive/block.rs`'s
    // `block_call`) is strict — any arity mismatch raises
    // `RuntimeError::Arity`; a body error still propagates through `call`
    // unchanged.
    support::check_negative("functions/negative");
}

#[test]
fn errors() {
    // `throw`/`try`/`on`/`catch`/`ensure` +
    // `Result`/`Ok`/`Err` + `Block#attempt()` — graduated from PENDING.
    support::check_pass("errors");
}

#[test]
fn system() {
    support::check_pass("system");
}

#[test]
fn time() {
    support::check_pass("time");
}

#[test]
fn time_negative() {
    support::check_negative_at_phase("time/negative", support::ExpectedFailurePhase::Any);
}

#[test]
fn math() {
    support::check_pass("math");
}

#[test]
fn concurrency() {
    // cooperative Fiber + scheduler/Future execution.
    // The active corpus covers manual call/try/yield/current/abort semantics,
    // truthful Fiber lifecycle, scheduler reservation, ticketed Future await,
    // durable terminal completion, Future async/combinator behavior, scheduler
    // failure isolation/observability and the retained native-boundary guards.
    //
    // Ordinary Function invocation and source-language collection callbacks use
    // VM-visible activations and may suspend when their execution owner permits
    // it. The remaining CannotYieldAcrossNativeFrame cases are specifically
    // native/host callbacks whose semantic continuation is still held in Rust
    // state; Language-control cases retain guards
    // on residual synchronous host algorithms.
    support::check_pass("concurrency");
}

#[test]
fn concurrency_negative() {
    // `Fiber.abort(_)` on the root fiber
    // (no resumer, spec §2 rule 7/§6), `Fiber#call` gated by the
    // restricted-switch guard underneath a native re-entrant frame (a
    // resume-specific diagnostic, distinct from the yield-specific one),
    // and C-FIB-5 — a block escaping to a *different* fiber's stack still
    // raises `DeadFrameError` once its home activation is dead (ADR-0013
    // fencing is fiber-agnostic).
    support::check_negative("concurrency/negative");
}

#[test]
fn option() {
    // `Option` transform/extract combinators — `map(_)`, `flatMap(_)`,
    // `filter(_)`, `ifSome(_)`, `unwrapOr(_)`, all pure `.telos` over the native
    // `match` eliminator (values-and-absence.md §3.3; catalog-delta.md §2.2).
    support::check_pass("option");
}

#[test]
fn list() {
    // kernel `List` — native array storage, `.telos`-defined
    // at(_:)/size/add(_:)/each(_:) protocol over the floor primitives.
    support::check_pass("list");
}

#[test]
fn bytes() {
    // the kernel octet buffer —
    // laws 1-8 of bytes.md §5, positive lane. The yield-mid-iteration row
    // (law 8) lives in the concurrency lane
    // (`concurrency_fiber_yield_through_block_call.telos`).
    support::check_pass("bytes");
}

#[test]
fn bytes_negative() {
    // bytes.md law 1's raise half: every precondition violation raises with
    // the named diagnostic — never `None`, never a silent clamp.
    support::check_negative("bytes/negative");
}

#[test]
fn collections() {
    // the shared collection-protocol contract, certified against
    // `List` as its reference implementation — sequence laws (size/at/add/
    // each) plus the structural `==`/`!=` this unit adds. Does not duplicate
    // `list()`'s own-unit corpus (see `list_map_and_filter.telos` etc.); this
    // corpus guards the shared contract any future collection must satisfy.
    support::check_pass("collections");
}

#[test]
fn mutable_bag() {
    support::check_pass("mutable-bag");
}

#[test]
fn indexed_dict() {
    support::check_pass("indexed-dict");
}

#[test]
fn ordered_set() {
    support::check_pass("ordered-set");
}

// list/tuple/grouping/brace-disambiguation and bounded-expansion PASS
// fixtures live in `tests/fixtures/language/collections/` and are exercised by
// `collections()` above.

#[test]
fn collections_literals_negative() {
    // Collection-literal lane mismatches plus E.3/F.2 provably-unbounded
    // outgoing spread diagnostics. These are real negative cases, not pending
    // success fixtures.
    support::check_negative("collections/negative");
}

#[test]
fn rest_dispatch() {
    // F.3: lane-aware rest declarations, structural selectors, pack capture,
    // and compatible super dispatch.
    support::check_pass("rest");
}

#[test]
fn rest_dispatch_negative() {
    // RD-01 / RD-02 (`07-rest-dispatch.md`): incompatible overrides against an
    // inherited rest contract fail override compatibility checking.
    support::check_negative_at_phase("rest/negative", support::ExpectedFailurePhase::Semantic);
}

#[test]
fn inheritance() {
    // single inheritance — `class B is A`, inherited instance
    // methods with subclass overrides, the parallel-metaclass rule making
    // `static` members inherit (ADR-0002 rule 4), `super.sel(…)` sends via the
    // `SuperSend` opcode (method-lookup.md §1.14), and constructor initializer chaining.
    support::check_pass("inheritance");
}

#[test]
fn iteration() {
    // the two-selector cursor protocol
    // (`iterate(_)`/`iteratorValue(_)`) on `List`, the `for (x in coll)`
    // surface lowering to an inlined cursor `while`, and `break`/`continue`
    // as jump-based loop control — all pure `.telos` + compiler lowering over the
    // existing floor (zero new primitives).
    //
    // `for_generator_suspends.telos`: a `for`
    // loop body running inside a `Fiber` suspends at each `Fiber.yield` and
    // resumes at the next cursor position on the next `call` — the direct-jump
    // `for` lowering (C-ITER-4) composes with fiber suspension.
    support::check_pass("iteration");
}

#[test]
fn iteration_disasm() {
    // a `for` body lowers to a
    // direct jump loop — `JumpIfFalse`/`Loop` + `iterate`/`iteratorValue`
    // sends — and emits **no** `Closure`/`block_call` on the taken path, so a
    // `for` inside a fiber can `yield` freely.
    support::check_for_no_block_call("iteration/for_disasm_no_block_call.telos");
    support::check_for_zero_alloc_loop("iteration/for_disasm_no_block_call.telos");
    support::check_for_no_wrapsome("iteration/zero_alloc_disasm_probe.telos");
}

#[test]
fn iteration_negative() {
    // A break or continue inside a materialized block cannot jump to an
    // enclosing loop. These cases require a runtime error.
    support::check_negative_at_phase("iteration/negative", support::ExpectedFailurePhase::Runtime);
}

#[test]
fn sequence() {
    // D.1/E.1: labeled predicate queries, explicit eager/lazy receiver semantics,
    // and the remaining cursor-based sequence tests.
    support::check_pass("sequence");
}

#[test]
fn iterator() {
    support::check_pass("iterator");
}

#[test]
fn iterator_negative() {
    support::check_negative("iterator/negative");
}

#[test]
fn sequence_negative() {
    // guard clauses raise `Error` for negative/non-number counts in
    // `SkipView`/`TakeView` construction.
    support::check_negative("sequence/negative");
}

#[test]
fn values() {
    // per-type `toString` — `Number`/`String`/`Bool`/`Symbol`/
    // `None`/`Some(_)` message rendering, kept in agreement with the native
    // print path (`Value::to_string`), plus the `Object` default
    // (`"<ClassName>"`, ADR-0015, DEFERRED F4).
    support::check_pass("values");
}

#[test]
fn family() {
    // Live bound Family references retain selector identity and dispatch
    // in the current world. The corpus also exercises legacy reflection
    // and ordinary (non-Family) doesNotUnderstand sends.
    support::check_pass("family");
}

#[test]
fn family_negative() {
    // Exact acquisition rejects absent operations; incompatible activation
    // shapes fail independently. Pattern cases still cover the legacy
    // runtime lane pending canonical acquired-inventory transport.
    support::check_negative("family/negative");
}

#[test]
fn string() {
    // Wren-suite port (test/core/string/*.wren, string_byte_sequence/*.wren,
    // string_code_point_sequence/*.wren): the behavior that already carries
    // over onto today's thin `String` floor (`+(_)`/`hash`/`toString`/static
    // `new`, primitive/string.rs) — content-equality `==`/`!=`, `+`
    // concatenation, `toString` identity, `isA`/`class` type tests, and the
    // `String(_)` any-value coercion (a deliberate divergence from
    // Wren's constructor-less `String` metaclass).
    support::check_pass("string");
}

#[test]
fn strings() {
    // String splitting, trimming, repetition and sequence views.
    support::check_pass("strings");
}

#[test]
fn strings_negative() {
    // Invalid delimiters, needles and repetition counts raise errors.
    support::check_negative("strings/negative");
}

// NB: no `string_negative` test — the two Wren-suite NEGATIVE ports
// (`string_concatenation_wrong_arg_type.telos`, `string_not_operator_unsupported.telos`)
// live in `tests/fixtures/language/runtime-errors/`, already fully exercised by
// `runtime_errors()` above (a second `check_negative("runtime-errors")` call
// would just re-run the same directory).

#[test]
fn indexing() {
    // postfix `[]` and `[]=` syntax sugar over `at(_)` / `at(_,put:)`.
    support::check_pass("indexing");
}

#[test]
fn indexing_negative() {
    // negative indexing scenarios (OOB write raises, non-indexable doesNotUnderstand).
    support::check_negative("indexing/negative");
}

#[test]
fn decorators() {
    // Standalone core-library classes the ratified decorator specs need
    // (Tracer/OffBehavior/Backoff, decorators-behavioral.md/
    // decorators-dispatch-observability.md) — shipped ahead of the
    // The decorator mechanism has separate dispatch and runtime tests.
    support::check_pass("decorators");
}

#[test]
fn ic() {
    // Dispatch-cache coherence: five tests verify that a version counter
    // correctly invalidates cached resolutions when the world is modified at
    // runtime. (1)-(4) cover the monomorphic method cache and its global
    // `world_version`; (5) covers F12's per-callsite *global-name* cache and its
    // per-module `globals_version`. Tests cover:
    // (1) override-after-caching — a missing version bump produces stale results;
    // (2) add-method-invalidates — adding a subclass override invalidates the
    //     parent method's cached entry;
    // (3) megamorphic-still-correct — one call site hit by 4+ receiver types
    //     thrashes the monomorphic slot but returns the right method each time;
    // (4) class-side-init-fallback — repeated resolution via the `init`
    //     selector fallback (value/mod.rs:171) maintains behavior parity;
    // (5) global-cache-shadow-invalidates — a site resolved through the core
    //     fallback stops seeing core's binding once this module declares the
    //     name, while assignment and re-declaration (which reuse the slot) do
    //     not disturb the cache. This is the case F12's unguarded prototype got
    //     wrong.
    support::check_pass("ic");
}

#[test]
fn streams() {
    support::check_pass("streams");
}

#[test]
fn streams_negative() {
    support::check_negative_at_phase("streams/negative", support::ExpectedFailurePhase::Runtime);
}

#[test]
fn path() {
    support::check_pass("path");
}

#[test]
fn path_negative() {
    support::check_negative_at_phase("path/negative", support::ExpectedFailurePhase::Runtime);
}

#[test]
fn static_data() {
    // TDR-0098: a data construction is static when its canonical constructor is
    // static-eligible and every argument is static; it materializes lazily as an
    // ordinary immutable instance (static-evaluation.md §3, §12).
    support::check_pass("static-data");
}


#[test]
fn corpus_inventory() {
    support::check_inventory();
}

#[test]
fn corpus_selection_rules() {
    assert!(support::selector_matches("tuples/access", "tuples/access/lookup.telos"));
    assert!(!support::selector_matches("tuples/access", "tuples/accessory/lookup.telos"));
    assert!(support::selector_matches("tuples/access/lookup.telos", "tuples/access/lookup.telos"));
    assert!(!support::selector_matches("tuples/access/lookup.telos", "tuples/access/lookup_extra.telos"));
    assert!(support::selector_matches("lookup", "tuples/access/lookup.telos"));
}


#[test]
fn data() {
    support::check_pass("data");
}

#[test]
fn data_negative() {
    support::check_negative("data/negative");
}

#[test]
fn patterns() {
    support::check_pass("patterns");
}

#[test]
fn patterns_negative() {
    support::check_negative("patterns/negative");
}


#[test]
fn run_selected_case() {
    support::check_single_case();
}

#[test]
fn collections_ranges() {
    support::check_pass("collections/ranges");
}

#[test]
fn option_combinators() {
    support::check_pass("option/combinators");
}

#[test]
fn dispatch_dnu() {
    support::check_pass("dispatch/dnu");
}

#[test]
fn reflection_methods() {
    support::check_pass("reflection/methods");
}

#[test]
fn control_flow_loops() {
    support::check_pass("control-flow/loops");
}

#[test]
fn iteration_protocols() {
    support::check_pass("iteration/protocols");
}

#[test]
fn classes_implementations() {
    support::check_pass("classes/implementations");
}

#[test]
fn classes_traits() {
    support::check_pass("classes/traits");
}
