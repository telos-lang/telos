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
| TI-P1 | typed-interception | machine-created Site/Arm evidence aligns selector/G and Arm result refines Site result | finite invocation construction | concrete bridge from `semantic_call_okb_sound` + least-arm provenance authored | invocation trace + construction audit | AUTHORED_NOT_RUN |
| TI-P2 | typed-interception | arm-indexed Rekey result is accepted by transformed caller contract and concrete caller Result safely contains that contract | safe-vs-exact Result representation controls authored | finite alternatives + `SafeResultRepresentation`/`ExactResultRepresentation` source authored | manifest/oracle caller Result representation gate authored | AUTHORED_NOT_RUN |
| TI-P2P | typed-interception | exact transformed caller Result representation is a precision property, not required for preservation | exact nominal representation analyzer authored | exact representation equivalence/no-spurious-result source authored | optional `caller_representation_claim=exact` oracle gate authored | AUTHORED_NOT_RUN |
| TI-P3 | typed-interception | Proceed target reselection remains within retained Arm result | fixed-surface transition model authored | concrete leastness-derived argument refinement + route-covariance result refinement bridge authored | v2 target-selection/return oracle authored | AUTHORED_NOT_RUN |
| TI-P4 | typed-interception | ordinary/mapped handler return preserves caller contract | fixed-surface handler machine authored | local preservation theorem source authored | v2 handler/caller-bound oracle authored | AUTHORED_NOT_RUN |
| TI-P5 | typed-interception | generated stub/handler/Proceed/final-bypass extension has local preservation and progress | fixed-surface machine authored | local preservation/progress theorem source authored | lifecycle trace contract authored | AUTHORED_NOT_RUN |
| TI-P6 | typed-interception | same-surface stacked proxies compose with inner Site equal to outer Arm and inner results unwind through every enclosing Arm/Site | arbitrary-depth stack driver + unwind controls authored | arbitrary-depth finite unwind relation/theorems authored; transformed stack open | structural parent oracle authored; nested unwind timeline still open | AUTHORED_NOT_RUN |
| TI-P8 | typed-interception | escaped Proceed remains typed across compatible later worlds | composed P1/P3 model | theorem using BWR-W4/W5 | publication + escaped-Proceed trace | BLOCKED on certified dependency |
| TI-P9 | typed-interception | rest stub preserves exact incoming selector with finite synthesis | symbolic-rest model authored | finite rest-site exact-selector/fixed-G lemmas authored | stub-count/key trace | AUTHORED_NOT_RUN |
| TI-P10 | typed-interception | actual entry-target finality bypasses handlers and direct result stays in caller contract | target-selected finality controls authored | selected-target finality key + ordinary direct-result acceptance bridge authored | v2 entry-target/final-bypass/direct-return oracle authored | AUTHORED_NOT_RUN |
| TI-P11 | typed-interception | Invocation/CallKey authority is not forgeable or unwrap-able through typed reflection | negative surface model | scoped no-forgery theorem | reflection/authority attack suite | PLANNED |
| TI-E1 | typed-interception | no-op nonescaping interception can execute without heap allocation of argument/message/invocation/proceed views | n/a | n/a | allocation/GC benchmark | PLANNED |

Every promoted row must link to exact raw artifacts and revisions. A paper-specific ledger may add finer rows but must not contradict this cross-paper index.
