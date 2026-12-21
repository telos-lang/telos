# Normative supersession and release gates

**Status:** Draft normative qualification and governance specification; not an accepted language-wide decision.
**Depends on:** 00-ratification-and-end-state.md, 01-canonical-tuple-value-semantics.md, 03-variadic-binders-as-tuple-values.md, 04-unit-nullary-tuple-identity.md, 10-typed-tuple-public-api.md, 21-complete-tuple-type-reflection-shape.md, 31-artifact-versioning-compatibility-and-publication.md, 32-universe-tuple-surface-migration.md, 33-variadic-and-rest-producer-cutover.md, 34-proper-pack-identity-retirement.md, 35-private-lane-and-argument-machinery-consolidation.md, 36-virtual-product-provenance-and-scalar-replacement.md, 37-tuple-operation-fusion-and-elision.md, 38-rematerialization-and-product-optimizer-integration.md, 39-allocation-and-storage-transfer-optimization.md, 40-functional-conformance-and-observational-expectations.md, 41-source-free-artifact-and-incremental-qualification.md, 42-allocation-complexity-and-performance-qualification.md.
**Owns:** Final acceptance ledger, canonical language documentation transition, ratification/supersession procedure and release closure. This document does not itself supersede accepted TDRs or authorize production release.

## Purpose

Stable Tuples is complete only when the approved semantic rules, production compiler/runtime, Universe authority, portable artifact contracts, dependent packages, qualification evidence and canonical language specifications agree. A completed plan is not a completed feature. A successful focused test batch is not release qualification. No new language-wide normative change is made merely by writing this draft.

Preserve the historical rationale for Pack. Replace incompatible current rules through explicit amendments or supersession according to the decision registry, not by deleting historical evidence or silently rewriting it.

## Existing decision registry

docs/decisions/README.md describes the single Telos Decision Record registry: TDRs are historical decision evidence, canonical specifications are normative authority, accepted records have canonical numbers, proposed/retired records are unnumbered, and a superseded central ruling moves to retired with its former number retained. If a central ruling survives, retain the accepted record and name it under Amends in the new decision. Follow actual registry conventions and allocate accepted numbers only at ratification.

The inspected tree contains docs/spec/lang as the language specification surface. The decision registry text references docs/specs; resolve the canonical repository path/registry convention during release documentation review rather than create a second normative tree.

## Principal authority changes

| Existing decision | Current rule or preserved subject | Stable Tuples disposition |
| --- | --- | --- |
| TDR-0081 — Tuple and Record Are Transparent Structural Value Products | Tuple ordered lanes; Record unordered keys; structural exactness independent of representation | Preserve central rule; extend consistent Tuple/Unit semantics where needed, do not collapse Record |
| TDR-0090 — Structural static evaluation, Pack/Product/Sum reflection, and binding semantics | Pack first-class two-lane product, Pack() distinct from Unit/Tuple, rest captures Pack, Pack classifiers | Amend incompatible Pack sections with canonical Tuple/Unit, typed static Tuple, rest capture and retained private lanes; preserve unrelated binding/static/product/sum rules |
| TDR-0095 — Domain classifies static entities; kinds are intrinsic data; packs are values | Prefixed binder proper Pack value classifiers; public C3 pack domains retired; internal TypePack optimized representations remain | Amend proper classifier/reified value rules; preserve Type/Domain/Row, explicit kind polymorphism and internal lane meaning |
| TDR-0109 — Callable reflection preserves declaration shape | Callable reflection authority preserves declaration shape | Preserve central rule; amend only sequence/result surface where required |
| TDR-0049 — [] Is a Real, Overridable Selector | Behavioral subscript, not at lowering | Preserve ordinary dispatch; structural dot proof is separate and intrinsic lowering requires canonical selection |
| TDR-0075 — Range slicing uses normalized bounds | Range normalization contract | Preserve applicable normalization, explicitly reconcile Tuple-specific shape typing and view semantics |
| TDR-0048 — Performance strategy | Measure-first, behavior invariant | Preserve; physical claims require 42 |
| TDR-0084 — Canonical type-level terms and inference lifetimes | §§2,4–9: kinded terms, symbolic reductions, Pack-kinded inference, stable metadata | Preserve canonical/ephemeral split; amend public-domain examples and proper classifier bridge under 03/05/26/35; retain private kinded operations |
| TDR-0085 — Parameterized type members and symbolic projections | §4 result domains: Positionals -> TypePack, Labeled -> LabeledTypePack | Amend public Tuple members to proper Tuple types under 05; preserve domain-aware identity, symbolic residuals and private kinded members |
| TDR-0087 — Structural Map preserves shape | §§4,10,11 Tuple mapping, unconditional valid-index Map/At law, empty shape | Amend open/bottom-tail topology and Map/At law per 05/25; preserve valid closed fixed-coordinate law and independent private lane/RecordRow mapping |
| TDR-0088 — Closed compiler normalization of native type operations | Positionals: TypePack example; §§3–9 semantic normalization and closed operation set | Amend public lane result declarations; preserve canonical identity, deterministic compiler normalization and no type-member VM execution |
| TDR-0096 — Lazy runtime type reification | §§6–8 lazy materialization and TypeShape Applied/Union/Intersection/Projection Pack sequences | Amend proper sequence classifiers to Tuple under 21/22/24/32; retain lazy type-value algebra and closure policy |
| TDR-0101 — Classifiers are proper types | §§1–3 Pack classifier, Kind::Arrow parameter sequence; §5 sealed protocol | Amend proper value examples and public sequence classifiers under 03/32/35; preserve proper classifier, kind arrows, binder mode and bound-preserving protocol |

These thirteen records are the primary disposition candidates, including all nine accepted files found by the Pack/EmptyPack/PositionalPack/LabeledPack/CompletePack/TypePack lexical census plus four nonlexical authority records. TDR-0087 §10 must not be carried forward as an unconditional open/union law: a total lookup joins successful candidates and Never for no success; arbitrary F need not preserve joins or bottom and mapping may change tail closure. Apply exactly 05's fixed-coordinate/independent-equivalence conditions and 25's actual presence calculus. Do not amend unrelated Map semantics. Perform a complete authority/edge audit against the release revision; record exact clauses, old/new rule, retained central ruling, Amends/Supersedes edges, normative owner and evidence. Validate unique accepted numbers, former numbers, status directory and registry links, edge targets and absence of conflicting live rulings. Use any existing registry validator if available; no existing validator was established by this pass. The recommended disposition for 0090/0095 is amendment, since their central subjects include broader surviving static semantics and Domain classification. Final registry disposition requires review; do not retire an entire decision just because one section changes.

In particular, TDR-0090 contains an INC-P3-2 amendment note, and TDR-0095 explicitly supersedes that note's public C3 domain exposure. Preserve that history and the current distinction between private kinded lanes and proper value classifiers (03/35). Do not infer a new public TypePack feature from surviving compiler names or existing transitional Universe exports.

## Canonical language document inventory

The following inspected files contain Pack-related references. Not every occurrence is an incompatible rule; inspect context and resolved normative authority.

| Domain | Paths under docs/spec/lang |
| --- | --- |
| Products | product/README.md, product/recognized-products.md, product/composition.md |
| Callables | callables/arguments.md, callables/closures.md |
| Dispatch | dispatch/callable-reflection.md, interception.md, representation.md, route-sets.md, selectors.md, surfaces.md, transformers.md, typed-callables.md, typed-dispatch.md |
| Objects | objects/class-tower.md, classes.md, ellipsis.md, source-declarations.md |
| Reflection | reflection/authority.md, runtime-typing.md, structural.md |
| Typing | typing/associated-types.md, generic-constraints.md, static-evaluation.md, type-level-domains.md, type-members.md, type-values.md, type/type.kind.md |

Re-run the inventory at release time, including syntax/diagnostic/intrinsic rules, source examples, tooling, accepted registry and cross-links. Lexical search is a candidate discovery mechanism, not proof of normative completeness. Record per-document old rule, new rule, owner spec, amendment decision, affected examples, implementation evidence and status.

## Required canonical end-state rulings

- Tuple is the single proper ordered structural immutable product. Unit is its empty type/value identity. Record and nominal Data/Variant remain distinct.
- Canonical fixed/open shapes preserve ordered lanes, exact Symbol labels, proper payloads and independent tail states; admission-equivalent types need not have equal declaration identity.
- Prefixed binders capture canonical Tuple values/classifiers while retaining legitimate internal kinded lane composition and private invocation layouts. Preserve ordinary Domain and Row distinctions.
- Explicit checked Tuple calls derive mandatory static result/presence facts independently of optimization. Structural dot projection uses fixed lane evidence and named behavioral fallback rules; ordinary getters and behavioral subscripts remain behavioral.
- Static values, reflection descriptors, metadata and runtime recipes preserve canonical shape/value authority; no public proper Pack result or hidden empty carrier.
- Portable publication and compatibility obey 26–31; historical Pack is not universally translated by tag rename. Private builders and legitimate kinded lanes remain distinct from guest values.
- Qualified physical representations/optimizations preserve actual language observations, required effects and lifetimes. Mandatory performance contracts are supported by actual evidence rather than allocation promises.

Use existing language syntax and examples qualified under 40. Do not add unrelated syntax sugar, new kind syntax, general expectation namespaces, public cursor APIs or optimizer obligations through supersession. Resolve any discrepancy between the plan and existing authority explicitly before ratification. If implementation evidence reveals a required semantic change, update the owning specification, oracle/fixtures and affected dependencies, then rerun relevant qualification; do not silently amend through test expectations.

## Final gate mapping

Preserve the G0–G8 delivery graph in impl-spec/00 and the high-level ST roadmap. The following are evidence conditions, not a second milestone schedule.

| Gate | Required acceptance evidence |
| --- | --- |
| G0 | Provenance, specification/fixture inventory and actual test/measurement seams |
| G1 | Canonical proper/scoped formation, ordered relation/membership, normalization, contextual metadata/recipe validation and appropriate source-denied proof |
| G2 | Exact Symbol authority, checked source contribution plan and effects, static demand/cycles, open/symbolic solver and dependent lane bridge |
| G3 | Production lookup/slice algebra, proper type members, substitution and independent oracle differential |
| G4 | Checked canonical call selection, mandatory specialization and actual native result ABI/Option contracts |
| G5 | Parser/ordinal syntax, structural projection, named behavioral miss dependencies and portable executable proof |
| G6 | Dense canonical static/rest/reflection and Universe/package producer migration, proper Pack retirement and compatibility cutover (32–35) |
| G7 | Required qualified root/view, scalar/rest/forwarding and metadata optimization paths, GC/escape and physical evidence (36–39/42) |
| G8 | Complete functional, adversarial, source-denied/incremental, benchmark and normative documentation release matrix (40–43) |

Each gate has an explicit obligation-to-evidence ledger, applicable source and authority fingerprints, actual test outcomes, outstanding blockers and a rollback boundary. A prerequisite's focused pass cannot silently satisfy its broader release condition. Development can overlap behind unexposed interfaces as permitted by the delivery graph; publication requires coherent dependencies and validated native/executable authority.

## Historical evidence and current disposition boundary

The earlier G2a3 authoring snapshot reported G1a–G1f focused-tested with full release qualification open. G2a first slice and G2a2 parser/checker/static Record/native effect tests have focused passing evidence (32 and 55 passing tests, overlapping suites). G2a3 attributes and repairs the earlier range_map Universe refresh failure (scalar extent versus payload knowledge) and reports normal refresh and four focused core passes before its imported-demand change. It reports 70 distinct passing tests in the batch, one adjacent static-constant failure (product_constant_reduces_to_canonical_data_value, not independently bisected) and one source-denied acceptance failure at portable StaticConstant dependency closure, explicitly ignored pending repair. Do not treat the ignored case as passed or the earlier core tests as covering the later driver revision.

Subsequent G2a4/G2a5 logs report focused portable dependency-only constant and ordinary callable demand/replay passes; G2a6 reports local mixed-owner value execution and V57 local imported operational application authority. The 04:40 G2a6 V57/G2b log records 196 combined regression passes, including 65 inference tests, not additive to the earlier 120-test run. Proper open Tuple solver shapes are now focused-tested; kinded open lanes, complete binder/rest adapters and G2b acceptance remain open. General static-owner scheduling, cross-package/source-denied early application acquisition, dedicated executable fingerprints, durable contribution authority and static Tuple value/residual portability remain open. Consult the live implementation README and dated logs for current status; no gate is closed by this historical summary. The source expectation runner is absent per current records. G1f source-denied membership and attribute recipe relocation are positive scoped evidence, but the earlier top-level exported callable MissingRoute case, broader artifact parity, full workspace/release qualification and performance certification remain outstanding. The optimizer baseline audit in 36 identifies source-derived obligations, not newly reproduced regressions.

Retain unresolved requirements until implementation evidence changes their status; do not carry superseded historical failures forward as current blockers. This document does not close any implementation gate. The status snapshot is historical authoring evidence; current gate decisions use the live roadmap and validated logs, not these paragraphs alone.

## Release acceptance ledger

The logical release record contains:

~~~rust
struct GateAcceptance {
    gate: GateId,
    obligations: Vec<ObligationEvidence>,
    source_and_authority: ReleaseProvenance,
    status: QualificationStatus,
    blockers: Vec<Blocker>,
    rollback: CoherentBoundary,
}
~~~

Illustrative fields only. Each obligation links normative owner/invariant, implementation revision, fixture/case IDs, test command and raw result, relevant artifact or benchmark digest and final review disposition. Include every required test category; blocked, failed, skipped or not-run is not Pass. Separate mandatory contracts from optional future improvements explicitly. A waiver of a mandatory contract requires a ratified scope change, not a status field or arbitrary reviewer override.

Record exact compiler/Universe/VM provenance, native ABI/anchor digest, semantic normalization identity, schema compatibility matrix, source-denial proof, checked and runtime observation parity, migration deletion ledger, affected package closure, performance metrics and release documentation diff. Preserve previous logs and snapshots as historical evidence; never sum reruns as distinct coverage.

### Machine-readable evidence envelope

Use a versioned JSON manifest conforming to ../qualification/evidence-manifest-v1.schema.json (structural contract for qualification records, not a new production artifact format). Spec 43 owns its interpretation; 40/41/42 supply functional, portable and physical obligations respectively. No new mandatory language feature is implied by the evidence tooling.

A manifest names one primary frozen qualification snapshot, gate and obligation set, plus matched comparison snapshots as needed. The snapshot records HEAD, a digest of a sorted path/content manifest including relevant dirty/untracked inputs, compiler/VM binary, Universe and dependency artifacts when applicable, fixture/oracle corpus and specifications, toolchain and configuration. An absent compiler/VM/Universe field is admissible for a reference-only or documentation-only snapshot, never for a production pass that depends on it. Each run refers to that snapshot, exact command/arguments, configuration, exit status and content-digested raw evidence. Enabled/disabled, cold-control and observer-off comparisons may reference separate matched snapshots; record their permitted differences and compare canonical contract, not raw IDs. If any relevant input changes, use a new snapshot/run; do not attach old passes to the new revision without independently justified equivalence evidence and review.

Every obligation has a stable ID, owner spec/invariant, mandatory/optional flag, evidence class, expected criterion, status, linked runs and actual observation. Blocked names the prerequisite and responsible owner, Fail names the violated criterion, NotRun records no attempted qualifying observation. Pass requires actual evidence for the criterion; skipped, ignored, aborted-before-observation or missing results cannot be Pass. Negative tests may pass with expected nonzero exit only if exact phase/reason matches. Optional deferred work remains NotRun or Blocked with disposition, not an invented Pass.

Structural schema validation is necessary, not sufficient. A receiving acceptance check verifies unique snapshot/run/obligation IDs, all references resolve, content digests match immutable files, snapshot compatibility, full required obligation coverage (including 42 P01–P13), actual results and gate dependencies. Require gate Pass iff every required obligation passes with validated evidence and prerequisites; a missing required obligation blocks closure. No aggregate status may override this rule. Keep raw evidence and historical manifests unchanged; generate a new record on rerun. A report can be structurally valid and still fail acceptance.

## Release sequence and rollback

1. Close required semantic/portable implementation slices and qualification; repair and attribute bootstrap/runtime blockers under the existing authority.
2. Build and independently validate a coherent replacement Universe/compiler/runtime and dependency closure. Qualify required source and artifact paths, stale version rejection, and actual absence of proper Pack publication.
3. Qualify required physical contracts and full production/release tests; obtain actual evidence for the final feature configuration.
4. Prepare canonical language documentation amendments, new decision record proposal and registry edges. Review differences with the approved plan and evidence; no canonical numbering or accepted status before ratification.
5. Ratify the exact scope and compatible release authority together. Update accepted/retired records according to registry rules, canonical language docs, cross-links, migration guidance and release notes.
6. Publish only coherent compiler/Universe/native/runtime/artifact products and matching documentation; record the exact release boundary, remaining optional work and recovery path.

Do not force historical artifacts through incompatible new contracts for rollback. Preserve validated predecessor artifacts/toolchain and documented rebuild/migration boundaries where appropriate. Rollback is a coordinated authority change, not mixing a prior native registry with new source semantics or dropping validation. Do not delete user caches, replace live artifacts, commit, push or ratify records merely to complete this planning document.

## Qualification and final definition of done

All required gate obligations pass; every intended source fixture has the applicable observations; independent production oracle comparisons and hostile input checks pass; source-denied and incremental cold-control parity is established; proper Pack emission/publication paths are retired with legitimate private survivors justified; required allocation/complexity and performance contracts have provenance-controlled evidence; compiler/runtime/Universe/package authority is coherent; canonical language docs and TDR registry are explicitly reconciled and ratified.

Maintain a final report that distinguishes implemented, focused-tested, fully qualified and released. A completed 00–43 specification family is the design/qualification contract for the program, not evidence that any of these final conditions already holds.
