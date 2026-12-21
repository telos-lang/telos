# 12 · Standalone dependency scheduling

T0056 records bounded DAG scheduling for standalone checks, preserving production-edge selection and canonical error order. [Scoped evidence](../../../../tasks/closed/opt.compile.package-dag-bounded-parallel-scheduler.md).

## Remaining work

T0106 retains dependency-local worker inputs and coordinated memory limits. Verify worker closure and resource bounds before wider qualification. [T0106](../../../../tasks/open/opt.compile.package-dag-locality.md).

The [historical proposal](../../../../logs/planning/optimization/compiler/incremental/proposal-history/12-parallelize-standalone-check-dependencies.md) preserves the original measurements, implementation steps and acceptance details. The [acceptance audit](ACCEPTANCE-AUDIT.md) tracks this scope with the other compiler proposals.
