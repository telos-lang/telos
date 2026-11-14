# Cross-paper claim-to-evidence ledger

Status values follow [../EVIDENCE-CONTRACT.md](../EVIDENCE-CONTRACT.md). This file is an index, not a result report.

| Claim ID | Paper | Claim | Model evidence | Proof evidence | Production/evaluation evidence | Status |
|---|---|---|---|---|---|---|
| SH-D2 | shared | well-formed covered route has unique least arm | finite selector/oracle | shared kernel theorem | selector/cache differential | historical work exists; recertification separate |
| SH-D3 | shared | more-specific arm result refines broader result | finite world formation | shared kernel theorem | route-admission compiler/runtime checks | historical work exists; recertification separate |
| BWR-W4 | behavior-world-refinement | mixed-world program-step preservation under compatible publication | P1 machine model | P1 mechanization | publication/runtime traces | see P1 records |
| BWR-W5 | behavior-world-refinement | old caller may select new compatible specialization | P1 scenarios | P1 theorem dependency | unchanged-code execution | see P1 records |
| TI-N1 | typed-interception | caller-site-only result transformers are unsound when transform does not preserve relevant joins | minimal denotational counterexample | negative theorem | compiler/control probe optional | AUTHORED_NOT_RUN |
| TI-N2 | typed-interception | join-preservation is the boundary for site-only result transformation in the finite formulation | transform enumeration | characterization theorem | optional | PLANNED |
| TI-P1 | typed-interception | machine-created Site/Arm evidence aligns selector/G and Arm result refines Site result | finite invocation construction | alignment theorem | invocation trace + construction audit | AUTHORED_NOT_RUN |
| TI-P2 | typed-interception | arm-indexed Rekey result lies within transformed caller result | mapped-route model | Rekey theorem | generated-stub/key audit | AUTHORED_NOT_RUN |
| TI-P3 | typed-interception | Proceed target reselection remains within retained Arm result | transition model | reselection lemma | target-selection trace | PLANNED |
| TI-P6 | typed-interception | stacked proxies compose with inner Site equal to outer Arm | stack model authored | composition theorem target | nested trace oracle authored | AUTHORED_NOT_RUN |
| TI-P8 | typed-interception | escaped Proceed remains typed across compatible later worlds | composed P1/P3 model | theorem using BWR-W4/W5 | publication + escaped-Proceed trace | BLOCKED on certified dependency |
| TI-P9 | typed-interception | rest stub preserves exact incoming selector with finite synthesis | rest generator | exactness lemma | stub-count/key trace | PLANNED |
| TI-P10 | typed-interception | target finality bypasses handlers and survives transformation | finality controls authored | finality theorem target | handler-bypass oracle authored | AUTHORED_NOT_RUN |
| TI-P11 | typed-interception | Invocation/CallKey authority is not forgeable or unwrap-able through typed reflection | negative surface model | scoped no-forgery theorem | reflection/authority attack suite | PLANNED |
| TI-E1 | typed-interception | no-op nonescaping interception can execute without heap allocation of argument/message/invocation/proceed views | n/a | n/a | allocation/GC benchmark | PLANNED |

Every promoted row must link to exact raw artifacts and revisions. A paper-specific ledger may add finer rows but must not contradict this cross-paper index.
