# Guest error cutover

[DIAG001.C1.P2](CHECKPOINT.md) implements the [2026-12-30 rulings](../../../workflow/plans/universe/errors/decisions.md#ratification-register).
The [diagnostic index](../../../spec/lang/diagnostic/README.md) identifies the
current owners. The targets below govern private development. The owners
publish each change with the corresponding implementation and evidence.

| Ruling and owner | Current behavior and client change | Discriminator before publication |
|---|---|---|
| D1 • [Guest raises](../../../spec/lang/diagnostic/error-model.md), [final members](../../../spec/lang/objects/final-members.md), [proxies](../../../spec/lang/dispatch/proxies.md) | Class Error supplies a Dynamic raise. Require Display and explicit Error evidence for the final native Never route. A proxy keeps its exposed route and interception. Native registration needs a trait default distinct from the transitional class. | G2 checks a fake returning method, hidden route, forwarding count, Dynamic failure and a fatal exit. |
| D2 • [Result](../../../spec/lang/diagnostic/result.md) | Keep unconstrained E, Ok and Result::Error. Keep the existing unqualified Err alias wherever available. The retained proposal to rename the case is superseded. | G1 and G4 return a String failure with an Error import. Inspect both case identities after loading. |
| D3 • [Result](../../../spec/lang/diagnostic/result.md) and [callables](../../../spec/lang/callables/INDEX.md) | Current unwrap sends raise to E. Move propagation callers to constrained get(). Wrong-case getters and expect methods wrap the original payload and note. Option wraps absence. Offer value-only attempt and occurrence-preserving attemptRaised. Warn on discarded outcomes including cleanup except explicit discard. | G4 compares string unwrap, rejected string get(), witnessed get(), both wrong cases, nested results and ignored close. |
| D4 • [Products and sum cases](../../../spec/lang/product/README.md) and [attributes](../../../spec/arch/README.md) | Resolve the imported recipe by identity and bind fields to exact product or case components. Generate all witnesses together. Only explicit convert requests a conversion. | G5 checks a shadow attribute, missing case, invalid specifier and rename after a field edit. G8 owns conversion overlap. |
| D5 • [Error model](../../../spec/lang/diagnostic/error-model.md) | Replace mutable causal storage with one optional AnyError cause. Forwarding keeps the inner value and elides duplicate display. | G5 and G6 check lookup across a forwarder, cyclic causes and one printed line. |
| D6 • [Catch syntax](../../../decisions/accepted/0027-error-handling-surface-syntax.md) and [membership](../../../spec/lang/typing/type-tests.md) | Replace class-only targets with checked proper types including exact selector-shaped cases. Admit an optional Raised binder. Keep nested callbacks. Migrate repeated or interleaved catch-alls to explicit nesting. | G3 checks unrelated handlers, wrong applied types, repeated catch-all, rethrow, one cleanup and fatal bypass. |
| D7 • [Origin and displacement](../../../decisions/accepted/0062-errors-carry-structure-and-cheap-origin.md) and [primitive floor](../../../decisions/accepted/0017-freeze-vm-blessed-primitive-floor.md) | Move displacement from mutable value slots to Raised. Admit read-only occurrence operations. Capture before destructive unwind, including cleanup first. Rethrow preserves the occurrence. A plain returned failure captures nothing. | G3 and G4 compare two sites, double cleanup failure, forced GC, suspension and rejected versus thrown futures. |
| D8 • [Closures](../../../spec/lang/callables/closures.md) and [Result](../../../spec/lang/diagnostic/result.md) | Leave postfix propagation disabled until G8. Then evaluate once, return from the nearest real callable and select at most one checked conversion. Existing optional operators keep their meaning. | G8 compares explicit mapErr with counters and rejects a second conversion hop or an Option operand. |
| D9 • [Classes](../../../spec/lang/objects/classes.md) and [native root](../../../decisions/accepted/0031-amend-floor-admit-error-root.md) | Isolate the old layout under ErrorObject. BaseError supplies read-only details. Plugin subclasses declare witnesses separately. | G2 tests the legacy adapter and an unwitnessed subclass. G9 rejects stale class-key images. |
| D10 • [Printing](../../../spec/lang/printing/console-printing.md) and [formatting](../../../spec/lang/printing/formatting-traits.md) | Give Report an ordinary witness. Catch its own type. Search causes explicitly. Only a selected sink or an uncaught host boundary renders a diagnostic. | G6 captures both streams, writer failure, JSON and redaction. Handled errors have no host output. |
| D11 • [Exception families](../../../spec/lang/diagnostic/runtime-exceptions.md), [text](../../../spec/universe/text.md) and [I/O](../../../spec/universe/io.md) | Migrate class clients and native producers by family. Preserve channels, payload coordinates and the old narrow catch sets. Keep separate products when case equivalence is unproved. | G7 uses the [producer ledger](../../../workflow/plans/universe/errors/migration.md), byte prefix 2, malformed selectors, duplicate keys, frozen contracts and partial writes. |

The existing [handler primitives](../../../decisions/accepted/0032-amend-floor-admit-block-on-ensure.md)
retain one transfer path. The floor amendment must cover native trait dispatch
and read-only occurrence access. Resource termination, controlled exit, fatal
faults and private operator decline stay outside guest matching.

Keep G2 through G4 private as a unit. The G9 release owner can retire the
class adapter after the [retirement criteria](../../../workflow/plans/universe/errors/migration.md#retiring-the-class-root)
and stale-client checks pass. Roll back both compiler and matching image
together. The [checkpoint](CHECKPOINT.md) records the working pair.
