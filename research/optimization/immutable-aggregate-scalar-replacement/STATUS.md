# IASR status

- State: investigating.
- Milestone: M2 source audit is substantially complete across Data, Tuple/Record, Pack, general variants, static values, patterns, exact calls/Families, control flow, GC and representation effects; M3 attribution/baseline protocol is specified but runtime measurements are blocked; the provisional M4 architecture, four M5-style research prototype cuts, E001–E015 experiment matrix and M7 validation plans are populated but not ratified.
- R001: LLVM SROA first checkpoint; deeper rewrite branches outstanding.
- R002/R003: GHC CPR/worker-wrapper checkpoints; pinned 9.12.2, independent 9.14.1 Core probe.
- R004: Swift SIL SROA/mem2reg/ownership checkpoint; pinned 6.2.3, independent Apple Swift 6.3.2 probe.
- R005: Flambda2 continuation unboxing, callable wrappers and Reaper initial checkpoint; pinned OxCaml source and three checked-in Fexpr references; no Flambda2 execution.
- R006: Graal PEA virtual states, materialization, merge, loop and deoptimization checkpoint; pinned source and regression assertions inspected, no Graal compiler execution. T0025 live ticket cross-checked.
- R007: MLton local/global flattening, structural demand, deep storage flattening, packed representation and monomorphisation first checkpoint; pinned source and two functional regression references; no MLton compiler execution.
- R008: Lean reset/reuse and borrow/RC; Koka Perceus token analysis and selective reuse; pinned source and checked-in regression evidence. Live Telos tracing heap cross-check; no Lean/Koka compiler execution.
- Findings: IASR-F001–F261. Source, normative, structural IR and derived architecture evidence; no runtime performance measurements.
- Active correctness experiments: E003 nested coordinates, E009 represented-component effects, E010 semantic-while deopt capture, E011 virtual-let publication/shadowing and E013 generic variant case environment. E012 qualifies Tuple/Record reachability; E014 product destructuring and E015 exact live Family capability extend the boundary matrix. The full E001–E015 experiment set is designed; runtime differentials are not yet run to completion.
- Next: with production authorization, execute Prototype B/C first: C0–C4 conservative correctness containment, then T0019-class attribution. When a provenance-safe reusable runtime target exists, run E001–E015 structural/semantic differentials and Ecom M3 baselines; use those results to accept/reject M4 and decide whether Prototype D, T0022/T0023/T0026, T0025/T0147 or larger residual mechanisms are justified.
- Blockers/limitations: production remediation/attribution is not authorized; no reusable compatible Telos runtime target is present; pinned upstream compiler tests were not executed; GHC/Swift probe versions differ and Flambda2/Graal/MLton/Lean/Koka executables were not established. Runtime differential evidence, T0019 attribution and measured M3 baseline remain outstanding.
- Production modifications/ticket activation: none.

Update this record at each durable checkpoint.
