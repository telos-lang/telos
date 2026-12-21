# Workstream B closure checkpoint (B6–B10) — 2026-12-20

Branch: `candidate/foundational-consolidation-20261216`
Base commit: `cea11f6a1` (`fix(vm): prefer non-materializing subtype check for lazy MetadataTuple receivers (P11) and record B6 receipt`).
Prior commits in stream: `cd1e573a3`, `8495855d8`, `b75adc246`, `cab2a873c`.

## Artifact & environment provenance

- Fresh Universe artifact: `/tmp/tuples-b.fFd0Br/b6-universe.telosc` (state `/tmp/tuples-b.fFd0Br/stateB6`), refreshed with rebuilt `telos-cli` (`telos universe ensure --fresh`, 10.26s).
  SHA-256: `11fa2f2182b01951eb2b93c5711370eaa0559585ae2499fe84aa37cce6c09bcb` (deterministic; unchanged before/after B6 and B10 matrices).
- Unstaged `artifacts/universe.telosc` left untouched (auto-refreshed earlier; matches `b6-universe.telosc` SHA-256). Not staged/committed.
- Pinned backup `/tmp/tuples-b.fFd0Br/final.telosc` untouched (`18c9a77a61961048be6155ad12220e0b2a850637234430e3ae8cf045d7c17a9d`).
- `/System/Volumes/Data` disk space: ~13 GiB free (97% used) after B9 release builds.

## Code changes in B8–B10

- `telos-core/src/vm/send.rs` (in `cea11f6a1`): prefer non-materializing `subtype(receiver_ty, projected_tuple) == Some(true)` before `reflected_value_membership` in `is_tuple_covariant_activation` so lazy `MetadataTuple` receivers do not eagerly reify all elements (P10/P11). Recorded in `STABLE_TUPLES_DECISIONS.md` under `## B8`.
- `telos-core/examples/stable_tuple_bench.rs` (B9): changed `value.count` to `value[#count]` in `mixed(_)` so labeled Tuple lookup uses `Tuple::[_ label: Symbol]` instead of colliding with the sequence `count` method (`Iterate` conformance panic).
- `telos-core/src/heap/mod.rs` (B9): added `#[cfg(feature = "runtime-counters")] pub fn allocation_totals(&self) -> (u64, u64)` returning `(self.counters.total_allocations, self.counters.total_estimated_bytes)`.
- Recorded `## B9` in `STABLE_TUPLES_DECISIONS.md`.

## Qualification receipts

### Passing
- **B6 source-denied Tuple/Range witnesses** (`docs/workflow/plans/language/tuples/qualification/2026-12-19-b6/`): **10/10 PASS**.
- **B8 P10/P11 lazy metadata counters** (`--features runtime-counters`, `/tmp/tuples-b.fFd0Br/b8_counters_fix.log`): **1/1 PASS** (`stable_tuple_g7_tuple_fusion_lazy_metadata_and_virtual_rest_counters`).
- **B8 covariant Tuple regressions** (`/tmp/tuples-b.fFd0Br/b8_covariant_reg.log`): **5/5 PASS** (`stable_tuple_g4_dependent_endpoint_getters`, `stable_tuple_g4_native_at_broad_carrier_identity`, `stable_tuple_g4_native_at_broad_generic_and_bound_routes`, `stable_tuple_g4_native_at_broad_open_receiver`, `stable_tuple_unqualified_static_key_calls_survive_source_free_package`).
- **B9 release timing benchmark** (`docs/workflow/plans/language/tuples/qualification/2026-12-19-b9/timing.log`, release, default features, `n = 20,000`, 6m 03s build, warm rounds 3–9 medians):
  - `ordinary(_)`: Disabled 14.666 ms vs Enabled 14.725 ms (1.004×, +0.40%)
  - `positional(_)`: Disabled 7.313 ms vs Enabled 7.110 ms (0.972×, -2.77%)
  - `mixed(_)`: Disabled 25.247 ms vs Enabled 24.981 ms (0.989×, -1.05%)
  - `rest(_)`: Disabled 16.744 ms vs Enabled 16.743 ms (1.000×, -0.01%)
- **B9 matched release counter benchmark** (`docs/workflow/plans/language/tuples/qualification/2026-12-19-b9/counters.log`, release, `--features runtime-counters`, `n = 1,000`, 9m 04s build; both rounds identical):
  - `ordinary(_)`: 1 alloc / 40 B (Disabled & Enabled)
  - `positional(_)`: 1,000 allocs / 40,000 B (Disabled & Enabled)
  - `mixed(_)`: 1,000 allocs / 40,000 B (Disabled & Enabled)
  - `rest(_)`: 1 alloc / 40 B (Disabled & Enabled)
- **B10 final source-denied Tuple/Range witnesses** (`docs/workflow/plans/language/tuples/qualification/2026-12-20-b10/`, 80.24s against refreshed `b6-universe.telosc`): **10/10 PASS**.
- **Release-gate validator & TDR registry**: `scripts/validate_release_gate.py --check-tdrs --check-schemas` **PASS** (exit 0); `scripts/test_validate_release_gate.py` **12/12 PASS**.

### Failing / assigned out of Workstream B
- `invocation_membership_survives_source_free_package_loading`: **FAIL** (exit 101, `type.application.too_many_arguments` in typed interception). Assigned to **Workstream C**.

### Noted baseline / unexecuted gates
- `cargo fmt --all -- --check`: **1,256 pre-existing diffs** logged in `/tmp/tuples-b.fFd0Br/b10_fmt.log`; left untouched.
- Full workspace CI clippy, Miri (`telos-ast`), VS Code E2E, and broad workspace test suite remain for **A-final** after Workstreams C and D.

## Next actions
- **Workstream C:** Fix `invocation_membership_survives_source_free_package_loading` (`type.application.too_many_arguments`) and complete remaining typed interception work.
- **Workstream D:** Queued after C.
- **A-final:** Requalify all streams together on a fresh canonical Universe and decide on `main` promotion explicitly.
