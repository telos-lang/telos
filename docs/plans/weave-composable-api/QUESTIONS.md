# Open questions and gates

| ID | Question / gate | Resolution and fallback |
|---|---|---|
| Q01 | How is promised S chosen at application without lexical-viewer widening? | Read proxies/surfaces/authority; probe explicit S and caller acquisition. Expose explicit surface form if inference cannot preserve authority. Never derive it implicitly inside Universe. |
| Q02 | Is polymorphic decorator application representable by an existing trait/family/callable? | Probe higher-kinded associated type, generic methods and references. Fallback typed concrete policy with apply<S>; direct functions remain available. |
| Q03 | Can a heterogenous variadic pack fold preserve intermediate output types? | Probe type-map recipes, pack splitting and evidence. Fallback binary typed compose and direct nested operations, not List<Any> or fixed-arity permanent API. |
| Q04 | Can constructor and module function overloads coexist, including label-only targetless variants? | Compile positive and negative samples; choose nonambiguous supported selectors. |
| Q05 | Are Duration literal values closed const attribute arguments and portable? | Verify static evaluation/ATTR001/artifacts; keep integer cooldown compatibility until proven. |
| Q06 | How should retry safety and failure classification be configured? | Require explicit all-calls opt-in or selected routes/predicates. No auto-idempotency promise. Specify attempts vs retries, actual sleeper support and typed errors. |
| Q07 | Does a uniform transforming proxy support desired getter behavior? | Uniform mapping is normative; selective result mapping requires spec change or projected sub-surface. |
| Q08 | What exact references and acquisition operations work for overload-aware contracts/stubs? | Use callable-ref specs, not fictional &Type#name forms. Verify receiver capture, route evidence, ambiguity, authority and exact invocation. |
| Q09 | How to validate typed Command::Result for reflective discovery? | Check full handler signature at registration and checked invocation; prefer explicit typed registration when proof unavailable. |
| Q10 | Can inspection offer a passive field mode without acquiring new authority? | Probe field/reflection contracts; default metadata-only/explicit active access. |
| Q11 | Can testkit be optional or split without breaking Archon packaging? | Inspect manifest model and dependents; use separate package only when justified. |
| Q12 | How to retain metadata identity for renamed attributes? | Test alias semantics, reflection, hidden slots, artifact loading. Never assume aliases are declaration identity. |
| Q13 | How does new collection iteration/KeyEq affect caches and public lists? | Coordinate collection plan; revalidate equal/hash/egal behavior and mutable snapshot boundaries. |
| Q14 | Where should general library style be promoted? | Draft local style now, separately approve docs/dev changes; inspect existing conventions. |
| Q15 | Is a generic compose abstraction appropriate in Universe? | Demonstrate reusable non-Weave use and typing laws first; keep local implementation until justified. |

## Second-pass dispositions

Q01: explicit-S normative inference confirmed; source implementation mismatch tracked. Q02: parameterized associated members excluded by §20.2; trait parameter S chosen as candidate, still compile-gated. Q05: Duration is const data with private constructor; ordinary factory methods and lexical suffix binding must be probed separately. Q06: explicit selection or all-calls opt-in chosen. Q12: do not assume alias identity. Recorder/Spy root collisions and exact module exports now have migration plans. Q03/04/07–15 remain evidence or specification gates where applicable.
