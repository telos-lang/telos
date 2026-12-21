# Instantiated arm argument contracts — 2026-11-30

Worktree: `const-data`, branch `feat/const-data`, baseline HEAD `2a52ffec1` plus pre-existing dirty changes. No checkpoint is certified by this receipt.

## Implementation

- `telos-core/src/typing/arm_contract.rs`: internal physical argument contract built from canonical callable metadata and a fixed runtime type environment. Fixed positional, labeled and assigned roles are consumed before rest capture. Complete and split rest lanes support element and whole-lane contracts. Descriptor admission uses exact type relations; runtime admission uses membership, including actual Pack membership for whole-lane captures. No guest-visible reflection descriptor is needed to select an arm.
- `telos-core/src/primitive/route_reflection.rs`: shared binder environment construction; descriptor resolution selects on instantiated contracts before materializing the selected signature; checked exact DynamicMethod activation uses the same value admission, preserving its acquisition scope and receiver/access checks.
- `telos-core/src/vm/interception.rs`: checked rest calls use the canonical physical contract; non-attribute generic multi-arm checked selection has an instantiated admission path before arm choice. Existing monomorphic nominal selection and attribute-forwarding selection are not migrated.
- `telos-core/src/primitive/message.rs`: regression exercises valid complete/split element rest calls and rejects an incorrect value independently in each of five physical slots.

## Evidence

Evidence directory: `../evidence/run-2026-11-30-kernel/`.

- `core-check.log`: `cargo check -p telos-core --test core` passed after module extraction.
- `message.log`: `cargo test -p telos-core --lib primitive::message::tests -- --test-threads=1` passed 3/3 before module extraction (including new rest matrix, fixed G resend/exact invocation, and existing nominal route parity). Isolated Universe artifact/state under `/tmp/telos-dispatch-kernel-20261130.telosc` and `/tmp/telos-dispatch-kernel-state`; no shared artifact deliberately replaced.

- `reflection.log`: `cargo test -p telos-core --test core reflection_conformance:: -- --test-threads=1` passed 9/9 after extraction. The earlier incorrect filter matched zero tests and is not counted.
- `interception-rest.log`: focused `language::typed_interception::checked_rest_backed_send_reports_the_exact_caller_selector` passed 1/1 after extraction.

- `message-final.log`: same Message suite rerun after extraction, passed 3/3. Final focused total: 13 tests passed (9 reflection, 3 Message, 1 interception).

## Open obligations

- K01: argument-side contract exists; canonical complete arm identity/holder/receiver/result and evidence environment model remains incomplete.
- K02: whole-lane, setter and fixed-label-after-rest regressions are still needed. Generic inference and legacy site projections still use the old template collector; missing generic metadata and unpublished slots need explicit policy (checked runtime path currently retains legacy tolerance for unpublished slots). No full physical mapping parity claim.
- K03: checked generic multi-arm runtime selection exists, but source formation and direct-send parity are not yet verified. Ordinary monomorphic and attribute-forwarding selection remain on their earlier paths. Do not infer source support from the new runtime consumer.
- K04: complete holder/conformance environment transport is outstanding; no authority is added by this patch.
- K05: structured boundary errors and unified result checks remain outstanding. Fixed-G Family gateway, broader callable corpus, artifact parity and performance/GC measurements not certified.

Implementation was left uncommitted to preserve concurrent edits. No specification change or additional public API introduced.
