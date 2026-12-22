# Stable Tuples — planning and implementation workspace

> [T0233 — Complete stable Tuple and Range qualification](../../../tasks/open/lang.stable-tuples-qualification.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


**Status:** consolidated draft specification family; production qualification and language-wide ratification remain open.

## Start here

- [Normative direction and authority map](spec/00-ratification-and-end-state.md): the single index of semantic owners and invariants ST-I01–ST-I43.
- [Implementation roadmap and live disposition](implementation/README.md): current ST workstreams and implementation status.
- [Delivery graph](impl-spec/00-implementation-architecture.md): G0–G8 prerequisites, vertical slices, architecture and publication boundaries.
- [Dated implementation evidence](../../../logs/planning/language/tuples/logs/README.md): actual changes, focused passes, failures and blockers.
- [Source fixtures](../../../../../telos-core/tests/fixtures/language/tuples/README.md), [reference oracle](scripts/README.md) and [evidence schema](qualification/evidence-manifest-v1.schema.json): test inputs and qualification tooling, not proof of implementation.

The numbered spec files are the detailed draft contract. Implementation sketches, examples, fixture expectations, source observations and historical reports do not override their normative owners. A current implementation failure does not change the target contract. If two rules conflict, resolve them at their owner and record the change; do not add a third competing formulation. Spec 43 governs final supersession of accepted language-wide decisions. No accepted record is altered merely by consolidating this workspace.

General testing grammar and execution are owned by the [TelosDoc Expectations specification](../../tooling/expectations/spec/00-overview-and-authority.md). Stable Tuples retains its domain-specific observations and gate obligations; the existing parenthesized source corpus is a migration input.

## Reading paths

Use the document owners below in task-specific order. Backward Depends on metadata indicates foundational design prerequisites, not all consumers, reciprocal cross-references, or a second implementation schedule.

| Task | Primary spec owners | Integration guide / gate |
| --- | --- | --- |
| Canonical shape and membership | 01, 02, 04, 24, 26 | impl-spec/01; G1 |
| Construction and exact static keys | 02, 03, 20, 27, 31 | impl-spec/02, 04; G2a |
| Open and symbolic lane solving | 03, 05, 26, 33, 35 | impl-spec/02; G2b |
| Lookup and slice type algebra | 05, 25 | impl-spec/03; G3 |
| Typed callable/native API | 10–13, 25, 27, 29 | impl-spec/04; G4 |
| Ordinal/named structural projection | 06–09, 25, 27, 30 | impl-spec/05; G5 |
| Static/rest/descriptor cutover | 17–21, 24, 28–35 | impl-spec/02, 05–08; G6 |
| Physical representations and optimization | 12, 14–18, 22–23, 36–39, 42 | impl-spec/06–07; G7 |
| Complete conformance and release | 31, 34, 40–43 | impl-spec/08; G8 |

These are navigation groupings; exact gate dependencies remain in impl-spec/00. Read the owning specification before editing a consumer. In particular, spec 25 owns mandatory result typing, 20 owns demand, 27 owns durable checked evidence, 30 owns executable admission, 31 owns portability policy, and 42 owns the mandatory physical witness ledger. Do not derive a semantic fact from physical success or select a weaker type to fit an optimizer.

## Complete specification index

### Direction and authority

- [00 — Stable Tuple ratification and end-state](spec/00-ratification-and-end-state.md): Program scope, identity invariants, migration direction and document authority map.

### Semantic foundations

- [01 — Canonical Tuple value semantics](spec/01-canonical-tuple-value-semantics.md): Canonical visible value topology, ordered labels, equality, hashing, exactness and construction semantics.
- [02 — Tuple type shape and open lanes](spec/02-tuple-type-shape-and-open-lanes.md): Normalized proper shape formation, label classification, ordered admission, prefix/tail bounds and inhabitance.
- [03 — Variadic binders as Tuple values](spec/03-variadic-binders-as-tuple-values.md): Variadic binder semantics, proper classifiers and private kinded lane composition.
- [04 — Unit and nullary Tuple identity](spec/04-unit-nullary-tuple-identity.md): Nullary Tuple/Unit canonical identity and empty observations.
- [05 — Tuple intrinsic type-member algebra](spec/05-tuple-type-member-algebra.md): Public type-member contracts, canonical join and structural transformation semantics.

### Projection and public operation contracts

- [06 — Structural ordinal Tuple access](spec/06-structural-ordinal-access.md): Ordinal syntax, lexical disambiguation, fixed-coordinate admission and diagnostics.
- [07 — Structural labeled Tuple access](spec/07-structural-labeled-access.md): Named dot resolution, behavioral precedence and fixed-label projection admission.
- [08 — Structural accessor semantic identity](spec/08-structural-accessor-semantic-identity.md): Canonical checked structural projection identity, source-site authority and semantic publication.
- [09 — Structural Tuple accessor lowering](spec/09-structural-accessor-lowering.md): Structural executable lowering and representation-neutral lane read contract; 30 owns receiving executable validation.
- [10 — Typed Tuple public API](spec/10-typed-tuple-public-api.md): Final Universe Tuple API and temporary source convenience policy.
- [11 — Direct native Tuple members](spec/11-direct-native-tuple-members.md): Direct native binding, ABI and actual specialized native result obligations.
- [12 — Runtime intrinsics for Tuple operations](spec/12-runtime-intrinsic-tuple-members.md): Intrinsic operation catalog, exact callable authority, physical guards and fallback.
- [13 — Dynamic Tuple access](spec/13-dynamic-tuple-access.md): Concrete Int/Symbol/Range lookup and error semantics; 25 owns checked result calculus.

### Runtime and static representations

- [14 — Runtime Tuple physical representations](spec/14-runtime-tuple-physical-representations.md): Runtime carrier representations, root/view layout, GC and representation-independent observation.
- [15 — O(1) Tuple views and slicing](spec/15-o1-tuple-views-and-slicing.md): Visible runtime view coordinate algebra, lane/range operations and root retention.
- [16 — Tuple realization, materialization, and escape](spec/16-tuple-realization-materialization-and-escape.md): Semantic realization, escape and lifetime boundaries; 36–39 own compiler plans and storage optimizations.
- [17 — Invocation windows and Tuple rest capture](spec/17-invocation-windows-and-tuple-rest-capture.md): Invocation admission, residual capture, window stability and argument transport.
- [18 — Private argument assembly and forwarding](spec/18-private-argument-assembly-and-forwarding.md): Private builder execution, reservation/effect ordering and expansion/forwarding semantics.
- [19 — Static Tuple backing and views](spec/19-static-tuple-backing-and-views.md): Static backing, visible typed identity, interning, hashing and representation dependencies.
- [20 — Static Tuple evaluation and slicing](spec/20-static-tuple-evaluation-and-slicing.md): Checked static evaluation, demand classification, residual computation and failure/budget outcomes.

### Reflection, runtime types and shared calculus

- [21 — Complete Tuple type reflection shape](spec/21-complete-tuple-type-reflection-shape.md): Complete Tuple descriptor algebra, topology and reflection round trips.
- [22 — Lazy metadata-backed reflection Tuples](spec/22-lazy-metadata-backed-reflection-tuples.md): Metadata-backed carriers, acquisition/snapshot authority, reification and lifetime.
- [23 — Reflection Tuple projection fusion](spec/23-reflection-tuple-projection-fusion.md): Reflection-specific observation fusion and reification bounds; 37 owns general fusion planning.
- [24 — Runtime Tuple type representation and recipes](spec/24-runtime-tuple-type-representation-and-recipes.md): Canonical runtime type representation, recipe semantics, membership and visible type authority.
- [25 — Tuple lookup and slice shape calculus](spec/25-tuple-lookup-and-slice-shape-calculus.md): Lookup payload/presence/slot calculus, mandatory checked callable refinement and slice typing.

### Portable authority

- [26 — Portable Tuple semantic type graphs](spec/26-portable-tuple-semantic-type-graphs.md): Semantic type-graph wire identity, contextual graph validation, canonical relocation and graph dependency closure. Compatibility and publication are owned by 31.
- [27 — Portable checked Tuple evidence](spec/27-portable-checked-tuple-evidence.md): Checked-product portability, site identity, dependency closure, relocation and receiving semantic validation. 08 owns canonical structural identity; 25 owns the calculus.
- [28 — Portable static Tuple values and residuals](spec/28-portable-static-tuple-values-and-residuals.md): Static graph encoding, representation closure, typed identity and portable residual products, including static attribute/surface values.
- [29 — Portable Tuple runtime recipes and constants](spec/29-portable-tuple-runtime-recipes-and-constants.md): Portable executable recipes for Tuple type/value reconstruction, result adaptation, layout linkage and executable attribute materialization. Runtime type semantics remain owned by 24; validation of instruction use by 30.
- [30 — Tuple executable instructions and validation](spec/30-tuple-executable-instructions-and-validation.md): Executable operation encoding and use-site validation, including builder lifecycle and operand/frame authority. 09 and 12 own the semantic lowering and intrinsic applicability contracts.
- [31 — Stable Tuples artifact versioning, compatibility and publication](spec/31-artifact-versioning-compatibility-and-publication.md): Cross-product compatibility, version allocation criteria, migration admission, transactional publication and reusable authority. Does not redefine the language semantics of 00–25.

### Migration and retirement

- [32 — Universe Tuple surface migration](spec/32-universe-tuple-surface-migration.md): Universe declaration and package source transition, consumer adaptation, and coordinated source/native/bootstrap authority changes. 10 owns the final Tuple API; 03 owns binder semantics; 21 owns descriptor algebra.
- [33 — Variadic and rest producer cutover](spec/33-variadic-and-rest-producer-cutover.md): Coherent producer/consumer transition for variadic classification, call admission, rest binding, reification, capture, forwarding and replay. 03 and 17 own the underlying semantic and invocation rules.
- [34 — Proper Pack identity retirement](spec/34-proper-pack-identity-retirement.md): Semantic identity retirement inventory, deletion prerequisites, negative authority tests and cutover gate. 31 owns historical artifact admission; 35 owns surviving private machinery.
- [35 — Private lane and argument machinery consolidation](spec/35-private-lane-and-argument-machinery-consolidation.md): Classification, consolidation and optional terminology migration of surviving lane/transport machinery. Does not change language grammar, kind algebra or public Tuple API.

### Optimization architecture

- [36 — Virtual product provenance and scalar replacement](spec/36-virtual-product-provenance-and-scalar-replacement.md): Compiler virtual product identity, origin/constituent mapping, eligibility, scalar replacement and use classification. 16 owns semantic realization and escape; 37 owns operation composition; 38 owns execution of realization plans.
- [37 — Tuple operation fusion and elision](spec/37-tuple-operation-fusion-and-elision.md): Shared product operation planning, composition rules, carrier elision and authorized fallbacks. 23 remains the owner of reflection-specific semantics and fusion requirements; 25 owns type calculus.
- [38 — Rematerialization and product optimizer integration](spec/38-rematerialization-and-product-optimizer-integration.md): Per-body integration, realization frontier planning, nested reconstruction, lifetime/root correctness, optional materialization caching and executable handoff. 16 owns semantic realization requirements.
- [39 — Allocation and storage transfer optimization](spec/39-allocation-and-storage-transfer-optimization.md): Physical allocation accounting, builder-to-carrier transfer, storage packing, bounded scratch reuse and allocation-aware carrier selection. 14/15/17/18/22 own the representation, lifetime and operation semantics.

### Qualification and release

- [40 — Functional conformance and observational expectations](spec/40-functional-conformance-and-observational-expectations.md): Tuple-specific functional acceptance evidence, independent oracle use, required observations and coverage. General directive grammar, attachment, comparison and runner authority are in ../../telosdoc-expectations/spec/00–09; ../impl-spec/08-expectations-migration-and-qualification.md owns the Tuple corpus integration.
- [41 — Source-free artifact and incremental qualification](spec/41-source-free-artifact-and-incremental-qualification.md): Evidence protocol for independent acquisition, relocation, source-denied execution, mutation/rollback, incremental reuse and compatibility. 26–31 own the actual portability and publication rules.
- [42 — Allocation, complexity and performance qualification](spec/42-allocation-complexity-and-performance-qualification.md): Physical acceptance protocol, complexity measurements, allocation/reification attribution, benchmark reproducibility and optimization promotion criteria. Existing semantic and physical contracts remain owned by their respective specifications.
- [43 — Normative supersession and release gates](spec/43-normative-supersession-and-release-gates.md): Final acceptance ledger, canonical language documentation transition, ratification/supersession procedure and release closure. This document does not itself supersede accepted TDRs or authorize production release.

## Evidence and change discipline

Use the live implementation log index for status rather than copying a dated status into this navigation file. Source-evidence sections inside specifications and source manifests are historical inspection snapshots, even when they describe existing mechanisms in the present tense. Reinspect exact source and relevant dirty inputs before relying on them. Preserve older reports/manifests; append new fingerprinted evidence rather than overwriting historical results.

The independent reference suite and generated G1 corpus check can run without rebuilding Universe or changing production state:

~~~sh
python3 -B scripts/verify_tuple_shape_calculus.py --json
python3 -B scripts/export_g1_production_cases.py --check
~~~

A reference pass does not qualify production semantic, runtime, artifact or physical gates. See 40–43 for the evidence distinction and required acceptance. Do not label an ignored/blocked fixture or an unselected mandatory optimization as passed.
