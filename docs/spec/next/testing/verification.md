# Testing specification verification record

Status: **informative conformance and implementation-status record**, revised 2026-11-21.

## 1. Scope

This record separates normative target behavior from implementation progress.
The normative owners are the other documents in this subtree; implementation
architecture is owned by ../../arch/testing/.

## 2. Architecture/specification consistency checks

The testing specification requires these distinctions:

- package != target;
- module != target;
- target discovery != module discovery != test registration;
- stable TestId != artifact TestEntryId;
- descriptor observation != execution authority;
- runtime tests != source/toolchain execution lane;
- static tests != runtime-created dynamic children;
- reporter/transport representation != testing semantics.

The architecture subtree must preserve each distinction.

## 3. Current implementation mapping

At the feat-attributes baseline used for this revision, implementation evidence
includes:

| Capability | Status |
|---|---|
| explicit runtime test targets/development worlds | implemented |
| common testkit Suite/Harness runtime | implemented |
| structured host event channel | implemented |
| sentinel compatibility records | implemented |
| runtime target timeout/crash supervision and restart | implemented |
| source fixture discovery and structured matching | implemented |
| lane-neutral Archon identity/filtering | implemented |
| TEST_CATALOG V1 artifact metadata | prototype |
| pre-run catalog TestPlan/deselection | prototype |
| automatic integration-root discovery | not implemented |
| synthesized library unit-test variant | not implemented |
| stable TestId / artifact TestEntryId split | not implemented |
| direct selected TestEntryId invocation | not implemented |
| body-free static list across all target kinds | incomplete |
| static reflection-discovery retirement | not implemented |

Exact source paths and compatibility bridges are documented in
../../arch/testing/implementation-map.md.

## 4. Required certification matrix

Completion requires tests demonstrating at least:

1. several test-bearing production modules remain one library unit-test target;
2. an unreachable source file containing @test does not join the unit target;
3. tests/foo.telos creates exactly one integration target;
4. nested integration helper modules do not become independent targets;
5. unit tests receive intended target-internal visibility;
6. integration tests cannot bypass package visibility;
7. static listing invokes no test bodies;
8. stable TestId survives unrelated package rebuild changes;
9. TestEntryId is rejected against the wrong artifact generation;
10. descriptors cannot be converted into arbitrary callable capabilities;
11. excluded static tests receive no invocation;
12. every started selected test obtains one terminal outcome;
13. target crash/restart does not rerun already completed cases;
14. source and runtime tests coexist in one workspace plan;
15. dynamic children do not mutate the static catalog;
16. explicit test targets remain usable with conventionally inferred targets;
17. reporter selection changes no test selection or truth.

## 5. Documentation validation

The documentation set should be checked for non-empty Markdown, balanced fenced
blocks, resolvable relative links, unique testing invariant identifiers, and a
synchronized MANIFEST.json.

Implementation status must be updated when prototypes land; normative documents
must not be rewritten merely to mirror temporary implementation limitations.
