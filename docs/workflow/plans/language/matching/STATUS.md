# Status

> [T0231 — Complete pattern matching across semantic and executable paths](../../../tasks/open/lang.pattern-matching-closure.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


## Baseline

- Date: 2026-11-30
- Worktree: `/Users/altunhasanli/telos-lang/.worktrees/const-data`
- Branch at audit: `feat/const-data`
- HEAD: `d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8`
- Tree state: already dirty with unrelated dispatch/callable/Universe/collection/semantic/runtime changes.
- This plan must not revert, stage, reformat, or absorb unrelated edits.

## Planning maturity

Repository audit: **implementation-grade for C1; C2/C3 retain explicit C0 specification gates.**

The plan now separates:

1. normative/current language contracts;
2. observed implementation behavior;
3. implementation architecture;
4. unresolved language gates;
5. checkpoint execution.

## Confirmed implementation facts

1. `Pattern` currently contains Wildcard, Char, Name, Tuple, List, Variant, Or, Record, Map.
2. `name is T` is normative but absent from Pattern syntax/semantic IR.
3. Variant patterns are declaration-backed and retain exact-case/GADT products.
4. Match lowering is emitted only from semantically proven exhaustive MatchResolution.
5. Runtime refutable patterns stage bindings and commit only after whole-pattern success.
6. Match scrutinee evaluation is explicitly once.
7. `for` lane mismatch currently raises; existing `for` is not a filtering pattern site.
8. Semantic sequence resolution currently recognizes List/Array/Vector.
9. Runtime List pattern emission currently exact-tests List, creating a phase mismatch for Array/Vector acceptance.
10. Record AST supports `**rest`, but `PatternResolution::Record` and `ExecutablePattern::Record` retain only fields; this requires C2 closure.
11. Static List rest supports only wildcard child.
12. Static Map pattern returns NoMatch unconditionally.
13. Static Data product values are currently handled in the Variant matching branch.
14. Record/Map coverage remains opaque.
15. Tooling witness/source formatting needs round-trip correction.

## Current phase

**C0/C1 preparation.**

C1 can begin without product syntax decisions because `name is T` is already ratified.

C2 must not close Sequence/Record/Map parity until C0 records their exact language contracts.

C0.D4 was ratified on 2026-12-01. C3 nominal Product syntax is authorized; implementation and remaining C2 dependencies are still open.

## Immediate implementation order

1. Complete C0 decisions that affect live forms.
2. Implement C1 type patterns.
3. In C2, fix semantic/runtime domain mismatches and lost rest semantics before adding coverage precision.
4. Implement C3 against the ratified product syntax; coordinate with C2 and the collection P10 structural work.
5. Close artifacts/incremental/tooling in C4.
6. Profile/optimize in C5.

## Completion accounting

A checkpoint receipt should record:

- files changed;
- invariant IDs affected;
- requirements-traceability rows closed;
- tests added/run;
- blocked questions;
- artifact/incremental impact;
- performance impact where relevant.

Do not mark a checkpoint complete on parser or runtime tests alone.

## 2026-12-01 — C3/P10 implementation evidence

The nominal product projection kernel now exists in data_semantics.rs
(NominalProductProjection, DataProjectionCoordinate). It establishes canonical
owner/type, viewer-filtered shape, distinct positional/labeled/key coordinates,
duplicate rejection and exact visible completeness; structural reflection
reuses formation. Six structural reflection tests passed. This advances
C3.P2/P3/P4 foundations, not C3 source/IR execution. The source-denied
exact-case slot regression passed; static Variant matching no longer treats
Data as a variant or substitutes an arbitrary positional field. See the
COLL007.C1.P10 receipt for evidence and remaining work.


## C3 continuation — dedicated nominal product observations (2026-12-01)

Implemented Product resolution and recursive DataComponentId-bearing fields in
match_semantics, checker/pattern, proof freezing, provenance, phase evidence,
artifact roots, fingerprinting, static callable binding collection and static
matching. Contextual tuple/record patterns now use canonical nominal projection;
fixed declared fields retain exact specialized types. Named parenthesized patterns
are classified by canonical declaration and contextual variant candidates, not
capitalization. Ambiguous names are rejected. Empty all-hidden named products
are distinct from singleton variants. Complete-state coverage decomposes fixed
nominal products, retains hidden fields for inhabitation, and constrains only
selected canonical components. Public product witness summary is deliberately
opaque pending viewer-scoped structured witnesses. Runtime lowering performs
nominal membership and direct logical GetDataComponent operations, with staged
bindings. V33 adds a schema-gated portable Product proof node; import/export,
local contract validation, coordinates, duplicate and visibility checks are wired.

Verification (logs alongside receipt): core library check passed; focused
nominal semantic tests 4/4, contextual unordered regression independently passed;
contextual runtime product test passed after canonical Universe rebuild; matching
suite 186 passed/7 ignored with RUST_MIN_STACK=33554432; default-stack attempt
aborted in canonical Result self-match (cause not isolated). Subsequent named
Point/State semantic regression passed separately. Source-denied product provider
artifact regression passed, including mutated hidden-coordinate rejection,
consumer static evaluation and runtime execution. Runtime/artifact and broad
suite binaries precede the final named-classification patch; that patch was
compiled and tested at semantic level only.

Remaining: explicit applied and qualified braced syntax, declaration-site
irrefutability, expansions and rest semantics, generic template substitution and
reified generic runtime membership, full viewer-aware witness presentation,
upstream relocated component/type authority validation, and default-stack
regression investigation. Do not mark C3 complete. No changes staged or committed.


## C3 continuation — qualified targets and declaration sites (2026-12-01)

Implemented:
- QualifiedProduct AST retains explicit applied and module-qualified type syntax,
  tuple/record shape and source ranges. Plain Name(...) remains subject to
  canonical product/variant classification. Recursive source hashing, interface
  binding census, advisory facts, source index and syntax root traversal updated.
- Checker resolves explicit type targets against established subject domain.
  Fixed specialized nominal products distinguish Pair<Int> and Pair<Char>,
  named braced records retain canonical component IDs, all-hidden records empty.
- Applied product targets added to both runtime root censuses; executable
  lowering uses TypeTestReified before component loads, not erased class tests.
- Declaration sites resolve detached bindings, prove irrefutability, commit
  canonical binding IDs preserving mutability, and retain checked pattern sites.
  Runtime compiler stages observations, commits globals/locals only after
  successful observation, and releases temporary slots.
- V34 schema-gated Declaration pattern site tag, export/import/fingerprint and
  proof validation. Declaration proof requires known exact subject, Product root,
  unblocked nested Product/Binding/Wildcard tree, and ordered exact binding
  correspondence. No additional scratch allocation in proof validation.

Verification:
- Parser qualified product shape 1/1.
- Explicit-target semantic test 1/1, declaration semantics 2/2 (positive
  binding types and negative refutability).
- Static applied product discrimination 1/1 (7 and 11). Original fixture
  using Pair<Int>.read failed static call evaluation; non-generic Reader
  with separately typed input constants isolates pattern semantics and passes.
- V34 codec gate 1/1 and malformed declaration site rejection 1/1.
- Core library check and core test-binary compilation passed.
- Finalized program compilation and semantic lowering projection for both
  applied and declaration fixtures: 1/1. Includes local/global/mutable/let
  expression source and exact applied membership recipes. Kernel-only bytecode
  materialization attempt failed because universe:diagnostic.error was not
  registered; compile-only regression now tests the proper separate gate.
- Full runtime fixtures 0/2, both blocked before reaching user program by
  canonical Universe guest bootstrap: argument contract requires semantic
  callable metadata. Existing enum_singletons_and_independent_payload_cases_are_exact
  reproduces the same bootstrap failure. Exact missing method not isolated.
  Did not weaken argument-contract validation. Universe artifact rebuilt during
  verification; generated artifact remains modified and unstaged.
- Scoped whitespace and task registry/index checks passed.

Remaining: full guest runtime and source-denied V34 declaration verification,
module-qualified cross-package semantic test, generic template substitution,
expanded products, discarded rest patterns, viewer-aware witness presentation,
upstream relocation authority, static declaration destructuring (const binding
explicitly rejected; static callable destructuring not lowered), default-stack
regression. Initial declaration lane admits only nominal Product trees with
Binding/Wildcard leaves, not arbitrary nested anonymous patterns. C3 remains open.


## C1 continuation — membership and pattern-matrix stabilization (2026-12-01)

C1 remains open, focused tested. Closed-union coverage and disjoint blocked
membership evidence are implemented; subsequent duplicate binding, shared or
binding, nested coverage, artifact validation/rollback and reified/structural
runtime parity regressions pass. Static source value-domain pattern evaluation
passes. See [implementation receipt](../../../logs/planning/language/matching/journal/2026-12-01-c1-membership-evidence.md).
The broad matching baseline passed 198 enabled tests (7 ignored) before the
latest coverage changes; full integrated rerun remains required. No changes
staged or committed.


## C1 continuation — source static membership (2026-12-01)

Source-backed static expression membership and pattern parity implemented and
focused tested, including negation, exactly-once subject evaluation, checked
constant initializers, per-iteration evidence and incremental fingerprints.
Static proof failure no longer becomes false. Both documented TypePack
iteration baseline failures pass after direct kinded cursor integration.
Portable operational lowering and runtime-selected TestOf<B> RHS remain open.
See [journal](../../../logs/planning/language/matching/journal/2026-12-01-c1-membership-evidence.md) for evidence.

## C1 continuation — portable and bounded static membership (2026-12-01)

V36 portable static expression membership and callable lowering are implemented
and source-denied tested for the prior checkpoint. See
[journal](../../../logs/planning/language/matching/journal/2026-12-01-portable-static-membership.md).
H13 now retains relation terminal outcomes, uses the evaluator's shared query
budget and cancellation token, and treats open unions disjunctively. Generic
static target specialization passes the six-case source/canonical matrix.
Nominal Family<P> getter certification repaired; all 38 static callable tests
pass, as do the 20 focused membership unit tests and 13 type-pattern tests. Both source-free core package regressions pass (2/2).
See [bounded membership receipt](../../../logs/planning/language/matching/journal/2026-12-01-bounded-static-membership.md)
for exact results and remaining boundaries. Keep C1 open: runtime-selected
TestOf<B> RHS, full static-definition pattern portability, exhaustive
specialization/terminal-state coverage and integrated source-free parity are
not yet certified. TASK-0457 remains open.

## C1 continuation — structural membership and type-value carriers (2026-12-01)

Bounded structural target traversal, blocked pattern outcome propagation,
lexical target shadow protection, and the compiler-derived semantic
type-value lattice are implemented and focused tested. Runtime-selected
TestOf<B> operands still require executable carrier admission and witness
transport; tracked independently as TASK-0458. No schema change.
See [receipt](../../../logs/planning/language/matching/journal/2026-12-01-type-value-carrier-prerequisites.md).
C1 remains open; no full runtime/semantic parity claim.

## C1 continuation — runtime carrier admission (2026-12-01)

Initial internal TASK-0458 admission witness implemented and focused tested:
actual target and bound preserved, shared kernel atom certification, descriptor
context ownership, validation capability and Option viewer propagation. Prior
32 semantic and 2 source-free core gates recovered as passing; initial runtime
membership suite 8/8, final admission/context tests 4/4. See
[journal](../../../logs/planning/language/matching/journal/2026-12-01-runtime-test-carrier-admission.md). Guest carrier
representation, native operation bridge, runtime RHS, generic and structural
coverage and portable witness transport remain open. No schema change.

## C1 continuation — persistent runtime test carriers (2026-12-01)

Persistent VM-local TestOf evidence, generational lifetime and nominal GC roots;
internal asTest/admits/narrow operations with exact Option specialization;
canonical refined runtime carrier classification and class-object proper kind
recognition implemented and focused tested. Final core 7/7, semantic relation
24/24 and affected-crate check passed. See
[journal](../../../logs/planning/language/matching/journal/2026-12-01-persistent-runtime-test-carriers.md). Source
intrinsic lowering/native registration, static execution, runtime RHS and
portable artifact transport remain open. C1 and TASK-0458 remain open.

## C1 continuation — runtime test carrier lowering, runtime-selected `is`, and V37/V22 transport (2026-12-01)

Implemented and focused tested compiler-owned runtime `TestOf<B>` operations
(`SubtypeOf<B>.asTest`, `TestOf<B>.admits(_)`, `TestOf<B>.narrow(_)`) by
canonical `CallableId`, acyclic carrier dispatch promotion (`ClassObject(C) ->
Meta<C> -> TestOf<C> -> SubtypeOf<C>`, `Type -> SubtypeOf<Any>`), checked
runtime-selected `value is target` / `value is not target` with positive-only
upper-bound flow refinement and left-to-right exactly-once operand evaluation,
expanded total-target certification (tuples, open tuples, packs, open packs,
closed/anonymous/general records without parameter tails, and scalar/pure-structural
`Exact` values with nominal GC root retention), V37 semantic world transport
(`CallableTypeTestClassificationV1::RuntimeCarrier`), and V22 / ABI-12
executable artifact transport (4 carrier opcodes with full wire/semantic/operand
validation).

Verification: `telos-compiler-artifact --lib` 51/51, `executable_image_codec_test`
1/1, `telos-semantic --lib` 25/25, focused `telos-semantic --test semantic` 38/38,
`telos-core --lib` 14/14, and source-denied `telos-core --test core` 4/4 passed.
See [journal](../../../logs/planning/language/matching/journal/2026-12-01-runtime-test-carrier-lowering-and-runtime-is.md).
Remaining: `const native` static evaluation + static-to-runtime `TestOf<B>`
materialization, runtime-selected type patterns in `match`/`if let`, behavioral/
applied/generic carrier admission, static-definition operational match portability,
`TASK-0457`, and broader workspace/package certification. `TASK-0458` and `C1`
remain open.


## C1 continuation — bounded static carrier admission and checked type values (2026-12-01)

Implemented bounded and cancellation-aware static testability, correct paired
exact-value arena ownership, closed-target refusal as canonical Option.None,
preservation of terminal membership outcomes, and checked type-form evaluation
in ordinary value contexts. Focused admission regression passed twice; the
combined source-denied fixture now compiles as Rust but provider artifact
admission remains blocked on unsupported value-level type union. The
full-Universe semantic fixture remains blocked on SuppressedDependency.
No closure of TASK-0458 or C1 is claimed. See
[journal](../../../logs/planning/language/matching/journal/2026-12-01-static-test-carrier-admission-and-type-values.md).

Final focused verification: static membership 17/17; terminal outcomes 3/3.

## C1 continuation — checked const-native type union (2026-12-01)

Canonical type union execution, proper-kind conditional member lookup,
upper-bound refinement and bodyless native conditional impl provenance are
implemented. Semantic check and 17/17 membership tests pass. The combined
source-denied fixture now constructs its provider artifact and publishes
both certified carrier options and V37 pattern evidence; consumer analysis
remains blocked on the imported DYNAMIC_BOX_OPT pattern and target type
evidence. Semantic import certification and full-Universe publication remain
open. See [journal](../../../logs/planning/language/matching/journal/2026-12-01-const-native-type-union.md).

## C1 continuation — imported carrier binding and runtime materialization (2026-12-01)

The combined source-denied integration fixture now passes all exact
runtime output assertions. Validated applied type-value binding contracts
survive ordinary module checking and import, and reified materialization
preserves explicit Dynamic argument slots without relaxing ordinary ground
instantiation. Ground-recipe 3/3, existing runtime-carrier integration 1/1,
static membership 17/17 pass. Independent semantic import certification,
direct applied bound runtime verification, and remaining C1 work stay open.
See [journal](../../../logs/planning/language/matching/journal/2026-12-01-imported-carrier-materialization.md).

## C1 continuation — independent semantic TestCarrier import certification (2026-12-01)

Shared static testability now gates newly admitted paired and ordinary carrier
rows using authenticated local and dependency-prefix declaration authority,
bounded traversal, and fail-closed publication. Public graph-only import
APIs refuse carriers absent semantic-world authority. The production
negative regression covers valid, forged, nested and transactional rollback
cases, including raw-graph bypass rejection. Combined source-denied execution
passes with the gate; shared admission budget and static membership pass.
The previous applied-origin GC-root regression passed. Full-Universe
overlay publication, direct applied carrier bounds, and wider C1 work remain
open. See [journal](../../../logs/planning/language/matching/journal/2026-12-01-semantic-test-carrier-certification.md).

## C1 continuation — direct applied bounds and executable reification (2026-12-01)

Direct applied wildcard SubtypeOf/TestOf bounds now execute in both imported
const and live runtime paths. Schema 23 / ABI 13 adds ReifyTypeForm, retaining
the applied denotation in value position and nominal class identity for
class-side dispatch. Metadata-pool remapping fixed cross-package identity.
Extended and existing source-denied integrations pass; codec and core
opcode/operand tests pass. General applied reification, full-Universe
publication and remaining C1 work stay open.
See [journal](../../../logs/planning/language/matching/journal/2026-12-01-direct-applied-carrier-bounds.md).

## C1 continuation — general applied-type reification (2026-12-01)

Concrete/mixed nominal application and frame-grounded template reification
now preserve canonical arguments in runtime type values. Ordinary class-side
dispatch remains distinct. Inferred and explicit Type/SubtypeOf binding
classifiers reflect the value, and missing reification recipes fail closed.
Fresh Universe artifact build, existing and extended source-denied
integrations, and missing-recipe compiler regression pass. Generic membership
certification beyond the all-Dynamic fragment and wider type-value contexts
remain open. See [journal](../../../logs/planning/language/matching/journal/2026-12-01-general-applied-type-reification.md).

## C1 continuation — applied membership evidence (2026-12-01)

Related bare/erased generic subjects no longer become false merely because
specialization evidence is missing. Runtime subtype adapter preserves
incomplete refutations; focused kernel and both source-free package
integrations pass, including retained Box/List specialization checks.
Concrete/mixed total TestOf admission remains blocked on representation
coverage authority, not target descriptor reification. Semantic session
overlay still fails with SuppressedDependency.
See [journal](../../../logs/planning/language/matching/journal/2026-12-01-applied-membership-evidence.md).

## C1 continuation — static carrier semantic publication (2026-12-01)

Identified the prior overlay failure as a bare trait value recording a
nonexistent nominal DeclarationShell. Corrected trait-header dependency
tracking and causal rejection; replaced the invalid carrier fixture target
with proper but uncertified Box<Int>. Full-Universe carrier integration
(all ten assertions) and independent incremental trait rejection/recovery
regression pass. See [journal](../../../logs/planning/language/matching/journal/2026-12-01-static-carrier-semantic-publication.md).

## C1 continuation — early static carrier formation (2026-12-01)

StaticConstantDemandDriver and both session computed-key projection lanes
now supply mutable canonical store, hierarchy and declaration authority
without requiring conformance indexes. Full-Universe carrier integration
passes with cold transitive/direct computed keys and late constant-key
formation. Five existing computed-key regressions also pass. Public
immutable projection API retained. See
[journal](../../../logs/planning/language/matching/journal/2026-12-01-early-static-carrier-formation.md).

## C1 continuation — portable static-callable type values (2026-12-01)

Implemented separate TypeValue operational stack semantics, canonical
relocation/fingerprints and V38 wire tag 30. Source-denied package integration
and schema/reference validation pass. Executable conditional native type
union invocation remains blocked (ImplCallableMismatch); passing fixture
isolates direct type descriptors. Static-definition value-position lowering,
generic frame coverage and structural reification remain outstanding.
See [journal](../../../logs/planning/language/matching/journal/2026-12-01-portable-static-type-values.md).

## C1 continuation — executable proper-type union (2026-12-01)

Closed the specific conditional native union ImplCallableMismatch blocker.
Compiler-certified RuntimeTypeUnion uses canonical TypeStore normalization
and existing runtime member handles; executable schema V24 / bytecode ABI
V14. Source-denied static and runtime union operations pass, including
nested duplicate normalization and ordinary integer bitwise-or; three
unit tests and both portable-static integration tests pass. Other native
type operations and dynamic/first-class operator dispatch remain open.
See [journal](../../../logs/planning/language/matching/journal/2026-12-01-executable-type-union.md).

## C1 continuation — portable static-definition descriptor values (2026-12-01)

Value-result static definitions lower descriptor denotations through
TypeValue while retaining lexical reads and kinded TypeForm results.
Named value-domain descriptor arguments are supported in source and portable
evaluation; generic specialization and nested forwarding verified across
source-denied artifacts. Three portable static integrations and all 15
static-definition body regressions pass (three stale fixture contracts
corrected). No new schema. Mixed value positions in kinded-result bodies,
arbitrary computed static arguments and portable definition matching remain
open. See [journal](../../../logs/planning/language/matching/journal/2026-12-01-static-definition-descriptor-values.md).

## C1 continuation — position-sensitive static operational lowering (2026-12-01)

Canonical static definition lowering now propagates explicit Value/Kinded
lanes per expression consumer. Source-denied kinded definitions with local
descriptor mutation and direct membership subjects pass; the 15-test
static-definition suite passes. New opt-in publication trace identifies
remaining checker implicit kinded-join, unreachable-tail and combined
proof/membership condition gaps. Source-AST fallbacks, general computed
application arguments and independent static-definition pattern tables
remain open. See [journal](../../../logs/planning/language/matching/journal/2026-12-01-position-sensitive-static-lowering.md).

## C1 continuation — checked static reachability and short-circuit authorization (2026-12-01)

CheckedStaticBody publishes explicit unreachable statement ranges and
fingerprints them; canonical lowering omits certified unreachable tails.
Exact canonical Bool and/or selection is admitted for short-circuit
operations. Previously blocked combined proof/membership and guaranteed
return definitions pass source-denied integration. Three fingerprint and
15 definition-body regressions pass. Implicit kinded joins and scoped
iteration reachability remain open.
See [journal](../../../logs/planning/language/matching/journal/2026-12-01-static-reachability-short-circuit.md).

## C1 continuation — kind-aware static conditional results (2026-12-02)

Static definition checking retains a shared result kind across normally
completing conditional branches without inventing an exact denotation.
Implicit and explicit return validation consume the same helper. Source-denied
conditional specializations pass; 15 body regressions, mixed-category
negative test and proof-escape regression pass. No schema change. General
computed kinded arguments, higher-kinded coverage and portable definition
matching remain open.
See [journal](../../../logs/planning/language/matching/journal/2026-12-02-static-kinded-conditional-joins.md).

## C1 continuation — runtime reification and membership verification (2026-12-02)

Core R07/R09 and mixed-wildcard/structural recipe regressions compile and
pass; runtime_type_ 4/4, relation 6/6, membership 18/18. Runtime type-form
root collection is narrowed and the semantic-world carrier import
admission gate is confirmed. Three semantic integration filters pass
(38 tests); stale opcode count corrected and round-trip passes.
C1 remains open: T14 exact-case metadata format decision, T15
representation/alignment matrix, and T16 canonical intersection contract
are unresolved. G3/G4 and fresh Universe are not certified.
See [journal](../../../logs/planning/language/matching/journal/2026-12-02-checkpoint-c-runtime-reification-verification.md).

## C1 continuation — generated variant getter authority (2026-12-02)

Canonical-image fingerprint mismatch fixed by owner-tracked generated getter
publication and baseline replay protection. Six-revision incremental getter
regression, generated-callable 9/9, LSP completion, all-target workspace check,
R08 3/3 and R12 1/1 pass. ADT semantic sweep 373 pass, 3 fail, 10 ignored;
baseline not isolated. C1 remains open: T14/T16 contract decisions, T15
static/runtime per-root accounting and source-denied structural verification,
G3/G4 and fresh Universe. See [journal](../../../logs/planning/language/matching/journal/2026-12-02-checkpoint-c-generated-variant-getter-authority.md).

## C1 continuation — static type-relation kernel (2026-12-02)

Concurrent certification accounting and record metadata receipts are green;
contextual variant and existential fixtures now pass their focused filters.
T16 proper-type subtype/equivalence native registration, cost and bounded
decision kernel implemented; native cost tests 8/8, kernel 1/1. Source-driven
ten-constant regression fails: Ready method expressions lack selected callable
authority. T16 remains partial; no runtime activation or schema change.
Ordered data bodies require separate constructor-input and initialized
structural-component contracts, not a parser-only correction.
See [journal](../../../logs/planning/language/matching/journal/2026-12-02-checkpoint-c-static-type-relations.md).
G3/G4 remain open.

## C1 continuation — canonical TypeForm specialization publication (2026-12-02)

Canonical baseline now completes structural declaration products and publishes
enum/data semantic tables before forming inherent impl heads. The
TypeForm<Kind::Type> conditional set is populated (four members). Independent
source regression passes five direct subtype/equivalence values with no error
diagnostics. The original ten-case regression remains failing on top/bottom
and generic forwarding/union cases. No runtime activation, intersection
contract or schema change. See the follow-up in
[journal](../../../logs/planning/language/matching/journal/2026-12-02-checkpoint-c-static-type-relations.md).
T16/C1 and G3/G4 remain open.

## C1 continuation — proper type relation receiver classification (2026-12-02)

Canonical Type annotation identity, Any/Never denotations and kinded static
parameter descriptor classification corrected while preserving assumed
class-side conformance dispatch. Ten-case source regression passes all
values; static_definition_bodies 23/23; prior canonical immutability 1/1.
Portable source-denied type-relation package-chain regression added and
compiled; fresh Universe/package execution receipt not yet established.
See [journal](../../../logs/planning/language/matching/journal/2026-12-02-checkpoint-c-static-type-relations.md).
T16 runtime operations, intersection, C1 and G3/G4 remain open.

### Portable type relation verification receipt

Fresh Universe V39 artifact built and loaded. New source-denied regression
fails at provider definition publication: portable operational lowering
does not support the checked isSubtype/isEquivalent MethodCall expressions.
Exact-native source regression and full static_definition_bodies suite
remain green (23/23). See journal for logs, schema implications and next
implementation scope. No claim of source-denied execution or G3 completion.

## C1 continuation — V40 portable native type relations (2026-12-02)

Portable static-definition publication blocker resolved. TypeSubtype and
TypeEquivalent are version-gated binary operational tags; source and
portable evaluation share native metering and bounded relation kernel.
Fresh Universe V40 and source-denied provider/consumer package-chain
regression PASS (ten exact Boolean reductions plus VM output). Focused
wire round-trip and V39 rejection PASS, static_definition_bodies 23/23
before final test hardening. Artifact directory now advertises actual
semantic schema. No executable schema/ABI change. See journal for receipts.
Remaining T16 runtime operations, dynamic/first-class activation, general
equality/intersection, and G3/G4.

Final hardened verification: semantic suite 23/23, portable chain rerun
1/1 against fresh V40 Universe, artifact round-trip suite 22/23
(legacy V17 fabricated downgrade fixture remains failing).

## C1 continuation — V25 direct runtime native type relations (2026-12-02)

Implemented RuntimeTypeOp(Subtype|Equivalent), executable V25/ABI15,
with closed operand tags, old V24 union retained, exact checked dispatch
lowering, bounded canonical runtime relation and shared equivalence
budget. Added Any/Never reification roots. Core focused tests 6/6, opcode
manifest/codec 4/4, source-denied V25 package chain PASS (14 outputs,
including ordinary same-spelled method). Fresh provider/consumer artifacts
use prior verified V40 Universe. Dynamic/first-class invocation, general
equality/intersection and complete G3/G4 remain open. See journal.

Prior source-denied static type-value/relation regression sweep PASS 2/2.
