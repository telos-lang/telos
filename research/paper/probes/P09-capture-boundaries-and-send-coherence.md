# P09 — Capture timing and one-send coherence

**Status:** NOT RUN; runtime hooks pending. Offline trace checker authored, unrun.

## Why this matters

An immutable table is insufficient if a helper reads a newer global pointer halfway through resolution. Conversely, capturing before operand evaluation misses an update performed by an argument expression. Both defects can preserve result types and evade ordinary output assertions.

The design authority is `TD-WORLD-CAPTURE-AFTER-ARGS` and `TD-WORLD-NO-RECAPTURE` in `docs/buildwork/arch/typed-dispatch/dispatch-worlds-and-runtime.md`. This is the target design, not an assertion of current implementation.

## Deterministic schedules

Use barriers rather than sleeps. Publish after each of: receiver evaluation, first argument evaluation, final argument evaluation, capture, lookup, conditional filtering, generic fixing, arm selection, binding, and body entry. Log receiver/argument evaluation counts and side-effect order. Every operand must be evaluated once; arguments remain left to right. Updates before capture affect the outer send; updates after capture do not affect its resolution. A nested language send captures afresh.

Repeat for ordinary exact selector calls, module functions, `super`, rest fallback, trait/existential witnesses, dynamic inference, and dNU lookup. Preserve the distinction between selector absence and an existing route with no admitting arm. A route miss must not be reclassified as dNU merely to find a successful target. Separate nested forwarding/proceed sends from helpers participating in the original send.

## Controls and oracle

Give old/new tables different arm ordinals and different bodies while keeping both internally valid. This catches accidental reuse of an ordinal under another world's table. Mutate a test implementation to recapture once; the probe must detect it. Mutate capture timing to before arguments; an argument that publishes must detect it. A no-publication run controls ordinary dispatch behavior.

[runtime/trace_oracle.py](runtime/trace_oracle.py) checks explicit phase identities for serialized traces, using the command in P08. It does not check operand side effects; attach the ordered operand event log and compare it independently with the source evaluation order. Do not let instrumentation re-run dispatch to discover a selected target.

## Acceptance and interpretation

PASS requires every phase of a send to use one retained world, capture to observe the world current immediately after operand evaluation, and nested sends to have their own boundaries. Save one complete trace for every schedule/path plus the negative-control failure trace. Missing event coverage is UNAVAILABLE. A run with publication but no executed target send is not evidence.

This is per-send resolution coherence, not transaction isolation and not a claim that the entire method body executes in one world. P10 covers concurrent linearization; P17 covers reference lifetime.
