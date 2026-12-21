# Decisions

## User-adopted direction

| ID | Decision |
|---|---|
| W-D01 | Attributes generally lower snake_case; select rate_limit and circuit_breaker as canonical multiword spellings, handles for marker. No indiscriminate global language syntax change. |
| W-D02 | Prefer direct constructors (Spy(target), Spy(on: target)) for meaningful objects, and module functions for transformations (deferring(target)). |
| W-D03 | Weaving is a set of convenient composable operations. No mandatory Weave(...).with(...), Weaver, .transforming or .build in canonical API. |

## Selected planning defaults (reviewable)

| ID | Decision |
|---|---|
| W-D04 | Direct decorator application returns a typed surface, not nominal target and not Dynamic. Target-independent decorators are reusable policies with fresh attachment-local state. |
| W-D05 | weave(target, outer, inner) and compose(outer, inner) mean outer(inner(target)); call entry follows listed order, return unwinds in reverse. Construction necessarily applies inner first. Preserve old builder order in any compatibility adapter. |
| W-D06 | Use explicit opt-in for broad caching/retry, typed quantity configurations, default production clocks with injectable test clocks; do not silently use a no-op sleeper with positive delays. |
| W-D07 | Expose observation/control capabilities and immutable snapshots; hide mutable implementation structures. |
| W-D08 | Functional domains own both declaration and proxy policy adapters. Keep fixtures/bench implementation out of the canonical consumer surface; isolate testkit integration if supported. |
| W-D09 | Properties observe; commands use explicit method calls. Functions/methods lower camelCase, types PascalCase, modules/files snake_case. |
| W-D10 | Preserve explicit low-level extension through Universe Intercept/TransformSend and checked adapters; avoid parallel implementations of policy semantics. |
| W-D11 | Prefer exact Method or Family evidence to Selector-only APIs when type correctness depends on argument/result evidence. |
| W-D12 | Keep attribute application identity/metadata, existing artifact consumers and old API migration separate from new spellings. Preserve compatibility adapters until usage is inventoried and retirement explicitly approved. |

## Not ratified language changes

Generic polymorphic decorator representation, variadic higher-kinded fold, implicit callable invocation, selective result transforms, field-only inspection authority, strict target-free mocks and typed command registration must be proven against current specs and implementation. A failed probe is a blocker, not authority to add ad hoc syntax. No final decision on exact generic signatures, public global style promotion, deprecation window or dependency split.

## Second-pass refinements

- W-D13: Use Decorator<S> with ordinary associated Output as the probe baseline; reject unsupported parameterized associated Output<S> as an assumed language feature.
- W-D14: Metadata Recorder becomes CallRecorder; Recorder<S> denotes tape instrument. Old domain paths retain old semantics during migration. Spy interceptor likewise becomes SpyInterceptor before generic instrument export.
- W-D15: Explicit-S creation is a release gate for ordinary direct wrappers; current Universe proxy source differs from authoritative contract.
- W-D16: Memoization requires nonempty matching rules or explicit all opt-in; retries require selected routes or explicit broad opt-in, positive delay requires real sleeper.
- W-D17: Plain decorator returns only surface; management capability is separate. Detailed default and error contracts in architecture/interfaces.md and policy-contracts.md.
