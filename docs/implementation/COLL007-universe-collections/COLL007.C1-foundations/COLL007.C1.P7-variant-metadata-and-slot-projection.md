# P7 — Variant callable metadata, receiver specialization and slot addressing

Status: partial. Worktree: const-data; branch: feat/const-data.

## Implemented

- Publish synthesized, final payload getter signatures with exact variant ownership,
  declared result contracts and zero parameters. Slot-only components do not
  acquire synthesized getters.
- Bind actual generated and explicit case methods to published metadata by
  stable owner and selector; never synthesize a missing checked contract.
- Retain exact runtime case evidence alongside the enclosing sum application
  when specializing a receiver. Verify variant ownership in the shared
  callable-specialization path instead of treating the enclosing sum as the case.
  Runtime overlay identity, semantic type adaptation, inspection, substitution
  and membership recognize this evidence. Portable artifact capture and
  public descriptor materialization explicitly reject this runtime-only form;
  portable exact-case metadata remains a follow-up, not a certified feature.
- Correct shorthand slot-only product constructor labels: _secret uses secret
  as its public label; _ _secret remains positional; explicit labels remain.
  Existing direct owner access and product getter suppression are preserved.

## Verification so far

- Initial ADT execution: 11/12 pass (P6: 9/12). Both direct getter regressions
  pass; remaining case-method dispatch failure exposed receiver specialization.
- Parser data syntax: 32/32 pass, including new slot addressing test.
- Live-source baseline (P6 CLI binary; current unmodified copied Universe):
  30 diagnostics independent of the storage fixture. Source attribution:
  callable.dispatch: 4 (133,136), tuple: 4 (301,303),
  type.shape: 2 (92), type.type: 20 (46,49,52,55,58,61,66,71,74,79).
  The additional unsaturated-constructor diagnostic in the P6 fixture remains
  unattributed. No semantic checks disabled.
- Focused diff whitespace check passed.

## Remaining gates

TASK-0453: public reflection and portable metadata verification still required.
TASK-0454: decomposition/reflection privacy and full variant slot-only syntax
remain open. Do not infer privacy from suppression of synthesized getters alone.
TASK-0455: nested Option exact specialization remains open.
TASK-0456: live source baseline is not clean; storage fixture cannot be certified.

PersistentVector remains a private-representation source draft, not promoted.
R001/R006/R003, artifact portability and full performance gates remain open.

## Final verification — 2026-12-01

- RUSTFLAGS='' cargo test -p telos-core --test core algebraic_data_execution -- --test-threads=1: 12/12 passed (149.44s).
- RUSTFLAGS='' cargo test -p telos-core --test core variant_getter_metadata_keeps_same_named_case_owners_distinct -- --test-threads=1: 1/1 passed (54.07s).
- RUSTFLAGS='' cargo test -p telos-ast --test integration data_syntax -- --test-threads=1: 32/32 passed.
- Final focused total: 45 distinct passing tests. The initial 11/12 run is superseded, retained as evidence.
- Task registry validates (456 tickets, 225 unique test identities); index current.
- No full workspace, public reflection, portable exact-case or C02 source execution certification.
- No staging or commits; existing concurrent changes and dirty Universe artifact retained.
