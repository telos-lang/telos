# Audit coverage and open checks

[Audit index](README.md) · [Law index](law-index.tsv) · [Evidence](evidence/README.md)

## Language rules

The [type registry](../../../spec/lang/typing/type/README.md) contains
408 distinct law IDs in 23 family files. The tab-separated index records the
ID, declared name, owner relative to that directory, line, strongest evidence
in this pass and relevant finding numbers. It excludes headings, examples
in the registry README and workflow ticket IDs. The registry does not
enumerate every language or architecture obligation. In particular,
hashing and proof immutability have separate owners.

| Index value | Rows | Meaning |
|---|---:|---|
| counterexample | 15 | At least one concrete instance disagrees with the rule under the conditions in the linked finding. Several laws can describe the same failure. |
| control | 10 | A positive or negative check matched the rule on particular operands. A control cannot qualify a whole law. |
| context | 14 | The rule supplies a premise or identifies a risk. No direct pass or failure is assigned. |
| open | 369 | No classification in this pass. |

For T1029 compare the two sessions after the list mutation. At that
point the current assumptions, IDs and query are the same. For T1053 and
T1054 static and runtime observations agree on the sampled programs. Both
can be wrong together. For T0668 equality succeeds even though hashing
fails. Use the findings for these distinctions when reading the index.

To extend the index, match each `@id(Tnnnn)` and following `@name(...)`
at the start of a line under `type.*.md`. Join on the ID, compare the name,
refresh paths and line numbers, and keep new IDs open until examined. A
removed or renamed rule needs authority review. A test count or a text
match is insufficient to close a law.

## Package adversarial fixtures

The [verification plan](../packages/telos-semantic/implementation/03-verification-and-parity.md#L33)
specifies A01–A15. The table describes inspected test bodies. No package
test is reported as passing in this checkout. Where the [isolated engine](evidence/engine.txt)
adds executable evidence, the row gives the output lines.

| Case | What the current fixture checks | Remaining distinction |
|---|---|---|
| A01 | [Two stores](../../../../packages/telos-semantic/tests/relation_test.telos#L966) allocate the same raw ID for different declarations. | The assertion ends after establishing the collision. Cross the boundary at an actual checked consumer and verify rejection or explicit translation. The [session](../../../../packages/telos-semantic/src/session.telos#L108) places ownership on callers. |
| A02 | [Relation test](../../../../packages/telos-semantic/tests/relation_test.telos#L976) checks the unassumed side. [Session test](../../../../packages/telos-semantic/tests/session_test.telos#L133) checks a lexical proof, transitivity and a different environment at line 207. | Lines 28–32 reproduce isolation on alternating hits. Lines 52–58 expose the separate stale assumption problem in SA-11. |
| A03 | [Direct queries](../../../../packages/telos-semantic/tests/relation_test.telos#L985) use 0 then 64 steps on the same reflexive pair. | Lines 69–73 cover a nontrivial retry and zero proof allocation. Neither experiment shares a budget-sensitive session cache across retries. |
| A04 | [A inherits B and B inherits A](../../../../packages/telos-semantic/tests/relation_test.telos#L996). The query asks for the direct A to B edge and accepts any outcome. | Demand an unreachable third type to force traversal around the cycle. Repeat and compare the terminal class and resource bound. |
| A05 | [Conditional conformance](../../../../packages/telos-semantic/tests/conformance_proof_test.telos#L514) requires itself and expects a dependency cycle. | Also check a cycle through two distinct subjects, an independently grounded alternative and a noncyclic sibling. |
| A06 | [Direct proof](../../../../packages/telos-semantic/tests/conformance_proof_test.telos#L395) requires Blocked. [Session proof](../../../../packages/telos-semantic/tests/conformance_proof_test.telos#L548) expects two conflicting implementations on overlapping concrete and generic heads. | Distinguish a genuinely unresolved condition from two applicable candidates. Record which API owns completeness and where it obtains that evidence. |
| A07 | [Witness check](../../../../packages/telos-semantic/tests/witness_test.telos#L292) pairs the exact result with a same-name missing result type and requires Blocked. | Show that the blocked reason is the competing signature. Resolve it both ways and inspect the resulting evidence. |
| A08 | [Session test](../../../../packages/telos-semantic/tests/checking_query_parity_test.telos#L227) invalidates two subtype cache entries and checks a counter. | No implementation is added. Follow a missing conformance through add, remove and undo. Compare the decision, proof, diagnostics and unaffected entries with cold sessions. See SA-13. |
| A09 | [Same test](../../../../packages/telos-semantic/tests/checking_query_parity_test.telos#L259) requires a proven cache hit with a truncated two-event trace. | Compare cold proof roots with tracing off, a zero trace budget and a truncated trace. |
| A10 | [Named diamond](../../../../packages/telos-semantic/tests/relation_test.telos#L1060) requires a nonempty store for a generic superclass derivation. | Lines 33–36 inspect both edges of a real shared child. Lines 49–51 then expose a mutable premise list in SA-12. Repeat for distinct intermediate parents and the unified arena. |
| A11 | [Substituted superclass](../../../../packages/telos-semantic/tests/relation_test.telos#L1023) requires `Sub<Int> <: Base<List<Int>>`. | Assert the actual substituted premise and owner. [Separate ancestry coverage](../../../../packages/telos-semantic/tests/relation_test.telos#L609) helps distinguish a malformed path from mere reachability. |
| A12 | [Projection test](../../../../packages/telos-semantic/tests/projection_refutation_test.telos#L161) supplies a Box declaration and asserts Blocked on a projection in an invariant argument. | Check the specific missing authority, then supply a witness and compare positive and negative results. |
| A13 | [Named conjunction](../../../../packages/telos-semantic/tests/relation_test.telos#L1071) tests a source intersection, a sufficient search, and allows either Refuted or Blocked. | Lines 41–45 use a source union, verify the blocked member comes first and obtain Refuted from a required failing premise. |
| A14 | [Target union](../../../../packages/telos-semantic/tests/relation_test.telos#L1080) has a blocked branch and a failed branch. | Lines 37–40 independently refute both branches and obtain Blocked from their sufficient search. Compare SA-02 before using Rust as a parity oracle. |
| A15 | [Analysis tests](../../../../packages/telos-semantic/tests/analysis_test.telos#L101) exercise ready, invalid and blocked envelopes. | No inspected test shows malformed user source and a distinct unsupported construct in one workspace with origin-preserving diagnostics. |

## What the package gates still need

Use [the package roadmap](../packages/telos-semantic/implementation/02-roadmap-and-slices.md)
for the intended gates. The [handoff](../packages/telos-semantic/implementation/HANDOFF.md)
records a prior build. The current standalone package copies failed
semantic analysis. The in-tree runtime suite and facade were not run.

| Gate | Highest-value evidence still missing |
|---|---|
| G0, build | A current library check, runtime suite and facade check after the eight diagnostics are understood. Keep prior receipts tied to their binaries. |
| G1, relations | A01–A04, the two reducer cases above and proof immutability. [Decision versus derivation](../../../../packages/telos-semantic/tests/relation_test.telos#L836) checks six pairs and allocation counts. Include indeterminate self-pairs and changed assumptions. |
| G2, conformance | A05–A07 plus proof ownership across the two stores. Compare an unresolved rival, a refuted rival and two applicable candidates with their distinct evidence. |
| S4, refutations | A12 plus environment-sensitive negative certificates. [The public method](../../../../packages/telos-semantic/src/session.telos#L435) passes an environment ID. Establish how the selected negative rule excludes an applicable assumption. |
| G3, inference | Replay all original constraints for each returned solution. Investigate SA-06 through SA-08 before relying on materialized generic call evidence. |
| S6, bodies | SA-09 and SA-10 through parsed functions, checked expressions, recorded calls and diagnostics. |
| G4, reuse | A08 and SA-11 through SA-13 under an actual edit, including new authority, invalidation and an unaffected product. |
| G5, parity | Compare decisions and proof roles against a shared language oracle. Run two fresh self-analyses on actual package sources. [The current test](../../../../packages/telos-semantic/tests/checking_query_parity_test.telos#L122) uses two synthetic modules in one process and compares only type-store node counts. |

The public Rust engine needs independent review even where the package
agrees. The required Never Record is one shared failure. A false Rust
refutation and an inconclusive package answer are a different kind of
disagreement. Keep those cases separate in any differential corpus.
