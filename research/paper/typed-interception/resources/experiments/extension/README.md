# Fourth-arm extension

## Contract

Introduce VectorKernelJob -> VectorKernelArtifact to the original three-arm application family. Both languages use the existing source-service contract, result replication, typed operation algebra, authority wrappers, and runtime dispatch. Python additionally exercises callable mapping and explicitly correlated union results.

The experiment copies the qualified applications into temporary directories, refuses inconsistent snapshots, applies checked source anchors, and runs the existing test suites together with new fourth-arm witnesses. The original sources are not edited.

## Measured result

| Language | Changed source files | Added lines | Removed lines |
|---|---:|---:|---:|
| Java | 4 | 55 | 2 |
| Python | 8 | 73 | 5 |

These are textual edit counts for the complete existing collection of baselines, including imports, formatting and declarations. They exclude the harness and new witnesses; they are not normalized effort or minimal edit counts. Python has additional experimental baselines, so totals must not be interpreted as a head-to-head language productivity ranking.

Java's generic reflective mapping and typed combinator remain unchanged. Its source interface, mapped interface, typed decorator and operation declarations, dispatcher, and capability forwarders are extended. Python's generic dynamic and ParamSpec combinators remain unchanged; the explicit runtime registry, overloads, typed decorator, operation declarations, correlated union and dispatch branches are extended.

## Qualification

- Java 17: strict compilation, 12 existing runtime scenarios, four expected compile-time rejections, and the dedicated fourth-arm witness.
- Python 3.12: 27 passing pytest cases, mypy strict positive suite (16 files), Pyright strict positive suite, five expected rejections per checker, and the existing exploratory probes.
- Fourth-arm witnesses verify concrete artifact type, worker identity, output content, generic load, broad dispatch, restricted and gated invocation, deferred revocation, and rejection of a mixed pair.
- Both experiments in the recorded tranche used identical source fingerprints.

## Evidence

- evidence/changes.json: per-file edit counts.
- evidence/java.patch and evidence/python.patch: exact source changes.
- evidence/inputs.json: SHA-256 input fingerprints.
- evidence/verification.log: commands, output and exit statuses.

Run the command documented in ../README.md. Anchor-based edits are deliberately scoped to this fixture; if source structure changes, update the experiment instead of silently weakening an anchor.
