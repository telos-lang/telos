# Implementation sequence

**Design ratified. Implementation in progress.** [DIAG001.C1.P2](../../../../implementation/DIAG001-result-error-surface/C1-result-errors/CHECKPOINT.md) owns execution. [D1–D11](decisions.md#ratification-register) govern the change. The user approved extending native registration and portable anchors for trait defaults. T2 must bind the canonical declaration and exact selector, check both on load and reject substitution of a class primitive. The [reference source](source/README.md) remains a separate check. The user also approved a portable existential type node for aliases. Preserve the exact trait application and fixed associated bindings without conferring witness authority.

Use the [task lifecycle](../../../tasks/README.md) and [implementation convention](../../../../agents/implementation-record-lifecycle-convention.md) when authorized to commission work. Link each work unit to its owning ticket and checkpoint. At start record the actual revision, baseline, accepted decisions and scope. Update the shared checkpoint on a durable decision, interface change, completed gate, consultation or deferred failure. On completion record implementation and verification separately and write the numbered walkthrough and next handoff. Keep design history here. The plan creates no ticket or release claim.

## Dependency order

| Work unit | Needs | Exit gate | Can be held separately? |
|---|---|---|---|
| T1. Baseline and specification changes | [Decision register](decisions.md) | G1 | Required before any public change |
| T2. Trait, bootstrap and one structured raise | T1 | G2 | Private proof only until T3–T4 agree |
| T3. Typed handlers, capture and cleanup | T2 | G3 | Same public cutover as T2 |
| T4. Result, Option, Function and asynchronous bridges | T2–T3 | G4 | Existing callers of `unwrap` must move with its change |
| T5. Error recipes, generated witnesses and editor facts | T1–T2 | G5 | Handwritten implementations keep T3–T4 independent of recipe generation |
| T6. Application reports, sinks and tools | T3–T5 | G6 | Test against handwritten values before enabling templates |
| T7. Universe families and native producers | T2–T6 | G7 per family | Separate family waves, each with a matching source and image |
| T8. Postfix `?` and checked conversion | T4–T5 | G8 | Can be deferred without holding handwritten result handling or retiring the root |
| T9. Compatibility removal and publication | T7, plus G8 only if shipping it | G9 | Final release decision |

T2–T4 form a coordinated change to the public ABI. Intermediate private states are allowed. Keep the previous coherent toolchain usable until the replacement passes its gates. T4 may move unrelated families to temporary witnessed classes with their existing identities. It must already move the root, extraction and bridge APIs to the new contract. Implement artifact projection, negative tests and source indexing alongside every unit that changes a canonical product. A later sweep cannot recover lost identity.

## T1. Baseline and specification changes

- Carry the dated [D1–D11 rulings](decisions.md#ratification-register) into the owning execution record. Map each change to its current specification, retained design and required amendments. Include class-only catch restrictions, exact-case targets, `AnyError` upcast/opening, the primitive floor, displacement, capture timing, extraction and public Result compatibility. Preserve the existing [final-member rules](../../../../spec/lang/objects/final-members.md). Reopen a ruling only if new evidence requires an amendment.
- Refresh [source inventory](inventory.md). Trace one existing narrow class catch, one structured raise and one returned failure through source, compiled and host APIs. Capture the real trial names, selected counts and command outputs. Check whether the image matches the working tree. Treat stale artifacts as a separate baseline.
- Establish a paired provider/consumer fixture, plus a minimal class-only adapter project. Include no-error code that defines an unrelated `error` attribute and `raise()` method. Keep these controls throughout.
- Establish unmodified negative controls for the selector-native mismatch, UTF-8 offset, generic unwrap, cleanup override, frozen contract modes and secret handling. Record a failing baseline as a failure.

**G1.** Each breaking change has a recorded baseline, intended behavior, governing decision ID and named specification owner. The first discriminating tests run on the prior supported image or have a precise baseline blocker. The decision register alone cannot satisfy G1.

## T2. Prove one structured error from source to runtime

1. In [native metadata](../../../../../telos-native-meta/src/universe.rs), [semantic core surface](../../../../../telos-semantic/src/core_surface/), [prelude](../../../../../telos-semantic/src/prelude.rs), [core classes](../../../../../telos-core/src/universe/core_classes.rs), [bootstrap](../../../../../telos-core/src/vm/bootstrap.rs) and [invariants](../../../../../telos-core/src/universe/invariants.rs), separate the old native class key from the new declaration of the trait. Publish the canonical trait and alias once. A temporary `ErrorObject` must have its own identity and layout.
2. Check bootstrap ordering for `Display → TextWriter/StringBuilder`, `Error → Display/Option/AnyError`, `Result → UnwrapError`, console formatters importing Result and error-bearing collections. Link nominal headers before checking witness bodies. Keep the minimal root independent of report and IO modules. Do not require constructing an Error to diagnose failed Universe bootstrap. If the dependency cycle cannot be broken by normal declaration staging or moving leaf implementations, stop for a module-owner decision.
3. Establish the [trait contract](declarations.md) with handwritten evidence on `TypeError`, a leaf product and the transitional class root. Make all remaining guest subclasses explicit conformers before publishing this ABI. Prove a group extension, a generic wrapper, an existential opening and rejection of an unrelated method. Keep current `Result::Error` registration and data shape.
4. In [statement checking](../../../../../telos-semantic/src/checker/statement.rs), [expression checking](../../../../../telos-semantic/src/checker/expression.rs), [flow](../../../../../telos-semantic/src/checker/flow/graph.rs) and [operational artifacts](../../../../../telos-semantic/src/artifact/operational.rs), attach the same evidence to a throw and a send resolving to the final slot. Retain the operand type, witness or dynamic boundary plan, exposed route, mediation requirements, use range and bottom result. Preserve [proxy and capability rules](../../../../spec/lang/dispatch/proxies.md). An unrelated send keeps its own resolution and return type.
5. [Compiler lowering](../../../../../telos-core/src/compiler/lib/mod.rs) consumes that evidence. Bind directly only when the receiver representation and dispatch world prove that the same native route would run. Preserve interception for mediated receivers. Replace literal-only authority once semantic rejection is live. [Native raise](../../../../../telos-core/src/primitive/error.rs) and [structured constructors](../../../../../telos-core/src/vm/adt.rs) enter one guest transfer path. Preserve existing result, stack and safepoint discipline. Never invoke a guest getter during the transfer.

**G2.** Deliver a single `TypeError` through the existing root catch and verify its exact reified type and fields before and after packing. Throw and send agree on payload and reachability, with a distinct site for each written operation. A mediated receiver preserves its exposed route. Omitted or returning routes cannot authorize an Error raise. A legacy class works with explicit evidence, a fake method cannot be thrown, and a fatal fault bypasses the controls. Compare cold and source-denied runs. T3 adds exact-target handlers, the second parameter, cleanup provenance and richer matching.

**Approved T2 amendment, 2027-01-01.** A forwarding capability may
retain the compiler-checked final route exposed at its creating site.
Carry that route through portable validation and normal interception for
both `throw e` and `e.raise()`. Call the target only through the interceptor's
ordinary delivery. Do not copy nominal Error conformance to a proxy.
A hidden selector, returning projection or coincident name grants no route.

## T3. Extend the existing control machinery

- [Parser](../../../../../telos-ast/src/parser.rs) should retain the original target, optional second name, clause origins and source ranges until checked. Keep the eager nested callback semantics. A dedicated source node or origin-preserving expansion is a mechanical choice if diagnostics, return targets and ordinary sends remain equivalent. Reject a trailing handler after catch-all with an explicit nesting migration.
- Resolve proper target types and exact selector shapes in semantic analysis. Preserve generic substitutions, access and handler join facts. [Membership](../../../../../telos-core/src/typing/membership.rs) owns the proof and runtime test. Verify the actual admissible representation for group existentials and type values. Do not invent a new subtype lattice or admit arbitrary class values because the old primitive did.
- In [Closure primitives](../../../../../telos-core/src/primitive/block.rs) and [control](../../../../../telos-core/src/vm/control.rs) carry a verified target, handler arity and saved occurrence across OnBody, OnMatch, OnHandler and EnsureCleanup. Normalize guest failures once. Unwind to the callback floor before invoking user code. Preserve ownership of a private decline. Propagate a non-match unmodified.
- Replace repeated native wrapping in OnBody, [fiber capture](../../../../../telos-core/src/vm/dispatch.rs) and [numeric conversion](../../../../../telos-core/src/vm/api.rs) with a single classification contract. First retain enough producer data to distinguish the failure. A transitional guest adapter is allowed only for classified guest conditions. No generic conversion of terminal outcomes.
- Track all retained values and witnesses in [GC roots](../../../../../telos-core/src/vm/gc.rs), including suspended activations, displacement, rethrow, failed guards and async handoff. Qualify cleanup-before-catch capture and native/fiber provenance before turning on `Raised` access.

**G3.** The [transfer matrix](handling.md#cleanup-is-an-exit-rule) passes with handler misses, nested rethrows, suspension and forced collection. The original body failure is independently inspectable when cleanup wins. No trace field is stored on the immutable error.

## T4. Correct extraction and preserve application boundaries

Add `get()` and migrate callers that intentionally propagate the payload before changing the [Result](../../../../../packages/universe/src/result.telos) and [Option](../../../../../packages/universe/src/option.telos) getters. Add all three UnwrapError cases. Verify typed success for [Function](../../../../../packages/universe/src/callable/function.telos) and delegate directly through the existing handler protocol. Carry an occurrence through [fibers](../../../../../telos-core/src/primitive/fiber.rs), [futures](../../../../../packages/universe/src/concurrency/future.telos) and [completion sources](../../../../../packages/universe/src/concurrency/completion_source.telos) when one exists. Avoid storing a second independently writable terminal status.

**Approved T0249 amendment, 2027-01-01.** Generic conditional calls
may use the existing witness of a packed receiver for its own exact
trait. Carry the requirement to the point of use so success needs no
failure value. Do not introduce a new conformance source, a second get
or a selector exception. At method entry retain the checked extraction
helper identity and caller range for diagnostics. Preserve the original
raise site, bounded traces and fallback when no caller range is available.
The same-named user method remains an ordinary method.

**G4.** The same payload has distinct, intentional observations through `get()`, `unwrap`, `attempt` and `attemptRaised`. Unconstrained failures still compile and round-trip. Async success, rejection, callback failure and suspension all preserve their original channel. The adapter can now run real class and data clients together.

## T5. Generate ordinary evidence and tooling metadata

Use [attribute analysis](../../../../../telos-semantic/src/attribute_analysis.rs), [staging](../../../../../telos-semantic/src/attribute_staging.rs) and [publication](../../../../../telos-semantic/src/attribute_publication.rs). [CLI derivation](../../../../../telos-semantic/src/cli_derive_plan.rs) is a useful example of canonical identity and case traversal. It is not an error implementation to fork.

| Product or operation | Required information | Consumer |
|---|---|---|
| Resolved recipe | Canonical attribute identity, owner declaration and optional exact VariantId, component coordinates, generic substitutions, visible literals, source spans and formatter obligations | Witness generation, diagnostics, editor, public code index |
| Error evidence | Ordinary Error and Display impl IDs and slots, chosen defaults, explicitly provided methods, optional conversion heads and group projection | Checking, dispatch, lowering, reflection |
| Raise and handler use | Callable/slot identity, witness or runtime boundary, test evidence, binder types, transfer target and ranges | Compiler, VM, flow and source maps |
| Reporting projection | Trusted scalar/literal segments, forwarding or contextual policy, disclosure flags, code owner, optional static hint and safe fallback | Report layout, uncaught rendering and tools |

Resolve the actual imported attribute before choosing template analysis. Today `parse_attribute` retains `call` for a member path but constructs `AttrKind::User(name)` for a bare user attribute. Preserve the delimiter span for the root form if distinguishing `@error` from `@error()`. Do not infer that distinction from the number of arguments. Bind holes against the case product after layout is known and before dependent bodies rely on its witnesses. Reuse `validate_interpolation_format_spec` and [console rules](../../../../../telos-semantic/src/console_intrinsic.rs), factoring a shared typed operation if needed. Preserve ordinary static checking for all unrelated attributes. Prove which case-level ownership data the live pipeline actually publishes. Extend that owner if case identities would otherwise be lost.

Validate the whole sum, coherence, reserved selectors, code uniqueness and visibility before committing a single declaration transaction. Failure publishes neither partial witnesses nor partially indexed codes. Lower the checked bodies through [attribute plans](../../../../../telos-core/src/compiler/attribute_plan.rs) and ordinary [semantic lowering](../../../../../telos-core/src/modules/semantic_lowering.rs). No guest macro runs at delivery. [Occurrence indexing](../../../../../telos-semantic/src/source_index/occurrence.rs) records bound references inside holes and field symbols.

**T0254 amendment, approved 2027-01-01.** For direct, generic and erased calls, keep the implementation's substitutions and prerequisites on its selected methods. A trait default consumes its own checked header and Self requirements. An implementation's prerequisite index grants no slot in that layout. Collect runtime type roots from the same checked evidence. Apply this rule equally to authored and synthesized methods.

**G5.** A manually implemented and a generated type with the same declared API behave equivalently. Each non-propagation example has exact semantic targets. Use handwritten `mapErr` in G5 when G8 is deferred. Reserve generated conversions and postfix cases for G8. Cold, incremental and artifact projections agree after edits to a single field, template, cause, import or witness. Generated methods cannot bypass normal coherence or visibility.

## T6. Produce one diagnostic per chosen sink

Connect [report API and language assistance](reporting.md) through [console execution](../../../../../telos-core/src/vm/console_intrinsic.rs), [pretty printing](../../../../../telos-core/src/value/pretty.rs), [suggestions](../../../../../telos-core/src/diagnostics/suggest.rs), [tracebacks](../../../../../telos-core/src/diagnostics/traceback.rs), [CLI](../../../../../telos-cli/src/dev.rs) and [Archon](../../../../../archon/src/cli.rs). Reconcile explicit guest formatting and non-reentrant host snapshots before deprecating the legacy renderer. Connect LSP presentation and TelosDoc to the checked snapshot. Keep compiler diagnostics separate from guest error types.

**G6.** Compare exact stdout, stderr, String, custom writer, redirected VM and JSON events. Include context, selector help, color modes, cycles, a failing formatter, redacted data and absent provider source. Editor navigation and fixes must survive an incremental recheck.

## T7. Migrate families in waves

| Order | Coherent unit | Highest-risk gate |
|---|---|---|
| 1 | Five existing structured errors, scalar/UTF-8 parsing and selector syntax/formation | Proper return channel, [real byte offsets through both callers](end-to-end.md), original type descriptors, acquisition privacy |
| 2 | Arguments, intervals, indexing, collection conflicts, tuple accesses and strict zip | Exact-case and group catch sets. [Tuple primitives](../../../../../telos-core/src/primitive/tuple.rs), [bijections](../../../../../telos-core/src/primitive/bijection.rs), [mutable keys](../../../../../telos-core/src/primitive/mod.rs) and [loop lowering](../../../../../telos-core/src/compiler/lib/loops.rs) use the same structured producers |
| 3 | [Compiler-generated contracts](../../../../../telos-core/src/compiler/attributes.rs), assertions, testing protocol and attribute rejection | Preserve contract modes, assertion detail and checked registration |
| 4 | Numeric, time, randomness, managed limits and remaining Dynamic-only boundaries | Preserve normalized sites and operation identity. Keep hard terminations out of the guest path |
| 5 | Native message misses, fiber and future errors, resources and stream failures | Trace across fibers, cleanup before catch, partial writes and old class-key removal |
| 6 | Remaining package consumers, legacy constructors, broad annotations, imports, examples and old kind access | No unresolved root reference or unintended widening. Every [migration row](migration.md) has evidence |

**G7.** Require producer, typed catch or Result observation, fallback/miss, host output and source-free parity for each family. A change that fails a family gate does not justify changing the test's expected semantic result. Defer a rename while retaining the immutable product if catch equivalence cannot be proven.

## T8. Postfix propagation and checked conversion

Implement `FromError` coherence and explicit conversion calls before parser sugar. Require ordinary conformance evidence across modules and applied generic destinations. Then add the postfix form, its exact token boundary, return target, flow join, diagnostics and lowering. Lower to one evaluation and an existing ordinary return. No new VM transfer reason is needed. D8 settles the semantics. Enable the syntax and generated conversions only with G8 evidence. Keep manual mapping and examples without `?` available for earlier releases.

**G8.** Compare each short form with its [explicit expansion](handling.md#propagation-without-unwinding). Include distinct side effects, a nested closure, cleanup, a converted failure and compile-time negatives. No trace capture or exception on the ordinary propagation path.

## T9. Version and retire

For each earlier step apply the [artifact contract](../../../../spec/compiler/telosc.md). The [wire owner](../../../../../telos-compiler-artifact/src/), [semantic import and export](../../../../../telos-semantic/src/artifact/), [executable materializer](../../../../../telos-core/src/artifact/semantic_materialize.rs) and [package loader](../../../../../telos-core/src/modules/package_artifact.rs) must agree. Reuse existing portable products. Add a versioned field or section only for genuinely missing information. Bump affected schema, capability and native-catalog versions by their current owners' rules. Do not hard-code the reviewed version as the next one.

Serialize stable declaration, variant, requirement, callable and component identities, applied types, recipe data, source maps and visibility needed by the consumer. Reject missing owners, mismatched witnesses, impossible selector shapes, bad ranges, excessive segment counts and malformed references before publication. Never serialize live errors, heap references, controls, traces, unresolved inference variables or frame tokens. Validate and remap each referenced identity. A consumer must not reparse provider source to recover semantics.

Fingerprint a change to public code, help or message text wherever it affects executable presentation, downstream documentation or a retained inline body. Preserve unrelated type and proof products when the witness shape is unchanged. A field type, cause selection, conversion, visibility or group change must invalidate dependent typing and lowering. Recheck cold equality and negative diagnostics after removing and restoring evidence.

**G9.** Apply the [retirement conditions](migration.md#retiring-the-class-root) and [verification matrix](verification.md). Publish the approved language changes in the owning specifications, explicit divergences in the implementation record and a versioned migration guide for package authors. Update architecture claims only with completed receipts. A failed strict image or stale-client check blocks removal. Roll back the compatible release pair together.

## Implementation latitude and stop conditions

**Fixed by D1–D11.** Preserve semantic authority, catch sets, the distinction between value and occurrence, one unwinding path, trace lifetime, channel behavior and visibility. Publish complete declarations atomically. Keep host faults outside guest handling.

**Mechanically flexible** are helper names, exact module splits, internal encoding, method decomposition and how the parser retains origins when behavior stays equivalent.

**Verify first** are native trait-slot support, existential opening, exact-case testability, multiple applied conversion witnesses, class inherited surfaces, module linking order, current schema versions, terminal source access and the current package clients.

Stop the affected slice for a new ownership rule, a changed catch set, a second witness/identity authority, unrooted transfers, unknown terminal behavior, an ambiguous protected disclosure, a change in an approved oracle or a failed serious semantic correction. Use the [consultation protocol](../../../../agents/shared-consultation-escalation-protocol.md) with the exact invariant, failing fixture, producer, scoped diff, observed path, prediction and requested decision. Record the answer and amend the owning plan before resuming. Routine spelling drift stays local.
