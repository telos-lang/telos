# Runtime Intrinsics & Reactor — opt.proof.guaranteed-representation-proofs Entry-Domain Soundness, Hostile Matrix, and opt.runtime.safepoint-polling-fast-path Timer Cadence

Date: 2026-12-07
Status: **STRUCTURAL_VERIFIED** (focused correctness and build gates pass; release timing, `portable entry-domain certificate follow-up` portable entry-domain certificate, and workspace-wide `RELEASE_COMPLETE` remain open)
Tickets: `opt.proof.guaranteed-representation-proofs`, `opt.runtime.safepoint-polling-fast-path`, `opt.bytecode.runtime-input-quickening`, `opt.bytecode.predicate-branch-fusion`

## Summary of Changes

1. **opt.proof.guaranteed-representation-proofs entry-domain soundness (P0 remediation)**
   - Updated `Chunk::materialize_runtime_intrinsic_entry_guards` (`telos-core/src/vm/runtime_intrinsic.rs`) to require explicit `entry_domain_evidence: &[Option<RuntimeIntrinsicFastShape>]` matching the site's `Guaranteed(CanonicalDomain)` shape instead of hoisting site-local flow-refined proofs to function entry.
   - Updated all production callers (`telos-core/src/compiler/lib/mod.rs` and `telos-core/src/artifact/materialize.rs`) to pass `&[]` until portable entry-domain certificates exist (`portable entry-domain certificate follow-up`), keeping guarded per-site checks active.
   - Added `Chunk::runtime_intrinsic_entry_guard_count` and `Chunk::runtime_intrinsic_unchecked_site_count` (`telos-core/src/chunk.rs`).
   - Replaced the O(N·K) per-candidate scan in `materialize_runtime_intrinsic_entry_guards` with a single O(N+K) prepass and `HashSet` guard deduplication.
   - Narrowed `opt.proof.guaranteed-representation-proofs` documentation (`docs/workflow/tasks/open/opt.proof.guaranteed-representation-proofs.md`) to reflect the disabled checked-entry slice, the entry-domain invariant, and the fact that `Value::as_raw_char_unchecked` still validates Unicode-scalar legality (`char::from_u32(...).expect(...)`) in release builds.

2. **Hostile source-free `.telosc` matrix & `push_frame` recovery audit**
   - Added `telos-core/tests/core/language/compiler/runtime_intrinsic_entry_domain.rs` covering flow-narrowed `Dynamic` unary intrinsics (`isNaN`, `not`, `isAsciiUppercase`, `numericRelationShape`) in source and source-free `.telosc` execution, plus a source-site invariant test.
   - Added `telos-core/tests/core/modules/entry_domain_hostile_artifact.rs` mutating a compiled `.telosc` container across 9 vectors (forged `Guaranteed` proof on Dynamic slot, swapped shape, swapped operation, altered parameter shape, inserted `SetLocal`, inserted `ReserveScratchLocal`, branch target into sequence, `Closure` opcode, tampered callable selector) and asserting admission rejection or zero materialized entry guards/unchecked sites.
   - Audited all 8 production `VM::push_frame` callers and added `entry_domain_guard_guest_call_unwind_restores_caller_stack_and_frames` (`telos-core/src/vm/runtime_intrinsic.rs`). Recorded escalation finding: `telos-core/src/primitive/fiber.rs:610` parks `caller_ref` (`FiberStatus::BlockedOnChild`) and sets `callee_ref.consumer` before `vm.push_frame(frame)?`, which must be hoisted or rolled back before `portable entry-domain certificate follow-up` re-enables entry guards.

3. **opt.runtime.safepoint-polling-fast-path timer cadence alignment & observability**
   - Removed `ReactorSource::Timer` from `Reactor::has_cadenced_ingress_sources` (`telos-core/src/reactor/mod.rs`), aligned `poll_ingress_safepoint` docs and `docs/workflow/tasks/open/opt.runtime.safepoint-polling-fast-path.md` so timers are serviced at scheduler/idle completion-delivery boundaries (`drain_completions`), and added `timer_only_safepoint_avoids_cadence_and_delivers_at_scheduler_boundary`.
   - Added `rif_entry_guard_checks`, `rif_entry_guard_failures`, and `rif_entry_guard_authorized_sites` counters to `RuntimeIntrinsicCounters` (`telos-core/src/vm/runtime_counters.rs`).
   - Fixed stale `tasks/open/...` links in `docs/workflow/plans/optimization/runtime/intrinsics/README.md`.

## Verification Results

- `RUSTFLAGS='' cargo test -p telos-core --lib --features runtime-counters runtime_intrinsic`: **36 passed, 0 failed**
- `RUSTFLAGS='' cargo test -p telos-core --test core entry_domain`: **4 passed, 0 failed**
- `RUSTFLAGS='' cargo test -p telos-core --lib reactor`: **22 passed, 0 failed**
- `RUSTFLAGS='' cargo test -p telos-core --test core runtime_intrinsic_m6`: **16 passed, 0 failed**
- `RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets`: **passed** (0 errors)
- `RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy -p telos-core --lib --tests`: **0 new warnings** in modified files

### Baseline / Unrelated Failures Observed (Class D)

- `RUSTFLAGS='' cargo test -p telos-core --test language-corpus`: **18 passed, 57 failed** (pre-existing `feat/const-data` baseline failures such as `type.call.argument_mismatch` in `booleans` and `Some(Any)` in `reflection_superclass_walk_to_root`)
- `RUSTFLAGS='' cargo test -p telos-core --test core package_chain`: **44 passed, 5 failed** (4 asserting legacy executable schema 15/17/18/19 vs schema 37; 1 `InvalidSupertypeTemplate`)
- `./target/debug/archon test --toolchain . --manifest-path packages/telogue/Archon.toml --test runtime`: **failed at parse** (`syntax.unrecognized_token` before `#` in `packages/telogue/src/evaluation/term-inspection.telos`)
- `cargo fmt --all -- --check`: pre-existing formatting diffs in unrelated files (`archon`, `telos-semantic`, `telos-type-meta`)

## Pending Gates

- `portable entry-domain certificate follow-up`: portable entry-slot domain certificate and `primitive/fiber.rs` pre-parking `push_frame` fix before re-enabling checked-entry zero-guards.
- `opt.runtime.safepoint-polling-fast-path` / `opt.bytecode.runtime-input-quickening` / `opt.bytecode.predicate-branch-fusion`: release-mode quiescent timing, sparse overlay representation evaluation, and global `drain_completions` batch bound.
- Workspace-wide `cargo test --workspace --all-targets` and remote CI run on the pushed SHA.
