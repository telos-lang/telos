# M6 — NumberMul forcing-slice acceptance evidence

Status: **correctness and same-binary performance demonstrated; final acceptance open**.

## Measured release control

On Apple Silicon macOS, `RUSTFLAGS='' cargo run --release -p telos-core --example rif_m6_bench` completed with the repository release profile (opt-level 3, fat LTO, one codegen unit, no runtime counters/tracing). The measured implementation contains the changes through `6e4079116` and the subsequent test-only cold/source-free regressions; the working tree also contained existing `expr.rs` formatting changes. The harness compiles once, clones the lowering products, clears only entry-module RIF projections in the control, confirms emitted site counts, and alternates 9 timed samples after 2 warmups per lane. Compilation and VM materialization are excluded. Units are ns per guest loop iteration, not ns per multiplication.

| Workload | RIF median [min,max] | Generic median [min,max] | Generic / RIF |
|---|---:|---:|---:|
| immediate | 826.55 [816.35,977.02] | 1427.15 [1405.91,1569.34] | 1.727x |
| mixed | 2280.15 [2212.02,2604.90] | 2552.06 [2474.11,2674.87] | 1.119x |
| generic addition | 1428.43 [1403.36,1742.17] | 1444.11 [1403.91,1506.87] | 1.011x |

The immediate loop has 42.1% lower elapsed time; mixed is 10.7% lower. Generic addition is a neutral same-binary control. Mixed and generic sample ranges overlap. Concurrent local compilation/test processes existed during this run; repeat under quiescent conditions before publishing a final performance claim. No cross-binary layout effect is isolated by this same-binary experiment. The binary was stripped; the guard and arithmetic lane were identified by instruction sequence and function boundaries (see below). Do not treat previous rank-19 timings as a controlled baseline for this implementation.

## Release assembly inspection (ARM64)

Measured example binary SHA-256: `623810578eb218ed2afa3b9ff0a3ceea39397844057830564bfece86ca1ed2fc`. Obtain the actual measured binary's code using:

```sh
xcrun llvm-objdump -d --start-address=0x1005c0be0 --stop-address=0x1005c0f10 target/release/examples/rif_m6_bench
```

The stripped handler at `0x1005c0be0` is identified from its site/arity/stack checks, paired raw metadata reads, miss IP adjustment, multiplication and cold promotion. Addresses are build-specific. Its common eligibility and arithmetic sequence is:

```asm
1005c0dd0  ldur x11, [x10, #-0x18]   ; lhs.meta
1005c0dd4  ldur x12, [x10, #-0x8]    ; rhs.meta
1005c0dd8  eor  x11, x11, #0x3
1005c0ddc  eor  x12, x12, #0x3
1005c0de0  orr  x11, x12, x11
1005c0de4  tst  x11, #0xffffffffff
1005c0de8  b.eq 0x1005c0e10          ; combined eligibility branch
; miss lane adjusts the frame IP and returns without mutating operands
1005c0e10  ldur x11, [x10, #-0x20]   ; lhs.payload
1005c0e14  ldur x12, [x10, #-0x10]   ; rhs.payload
1005c0e18  mul  x10, x11, x12
1005c0e1c  smulh x13, x11, x12
1005c0e20  cmp  x13, x10, asr #63
1005c0e24  b.ne 0x1005c0e74          ; overflow promotion
```

Seven metadata-load/test/branch instructions and six payload-load/multiply/check/branch instructions; no class projection, heap read, or helper call on the successful immediate arithmetic lane. Result publication uses a 16-byte store into the operand window. Defensive site bounds, operand count and stack length checks precede the guard; the handler also has a 0x120-byte native stack frame and a redundant-looking truncate bounds check. These are real costs, not part of the representation guard itself. Overflow invokes the out-of-line promotion helper; miss only updates the IP. This verifies the representation guard's intended lowering, not that total handler overhead is minimal. A symbol-retaining build would provide more convenient cross-binary attribution but is not the measured binary.

## Verification

- `compiler_runtime_intrinsic_m6`: 6/6, including same-binary differential (small/negative/overflow/LargeInt both positions), cold/hot evaluation once, mixed loop, nested scopes, golden custom arithmetic and ordering fixtures.
- `package_runtime_intrinsic_formal_admission_rejects_hostile_mutations`: pass, including missing/empty/wrong/sibling-only Universe anchor (`03909a8ff`).
- `m6_number_mul_intrinsic_survives_source_free_package_loading`: pass, exactly one portable NumberMul proof and one guarded opcode; source removed, outputs and counters agree (4 attempts, 2 hits, 2 misses/fallbacks, 1 overflow promotion).
- `deferred_miss_clears_stale_world_and_relocates_open_capture`: pass; synthetic VM bytecode verifies current-world lookup after stale lease and actual open capture relocation/write/release/close.
- `vm::runtime_intrinsic` with `runtime-counters`: 6/6 at `ce04f6570`, includes zero actual heap allocations and test-only structural probes on direct hit and representation-miss guard. Positive cold dispatch activates probes. Probe counts are scoped to instrumented entry points; they are not global allocation or whole-program accounting.
- Full `corpus::arithmetic` passed in 173.88 s, including all 33 active fixtures. The final relations fixture now uses a typed `Option<Int>::None`, explicitly imports `SelectorPattern`, constructs `Ellipsis()`, and checks equal/different String contents under the ratified `VALUE-EGAL` law (class-tower.md). The golden change is intentional: String is in the Value stratum, not the allocation-identity Object stratum.
- Exact compiler hot-region assertion passed (`104987b30`): two distinct argument reads, one guarded intrinsic, terminal Return; no preservation stores, scratch reloads, candidate operations or validation. Cold scratch/spill/reload order and back-edge verified.
- Expanded hot integration counter assertion passed (`317680370`): all seven bilateral opcode counters zero across 100 hits; cold positive control unchanged.
- `deferred_miss_exhaustion_and_error_unwind_release_world` passed (`14fb7face`): unsupported exhaustion clears the world before raising; an ordinary candidate error propagates instead of declining and unwind prunes the owner lease, closes the relocated capture and preserves the parent frame/slot/open upvalue. Synthetic operands test VM defensive behavior, not semantic admission.

## Open M6 gates

1. Run counter-free current Archon Ecom pricing/fiscal controls, compare with a provenance-known baseline; isolate cross-binary interpreter layout using no-op/control workloads. Keep benchmark profiles consistent. The existing old Archon binary was preserved locally but has unverified source provenance.
2. M7 work has proceeded by explicit user direction while M6 remains open; no M6 acceptance claim is made until the outstanding performance gates pass.

### Layout-control baseline provenance

A clean detached worktree `../rif-m6-baseline` was created at `e07bb775350311ef362ab4354edbb1d011ca56aa`, immediately before PR C replaces the legacy inline intrinsic opcode/executor with formally admitted resolved sites. It shares the exact Ecom sources, packages, Cargo manifests and lockfile of the current revision (verified `git diff --exit-code`). This is the pre-redesign legacy control, not an intrinsic-free binary. It retains broader legacy Int add/subtract/floor-division/remainder lowering through `eligible_bilateral_int_intrinsic` (the relational entries in that selector are unreachable through the ordinary relational expression lowering); the current forcing slice admits only NumberMul. Thus Ecom differences cannot be attributed to interpreter layout alone. A generic-only workload is necessary, and numeric catalog coverage must be restored or matched before claiming equivalent whole-program optimization. Its separate release target directory prevents accidental replacement of the current executable.

Use identical default release builds and each checkout's own Universe/package artifacts. Preserve baseline and implementation binaries and record SHA-256 and git revision. For the inert layout arm, follow the historical alignment perturbation (`RUSTFLAGS='-C llvm-args=-align-all-functions=5'`) at the same baseline revision; verify equivalent observable results and normalize disassembly before treating it as a layout-only draw. Do not compare timing while either release build or the corpus is running. Measure repeated fiscal/pricing and generic-dispatch runs across all arms in a quiet window; record dispersion and raw output. The prior local Archon executable is retained for inspection but cannot count as a provenance-known previous-good arm without independent provenance.

### Executable benchmark protocol

`benchmarks/vm/rif-layout-control` is a small attribute-driven control package whose body uses 16,385 stateful `Toggle.flip()` sends and no numeric operations or numeric loop control. The matching M6 integration test verifies execution and absence of intrinsic projections. Copy its manifest and source into every arm; do not modify the tracked Ecom sources. `benchmarks/vm/rif-m6-layout.py` (Python 3.11+) records the raw Archon measured windows, stable registration identity, sample order, load, revision and binary/Universe/source digests. Its acceptance mode requires all four arms and refuses contended execution (preflight load <= 0.5, in-run <= 1.5, no active compiler processes). Smoke runs are explicitly not timing evidence.

Prepare each arm's toolchain separately, **after its release build completes**, from its own worktree root. Archon's workspace canonical-Universe build path does not require admitting a stale Universe first:

```sh
mkdir -p .telos/rif-m6-toolchain/artifacts
./target/release/archon build --manifest-path Archon.toml -p universe --offline \
  --target-dir "$PWD/.telos/rif-m6-toolchain/artifacts"
cat > .telos/rif-m6-toolchain/toolchain.toml <<'TOML'
id = "telos-repository"
compatibility = "telos-repository"
universe = "artifacts/universe-0.1.0.telosc"
TOML
```

The runner uses this isolated toolchain instead of the tracked `artifacts/universe.telosc`. A smoke check with the old debug Archon rejected the current tracked Universe with a native-catalog fingerprint mismatch; that binary is not a valid baseline. The above preparation and attribute-driven package admission still require end-to-end verification on the freshly built binaries.

```sh
python3.12 benchmarks/vm/rif-m6-layout.py --smoke \
  --arm rif="$PWD" --arm base="$PWD/../rif-m6-baseline" \
  --output /tmp/rif-m6-smoke.json
# Only after the four prepared arms and a quiet machine are available:
python3.12 benchmarks/vm/rif-m6-layout.py \
  --arm base=/path/to/baseline --arm layout=/path/to/layout-control \
  --arm rif=/path/to/current --arm previous=/path/to/proven-previous \
  --parity-evidence /tmp/rif-m6-parity.json --output /tmp/rif-m6-results.json
```

Acceptance requires human review of the raw paired distributions and exact source/provenance. A successful run is evidence collection, not an automatic M6 acceptance decision.

### Parallel implementation checkpoint

At the implementer's explicit direction, M7 work proceeds while M6 measurement is outstanding. This does not mark the M6 milestone accepted. The measured M6 implementation is preserved at detached `../rif-m6-current` (`b5465f4b6`), with release Archon SHA-256 `38862164a52db9ca400632c876571f8da984c93cb3a65c6bc0e38d86f76c39f6` and matching isolated Universe SHA-256 `9a0031449e9a1dda34cc51710620936ac027b7b0d5230f6cf93fb6b1f240e0fe`. The legacy baseline at `e07bb7753` finished its release build (19m 42s), SHA-256 `b30913b2b9b2b7125fecb684e7e8c9aa0e152b6ad62e54c0c445c91244eaae86`, and its isolated Universe generation succeeded.

The copied M6 binary retains build-time canonical Universe manifest authority: scanning a different checkout's enclosing workspace rejects that checkout's ordinary `universe` manifest. Use its original workload checkout via `--workload-root` while retaining the pinned binary and toolchain from the detached measurement arm. The runner checks that workload/dependency source-tree identities match the binary revision. Both arms' generic parity registration tests passed with this correction. Do not rebuild or overwrite the isolated M6 artifacts with M7 products.

```sh
python3.12 benchmarks/vm/rif-m6-layout.py --smoke \
  --arm rif="$PWD/../rif-m6-current" --workload-root rif="$PWD" \
  --arm base="$PWD/../rif-m6-baseline" \
  --output /tmp/rif-m6-paired-smoke.json
```

M7 arithmetic slice `f4c9f4562` enables guarded exact Int add/subtract arms through shared scalar kernels. The M6 regression set passed 7/7 after expansion; M7 same-binary add/subtract differential passed with exact result/overflow/fallback attribution. The source-free package regression `2ecaa70ce` passed with both portable operation proofs and unchanged outputs after source deletion. The native catalog and tracked Universe were refreshed for the new arms. The multiplication-only M6 example explicitly filters projections to NumberMul so its experimental meaning remains unchanged. Remaining M7 work: relational predicate lanes (retain existing Number signatures, require proven Int operands and explicitly constrain admitted shapes), ordering singleton result proof, and common selected-call projection/emission.

### Paired smoke audit and acceptance disposition

Raw data: [m6-paired-smoke.json](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-paired-smoke.json). Both pinned release binary hashes were rechecked. Both use identical Ecom and package source tree identities and the same isolated Universe content hash; benchmark registration IDs, warmups (3), and measured iteration counts (5) agree. Each cell below is **one window**, not a median distribution. The host load ranged from 6.40 to 7.92, so these are diagnostic only.

| Workload | Legacy baseline (ms/iter) | M6 RIF (ms/iter) | M6 elapsed delta |
|---|---:|---:|---:|
| pricingEnterpriseBatch | 184.149 | 200.946 | +9.12% |
| signedFiscalRoundingBatch | 90.529 | 110.915 | +22.52% |
| genericDispatchControl | 22.785 | 22.982 | +0.86% |

The much larger numeric-workload changes are consistent with removal of the broader legacy intrinsic catalog in the NumberMul forcing slice, but the smoke run does not prove attribution. Do not dismiss the regressions as layout noise or use the neutral generic control as proof of no whole-program regression. The final comparison requires the inert alignment arm, the reconstructed prior optimized revision, repeated low-contention samples, and attribution of any remaining material regression.

Two detached worktrees are prepared: `../rif-m6-layout` at `e07bb775350311ef362ab4354edbb1d011ca56aa` (historical `-C llvm-args=-align-all-functions=5` perturbation) and `../rif-m6-previous` at `c934dd3a5e8125a8a704912125b127fd443c1577` (source revision containing Rank 19 evidence and optimizations). The latter is a reconstructed prior optimized build, not a claim to have recovered the exact historical measured executable (`d925e0c99+` was the original evidence's imprecise label). Source-tree parity checked. Separate release builds and matching Universe generation were initiated sequentially, logs `/tmp/telos-rif-{layout,previous}-{build,universe,provenance}.log`. Neither new binary was available at this checkpoint. Verify actual layout displacement and normalized interpreter disassembly before accepting alignment as inert.

The acceptance runner now also requires the base/layout revision match and checks all 84 Ecom library tests on every arm before timing, as the timed workloads do not assert their numeric results. It stores parity output with raw timing windows. Do not relax the quiet gate just to obtain results.

The pinned baseline and M6 release binaries each passed the full Ecom library suite: 84 passed, 0 failed, 0 skipped, 3 benchmark entries filtered out. Raw output is retained in [baseline parity](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-baseline-ecom-parity.log) and [M6 parity](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-current-ecom-parity.log). These are correctness results, not timing results.

### Independent parity and timing protocol

The previous runner re-ran all parity tests just before its quiet timing preflight, which could elevate load or thermal state and invalidate its own timing window. The revised runner separates `--verify-only` (no timing and no load gate) from the quiet acceptance run. The resulting certificate records exact binary, Universe, toolchain, workload/control source hashes, revisions and checkout paths; timing refuses missing, failed, skipped, duplicated, smoke-only or fingerprint-mismatched parity evidence. Six deterministic protocol tests passed (`python3.12 -m unittest discover -s benchmarks/vm -p 'test_rif_m6_layout.py'`).

From the active `const-data` checkout, after the four builds complete:

```sh
arms=(--arm base="$PWD/../rif-m6-baseline"
      --arm layout="$PWD/../rif-m6-layout"
      --arm rif="$PWD/../rif-m6-current" --workload-root rif="$PWD"
      --arm previous="$PWD/../rif-m6-previous")
python3.12 benchmarks/vm/rif-m6-layout.py "${arms[@]}" \
  --verify-only --output /tmp/rif-m6-parity.json
```

After verifying normalized layout disassembly and returning the host to the specified quiet state, collect the 96 timing windows without re-running the parity suite:

```sh
python3.12 benchmarks/vm/rif-m6-layout.py "${arms[@]}" \
  --parity-evidence /tmp/rif-m6-parity.json \
  --reps 8 --output /tmp/rif-m6-results.json
```

The array syntax above is Bash. The final acceptance review remains manual; the existence of a JSON file does not prove the performance gate passed.

M6 disposition: **OPEN — correctness/structural gates passed; performance gate not certified.** The four-arm comparison is not yet available.

### Stripped-interpreter layout audit checkpoint

The two-arm independent parity certificate completed, and the live provenance check passed: [m6-two-arm-parity.json](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-two-arm-parity.json). Both arms passed the 84 Ecom library tests plus the generic dispatch control. This is not the four-arm certificate.

The actual stripped baseline Archon (SHA-256 `b30913b2b9b2b7125fecb684e7e8c9aa0e152b6ad62e54c0c445c91244eaae86`) has a strongly identified interpreter function region `0x1005e9784..0x100609428` from Mach-O function boundaries, with 32,553 instruction words and entry alignment 4 mod 64. Identification uses the bytecode fetch (`add x9, x9, x2, lsl #3`; byte/halfword/word loads), IP increment, and indexed 16-bit dispatch table at offset `0x510` in this region. The table contains 157 entries (matching `Bytecode::VARIANTS` at the pinned revision), 148 unique destinations, all inside the region. No source symbol table survives stripping; attribution is by code structure, not symbol name.

The new diagnostic comparison utility parses Mach-O function boundaries and segment mappings, finds a unique matching prologue in the layout image, compares instruction words while preserving local branches/registers/immediates, records ADRP and external direct branch relocation targets, checks external branch mapping consistency, and verifies every relative dispatch-table destination. A baseline self-comparison passed (zero normalized differences, identical dispatch tables). This is a positive tool check, not actual layout equivalence. Relocated data/callee references must still be reviewed; a normalized body match alone is not semantic equivalence. Any unrecognized instruction difference requires review, not broadening the normalization indiscriminately.

Run on the real layout build when available:

```sh
python3.12 benchmarks/vm/rif-m6-disassembly.py \
  --base ../rif-m6-baseline/target/release/archon \
  --layout ../rif-m6-layout/target/release/archon \
  --base-start 0x1005e9784 --dispatch-offset 0x510 --opcode-count 157 \
  --output /tmp/rif-m6-layout-disassembly.json
```

The layout build is still active, and no final M6 acceptance decision has been made.

### Executable artifact inventory: actual catalog coverage

Decoded the existing Ecom `unit-lib-ecom.telosc` artifacts from the pinned release arms' smoke/parity runs using their matching executable decoders (offline inspection, no VM or release rebuild). Baseline ABI 18/schema 32 SHA-256 `59b2676b336974efc6123003b8ffadb6207e33d55a39a3a5ad2b002109e398c8`; M6 ABI 19/schema 37 SHA-256 `87d7cdbd048673821184ac8c696b6354914e1b1b998285987fc68598924b1669`. Each has 451 prototypes. Raw per-prototype/IP inventories: [legacy](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-legacy-ecom-inventory.txt), [M6](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-current-ecom-inventory.txt). These are emitted static instructions, not dynamic retirement counts, and do not establish that corresponding sites have identical semantics or hit rates.

| Operation | Legacy static instructions | M6 static instructions |
|---|---:|---:|
| Add | 96 | 0 |
| Subtract | 10 | 0 |
| Multiply | 24 | 24 |
| Floor divide | 14 | 0 |
| Remainder | 8 | 0 |
| Relational predicates | 0 | 0 |
| **Total** | **152** | **24** |

The old `eligible_bilateral_int_intrinsic` contains relational branches, but its sole caller is `compile_bilateral_binary`; `<`, `<=`, `>`, `>=` go through ordinary `emit_operator_send`, so their legacy executor entries were not emitted here. This corrects the earlier description of the legacy catalog.

The actual hot callables show the difference directly: `priceBatch(_)` loses two adds and one remainder (retains multiply); `DiscountPolicy.apply(_)` loses floor divide and subtract (retains multiply); `Rate.apply(_,rounding)` loses floor divide, two remainder sites, and one add (retains four static multiply sites, including mutually exclusive branches); `signedFiscalRoundingBatch()` loses both loop adds. `Money.plus(_)` loses its add. Source-level inspection therefore identifies six removed arithmetic fast-path executions per pricing iteration in the usual non-rejected discount path, and at least four per fiscal iteration (two loop adds, quotient and remainder), before conditional rounding operations. This is a source-path estimate, not a measured retired-opcode count.

This evidence confirms a substantial real coverage confound: the forcing slice has 128 fewer emitted intrinsic instructions (84.2%). It supports prioritizing restoration of exact, formally admitted Int add/subtract and floor-divide/remainder coverage before claiming legacy-equivalent Ecom performance. The M7 add/sub and selected predicates already landed; floor-divide/remainder require the explicit Phase G canonical kernel/exception contract, not reintroducing the legacy unproven opcode. A neutral generic-dispatch control alone does not satisfy the whole-program no-regression gate. Keep M6 performance acceptance open until the quiet four-arm comparison and any necessary matched-catalog follow-up establish attribution.

Reproduce the inventory with `benchmarks/vm/rif-m6-artifact-inventory.rs`: compile using `rustc --edition 2024 -L dependency=<matching-target>/deps --extern telos_compiler_artifact=<matching-rlib> --extern telos_type_meta=<matching-rlib>`, adding `--cfg legacy` for the ABI 18 decoder, and run on the corresponding existing package artifact. The actual legacy reader used release decoder `777747e51aa6e68e` and type-meta `9c2da7e2351fec61`; the ABI 19 reader used debug decoder `b11bd59919e834fc` and type-meta `ad0f4e124756356a`. Decoder builds are not timing arms.

### Actual inert alignment arm: build, parity and relocation review

The layout arm at `e07bb7753` completed release compilation in 17m 23s with `RUSTFLAGS=-C llvm-args=-align-all-functions=5`. [Build provenance](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-layout-build-provenance.txt); Archon SHA-256 `6108f7e8de3f5483aadfe5fa4ac9830433c3ea212db768a3adda9e5dcc2b6263`; isolated Universe SHA-256 `9a0031449e9a1dda34cc51710620936ac027b7b0d5230f6cf93fb6b1f240e0fe` equals the other two arms. The layout arm passed 84/84 Ecom library tests and the generic control; [independent parity certificate](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-layout-parity.json) revalidated against live provenance.

The actual [strict comparison report](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-layout-disassembly.json) intentionally reports `normalized_body_match=false`: its conservative first pass does not erase arbitrary ADD/LDR immediates. The interpreter moved from `0x1005e9784` to `0x100600300` (+93,052 bytes), alignment 4 -> 0 mod 64. Both have 32,553 instruction words and all 157 relative dispatch destinations are identical. External branch mapping is consistent. The 396 residual instruction differences are classified by inspection of paired ADRP plus immediate instruction encodings (same register and opcode, only the 12-bit immediate differs):

- 94 literal loads (86 Q-register and 8 D-register) read identical bytes at the resolved addresses.
- 252 ADD address formations to data resolve to matching 64-byte prefixes; this is a bounded check, not validation of every referenced object's entire extent.
- 50 ADD address formations resolve to function entry pairs (16 distinct pairs).
- 1,839 external direct call references plus the function pointer pairs resolve to 436 distinct target pairs. Of these, 429 function pairs match body length and normalized instruction words (ADRP, external branch displacement, and immediate relocation in adjacent matching ADRP/ADD or ADRP/LDR pairs); six are import stubs with identical indirect symbol identities (`free`, `malloc`, `memcmp`, `memcpy`, `memmove`, `posix_memalign`). The remaining pair `0x1005d65c0` -> `0x1005ecb40` has three nonadjacent Q loads at offsets `0x4f0`, `0x528`, `0x538` using the dominating ADRP x9 at offset `0x488`. The loaded 16 bytes are identical (`00000000000000000100000000000000`).

This supports a semantically inert layout perturbation for the measured controls: identical source revision, only alignment flag changed, equal interpreter instruction order apart from reviewed address relocations, equal dispatch targets, and application/control parity. It is not a whole-binary proof; the helper normalization is a bounded direct-callee inspection and the entire read-only section is not byte-identical. Alignment is systematic, not a randomized layout sample. Do not erase the strict report's negative flag or treat the layout draw as evidence of zero timing effect until measured.

The reconstructed previous optimized build is now compiling; no certified four-arm timings yet.

### Final-window preparation (three certified arms)

The runner accepts repeated `--parity-evidence` arguments for disjoint arm sets, validates each certificate against the current live fingerprints and requires exact coverage of the requested arms. Duplicate, missing, failed or stale records are rejected. This avoids unnecessarily re-running the already completed 255 tests (84 Ecom + one generic parity test on each of three arms) and contaminating the final quiet window. Three-arm certificate merging was verified against the actual live binaries. The 12 deterministic protocol/disassembly tests all passed.

The output now includes paired per-repetition elapsed-time ratios and their median, range, faster/slower/equal pair counts for layout/base, RIF/base, previous/base, RIF/layout and RIF/previous. Both pre- and post-window load are retained. These are descriptive paired comparisons, not an automatic pass/fail or a subtraction of independent effects. The generic control can diagnose layout sensitivity; the arithmetic rows remain confounded by the measured 128-site coverage gap. A single alignment draw does not establish the distribution of layout effects. Follow the repository paired-sign methodology and report any unexplained regression explicitly.

After `rif-m6-previous` finishes its release and isolated Universe build, run only the remaining parity suite (Bash, from `const-data`):

```sh
python3.12 benchmarks/vm/rif-m6-layout.py \
  --verify-only --arm previous="$PWD/../rif-m6-previous" \
  --output /tmp/rif-m6-previous-parity.json
```

Then, once the host is quiet, use the three certificates directly:

```sh
python3.12 benchmarks/vm/rif-m6-layout.py \
  --arm base="$PWD/../rif-m6-baseline" \
  --arm layout="$PWD/../rif-m6-layout" \
  --arm rif="$PWD/../rif-m6-current" --workload-root rif="$PWD" \
  --arm previous="$PWD/../rif-m6-previous" \
  --parity-evidence docs/workflow/logs/planning/optimization/runtime/intrinsics/evidence/m6-two-arm-parity.json \
  --parity-evidence docs/workflow/logs/planning/optimization/runtime/intrinsics/evidence/m6-layout-parity.json \
  --parity-evidence /tmp/rif-m6-previous-parity.json \
  --reps 8 --output /tmp/rif-m6-results.json
```

The fourth build and low-load window remain blockers. No changes to the ratified M6 gate, no new performance acceptance numbers, and no runtime implementation changes in this checkpoint.

### Fourth arm available

The reconstructed prior optimized revision `c934dd3a5` completed its release build in 18m 39s. [Build provenance](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-previous-build-provenance.txt) records the exact revision, flags, compiler and executable/Universe fingerprints; [parity certificate](../../../../logs/planning/optimization/runtime/intrinsics/evidence/m6-previous-parity.json) records 84/84 Ecom tests and the generic control. All four live arm fingerprints and disjoint certificates were revalidated together by the runner. The four builds and functional parity are now complete; only quiet timing and interpretation remain. Host contention still prevents timing. The implementation branch has since advanced through guarded Int/Float comparisons and Float arithmetic, but the pinned forcing-slice artifacts remain untouched. Use the committed previous parity certificate as the third `--parity-evidence` input instead of the temporary path.
