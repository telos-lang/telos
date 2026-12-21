# Rank 10 — opt.call.predecoded-call-sites (slice B)/C/D (+ opt.bytecode.compact-bytecode-cache-site-storage): Prepared Invocation Sites & Zero-Decode Fast Path

- **Tickets:** `opt.call.predecoded-call-sites (slice B)`, `opt.call.predecoded-call-sites (slice C)`, `opt.call.predecoded-call-sites (slice D)`, `opt.bytecode.compact-bytecode-cache-site-storage` (`docs/workflow/plans/optimization/runtime/execution/`)
- **Status:** `IMPLEMENTED / MEASURED_VERIFIED`
- **Measured on:** `feat/const-data` (`7c441349ce+`)

## What Changed
1. Added `PreparedInvocationShape` and `PreparedFamilyGateway` to `ExecutableInvokeSite` in `telos-core/src/chunk.rs`: precomputes `Selector::decode(...)`, `InvocationLayout::from_selector(...)`, `SendSiteId`, optional `RuntimeTypeBoundaryId` (`boundary`), and `RuntimeTypeEnvironmentId` (`call_environment`) at chunk finalization (`Chunk::prepare_invoke_sites`).
2. Updated `VM::invoke_at` and fused ops (`InvokeLocal`, `InvokeConst`, etc.) in `telos-core/src/vm/dispatch.rs` to pass `(ip, span_ip)` and consume the prepared site instead of decoding selectors, rebuilding `InvocationLayout`, or looking up `send_site` on every call.

## Phase 2 Counter & Timing Delta (Matched Release Ecom)

### Timed Release Ecom (`archon bench --release`, uninstrumented)
| Benchmark | Phase 0 Baseline | Phase 2 (Ranks 9–11) | Delta | Speedup |
|---|---:|---:|---:|---:|
| `pricingEnterpriseBatch` | 262.10 ms/iter | 214.37 ms/iter | -47.73 ms (-18.21%) | **1.22x** |
| `pricingStressBatch` | 2643.83 ms/iter | 2128.50 ms/iter | -515.33 ms (-19.49%) | **1.24x** |
| `signedFiscalRoundingBatch` | 165.45 ms/iter | 125.54 ms/iter | -39.91 ms (-24.12%) | **1.32x** |

### Instrumented Structural Counters (`--features opcode-histogram,runtime-counters,perf-observability`)
```text
[runtime-counters] label=pricingEnterpriseBatch iterations=5 send(invoke=800005,ic_hit=800005,ic_miss=0,decode=0,layout=0,send_site=0,rest=0,dnu=0) product(ctor=0,singleton=0,get_comp=500000,get_slot=0,classify=500000,desc=500000,map=500000,rep=0,load=500000,alloc=0) route(sel=400000,sorts=0,scans=0,fast_hits=400000) heap(allocs=150020,bytes=22803040,data=150015,str=0,list=0,gc_runs=0,gc_ns=0)
[runtime-counters] label=pricingStressBatch iterations=5 send(invoke=8000005,ic_hit=8000005,ic_miss=0,decode=0,layout=0,send_site=0,rest=0,dnu=0) product(ctor=0,singleton=0,get_comp=5000000,get_slot=0,classify=5000000,desc=5000000,map=5000000,rep=0,load=5000000,alloc=0) route(sel=4000000,sorts=0,scans=0,fast_hits=4000000) heap(allocs=1500020,bytes=228003040,data=1500015,str=0,list=0,gc_runs=0,gc_ns=0)
[runtime-counters] label=signedFiscalRoundingBatch iterations=5 send(invoke=503825,ic_hit=503825,ic_miss=0,decode=0,layout=0,send_site=0,rest=0,dnu=0) product(ctor=0,singleton=0,get_comp=226250,get_slot=0,classify=226250,desc=226250,map=226250,rep=0,load=226250,alloc=0) route(sel=351910,sorts=0,scans=0,fast_hits=351910) heap(allocs=5,bytes=760,data=5,str=0,list=0,gc_runs=0,gc_ns=0)
```

- `pricingEnterpriseBatch`: `selector_decode` **1,650,010 -> 0**, `layout_build` **800,005 -> 0**, `send_site_lookup` **800,005 -> 0** (`-100%`).
- `signedFiscalRoundingBatch`: `selector_decode` **1,007,650 -> 0**, `layout_build` **503,825 -> 0**, `send_site_lookup` **503,825 -> 0** (`-100%`).
