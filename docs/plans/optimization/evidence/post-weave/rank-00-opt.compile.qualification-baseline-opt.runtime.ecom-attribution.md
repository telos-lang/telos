# Rank 0 — opt.compile.qualification-baseline + opt.runtime.ecom-attribution: Minimal Baseline & Attribution Counters

- **Tickets:** [opt.compile.qualification-baseline](../../../../workflow/tasks/open/opt.compile.qualification-baseline.md), [opt.runtime.ecom-attribution](../../../../workflow/tasks/open/opt.runtime.ecom-attribution.md)
- **Base commit:** `feat/const-data` @ `7c441349ce9c4c81d30d71b4e1709cce09626744`
- **Rank result:** Ecom baseline and initial runtime counters captured. opt.compile.qualification-baseline and opt.runtime.ecom-attribution remain open: the compilation matrix is incomplete, and callable representation counters are zero.

## What Changed

1. **Zero-cost-off `runtime-counters` feature & VM/Heap attribution (`opt.runtime.ecom-attribution`):**
   - Added `runtime-counters = []` to [telos-core/Cargo.toml](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/Cargo.toml) and forwarded `opcode-histogram`, `runtime-counters`, and `perf-observability` through [telos-cli/Cargo.toml](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-cli/Cargo.toml) and [archon/Cargo.toml](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/archon/Cargo.toml).
   - Created [runtime_counters.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/runtime_counters.rs) with plain VM-local `u64` counters (`SendCounters`, `BilateralCounters`, `CallableCounters`, `ProductCounters`, `RouteCounters`, `StringPrimitiveCounters`, `FrameCounters`, `SafepointCounters`, `HeapCounters`) and `vm_counter!` macro in [lib.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/lib.rs).
   - Added `opcode_stats::reset()` in [opcode_stats.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/opcode_stats.rs) and reset both `opcode_stats` and `vm.runtime_counters` / `vm.heap.counters` **after** the 3 warmup iterations in `execute_bench_direct_entry` ([package_executable.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/modules/package_executable.rs)).
   - Instrumented `invoke_at` ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs)), `check_execution_control` ([api.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/api.rs)), `service_gc_safepoint` ([gc.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/gc.rs)), `poll_ingress_safepoint_counted` ([reactor/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/reactor/mod.rs)), and `Heap::insert` ([heap/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/mod.rs)).
2. **Semantic & build observability (`opt.compile.qualification-baseline`):**
   - Extended `PerfCounter` in [metric.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-observability/src/metric.rs) with query settlement, admission, dependency-copy, binder-index, relation-cache, CFG-worklist, probe-helper, and product-optimization counters.
   - Added revision-local settlement counters (`green_without_provider`, `evidence_only_green`, `early_cutoff`) to `IncrementalRevision` in [green.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/incremental/green.rs).
   - Populated `BuildStats` on `Disposition::Unchanged` in [engine.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/incremental/engine.rs).
   - Fixed pre-existing `perf-observability` compile error in [state.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/checker/flow/state.rs#L718) (`ProofFactSet`).
   - Wired `CompilerProductVirtualized` / `CompilerProductMaterialized` counters in [compiler/lib/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/mod.rs).

## Baseline Measurements (Two-Build Protocol)

### 1. Default Release Binary (Timed, No Counters)
Command:
```sh
RUSTFLAGS='' cargo build --release --bin archon -p archon && ./target/release/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --lib --offline
```
Output:
```text
running bench target `lib`
  plan: 3 of 87 catalog entries selected
  BENCH ecom::lib::stress::<module-behavior>::pricingEnterpriseBatch(): 262099116 ns/iter (5 measured, 3 warmup, 1310495583 ns total) [f1ef97e4bcd41327f9d9c27037e4e199]
  BENCH ecom::lib::stress::<module-behavior>::pricingStressBatch(): 2643827716 ns/iter (5 measured, 3 warmup, 13219138584 ns total) [ef7059edd7708c6510c0e0aa987f98f9]
  BENCH ecom::lib::stress::<module-behavior>::signedFiscalRoundingBatch(): 165447358 ns/iter (5 measured, 3 warmup, 827236791 ns total) [7a55e19e71741976c17da394cd1360a7]
  lib: 3 passed, 0 failed, 0 skipped, 84 filtered out
bench result: ok. 3 passed
```

### 2. Instrumented Release Binary (`--features opcode-histogram,runtime-counters,perf-observability`)
Command:
```sh
RUSTFLAGS='' cargo build --release --bin archon -p archon --features opcode-histogram,runtime-counters,perf-observability && ./target/release/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --lib --offline --filter pricingEnterpriseBatch && ./target/release/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --lib --offline --filter signedFiscalRoundingBatch
```

`pricingEnterpriseBatch`:
```text
[runtime-counters] label=CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: stress }, name: "<module-behavior>" }), selector: Selector { base: Named("pricingEnterpriseBatch"), kind: Method, slots: [] }, side: Instance, local: CallableLocalId(0) } iterations=5 send(invoke=800005,ic_hit=800005,ic_miss=0,decode=1650010,layout=800005,send_site=800005,rest=0,dnu=0) bilateral(prefer=0,arm=0,try=0,disarm=0,j_unsup=0,r_unsup=0,ord=0) callable(exact_fam=0,pat_fam=0,bound=0,method_fam=0,decode=0,lookup=0,proxy_rest=0) product(ctor=0,singleton=0,get_comp=0,get_slot=0,classify=0,desc=0,map=0,rep=0,load=0,alloc=0) route(sel=0,sorts=0,scans=0,fast_hits=0) string(borrowed=0,copied_bytes=0,join_clones=0) frame(iters=0,push=0,ret=0,native=0,reentry=0,unwind=0,nlr=0,fiber=0) safepoint(exec_ctrl=9800195,refresh_bytes=0,gc_safe=9800195,gc_taken=17,try_recv=9800195,os_poll=0) heap(allocs=150020,bytes=22803040,data=150015,str=0,list=0,gc_runs=0,gc_ns=0) per_iter(invoke=160001.00,decode=330002.00,allocs=30004.00)
opcode histogram: 9800195 instructions retired
        GetLocal         1550015   15.8%
             Pop         1050030   10.7%
        SetLocal          900020    9.2%
ReserveScratchLocal          800020    8.2%
ReleaseScratchLocal          800000    8.2%
          Return          600010    6.1%
     JumpIfFalse          600005    6.1%
   ConstructData          500000    5.1%
            Jump          450005    4.6%
          Invoke          450000    4.6%
        Constant          400030    4.1%
BilateralPreferReflected          400000    4.1%
  TryInvokeExact          400000    4.1%
     InvokeLocal          250005    2.6%
         GetSelf          250000    2.6%
LoadDataSingleton          150015    1.5%
     InvokeConst          100000    1.0%
    CloseUpvalue           50020    0.5%
            Loop           50000    0.5%
       GuardBool           50000    0.5%
             Nil               5    0.0%
      GuardBlock               5    0.0%
      MakeFamily               5    0.0%
MakeResolvedBoundMethod               5    0.0%
           TOTAL         9800195

statically-adjacent opcode pairs (superinstruction candidates):
        SetLocal -> Pop                      900020    9.2% of all instrs
             Pop -> ReserveScratchLocal         500000    5.1% of all instrs
        GetLocal -> ConstructData            500000    5.1% of all instrs
   ConstructData -> Return                   500000    5.1% of all instrs
        GetLocal -> GetLocal                 450000    4.6% of all instrs
             Pop -> GetLocal                 400010    4.1% of all instrs
        GetLocal -> BilateralPreferReflected         400000    4.1% of all instrs
ReleaseScratchLocal -> ReleaseScratchLocal         400000    4.1% of all instrs
BilateralPreferReflected -> JumpIfFalse              400000    4.1% of all instrs
  TryInvokeExact -> Jump                     400000    4.1% of all instrs
        Constant -> SetLocal                 250000    2.6% of all instrs
         GetSelf -> Invoke                   250000    2.6% of all instrs
ReserveScratchLocal -> Constant                 250000    2.6% of all instrs
ReleaseScratchLocal -> SetLocal                 250000    2.6% of all instrs
ReserveScratchLocal -> ReserveScratchLocal         200000    2.0% of all instrs
        Constant -> Pop                      150000    1.5% of all instrs
ReserveScratchLocal -> InvokeLocal              150000    1.5% of all instrs
ReleaseScratchLocal -> LoadDataSingleton         150000    1.5% of all instrs
        GetLocal -> SetLocal                 100000    1.0% of all instrs
ReserveScratchLocal -> GetLocal                 100000    1.0% of all instrs
           TOTAL  7400165 pairs over 9800195 instructions (2400029 control-flow transfers)
```

`signedFiscalRoundingBatch`:
```text
[runtime-counters] label=CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: stress }, name: "<module-behavior>" }), selector: Selector { base: Named("signedFiscalRoundingBatch"), kind: Method, slots: [] }, side: Instance, local: CallableLocalId(0) } iterations=5 send(invoke=503825,ic_hit=503825,ic_miss=0,decode=1007650,layout=503825,send_site=503825,rest=0,dnu=0) bilateral(prefer=0,arm=0,try=0,disarm=0,j_unsup=0,r_unsup=0,ord=0) callable(exact_fam=0,pat_fam=0,bound=0,method_fam=0,decode=0,lookup=0,proxy_rest=0) product(ctor=0,singleton=0,get_comp=0,get_slot=0,classify=0,desc=0,map=0,rep=0,load=0,alloc=0) route(sel=0,sorts=0,scans=0,fast_hits=0) string(borrowed=0,copied_bytes=0,join_clones=0) frame(iters=0,push=0,ret=0,native=0,reentry=0,unwind=0,nlr=0,fiber=0) safepoint(exec_ctrl=10267240,refresh_bytes=0,gc_safe=10267240,gc_taken=0,try_recv=10267240,os_poll=0) heap(allocs=5,bytes=760,data=5,str=0,list=0,gc_runs=0,gc_ns=0) per_iter(invoke=100765.00,decode=201530.00,allocs=1.00)
opcode histogram: 10267240 instructions retired
        GetLocal         1957710   19.1%
             Pop         1253870   12.2%
        SetLocal         1203840   11.7%
ReserveScratchLocal         1103840   10.8%
ReleaseScratchLocal          803820    7.8%
     JumpIfFalse          778200    7.6%
            Jump          502540    4.9%
          Invoke          352525    3.4%
BilateralPreferReflected          351910    3.4%
  TryInvokeExact          351910    3.4%
          Return          276290    2.7%
         GetSelf          226250    2.2%
   ConstructData          226250    2.2%
        Constant          201920    2.0%
     InvokeConst          151300    1.5%
    CloseUpvalue          150015    1.5%
InvokeAssociatedFamilyPack          150000    1.5%
       GuardBool           76250    0.7%
            Loop           50000    0.5%
    FinalizeEnum           50000    0.5%
           False           25000    0.2%
            True           23750    0.2%
       GetGlobal              30    0.0%
             Nil               5    0.0%
      GuardBlock               5    0.0%
       GetLinked               5    0.0%
LoadDataSingleton               5    0.0%
           TOTAL        10267240

statically-adjacent opcode pairs (superinstruction candidates):
        SetLocal -> Pop                     1203840   11.7% of all instrs
             Pop -> ReserveScratchLocal         551915    5.4% of all instrs
             Pop -> GetLocal                 551910    5.4% of all instrs
ReserveScratchLocal -> GetLocal                 451940    4.4% of all instrs
        GetLocal -> GetLocal                 401910    3.9% of all instrs
ReleaseScratchLocal -> ReleaseScratchLocal         401910    3.9% of all instrs
        GetLocal -> SetLocal                 351940    3.4% of all instrs
        GetLocal -> BilateralPreferReflected         351910    3.4% of all instrs
BilateralPreferReflected -> JumpIfFalse              351910    3.4% of all instrs
  TryInvokeExact -> Jump                     351910    3.4% of all instrs
ReserveScratchLocal -> SetLocal                 350020    3.4% of all instrs
        GetLocal -> ConstructData            226250    2.2% of all instrs
         GetSelf -> Invoke                   226250    2.2% of all instrs
   ConstructData -> Return                   226250    2.2% of all instrs
ReleaseScratchLocal -> ReserveScratchLocal         200005    1.9% of all instrs
        Constant -> SetLocal                 151880    1.5% of all instrs
ReserveScratchLocal -> Constant                 151880    1.5% of all instrs
        GetLocal -> InvokeConst              150045    1.5% of all instrs
        GetLocal -> InvokeAssociatedFamilyPack         150000    1.5% of all instrs
ReserveScratchLocal -> GetSelf                  150000    1.5% of all instrs
           TOTAL  8382015 pairs over 10267240 instructions (1885224 control-flow transfers)
```

## Key Baseline Analysis
- Both `pricingEnterpriseBatch` and `signedFiscalRoundingBatch` have **100% inline-cache hits** (`ic_miss=0`), yet execute **2 selector decodes**, **1 `InvocationLayout` heap build**, and **1 `send_sites` HashMap lookup** on every single `Invoke` (1.65M decodes / 800k invokes for pricing; 1.01M decodes / 504k invokes for fiscal). This directly validates **Ranks 9–10 (`opt.call.predecoded-call-sites`)**.
- Every dispatch iteration probes `reactor_try_recv_probes` (~9.8M–10.27M times per 5 iterations).
- `pricingEnterpriseBatch` allocates `150,015` `DataObject`s (`22.8 MB`) across 5 iterations (`17` GC safepoint triggers).
