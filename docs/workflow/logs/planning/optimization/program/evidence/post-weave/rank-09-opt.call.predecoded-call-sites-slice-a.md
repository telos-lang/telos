# Rank 9 — opt.call.predecoded-call-sites (slice A): Sparse Invoke Site Pool & 4-Byte IP Table

- **Ticket:** `opt.call.predecoded-call-sites (slice A)` (`docs/workflow/plans/optimization/runtime/execution/`)
- **Status:** `IMPLEMENTED / MEASURED_VERIFIED`
- **Measured on:** `feat/const-data` (`7c441349ce+`)

## What Changed
Replaced the dense per-bytecode-offset `caches: Vec<Option<InlineCache>>` and `gcaches: Vec<Option<GlobalInlineCache>>` (48 bytes per bytecode word across all instructions, including `GetLocal`, `Pop`, `Jump`, etc.) in `telos-core/src/chunk.rs` with:
- `cache_site_for_ip: Vec<u32>` (4 bytes/instruction, `u32::MAX` sentinel for non-invoke ops);
- `invoke_sites: Vec<ExecutableInvokeSite>` storing sparse invoke metadata (`site_id`, `span_ip`, `inline_cache`, plus prepared call shape/gateway fields for `opt.call.predecoded-call-sites (slice B)/C/D`);
- `global_caches: Vec<Option<GlobalInlineCache>>` indexed by sparse `GlobalSiteId`.

Updated all chunk constructors, compiler emitters (`compiler/lib/associated.rs`, `compiler/lib/mod.rs`), artifact projection/materialization (`artifact/project.rs`, `artifact/materialize.rs`), and VM dispatch (`vm/dispatch.rs`).

## Verification & Results
- Unit tests: `RUSTFLAGS='' cargo test -p telos-core --lib chunk::tests` -> passed.
- Integration tests: `RUSTFLAGS='' cargo test -p telos-core --test core language::typed_interception` -> 60 passed, 0 failed, 1 ignored.
- Combined Phase 2 release Ecom timings (with `opt.call.predecoded-call-sites (slice B)/C/D` & `opt.runtime.route-plan-publication-prevalidation`):
  - `pricingEnterpriseBatch`: **262.10 ms/iter -> 214.37 ms/iter** (`-18.21%`)
  - `pricingStressBatch`: **2643.83 ms/iter -> 2128.50 ms/iter** (`-19.49%`)
  - `signedFiscalRoundingBatch`: **165.45 ms/iter -> 125.54 ms/iter** (`-24.12%`)
