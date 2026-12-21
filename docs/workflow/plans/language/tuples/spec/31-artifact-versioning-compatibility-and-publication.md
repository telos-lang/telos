# Stable Tuples artifact versioning, compatibility and publication

**Status:** Draft normative compatibility and publication specification.
**Depends on:** 00-ratification-and-end-state.md, 08-structural-accessor-semantic-identity.md, 24-runtime-tuple-type-representation-and-recipes.md, 26-portable-tuple-semantic-type-graphs.md, 27-portable-checked-tuple-evidence.md, 28-portable-static-tuple-values-and-residuals.md, 29-portable-tuple-runtime-recipes-and-constants.md, 30-tuple-executable-instructions-and-validation.md.
**Owns:** Cross-product compatibility, version allocation criteria, migration admission, transactional publication and reusable authority. Does not redefine the language semantics of 00–25.

## Purpose and policy

Stable Tuples changes proper ordered-product identity, not just a spelling or file format. Compatibility must preserve the meaning of the artifact product being accepted. A successfully decoded legacy node is not necessarily a valid canonical Tuple, and a valid semantic graph is not necessarily a valid executable.

Default transition policy: reject/rebuild incompatible historical proper Pack products. Support an explicit compatibility conversion only when its complete semantic and executable authority can be established, and never keep a permanent parallel public Pack identity as a compatibility mechanism. Source compatibility aliases, if retained during migration, elaborate to canonical Tuple at the producer boundary (00, 02, 03). They are not a general license to reinterpret old compiled Pack code.

## Independent version dimensions

The inspected executable compatibility record in telos-compiler-artifact/src/executable/compatibility.rs contains executable_schema, portable_bytecode_abi, emitter_abi, native_runtime_abi, native_executable_abi_digest, compilation_profile and vm_operand_frame_abi. Compiler-image compatibility and executable compatibility are distinct. Semantic and compiler normalization revisions also exist in executable/wrapper.rs.

| Dimension | Advance or revalidate when |
| --- | --- |
| Semantic type graph | Type/scoped/lane wire representation or accepted tag set changes |
| Semantic world | Enclosing graph contract, checked rows or semantic authority changes |
| Static value graph | Value, backing, view or residual representation changes |
| Type metadata schema | Base/scoped metadata shape or admissible wire contract changes |
| ATTRIBUTES section schema | Independent attribute pools, descriptors or recipes change |
| Executable schema | Recipe, constant, layout, certificate or image structure changes |
| Portable bytecode ABI | Instruction encoding, availability or execution contract changes |
| Emitter ABI | Emitted contract changes incompatibly for existing consumers |
| Native runtime ABI and anchor digest | Native binding/result contract or required roles change |
| VM operand/frame ABI | Frame/operand/window convention changes |
| Semantic model/normalization identity | Canonical meaning or reuse equivalence changes |
| Compiler normalization/profile | Reusable compiler product or profile contract changes |

Version numbers are assigned when implementation lands, against the live branch, not reserved by this plan. A change need not bump every dimension. A semantic change may require invalidation without a new byte tag; an append-only tag may require a version gate even if old semantics remain unchanged. Do not rely on tag recognition alone to determine compatibility.

## Historical and updated implementation evidence

The G1e/G1f logs report semantic type graph V12, semantic world V56, executable schema V39 for OpenTuple and ATTRIBUTES V2 for the independent attribute recipe pool. The inspected static graph encoder emits V3. The metadata header at inspection declares TYPE_METADATA_SCHEMA_VERSION 26, SEMANTIC_MODEL_VERSION 2 and NATIVE_SURFACE_SCHEMA_VERSION 2. The executable catalog declares bytecode ABI versions through V19; the active required ABI is determined by the actual compatibility constructor/feature set, not the highest declared constant.

G1f records V1 attribute emission for products without the new recipe and V2 when OpenTuple is present, and directory/payload version agreement at four publication paths. Preserve those established compatibility checks. This section is source/log evidence at the writing baseline, not certification of every product or a prescription to allocate the next numeric version. Future G2–G6 changes must use the actual branch state. G2a4 retains StaticConstant wire tag 45 with AggregateDependencyEvidenceOnly profile support: the edge binds stable module/binding owner and authenticated reduced-leaf fingerprint; import validates the edge without installing a ready reusable StaticConstant query product. No schema bump was needed for that slice. The G2a6 V57 log and semantic/world.rs report current semantic world V57, V2 callable checked/executable application rows and scoped V4 export/import. Older schemas decode empty application inventories; scoped V3 export refuses nonempty inventories. This does not authorize dropping a required row, or cross-package execution without receiving authority. Local imported execution and five malformed-row cases are focused evidence only. Do not infer a new bytecode ABI or executable image version from V57.

## Reader and writer contract

New writers emit only canonical variants allowed by their declared schema and feature contract. Use an older supported encoding only if it preserves the entire product identity and all dependencies without downgrade or omitted authority. Validate the complete graph closure, including nested/scoped terms and auxiliary pools, when selecting a minimal compatible version. A new recipe hidden in an attribute or surface argument is still a new recipe.

Each reader verifies the outer container directory, section/payload version agreement, supported schema/ABI, nested tag admission, declared feature requirements and all relevant normalization/contract revisions before publication. Reject a future tag under an older header even if the local enum can decode it. Never silently drop an unknown mandatory proof or semantic field while converting to an older world. Retired discriminants remain reserved or explicitly legacy-version-only; do not reinterpret old numbers under their original version.

A current reader may decode supported historical products for inspection without admitting them for semantic reuse or execution. Distinguish decode support, semantic import support, migration support and executable support in compatibility records/tests.

## Legacy compatibility matrix

| Historical content | Admission policy |
| --- | --- |
| Canonical proper Tuple, unchanged identity | Accept if all enclosing and dependency contracts match |
| Old closed empty Tuple spelling | Canonicalize to Unit only through authorized normalization; otherwise rebuild |
| Old Pack type/value | Reject/rebuild by default; explicit semantic conversion requires complete equivalence proof |
| EmptyPack | Not automatically Unit: old identity/equality/dispatch differences require an authorized migration |
| Legacy Pack labels reordered or order unknown | Reject unless original authoritative order is recoverable and the complete conversion is valid |
| Old checked lookup/projection | Retain only if exact operation, calculus, site/dependency and result authority can be validated; otherwise recompute/reject |
| Old native ABI | Retain only under independently compatible contract/anchor; otherwise rebuild dependent executable |
| Private argument assembly/transport | Preserve or explicitly translate if execution, dataflow and ABI contracts are compatible |
| Symbolic TypePack or existential packing | Preserve when their private semantic meaning is unchanged; audit rather than rename blindly |
| New tag under old version | Reject, including nested and auxiliary pools |
| Unsupported future version | Reject or inspection-only where explicitly supported; never execute |

Label order recoverability is necessary, not sufficient. For example, legacy Pack label sorting may have lost the original order of z,a. Even if order is recovered, historical Pack() != Unit, nominal owner, reflection, overload selection, generic classification, equality/hash and native calls may differ. A migration cannot simply rewrite all Pack tags to Tuple. A whole-product conversion must prove that all affected type/value/operation identities and dependencies are legitimately translated, or require authoritative source recompilation under the new language contract.

No old checked executable is silently reinterpreted as if it were newly checked Tuple source. Transitional dual readers may coexist for supported historical formats; the final canonical semantic and runtime publication path does not emit two proper ordered-product identities.

## Product authority and transaction boundary

Logical admission pipeline:

~~~text
Acquire bytes and provenance
  -> Decode and local bounded structural validation
  -> Resolve compatibility dimensions and stable dependencies
  -> Stage canonical types, static values and checked facts
  -> Validate contextual and cross-product authority
  -> Stage runtime recipes, layouts and executable certificates
  -> Commit admissible dependency-closed products
~~~

Stages can interleave or be lazy if their invariants hold before publication. Existing validation boundaries are preferred. An artifact digest checks bytes/integrity, not semantic validity. A trusted acquisition identity binds the relevant source/interface/body/dependency revisions and normalization contract; it does not waive receiving structural or authority checks.

Publication means externally available as validated semantic/interface/registry/executable/cache authority, not every internal allocation. Invalid staged type roots, runtime overlay nodes, checked facts, attribute products or executable certificates must never be observable as trusted. Use existing transactional staging/commit, or equivalent isolation; on failure discard staged publication and restore externally observable state. Harmless unreachable append-only interned nodes may remain if they cannot act as authority and capacity accounting remains correct.

Commit dependency-closed product sets. A valid interface may remain usable while an independent executable must be rebuilt, if the interface's entire dependency closure is independently authenticated and the failed section is not required for it. Do not publish a partial result that implicitly depends on a failed recipe, checked fact, metadata pool or native binding. Validate linkage against the exact published graph/environment, not a different revision with matching labels. Do not permit a race between validation and replacement of dependency authority.

## Failure outcomes

| Outcome | Required behavior |
| --- | --- |
| Malformed wire, invalid references, forged facts | Reject affected acquisition/product before trusted publication |
| Unsupported schema/ABI or irrecoverable legacy meaning | Reject/rebuild from legitimate authority if available |
| Stale source/interface/body/static dependency | Invalidate affected reusable facts; recompute when authority permits |
| Budget exhausted/cancelled | Report incomplete non-success; no cached successful substitute |
| Optional physical proof unavailable | Use independently authenticated ordinary checked lowering if supported |
| Source denied and required semantic authority missing | Explicit acquisition/validation failure; no invented type, route or widened result |

These are logical classes; use existing diagnostic/error authority. Do not turn a corrupted artifact into a guest Tuple runtime error. Do not conflate a legitimate guest duplicate-label failure with malformed builder protocol. Do not repair unrelated baseline failures by weakening Tuple requirements.

## Reuse and invalidation

Separate identity domains:

~~~text
Canonical semantic identity
    ordered shape, declared tails, typed static values, canonical operation facts

Site applicability/dependency identity
    owning source/body, route and negative lookup authority,
    static key dependencies, generic substitution, semantic contract

Representation/encoding identity
    wire schema, backing closure, local layout, physical recipe, byte digest

Executable compatibility identity
    validated instructions, native anchors, ABI, carrier/lifetime proof
~~~

Use existing fingerprint and semantic acquisition infrastructure. Cross-store comparison uses relocated canonical authority rather than raw IDs. Validate referenced owner/dependency revisions; never treat a producer fingerprint as sufficient proof. A representation-only edit may preserve semantic facts while requiring fresh backing acquisition or executable validation. A const key edit, getter addition, type shape change or calculus revision invalidates affected site facts even if ordinary expression types remain unchanged.

| Change | Semantic reuse | Executable reuse |
| --- | --- | --- |
| Body-only implementation edit with unchanged relevant interface | Retain independent interface facts | Invalidate affected body/executable |
| Visible Tuple shape or typed static identity change | Invalidate dependent facts | Invalidate dependent recipes/code |
| Static key or named getter applicability change | Invalidate affected lookup/projection facts | Invalidate dependent lowering |
| Backing compaction or layout optimization | Retain equivalent canonical identity | Revalidate affected representation |
| Wire-only version change | Reuse if validated canonical meaning and dependencies match | Enforce exact compatibility |
| Native result contract revision | Retain independent valid semantic graphs; invalidate dependent calls as needed | Revalidate/rebuild affected operations |

Do not impose global invalidation for a local representation change. Conversely, do not let source-free or pre-provider reuse skip mandatory validation. Any independently reusable fragment must carry its complete necessary authority closure.

## Migration stages and cutover

1. Establish canonical checked formation and validation (G1). Preserve explicitly supported pre-cutover compatibility while proper Pack still exists.
2. Introduce new construction/solver, lookup and projection products with their versioned authority (G2–G5). Publish only coherent producer/consumer slices; old worlds lacking required evidence cannot authorize new executable forms.
3. Migrate static values, reflection, runtime recipes, rest capture and Universe/package consumers (G6). Audit standalone and auxiliary artifact families, not only primary type/constant tables.
4. Disable new proper Pack emission, remove proper Pack publication paths, and reject/rebuild incompatible historical artifacts. Keep private lane and invocation machinery where semantically legitimate.
5. Qualify optimized physical carriers separately (G7) and final release/source-free compatibility (G8 under the existing delivery graph). Optimization is not a prerequisite for semantic cutover unless it is needed for an established correctness contract.

Specs 32–35 refine the source and producer cutover, deletion prerequisites and private machinery classification; the artifact admission policy remains here.

Each transition records old/new schema and ABI dimensions, writer/reader policy, required dependencies, compatibility tests, rollback boundary and whether source rebuild is necessary. Do not silently mix a new Universe semantic contract with an old executable native authority.

## Qualification matrix

Spec 41 distinguishes malformed structure, stale/forged authenticated relationships and legitimate changed products. Reordered unique labels are valid as a new canonical shape; rejection applies to invalid/stale authority, not every semantic difference. The qualification evidence manifest in 43 is not a production artifact version.

| Qualification | Required result |
| --- | --- |
| Version gating | Correct writer selection; unsupported nested tag and directory/payload mismatch rejected |
| Cross-store/VM relocation | Exact canonical type/static/checked and runtime observations |
| Source-denied provider | Consumer check using authenticated provider artifact; fresh VM execution without source where required |
| Incremental edits | Actual reuse/invalidation on interface/body/static-key/getter/representation changes |
| Hostile mutation | Reject malformed graph/recipe/evidence/instruction/attribute before publication |
| Rollback | Failed staged product never grants trusted authority; unrelated valid dependencies remain consistent |
| Legacy matrix | Explicit accepted, migrated, inspection-only and rejected versions/products |
| Final retirement | No canonical proper Pack emission or runtime publication; private lanes/transport remain allowed |

The source fixtures under ../fixtures/artifact-roundtrip are target inputs, not a completed general harness. G1f's reported source-denied membership chain and attribute relocation are focused positive evidence. Its top-level exported function route failure (MissingRoute for admit) was bypassed with class-side methods to isolate the Tuple contract; retain this independent follow-up in final qualification. Do not infer full source-free checked lookup, projection, rest/static value or optimized executable parity from that test.

Use exact compiler/Universe/binary and artifact provenance, commands/results and independently validated negative tests. Separate codec, semantic, runtime, source-free and performance qualification. See impl-spec/08 for operational fixture/runner contracts. This specification establishes compatibility requirements, not a new claim of production conformance.
