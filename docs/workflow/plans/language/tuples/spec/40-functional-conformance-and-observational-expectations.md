# Functional conformance and observational expectations

**Status:** Draft normative qualification specification.
**Depends on:** 00-ratification-and-end-state.md, 02-tuple-type-shape-and-open-lanes.md, 03-variadic-binders-as-tuple-values.md, 06-structural-ordinal-access.md, 07-structural-labeled-access.md, 08-structural-accessor-semantic-identity.md, 10-typed-tuple-public-api.md, 20-static-tuple-evaluation-and-slicing.md, 25-tuple-lookup-and-slice-shape-calculus.md, 27-portable-checked-tuple-evidence.md, 36-virtual-product-provenance-and-scalar-replacement.md, 38-rematerialization-and-product-optimizer-integration.md.
**Owns:** Tuple-specific functional acceptance evidence, independent oracle use, required observations and coverage. General directive grammar, attachment, comparison and runner authority are in ../../../tooling/expectations/spec/00–09; ../impl-spec/08-expectations-migration-and-qualification.md owns the Tuple corpus integration.

## Purpose

A feature is qualified only by observations of the actual admitted production implementation at the required boundary. A reference algorithm, source parser, focused host unit test, target fixture, successful execution and performance measurement are different evidence classes. No class automatically substitutes for another.

The same canonical checked semantics must hold on the ordinary source and optimized paths. Expectation directives describe observations, not extra source constraints, implicit casts or execution instructions. This specification establishes the six observation families required for Stable Tuples, not a separate general TelosDoc language feature. The later TelosDoc Expectations draft owns the target syntax and runner; the original parenthesized fixture dialect is a migration input.

## Historical authoring evidence and inventory

The live authoring baseline is HEAD c444b3e7670cf6b76e9f4fe9971f90b818411355 with concurrent dirty implementation changes. The fixture inventory at inspection contains 40 Telos sources: 21 root positives, 14 semantic negatives, 2 uncaught runtime failures, 2 artifact modules, 1 optimization input. A lexical scan counts 505 directives: value 239, type 208, runtimeType 22, staticValue 11, tuple.lookup.presence 14, tuple.lookup.slot 11. These counts are not executed tests or validated attachments. The new tuple-static-construction-keys.telos is a target G2a input for const/alias/shadowing. Earlier 30/39-file and 376/471-directive counts remain historical.

The Python reference log reports 13,659 top-level cases (102 explicit, 13,557 generated). G1d reports 325 semantic relation decisions, 325 x 4 runtime relation directions and 1,278 x 2 runtime membership decisions: 4,181 production decisions, of which 3,856 are runtime. Later G1 reruns are not additive new coverage. G2a/G2a2 focused test batches report 32 and 55 passing tests with overlap; G2a2 initially failed checked runtime probes at Universe refresh; G2a3 identifies and repairs contextual coordinate loss, reports four core tests passing before its imported-demand change, and records 70 distinct passing tests in that batch plus one adjacent static-constant failure and one source-denied acceptance failure (then ignored pending portable dependency closure; the subsequent G2a4 focused source-denied test passed). Do not sum overlapping batches or certify the later revision with earlier core tests. These are existing records, not new certification. No expectation runner is reported implemented at this baseline.

## Independent evidence layers

| Layer | Subject | Required limitation |
| --- | --- | --- |
| A: reference oracle | Integer/Symbol lookup, relation, construction, slicing, substitution geometry | Finite atom/label abstraction, not whole Telos nominal/scoped calculus |
| B: production semantic/metadata | Actual TypeStore, checker, scoped solver, static evaluator and wire validation | Direct host tests do not prove source syntax or VM behavior |
| C: production runtime | Actual runtime typing, native result, storage, dispatch, effects and GC | Correct value alone does not prove checked type or portability |
| D: source conformance | Parse, check, static and runtime observations, intended failures | Target fixture text is not a test run |
| E: independent integration | Source-denied, incremental, adversarial executable and mode parity | See 41; valid source alone cannot authorize imported products |
| F: physical evidence | Allocation, work, complexity and performance | See 42; no inferred allocation result from source expectations |

Each gate requires the relevant layers. An unbounded proof in 25 is not replaced by bounded witness enumeration. Likewise an analytical proof cannot certify that the production implementation faithfully consumes its result.

## Reference and production differential contracts

The existing oracle is ../scripts/verify_tuple_shape_calculus.py with independent JSON cases under ../scripts/cases. Run it from the plan root using python3 -B scripts/verify_tuple_shape_calculus.py (optional --domain and --json). Keep explicit expected cases and independent concrete selection predicates separate from the analytical path. For the raw-affine proof, test both sides of breakpoints, final unbounded slope and late crossings; retain the historical nonempty 10..-10 counterexample. A passing finite witness set is evidence, not proof of universal behavior.

G1 already has a real adapter: ../scripts/export_g1_production_cases.py, telos-semantic/tests/fixtures/stable_tuple_g1.json and telos-semantic/tests/support/stable_tuple_oracle.rs. Use --check to verify generated corpus identity without rewriting it. Production checks use existing filters stable_tuple_production_relation and stable_tuple_production_runtime. Extend this approach to G2/G3 rather than replacing it with an unrelated model. Case IDs, schema, oracle revision and generated artifact digest are recorded; do not regenerate expectations from production output.

Parse arbitrary-precision key values losslessly. Map finite atom fixtures to actual disjoint nominal test types only where that mapping preserves the intended model. Add production-only cases for overlapping/subtype nominal payloads, scoped kinds, symbolic substitution, dependent inhabitance, actual budgets and cancellation, recursive normalization, and exact canonical identity versus mutual admission. Include invalid and blocked results independently of the positive relation grid. A nondefinitive outcome is not a refutation or success.

For lookup compare payload, presence, fixed slot and origin candidates where exposed, not just a joined type. Same payload at different coordinates is not fixed-slot proof. For slicing verify exact versus envelope policy, actual visible values and runtime membership. The independent model's result is not permission to approximate unsupported production facts.

## Expectation syntax and attachment

Use the canonical dotted directive grammar and general attachment/activation rules in ../../../tooling/expectations/spec/{03,04,05,06,07}. The existing 505 directives use the historical parenthesized dialect; retain those source bytes as a migration baseline until a deterministic conversion or explicitly selected temporary compatibility reader is implemented and qualified. Do not silently fall back to legacy parsing. Tuple obligations require the six canonical observation families below. For the existing binding fixtures the subject is the independently checked initializer root. General expression, binding, module and case observations are owned by the TelosDoc plan, not restricted by this corpus.

telos-doc/src/parser.rs and directive.rs implement a fixed documentation directive vocabulary; telos-semantic/src/documentation.rs attaches ordinary declaration docs. telos-test-support/src/expectations.rs is existing baseline diagnostic infrastructure, not the new observer. Reuse these appropriate seams without assuming existing local initializer attachment support. Test-only activation may consume validated expectation directives from the documentation stream; ordinary unrelated diagnostics remain unchanged. Do not rewrite source into assertion calls or introduce implicit contextual type information.

| Namespace | Observation and comparison |
| --- | --- |
| value | Actual executed structured value against restricted data pattern, including exact Symbols, ordered lanes, nested products and variants |
| type | Canonical checked initializer type under its lexical/generic declaration context, before optimization |
| type.runtime | Actual observed value's canonical exact visible runtime type, not static annotation |
| value.static | Actual checked static evaluator product, including typed static identity where applicable |
| tuple.lookup.presence | Checked fact at the exact admitted lookup/projection site, not inferred from successful execution |
| tuple.lookup.slot | Checked optional fixed lane coordinate; None means no fixed coordinate, not missing evidence |

Expected types are resolved independently after the ordinary checked initializer product is established, in the same legitimate lexical/generic context. Compare canonical declaration identity after normalization, not printed text, mutual subtype or assignability. Distinguish declared binding type and initializer type. Generic body observations retain scoped/dependent identity; ground instantiated observations are separate. Expected patterns cannot invoke arbitrary guest computation or overloaded equality just to recognize data.

A value.static directive with a value pattern checks the structure of the actual static evaluator product; it does not, by itself, assert exact typed identity. For example, None does not distinguish Option<Never> from Option<Int>. Where exact typed static identity is required, pair the pattern with a separately established expected static type and a host-level comparison of the authenticated typed static product under 19/28. An initializer type directive alone is not proof of the actual static product's type. No extra typed-static directive is required for this corpus; record the typed host observation as a separate obligation, not an implicit new directive.

Presence/slot directives attach to the initializer's checked root operation (after only transparent syntactic grouping), using its owner-qualified expression identity and canonical admitted lookup/structural evidence. For tuple[range].at(0), the root is at(0), not the inner slice. Do not search nested facts for a match. Missing, multiple incompatible, or unresolved evidence is Fail or Blocked according to the prerequisite state, never None/Conditional by default. Multiple linked fields of one canonical checked fact are not ambiguity.

All executed required value/type.runtime observations must satisfy the expectation; each required site executes at least once. Record frame/instantiation identity where needed. No vacuous success for unexecuted sites. Record attempted, executed and matched observation counts separately per site and instantiation. Every active required site must execute at least once and every occurrence must match; sampling is not an alternative qualification policy. If instrumentation changes escape/realization, retain ordinary uninstrumented semantic/effect controls; do not certify ordinary effect order from an observation run that executes additional guest code. Physical evidence always uses the separate uninstrumented path (42). A value.static observation is not optimizer-folded runtime output. Presence distinguishes Guaranteed, Conditional, Impossible and the separate Uninhabited outcome; unresolved/blocked/missing is not Conditional. Slot absence is not absence of the entire fact.

## Phase and failure protocol

| Fixture class | Required outcome |
| --- | --- |
| Positive | Parse and ordinary check succeed; static and runtime observations run as applicable |
| Semantic negative | Parse succeeds, checker rejects intended site/reason; unrelated bootstrap/parser failure is not success |
| Uncaught runtime failure | Check and compile succeed, then intended canonical runtime error |
| Catchable failure | Actual catch/error authority and effects as declared by source |
| Hostile artifact/host tests | Intended rejecting boundary before publication; see 41 |
| Optimization input | Ordinary semantic parity, separate uninstrumented physical qualification (42) |

Legacy negative fixtures use header comments for phase/reason. Migrate to canonical diagnostic/error observations only when the general TelosDoc protocol (spec 07/09 in its own plan) can preserve the intended phase, identity, site and message. Keep host-level coverage where the new syntax cannot express the exact contract. Bind actual stable diagnostic/error identity and location where available; transitional host DuplicateProductLabel is not an invented guest Error subclass. An unrelated error cannot satisfy a negative fixture. Explicitly distinguish intended parser negatives added later from existing semantic negatives.

## Result model and coverage ledger

~~~rust
enum QualificationStatus { Pass, Fail, Blocked, NotRun }
struct ObservationResult {
    site: OwnerQualifiedSite,
    namespace: ExpectationNamespace,
    expected: CanonicalObservation,
    actual: Option<CanonicalObservation>,
    status: QualificationStatus,
    reason: Option<StableFailureAuthority>,
}
~~~

Logical record only. A failed assertion on the intended path is Fail. A prerequisite preventing the path from being exercised is Blocked with exact failure and dependency. NotRun means no attempted observation. Pass requires actual expected observation and provenance. A fixture passes only if every required phase/directive passes. Record per-fixture status separately from directive status and generated witness count; do not inflate passing test totals by multiplying assertions or adding reruns.

Use the common evidence envelope and manifest in 43; expectation observations are one evidence class, not a second release ledger. Every result includes source/corpus digest, compiler/Universe/binary identity, relevant dirty content fingerprints, mode/features, exact command, exit status, expected and actual phase/authority, and supporting raw evidence. Use stable cross-store identities; local IDs are allowed as debugging details, never as independent identity comparison. Report coverage by namespace, fixture class, primary gate and invariant. A new or modified fixture invalidates its prior pass unless equivalent authority is explicitly demonstrated.

## Coverage matrix

| Gate | Required functional domains |
| --- | --- |
| G1 | Canonical shape/Unit, order, both tails, typed Any identity, kinded validation, semantic/runtime parity |
| G2 | Exact Symbols, prefix-safe construction, const/alias/shadowing, nonliteral demand/cycles, expansion order, open solver and variadic substitution |
| G3 | Int/Symbol/union lookup, fixed versus variable coordinate, lane/type members, Map and slice calculus |
| G4 | Exact canonical callable authority, safe/raising behavior, Some/None/nested Option, generic and erased calls |
| G5 | Ordinal parsing, Float/chained syntax, named behavioral miss/collision, immutability, checked structural reads |
| G6 | Static backing/evaluation, rest capture/replay, descriptors, reified calls, package and proper identity cutover |
| G7 | Root/view/virtual/window/metadata representation parity, escape/reentry/GC, optimizer legality |
| G8 | Complete matrix, source-free/incremental, performance and release evidence (41–43) |

Preserve the concrete fixture-to-gate mapping in impl-spec/08, including the static construction key input under G2a. Additional production cases may be host or source tests as appropriate: arbitrary precision, static demand exhaustion, negative getter dependency, nested projection offsets, disabled ephemeral optimizer, represented Data effects, hostile certificates, view overlap/hidden labels and failure order. Do not treat new source inputs as proof of implemented coverage.

## Qualification protocol and exit

Check independent oracle and generated corpus, run focused host tests, then the ordinary parser/checker/VM fixture driver on coherent Universe authority. Run mode parity on ordinary checked products and errors, including uninstrumented source for effects and separate physical measurements. Source-free paths use independent relocation under 41. Report blockers instead of hiding them by rewriting target syntax, relaxing expectations, using stale Universe authority or ignoring active failing tests.

A completed functional gate has an explicit obligation-to-evidence mapping with zero unresolved required observations. Focused passing subsets may be recorded and used for safe development overlap, but cannot close a broader gate. No full fixture qualification or expectation implementation is claimed by this document.
