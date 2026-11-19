# Evidence contract for both papers

## Status vocabulary

Use exactly these semantic states in prose and machine-readable records:

- `PLANNED` — requirement designed, no source yet.
- `AUTHORED_NOT_RUN` — source exists but no relevant checker/test/tool was executed at this revision.
- `CHECKED_MODEL` — executable reference-model evidence acquired.
- `CHECKED_PROOF` — proof assistant accepted the named theorem at the named revision and the assumption audit is recorded.
- `CHECKED_IMPLEMENTATION` — production compiler/runtime probe acquired from Telos.
- `MEASURED` — benchmark/evaluation result acquired under a frozen protocol.
- `BLOCKED` — prerequisite unavailable; reason required.
- `FAILED` — acceptance gate executed and failed.
- `INCONCLUSIVE` — execution occurred but does not decide the claim.

Do not collapse these into a generic PASS.

## Evidence separation

A central claim should normally have three independent rows:

1. **semantic/model evidence** — finite oracle or counterexample;
2. **mechanized theorem evidence** — checked theorem and assumption audit;
3. **production correspondence evidence** — compiler/runtime construction and execution trace.

A paper may publish with one category explicitly scoped out, but it must not cite another category as a substitute.

## Shared record keys

Every record must include:

- `claim_id`;
- `paper` (`shared`, `behavior-world-refinement`, or `typed-interception`);
- `evidence_kind`;
- repository revision and dirty-state identity;
- shared model revision when different;
- tool/runtime version;
- exact command or acquisition procedure;
- timestamps;
- input manifest/generator seed;
- raw artifact paths/digests;
- status;
- observed result;
- reviewer interpretation;
- explicit exclusions.

No field describing an observed result may be filled from an expected value or a design document.

## Typed-interception minimum result records

A P3 submission must be able to trace at least these claims to raw evidence:

| Claim | Model | Proof | Production |
|---|---|---|---|
| TI-N1 site-only unsoundness | minimal counterexample + shrink | formal counterexample theorem/derivation | compiler rejection/control if applicable |
| TI-N2 join boundary | enumerated transforms | theorem | optional |
| TI-P1 Site/Arm alignment | generated finite calls | theorem | captured invocation trace |
| TI-P2 exposed-arm transformation safety | mapped-route/exposed-selection controls | theorem | transformed surface/ExposedArm/Source provenance trace |
| TI-P3 Proceed reselection | model transition | theorem | target-selection trace |
| TI-P6 stack composition | stacked model | theorem | nested handler trace |
| TI-P8 live-world proceed | P1/P3 model composition | theorem depending on BWR result | publication + escaped proceed trace |
| TI-P9 rest exactness | symbolic-rest generator | theorem/lemma | stub-count + exact-selector trace |
| TI-P10 finality | final-route controls | theorem | mediated final-route trace |
| TI-P11 no forgery/opacity | negative model surface | scoped theorem | reflection/authority attack suite |
| allocation claim | n/a | n/a | allocation/GC measurements |

## Claim downgrade rule

If evidence fails, narrow the prose before weakening the model. Examples:

- if live-world transparency fails because publication can occur inside a handler, keep fixed-world transparency and state schedule-relative live behavior;
- if argument mapping cannot be typed with one source surface, exclude `MapArguments` from the theorem instead of pretending its caller site belongs to the source surface;
- if a no-allocation path materializes under identity observation, scope zero-allocation to nonescaping/non-identity-observing paths;
- if prior art already covers a claimed theorem shape, withdraw the novelty claim and retain only the implementation/design contribution.

Historical P1 result records moved under the P1 paper directory remain historical evidence. Their relocation does not change status.


## Parent-claim promotion rule

For typed-interception production claims that bundle multiple semantic obligations, a parent claim must not be promoted merely because one representative trace passes. The following parents are conjunctive:

- `TI-P1`: exact Site transport, selector equality, fixed `G`, selection from promised surface `S`, Site/Arm pack separation, and proven result refinement;
- `TI-P2`: mapped route admission, exposed-arm selection, retained source provenance, argument-map correspondence, result-map correspondence, no source preselection, absence of executable Rekey lookup, and one fixed generic environment `G` for symbolic transformed families with no mapped-side re-inference;
- `TI-P5C`: checked Site remains non-proven, no fabricated Arm-to-Site result fact, valid checked result accepted, invalid checked result rejected, and proven sites never boundary-rejected;
- `TI-P8`: continuation source-acquirable, repeatable, observes compatible later worlds, incompatible widening publication refused while retained, and dependency released when the continuation dies.

A parent may be reported `CHECKED_IMPLEMENTATION` only when every required child is itself supported by production evidence at the same or explicitly compatible revision. Partial success must be reported at child granularity and the parent remains `INCONCLUSIVE`, `BLOCKED`, or `FAILED` as appropriate.

Model or proof evidence for one child does not substitute for production evidence for another child.


## Multi-phase experiment acquisition

Preregistered typed-interception scenarios that span multiple world states, publications, authority changes, artifact phases, or invocations use three distinct artifacts:

1. the **experiment plan** records what will be attempted and which observations are required/forbidden before execution;
2. the generic **run record** records the concrete execution environment, revision, command, timestamps, selected tests and raw artifact paths;
3. the **experiment result** adjudicates every planned step and observation against preserved evidence.

The result must bind the exact plan bytes and exact run-record bytes by SHA-256. A result classified `PASS` is admissible only when every planned step is `PASS`, every required observation is observed, every forbidden observation is absent, and each adjudication carries at least one evidence reference. Plan text, expected values, or a successful command exit are not substitutes for observed result evidence.

Use `evidence/typed-interception-experiment-result-template.json` and `evidence/validate_typed_interception_experiment_result.py`. A validated result record still requires reviewer interpretation before any production claim is promoted.
