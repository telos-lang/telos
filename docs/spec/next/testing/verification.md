# Testing specification verification record

Status: **informative conformance and implementation-status record**, revised 2026-11-21.

## 1. Scope and baseline

This record separates normative behavior from implementation progress.

The second documentation audit was grounded against feat-attributes after the
testing architecture commits and current test/attribute work. The exact branch
head may advance independently; implementation claims below are source-shape
claims, not a statement that the future architecture is already complete.

Normative owners are the other documents in this subtree; implementation
architecture is under ../../arch/testing/.

## 2. Required conceptual separations

The documentation now consistently requires:

~~~text
package != target
module != target
inference provenance != target identity
target discovery != module discovery != test registration
stable TestId != ArtifactIdentity != TestEntryId
TestId != TestInstanceIdentity
descriptor != execution authority
catalog != execution request
runtime lane != source lane
static test != dynamic child
event semantics != wire encoding
reporter != test truth
~~~

## 3. Current implementation mapping

Current feat-attributes implementation evidence includes:

| Capability | State |
|---|---|
| explicit [[test]] targets and authored [tests] development worlds | implemented |
| target identity includes package/kind/name locally in Archon | implemented |
| development worlds receive dependencies + dev-dependencies + package library | implemented |
| testkit Suite/Harness | implemented |
| reflection TestCatalog.discover over class methods | implemented migration bridge |
| structured System.hostEmit event channel | implemented |
| sentinel compatibility records | implemented |
| target timeout/crash supervision + restart | implemented |
| package-relative tests/source fixture discovery | implemented |
| lane-neutral Archon runtime/source identity | implemented interim model |
| TEST_CATALOG V1 readable without loading program | implemented prototype |
| V1 package-digest-derived 128-bit TestId | implemented prototype, not final stable identity |
| pre-run catalog name/TestId selection | implemented prototype |
| ARCHON_TEST_DESELECT/FILTER/EXCLUDE compatibility transport | implemented |
| automatic integration-root discovery | not implemented |
| default effective [tests] world | not implemented |
| synthesized production unit-test variants | not implemented |
| stable TestId / ArtifactIdentity / TestEntryId split | not implemented |
| direct selected TestEntryId request/invocation | not implemented |
| module-function static test registration | dependent on attribute applicability/completion |
| unified structured selection engine | incomplete |
| body-free static list across every target category | incomplete |
| static reflection-discovery retirement | not implemented |

Exact sources and compatibility boundaries are documented in
../../arch/testing/implementation-map.md.

## 4. Cross-specification status

The older package-model specification still declares explicit integration tests
only, authored [tests] worlds, and no production unit-test declarations.

Therefore default tests world, inferred integration roots, and unit-test
variants remain cross-spec pending until that owner is amended.

TEST_CATALOG V2 and stable persistent TestId encoding likewise require compiler
artifact/stable-identity owner amendments.

See [cross-spec-reconciliation.md](cross-spec-reconciliation.md).

## 5. Required certification matrix

The authoritative architecture checklist is
../../arch/testing/verification.md. At minimum certification must cover:

- default/effective tests-world validation and collision handling;
- file and directory integration-root discovery;
- no module-per-target recursion;
- unit internal versus integration external visibility;
- stable TestId across unrelated rebuilds;
- entry/artifact stale-plan rejection;
- target selector versus text-filter behavior;
- body-free static listing;
- positive selected-entry runtime requests;
- no filtered fixture/setup/property work;
- exact terminal accounting and pre-start infrastructure failure;
- schedule-independent seed/ordinal semantics;
- LIFO/non-masking cleanup;
- source/runtime plan composition;
- no duplicate direct + reflection execution;
- reporter/protocol compatibility.

## 6. Documentation validation

The documentation set must keep:

- non-empty Markdown files with status lines;
- balanced code fences;
- resolvable internal links;
- unique normative invariant definitions;
- synchronized MANIFEST.json hashes/counts;
- no claim that temporary prototype limits are normative semantics.

The manifest should record the revision actually hashed rather than an older
audit SHA after subsequent documentation changes.
