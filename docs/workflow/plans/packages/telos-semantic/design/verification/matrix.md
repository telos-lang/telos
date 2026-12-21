# Verification matrix

| Area | Focused | Laws/generated | Differential | Package stress | Perf |
|---|---:|---:|---:|---:|---:|
| typed identities | required | nominal separation | n/a | indirect | n/a |
| module graph | required | order permutation | optional | parser/ecom | required |
| declarations/scopes | required | deterministic lookup | required | parser/ecom | required |
| type elaboration | required | normalization subset | required | parser/http/ecom | required |
| type store | required | idempotence/hash coherence | required | all | required |
| subtype/equivalence | required | mandatory | required | all | required |
| rows/structural types | required | generated rows | required | ecom | required |
| constraints/inference | required | sat/unsat generation | required | parser/ecom | required |
| call analysis | required | candidate permutation | required | http/ecom | required |
| diagnostics | required | deterministic order | code/range | all | secondary |
| query invalidation | required | mutation matrix | n/a | all | mandatory |
| self-analysis | smoke/regression | deterministic repeat | compiler summary | semantic | mandatory |

## Initial C0/C1 gates

1. staged source is syntax-auditable;
2. module dependencies are acyclic;
3. nominal identity domains are compile-time separated;
4. fixture declaration inventory is stable across runs;
5. diagnostics are deterministic;
6. indexing records baseline instrumentation before C2.
