# P09 — Capture timing and one-send coherence

**Status:** NOT RUN. The first production runtime capture-generation seam is authored in `telos-core/src/vm/send.rs` / `dispatch.rs`; immutable world snapshots and runtime trace hooks remain pending. Offline trace checker is authored and unrun.

## Why this matters

An immutable table is insufficient if a helper reads a newer global pointer halfway through resolution. Conversely, capturing before operand evaluation misses an update performed by an argument expression. Both defects can preserve result types and evade ordinary output assertions.

The design authority is `TD-WORLD-CAPTURE-AFTER-ARGS` and `TD-WORLD-NO-RECAPTURE` in `docs/buildwork/arch/typed-dispatch/dispatch-worlds-and-runtime.md`. This is the target design, not an assertion of current implementation.

## Current production seam

The VM now has an explicit `DispatchWorldCapture` taken only after an invocation
stack window has already been shaped. For shared dynamic selector dispatch,
ordinary lookup, rest fallback, and dNU forwarding consume the same captured
generation. The bytecode `Invoke` path likewise captures once before the inline
cache probe; cache-hit validation, cache refill after exact lookup, rest refill,
and terminal-miss forwarding are tied to that same generation.

The current token is intentionally only the existing monotonic
`world_version` cache-invalidation generation. Method dictionaries are still
mutable live structures, so this is **not** the paper's immutable
`DispatchWorld` implementation and does not permit old captured sends to
continue through an independently retained historical table. It establishes a
production boundary and fail-closed mixed-generation check that the immutable
world handle can later replace.

The source also authors a focused control that captures a generation, mutates
`world_version`, and requires the stale token to be rejected. It has not been
executed in this continuation.

## Deterministic schedules

Use barriers rather than sleeps. Publish after each of: receiver evaluation, first argument evaluation, final argument evaluation, capture, lookup, conditional filtering, generic fixing, arm selection, binding, and body entry. Log receiver/argument evaluation counts and side-effect order. Every operand must be evaluated once; arguments remain left to right. Updates before capture affect the outer send; updates after capture do not affect its resolution. A nested language send captures afresh.

Repeat for ordinary exact selector calls, module functions, `super`, rest fallback, trait/existential witnesses, dynamic inference, and dNU lookup. Preserve the distinction between selector absence and an existing route with no admitting arm. A route miss must not be reclassified as dNU merely to find a successful target. Separate nested forwarding/proceed sends from helpers participating in the original send.

## Controls and oracle

Give old/new tables different arm ordinals and different bodies while keeping both internally valid. This catches accidental reuse of an ordinal under another world's table. Mutate a test implementation to recapture once; the probe must detect it. Mutate capture timing to before arguments; an argument that publishes must detect it. A no-publication run controls ordinary dispatch behavior.

[runtime/trace_oracle.py](runtime/trace_oracle.py) checks explicit phase identities for serialized traces, using the command in P08. It does not check operand side effects; attach the ordered operand event log and compare it independently with the source evaluation order. Do not let instrumentation re-run dispatch to discover a selected target.

## Acceptance and interpretation

PASS requires every phase of a send to use one retained world, capture to observe the world current immediately after operand evaluation, and nested sends to have their own boundaries. Save one complete trace for every schedule/path plus the negative-control failure trace. Missing event coverage is UNAVAILABLE. A run with publication but no executed target send is not evidence.

This is per-send resolution coherence, not transaction isolation and not a claim that the entire method body executes in one world. P10 covers concurrent linearization; P17 covers reference lifetime.
