# Stable Tuples — implementation log index

The implementation plan remains in [implementation/README.md](../../../../../plans/language/tuples/implementation/README.md).
Individual logs record actual production changes, baseline blockers and completed
verification. A focused test result is not a release certification.

| Slice | Status | Log |
| --- | --- | --- |
| G1a | Implemented / focused-tested | [Ordered relation and membership](2026-12-10-g1a-ordered-relation-membership.md) |
| G1b | Checked formation implemented / focused-tested; full G1 open | [Canonical formation](2026-12-10-g1b-canonical-formation.md) |
| G1c | Topology and runtime recipes implemented / focused-tested; full gate open | [Metadata and runtime topology](2026-12-10-g1c-metadata-runtime-topology.md) |
| G1d | Oracle adapter and scoped Tuple preservation implemented / focused-tested; full G1 open | [Production oracle and scoped Tuple](2026-12-10-g1d-oracle-scoped-tuples.md) |
| G1e | Canonical authority corrections and V39 open recipes focused-tested; full gate open | [Canonical authority and qualification](2026-12-10-g1e-canonical-authority.md) |
| G1f | ATTRIBUTES V2, static normalization and source-denied package probes focused-tested | [Attribute schema and source-free qualification](2026-12-10-g1f-attribute-schema-source-free.md) |
| G2a (first slice) | Exact Symbol encoding and prefix-safe literal bounds focused-tested; static demand and construction evidence open | [Symbols and prefix construction](2026-12-11-g2a-symbols-prefix-construction.md) |
| G2a2 | Unordered expansion, parser key consistency, contextual tails and native effect probe focused-tested; runtime bootstrap blocked | [Construction admission](2026-12-11-g2a2-construction-admission.md) |
| G2a3 | Contextual coordinate repair and Universe bootstrap verified; imported-key portable closure blocked | [Coordinate repair](2026-12-11-g2a3-contextual-coordinate-repair.md) |
| G2a4 | Dependency-only StaticConstant evidence implemented; wire-profile and source-denied provider/consumer tests pass; semantic unit target blocked by existing compile errors | [Portable static evidence](2026-12-11-g2a4-portable-static-constant-evidence.md) |
| G2a5 | Ordinary callable static-key demand and selective replay implemented / focused-tested | [Callable static key demand](2026-12-11-g2a5-callable-static-tuple-key-demand.md) |
| G2a5 qualification follow-up | Semantic lib target restored; 20 focused unit tests passed | [Qualification recovery](2026-12-11-g2a5-qualification-recovery.md) |
| G2a6 (partial) | Exact source callable execution, transitive replay and mixed-cycle rejection focused-tested | [Source-callable static-key demand](2026-12-11-g2a6-source-callable-static-key-demand.md) |
| G2a6 continuation | Shared local early/bulk execution frontier; 86 integration tests passed | [Execution frontier reconciliation](2026-12-11-g2a6-execution-frontier-reconciliation.md) |
| G2a6 definition continuation | Nested source definitions, shared application frontier and bulk transitive constant reads; 107 passed / 10 fixture-authority failures | [Static-definition frontier](2026-12-11-g2a6-static-definition-frontier.md) |
| G2a6 mixed execution | Recovered definition fixtures, early read parity, definition-to-callable closure and invalidated-owner reacquisition; 118/118 integration tests passed | [Mixed static execution](2026-12-11-g2a6-mixed-static-execution.md) |
| G2a6 bidirectional execution | Callable-owned application evidence, value-domain lowering and mixed-owner frontier; 120/120 integration tests, semantic/core test target check passed | [Bidirectional static execution](2026-12-11-g2a6-bidirectional-static-execution.md) |
| G2a6 V57 / G2b (partial) | Portable local application round trip and imported execution; proper open Tuple solver shape, 65 inference tests pass | [V57 and open solver shape](2026-12-11-g2a6-v57-and-g2b-open-solver-shape.md) |
| G2a6 imported definition acquisition (partial) | Exact immutable owner guard unit-tested; 5 focused tests pass; core source-denied probe blocked by concurrent compile errors | [Immutable definition acquisition](2026-12-11-g2a6-immutable-definition-acquisition.md) |
| G2a6 core/publication recovery | Core builds restored; 5 focused semantic unit tests pass; package probes blocked during later Universe executable capture | [Core recovery and construction publication](2026-12-11-g2a6-core-recovery-and-construction-publication.md) |
| G3a/G3b (partial) | Concrete lookup/slice calculus and proper members focused-tested; full inhabitance, G2b and acceptance gates open | [Shared Tuple shape calculus](2026-12-11-g3-shape-calculus.md) |
| G3 continuation (partial) | Strict nominal inhabitance, 13,464 production decisions, scoped union round trip and snapshot parity pass; source owner scheduling and acceptance remain open | [Strict inhabitance authority](2026-12-11-g3-authoritative-inhabitance.md) |
| G3 source-owner frontier (partial) | Published nominal signature and transitive exact dependency replay pass; retained provider getter recovered; 8/8 focused G3 | [Source owner frontier](2026-12-11-g3-source-owner-frontier.md) |
| G4a continuation (partial) | Canonical declaration/registry, strict integer kernel and defensive exact Option recipe acquisition focused-tested; call publication and portable ABI open | [Callable authority and native lookup preparation](2026-12-11-g4a-callable-authority-native-lookup.md) |
| G4 / W2a (partial) | Shared module-static key acquisition, canonical at(Int) demand and focused incremental replay; exact result and ABI still open | [Module-static key acquisition](2026-12-11-g4-w2a-module-static-key-acquisition.md) |
| G4 / W2 source observation (partial) | Checked exact/dependent Int key and G3 concrete/symbolic result formation; portable and native publication remain open | [Checked at source observations](2026-12-11-g4-w2-checked-at-source-observation.md) |
| G4 / W2 V61 (partial) | Portable lookup candidates, wire validation and intrinsic replay focused-tested; native ABI open | [V61 Tuple.at semantic evidence](2026-12-11-g4-w2-v61-tuple-at-semantic-evidence.md) |
| G4 / W3 preparation (partial) | Runtime Element recipes; public native migration withdrawn after missing callable metadata | [Native Element and binding investigation](2026-12-11-g4-w3-native-element-and-binding.md) |
| G4 / W3 admission recovery (partial) | Non-enum source-native admission corrected; canonical publication and restored runtime qualified; Tuple native migration remains open | [Native anchor admission](2026-12-11-g4-w3-native-anchor-admission.md) |
| G4 / W3 native at (partial) | Broad native Option result and widened receiver qualified; source-denied intrinsic registry and precise executable results open | [Public native at](2026-12-11-g4-w3-public-native-at.md) |
| G4 / W3 source-denied and routes (partial) | Exact receipt-scoped artifact recovery; generic and bound routes pass; open receiver and precise executable result blocked | [Source-denied execution and call routes](2026-12-11-g4-w3-source-denied-and-routes.md) |
| G4 / W3 open receiver (partial) | Open owner specialization and broad native Option recipe; source-denied portable package qualified | [Open owner specialization](2026-12-11-g4-w3-open-owner-specialization.md) |
| G4 / W3 checked native result verifier (partial) | Runtime reification, checked key/receiver/calculus replay and exact carrier construction; executable site authority still outstanding | [Checked native result verifier](2026-12-11-g4-w3-checked-native-result-verifier.md) |
| G4 / W3 V40 executable site (partial) | Current semantic prefix replay, first broad-equivalent literal-parameter executable transport, 6/6 source-denied integrations and 55/55 codec tests; mandatory precise publication open | [V40 executable site authority](2026-12-11-g4-w3-v40-executable-site-authority.md) |
| G4 / W3 V62 mandatory precise result (partial) | First heterogeneous and impossible literal-tail results; mandatory executable census, installation and semantic-erasure rejection; general producer profiles open | [V62 mandatory precise result](2026-12-12-g4-w3-v62-mandatory-precise-result.md) |
| G4 / W3.1–W3.2 (partial) | Shared producer proof and multiple mandatory lookups in one callable | [Producer sequences and next steps](2026-12-12-g4-w31-producer-sequences.md) |
| Semantic reconciliation | Reference-qualified; production gates open | [Targeted audit reconciliation](2026-12-10-semantic-reconciliation.md) |

Earlier batches: 91 and 67 distinct tests passed, with one adjacent structural
Universe identity baseline failure. G1d: 126 distinct focused/adjacent Rust
tests passed, including 4,181 production differential decisions. See individual
logs for overlap accounting, baseline blockers and exact verification scope.

G1e: 226 distinct passing focused/adjacent tests, including source-free
metadata instantiation and executable recipe relocation. G1f adds ATTRIBUTES V2 migration, targeted source normalization and a
passing source-denied provider/consumer package chain (68 passing tests).
Broader normalization, GC stress and release verification remain open;
initial top-level-function import routing failure is recorded separately.
G2a first slice: 32 distinct passing tests. Exact static constant demand,
checked contribution publication and variadic solver remain open.
G2a2: 55 passing focused/adjacent tests; full runtime probes blocked by
Universe refresh. Static demand scheduling analysis and target fixture added.
G2a3: 70 distinct passing tests across focused/adjacent suites; Universe
bootstrap restored. G2a4 passes the dependency-only wire-profile and
source-denied provider/consumer checks. G2a5 passes focused checker and warm
incremental body-replay tests, including cold parity and unrelated-body reuse.
The G2a5 qualification follow-up repaired the lib-test compilation blocker
and passed 20 focused unit tests, including the previously unverified G2a4
regressions and G2a5 direct helper assertions. Full qualification remains open.
G2a6 partial: 38 distinct integration tests and 1 direct scheduler unit test passed across focused/adjacent runs; general static-owner scheduling, diagnostic parity and execution frontier unification remain open.
G2a6 continuation: shared local execution frontier and exact edge replacement passed both complete targeted integration modules (39 + 47); portable executable authority and general static-owner scheduling remain open.
G2a6 definition continuation: 41 + 47 complete targeted integration tests passed, adjacent static-definition suite 19 passed / 10 missing stable-project identity failures; early mixed execution and portable authority remain open.
G2a6 mixed execution: recovered all ten fixture identity failures; combined 42 + 47 + 29 integration tests pass. Definition-to-callable acquisition verified; reverse execution, general scheduling and portable authority remain open.
G2a6 bidirectional execution: 44 + 47 + 29 integration tests pass; source-local value-domain applications now execute through alternating callable/definition graphs. Portable application export is explicitly blocked until wire authority is implemented.
No legacy Pack retirement or new Tuple public API is implied.

G2a6 V57 / G2b partial: local imported application execution and five malformed portable-row rejection cases pass; 65 inference integration tests pass. Cross-package application acquisition, durable construction plans and kinded open lane capture remain blockers.

[G4 local results and reified operands](2026-12-12-g4-w32-local-provenance.md) · combined changes unverified.

[G4/G5 continuation: pack reification and parser parity](2026-12-12-g45-resume-reification.md) · compilation, parser and semantic checks pass; exact generic Option carrier remains blocking.

[G4 W3.3 mandatory symbolic result authority](2026-12-12-g4-w33-symbolic-result-authority.md) · exact generic carriers verified; semantic 19/19, artifact-backed core 11/11; affected-crate check passes, full workspace check blocked by E0463. Restricted profile only.

[G4 W3.4 complete-pack dependent results](2026-12-12-g4-w34-complete-pack-results.md) · direct variadic topology, paired inference, open bound carrier verified; 22/22 focused semantic, 67/67 inference foundations and 12/12 artifact-backed core. General concatenated receivers and dependent keys remain open.

[G4 W3.5 symbolic complete-pack forwarding](2026-12-12-g4-w35-symbolic-pack-forwarding.md) · class and cross-package module forwarding verified, 68/68 inference, 23/23 semantic, 13/13 core. Concatenated receivers remain next.

[G4 W3.6 concatenated receivers](2026-12-12-g4-w36-concatenated-receivers.md) covers ordered substitution, open lane grounding and 25 source-free carrier checks.

[G4 W3.7 static Int parameters](2026-12-12-g4-w37-static-integer-keys.md) covers mandatory dependent key loads, source-free exact carriers and GC stress.

[G5 conditional projections](2026-12-12-g5-conditional-projection.md) covers two authenticated projection arms and nine hostile mutations.

[G4 W3.8 dependent endpoint getters](2026-12-12-g4-w38-dependent-endpoint-getters.md) — exact runtime carriers and published Universe artifact, 13/13 strict, 3/3 GC stress.

[G4 W3.9 independent endpoint obligation](2026-12-12-g4-w39-endpoint-obligation-census.md) — seven hostile container mutations, five independent replay mutations, 15/15 strict after canonical ownership scoping.

[G4c / handoff G6: RangeSlice qualification](2026-12-13-g4c-range-slice-qualification.md) — V68/V44, exact endpoint producer, semantic replay and source-free execution; 23/23 combined strict G4 debug tests.

[G5c / handoff G7: projection prefix qualification](2026-12-13-g5c-projection-prefix-qualification.md) — semantic digest repair and exact source-free shadow rejection; 2/2 strict G5 debug tests; follow-up calculus 5/5, registry 1/1, expression composition 44/44, round-trip 24/25, documented baseline lint/legacy-wire blockers, and 1/1 rebuilt canonical applicable/conditional source-denied prefix regression (2026-12-14).

[G4c / G5c: decoder compatibility, V17 wire reconciliation, and stack-safe semantic qualification](2026-12-14-g45c-compatibility-stack-qualification.md) — V43/Symbol/Range decoder rejection tests, `StaticTupleLaneRowsV1` pre-V58 schema gating (`telos-compiler-artifact` 100% passing including 25/25 `round_trip_test` and 56/56 `executable_image_codec_test`), 2 MiB bounded-stack Horner semantic regression fixed (`expression.rs` + `occurrence.rs`), pre-T10 `type_member_closure.rs` expectation updated, and broad semantic/core baseline failures classified (`D` / strict-artifact environmental).

[G6 / G7: semantic Tuple cutover, O(1) TupleSliceObject, lazy MetadataTupleObject, intrinsics, and virtual rest elision](2026-12-14-g6-g7-completion.md) — complete `TupleShapeDescriptor` migration & `TypeDescriptor::Pack` retirement, static `StaticTupleBacking` + O(1) `intern_tuple_slice`, runtime `Tuple`/`Unit` rest capture, O(1) `TupleSliceObject` root-view + `TupleView` + GC tracing, lazy `MetadataTupleObject` (0 reifications on `descriptorCount`, 1 on `descriptorLast`), `TuplePositionalSize`/`TupleLabeledSize`/`TupleLabelAt` intrinsics, and `try_elide_virtual_rest_count` (`RestConsumer.count`).
