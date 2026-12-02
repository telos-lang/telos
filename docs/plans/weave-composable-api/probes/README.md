# Focused probe backlog

Before writing runnable probes, consult latest specs and active toolchain; every probe records expected positive/negative outcome, exact command and diagnostic. Place new experimental sources here or in appropriate existing package probes after implementation authorization. Do not treat sketch as supported syntax.

| Probe | Minimal program / assertion | Owner if blocked |
|---|---|---|
| P01 | direct generic proxy wrapper with explicit caller-approved S, private member excluded | dispatch/surfaces/authority |
| P02 | direct catching and deferring with exact mapped return, generic/rest calls | transformers/type-map recipes |
| P03 | reusable generic decorator value applied to unrelated surfaces | callable/family/associated types |
| P04 | binary compose preserving nested mapped type and heterogeneous variadic pack fold | callable/pack/static type evaluation |
| P05 | callable-valued getter and field direct invocation vs .call | callables/name resolution |
| P06 | overload constructor/target-independent module function forms | overload/selector resolution |
| P07 | Duration-valued closed const attr including literal suffix, negative duration, artifact load | ATTR001/static/numeric |
| P08 | alias/rename attribute reflection and application-local slots | attribute metadata |
| P09 | exact Method acquisition from Family, invalid stub/predicate compile error | typed callable/reflection |
| P10 | on<Args> typed variadic closure, 4+ arguments, labeled/rest if supported | callable packs |
| P11 | Command associated Result dispatch/registration mismatch | associated evidence/reflection |
| P12 | pack positional iterable including homogeneous Dynamic boundary | collections/iteration |
| P13 | passive fields inspection authority vs active getter | reflection |
| P14 | strict target-free mock construction with closed protocol | proxy construction |
| P15 | selected result mapping on projected surface, no ad hoc selective transformer | specification gate |
| P16 | two cache attachments same selector/args different result; repeated failed dispatch memory | library regression |
| P17 | old builder and new function parity, order and composition laws | library |
| P18 | testkit optional/dependency graph and fixture sharing after test root move | Archon packaging |

Probe outputs go under evidence/ with dated command and status. A blocked probe must not be replaced by an erased workaround. Keep direct wrappers as fallback while P03/P04 are blocked.
