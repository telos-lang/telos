# Semantic fixture corrections

## Scope and result

The [historical triage](semantic-failure-triage.md) records 161 failures from
`telos-semantic --test semantic`. This pass addressed the 87 cases previously
classified as stale syntax or expectations (S), fixture setup (F), or retirement
(R). The [case ledger](semantic-fixture-corrections.tsv) preserves the historical
row numbers and names, maps renamed tests, and records focused outcomes.

The focused run selected all 87 tests and finished with **82 passed and 5 failed**.
A subsequent build and focused run rechecked the constructor advisory case and
the independently split rest-mismatch cases. The rest test passed and the
advisory case still failed. The full integration target was not rerun. These
results do not establish a new total for the historical 161 failures.

The 24 B and 50 U cases remain outside the correction pass. Four of them received
separate focused probes for the shared Universe and native-surface investigation.
No compiler, semantic implementation, native catalog, or Universe source was
changed by this pass.

## Corrections

- Register a synthetic project for semantic test inputs that publish resolved
  project identities. Keep its temporary directory alive with the project
  authority. Use the same registered identity in linked modules and incremental
  fixtures.
- Migrate public Pack annotations and values to the current tuple and type-pack
  forms. Check positional and labeled lanes, forwarding, mismatch rejection,
  materialization, and warm/cold specialization with the corresponding
  products. Concrete tuple spreads flatten into ordered entries.
- Update constructor selectors, source imports and superclass modifiers. The
  initializer factory is `call` on the class side and the body is `init call` on
  the instance side. Resolve Universe declarations through canonical identities
  where available. Map and Set inherit Value in their current source.
- Keep import origins separate from lexical binding targets. Compare stable
  alias shape and dependencies across stores rather than comparing local IDs.
- Replace obsolete assertions about data-body defaults, an implicit method
  parameter, and source attachment incidents with checks for the surviving
  behavior. The binding-contract unit coverage still distinguishes eligible
  unknown evidence from blocked evidence. The old deferred-materialization
  assertions were replaced with checks of the materialized products.
- Analyze Future clients with a legal import preamble and real module
  publication. Preserve the random module's exports when adding test-specific
  declarations to its source override.

## Remaining focused failures

| Historical rows | Observation | Disposition |
| --- | --- | --- |
| 1 | The `init call` body summary is present but has an empty parameter list. The expected advisory fact is absent at its parameter identity. | Leave the advisory transfer implementation unchanged. The failure remains after correcting the fixture. |
| 28–29 | Client publication stops with `linked module prerequisite is missing for semantic source ModuleId { project: Universe, path: concurrency.backoff }`. | The import preamble is legal. The Future assertions have not been reached. |
| 46–47 | Client publication stops with `linked module prerequisite is missing for semantic source ModuleId { project: Universe, path: any }`. | The structural import path is canonical. The conformance assertions have not been reached. |

The missing prerequisites are observed publication failures. Their underlying
linking or session cause remains unconfirmed. The tests retain their original
behavioral assertions for use after publication is restored.

## Shared Universe probes

Rows 10–12 were also checked through the Universe-dependent algebra and literal
tests. The focused run reported `NameUnresolved` for `cos` and `sin` in
`numeric.float_complex`. The source imports the selectors from `math.float`,
which exports them. Selector import publication is a lead for investigation.
The probe does not establish the precise failing stage.

Row 131's native conformance probe reported generic arity disagreements for
BoundMethod, Method, Family and related forms. It also reported superclass or
declaration-kind disagreements for reflection identities and unresolved type
parameters on several native selectors. The catalog and resolver require
separate investigation. No expected conformance errors were suppressed.

## Verification

The integration target compiled with
`RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-semantic --test semantic --no-run`
under the handoff's serial Cargo lock. The resulting test binary was run with
`RUST_MIN_STACK=33554432`, `--exact`, and two test threads. The ledger lists the
87 selected names. The final narrow checks also exercised the constructor
advisory identity and each rest mismatch independently.

The Universe and native probes were separate runs. The broad semantic target,
workspace tests and release gates remain unverified for this working tree.

## Investigation follow-up

The [remaining failure investigation](semantic-remaining-failures.md) records
the constructor identity mismatch and the runtime-link cycle evidence.
A temporary symbolic-link harness passed the four Future and structural
tests. The permanent focused results above remain unchanged.

## Subsequent focused results

The [follow-up report](semantic-remaining-report.md) and [complete ledger](semantic-remaining-ledger.tsv) record the later corrections, retired cases and remaining failures.
