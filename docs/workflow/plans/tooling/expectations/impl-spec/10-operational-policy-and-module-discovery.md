# TE-01-05 continuation: operational policy and discovery

**Authority:** existing spec/01, 02, 04, 08 and impl-spec/01-05, 09. This is an implementation plan, not qualification. Preserve approved syntax.

## R0: coherent baseline
Coordinate shared compiler and canonical Universe/testkit artifact ownership with Stable Tuples. Preserve staged/unstaged binary-capable patches, untracked source contents, toolchain/profile/features, compiler executable and source/artifact digests, active processes, cache provenance. Do not reset, clean, stash or independently rebuild shared artifacts. Re-read current Tuple logs; historical G2a7 passes do not certify current G2/G3. Reproduce a current defect before controlled hunk-level differential isolation. Verify current targets and run:

~~~sh
RUST_MIN_STACK=33554432 cargo test -p telos-core --test core qualified_attribute_ -j 2 -- --nocapture
RUST_MIN_STACK=16777216 cargo test -p telos-semantic --test semantic attribute_family_static_getter_constructs_typed_policy_value -j 2 -- --nocapture
cargo test -p telos-ast --test attribute_syntax -j 2 -- --nocapture
cargo test -p telos-modules testing_header -j 2 -- --nocapture
~~~

Core tests at attribute_staging.rs:654/683 cover ordinary getter publication and canonical testkit getter/duration equivalence. Require actual admitted framework and source-denied parity. Reconcile four historical parser failures (defaulted data tuple property, record-row tail, for-loop/semicolon snapshots); do not blindly refresh snapshots. Record commands, counts and provenance; no full gate closure from focused pass.

## A1: authenticated policy
telos-modules/src/testing_header.rs:33 defines normalized request; :133 decoder has no production caller found. Preserve original ModuleHeaderParse alongside normalized request, owner/ranges/full source revision/header digest. Three products, conceptual interfaces:

~~~rust
struct RecoveredPolicy {
    header: ModuleHeaderParse,
    request: ModuleTestPolicyRequest,
    source: FrozenModuleIdentity,
    header_digest: Digest,
}
struct AuthenticatedPolicy {
    source: FrozenModuleIdentity,
    world: AdmittedTestWorldIdentity,
    authority: PolicyAuthorityIdentity,
    contributions: Vec<VerifiedContribution>,
}
struct EffectivePolicy {
    registration: ModuleRegistration,
    compiler: EffectiveCompilerConfiguration,
    runner: EffectiveRunnerPolicy,
}
~~~

Use existing identity types; private admitted constructors. Source request belongs in modules; privileged authentication in core. No reverse crate dependency. Validate full source/world/revision and exact authority at acquisition and execution. Inert metadata remains inert, invalid reserved expressions configuration errors in admitted world.

### A1.1 Registry
Reuse core/modules/testing_framework_authority.rs (exact artifact digest pin/receipt), canonical_artifact.rs LoadedUniverseArtifact, package_executable.rs producer/import admission and semantic/testing_attribute.rs TestingPackageAuthority (canonical project/declaration ownership). Receipt authenticates producer, not every getter contract. Proposed core/modules/testing_policy_authority.rs builds versioned registry from selected admitted Universe/framework independently of subject. Binding: exact canonical owner, side, selector/signature, canonical result type, typed contribution kind, admitted static definition and query fingerprints. Hash schema and stable identities, not local handles/names. Verify returned canonical value. Fixed getters may cache verified values; literal factories require admitted execution or versioned demonstrably equivalent restricted algorithm bound to canonical definitions. Reuse ordinary static execution; no duplicate evaluator, source-denied fallback or reusable StaticConstant root.

Reserved header names import-free in restricted environment; arbitrary body lexical definitions cannot shadow it. Reject conflicting authority. For valid body verify canonical construction agrees with preflight; for invalid subject use admitted preflight alone, no semantic snapshot prerequisite. Freeze source and authority before planning; reject stale generation.

### A1.2 Metadata and dependency boundary
modules/metadata.rs:99 rejects structured constructions, interface.rs calls it. Preserve default guard. Add admitted conversion checking exact source and approved applications, separating operational policies from inert metadata. No silently dropped attributes or release syntax compiled under debug. Version persisted schema if changed; validate import; preserve existing inert metadata/hash. Negative parse preflight must not depend on interface success.

semantic/attribute_analysis.rs:125 translates member attributes into normal expressions. phase_evidence.rs:1554 readiness helper does not alone prove transitive closure. Audit surrounding generated requirements and dependency graph: owner, nested calls/constants, relocation, occurrence. Test missing callable/analysis, wrong owner, changed dependency, unrelated reuse, source-denied. Strengthen existing evidence if gap reproduced.

## A2: canonical families and durations
Extend packages/testkit/src/registration.telos (or sibling) and .telos exports. Ordinary static getters returning typed policies: mode.debug/release/unchecked, phase.auto/parse/check/compile/run, contractMetadata.retain/strip, diagnostics.strict/allowWarnings and allowErrors literal factory; reuse isolate/timeout/tag/skip. Module test/suite legitimate module contribution, not fabricated CallableTarget. Verify actual grammar and export selectors. Minimal test/check subset first; remaining families iteratively. Variadic Symbol tags and String allowErrors require valid kinded lanes/static rest representation; block unsupported variadics explicitly, do not alter approved API. Exact positive u64 ns, zero/negative/overflow reject, 900s/500ms equivalent to Duration factories. Ordinary lexical suffix resolution; no global unit lexer. Header decoder alone is request normalization.

## A3: module topology
Extend modules/testing.rs PackageTestTopology/Manifest::test_topology, resolver/layout, archon/target.rs and build.rs. Preserve authored/derived tests world, namespace collision, explicit/inferred targets, autotests, library/binary variants and legacy tests/source. Recognize nested-only independent roots via canonical layout and containment; no second namespace convention. Helpers dependency only, implicit suite actual callable catalog, explicit suite groups cases, @!test independent root. Negative modules not pulled into unrelated discovery graph; explicit imports obey ordinary semantics. Preserve library-only cases with no fake entry. Freeze revision. Source logical entries merge with compiler-issued callable catalogs only for listing/selection, not authority. Do not scan legacy fixtures as new cases until migration opts in.

## A4: configuration and partitions
Archon build.rs:369 previously hardcodes Debug; core/toolchain/plan.rs:256 configuration only mode. Recheck. Resolve effective mode and metadata once; separate executable observation profile. Mode affects checking/lowering; metadata affects emitted product (audit semantic use); observer affects executable not inference. Runner timeout/isolation/tags/skip/diagnostic acceptance separate. Trace plan assembly, validation, digest/serialization, execute.rs profile/cache paths, compile.rs mode entry points, compile_session.rs, package_artifact.rs, package_executable.rs, class_decl.rs/impl_decl.rs and VM setup. Audit each hardcoded Debug by intent. Do not rebuild Universe per partition or propagate subject policy to prebuilt dependencies. Set metadata before lowering. Release retains by default, debug retains, unchecked strips; explicit debug-strip/unchecked-retain qualify or reject. No fallback.

Partition key = canonical target + source graph revision + toolchain/Universe/dependency authority + effective mode/metadata + executable observation profile. Distinct artifact placement and cache identities. Compile each partition graph under assigned mode; select cases only in owning partition; incompatible helper requirements conflict. Preserve stable logical vs artifact entry IDs via TestPlanV2; reject mixed policies until membership proved.

## Gate evidence
R0 focused results recorded. A1/A2 canonical typed return agreement, spoof/stale/mutation rejection, malformed body, inert metadata parity, source-denied duration/getter. A3 nested/library-only root and negative isolation, explicit/autotests parity. A4 actual guard/metadata behavior, incompatible cache/artifact rejection, no guest execution for parse/check. Diagnostic slice can deliver bounded supported subset; full gates remain open until all required features qualify.


---

## 6. Source-grounded integration design (2026-12-11 continuation)

The following expands A1-A4 using the actual code path inspected after the preceding plan. Names marked proposed are not existing APIs. The purpose is to make the first implementation tranche mechanically actionable while preserving the normative specifications.

### 6.1 Existing data path and the missing edge

| Existing product | Observed representation | Consequence |
|---|---|---|
| AST header recovery | telos-ast/src/parser.rs:152, ModuleHeaderParse { metadata, documentation, body_start, errors } | Can discover registration before successfully parsing the body; does not authenticate |
| Header envelope | parse_module_header, lexer with comment capture, stops at first body token/lexical error | Preserve current header-vs-body error distinction; no regex scanning |
| Request decoder | telos-modules/src/testing_header.rs:133 | No production consumer found on reinspection |
| Inert interface metadata | telos-modules/src/metadata.rs, MetadataTarget and ModuleMetadata | Cannot represent executable policy; do not persist structured syntax as LiteralV1 |
| Plan selection | core/toolchain/plan.rs RequestedTarget, SelectedTarget, BuildAction | Existing Test(TargetName) means integration harness, not source-only module; explicit independent target is needed |
| Realized package graph | core/modules/package_executable.rs:152, ResolvedPackageGraph { specs, root, dependency_artifacts, test_target_role } | No compilation configuration field in observed graph |
| Source realization | core/toolchain/execute.rs:552, realize_graph | Takes root source entry from source authority; do not assume SelectedTarget.entry automatically controls capture scope |
| Root registration | package_executable.rs admit_and_register_root | Registers source project against admitted dependency set; uses source realization entry |
| Check | check_package_from_resolved_graph -> PackageCompilerImage::check_resolved_root | Returns Result<(), TeloscArtifactError>; no config argument visible at this boundary |

Two different things must be carried end-to-end: the actual canonical entry root and the effective configuration. Adding them only to Archon's RootRequest or a display catalog does not implement either requirement. Trace package_image capture/check internals before selecting exact final representation.

### 6.2 Header policy admission transaction

Recommended separation:

~~~rust
// Pseudocode; adapt existing digest/identity types.
struct HeaderAdmissionInput<'a> {
    source: &'a FrozenSource,
    world: &'a AdmittedTestWorld,
    recovered: &'a ModuleHeaderParse,
    authority: &'a HeaderPolicyAuthority,
}
struct VerifiedApplication {
    ordinal: u32,
    source_range: SourceRange,
    syntax_digest: Digest,
    binding: CanonicalPolicyBindingId,
    contribution: VerifiedPolicyContribution,
    evidence: PolicyEvidenceIdentity,
}
~~~

Algorithm:
1. Discover candidate using canonical resolver and exact admitted tests world. Read source once, record canonical module identity, source digest and origin; use same bytes for prefix and subsequent processing where feasible.
2. Recover prefix and inner docs using current public header parser. Reject errors in header before considering skip or expected diagnostic. Header parse failure never yields a registered passing case.
3. Decode source request with the existing decoder. Keep every original application, including repeated tags/allowErrors, source ordinal, range, literal radix and exact member path. Do not reconstruct applications from the collapsed BTreeSet or u64 timeout.
4. For each operational application, obtain the exact registry entry from admitted toolchain/framework authority. Validate registration scope, binding owner/selector, argument profile and type. Evaluate via admitted static provider or verified fixed contribution. Normalize returned data with canonical identities and compare against request contribution.
5. Validate all applications before publishing any admitted policy. Reject duplicate singleton even if values identical; tags and allowErrors additive. Validate module-only applicability after registration is known. Retain first/second conflict ranges for reporting.
6. Publish immutable admitted policy only after successful full transaction. The record binds source identity, header and application digests, world, authority generation and typed contributions. No partial successful policy on error.
7. At full parse/interface boundary reconcile each operational application with the admitted record by ordinal and exact syntax identity; recheck source revision. Unrecognized inert attrs stay in ModuleMetadata; structured unadmitted attrs remain rejected.
8. At graph realization/build-plan validation recheck policy, selected root, dependencies and source authority. A plan for a different entry or source revision is stale even when header text matches.

Do not give a public modules-level constructor the ability to assert authentication. A lower crate may own the syntax partitioning helper returning inert metadata, but trusted admission must remain a core boundary. A proposed admitted source metadata projection may be threaded through the already trusted compiler context; verify that lower layers cannot independently treat that projection as privilege.

### 6.3 Canonical registry construction and invalidation

| Field | What it proves | Not sufficient alone |
|---|---|---|
| Selected toolchain identity | Which trusted producer/configuration | Toolchain display name |
| Universe artifact digest | Exact canonical native and semantic authority | Filesystem path |
| Framework artifact digest and receipt | Framework provenance | Package name or self-reported digest |
| Canonical declaration/selector + side | Actual selected getter or factory | Dotted source text |
| Signature and return identity | Contract of chosen callable | Matching arity |
| Static definition and dependencies | Executable/value authority | Ready expression type |
| Policy schema revision | Decoder/registry compatibility | Rust enum discriminant |
| Source world and revision | Authorization for this use | Identical header elsewhere |

The registry cache key includes all producer/contract inputs. A body-only change to a used getter invalidates its admitted value and any policy depending on it, even if the returned type is unchanged. A registry reconstructed from imported products must validate declaration relocation, exact static execution authority and dependency closure. Unrelated changes may reuse existing products only under existing authenticated dependency semantics, not a new name-based exception. If the initial implementation cannot preserve fine-grained invalidation safely, conservative generation-wide invalidation is acceptable; measure before optimizing. Preserve budget/cancellation outcomes; never convert exhausted evaluation into a default mode.

No artifact-provided policy table grants its own trust. If a persisted registry is later introduced, its codec is data-only until loaded under authenticated framework authority. Initial slice can keep registry process-local, reconstruct from actual admitted products and avoid creating a separate artifact format prematurely.

### 6.4 Effective policy fold and capability checking

Resolve module request and callable contributions only after authentication. For every field retain provenance (explicit module, explicit callable, selected runner default, mode default, explicit host override). Compiler fields bind the owning compilation unit; runner fields bind case. Example fold: module tags {stress, memoization}, callable tag {stress, overflow} => {memoization, overflow, stress}; module timeout 900s and callable timeout 500ms => 500ms; module skip dominates any child skip. A host deadline override is reported separately from catalog value. Guest timeout does not limit check phase. No global first-wins for singleton conflict.

Calculate required phase from active obligations before compiling subject where possible; for malformed body parse-negative use recovered module docs. For suite registered callables, actual catalog discovery may require check first; activation and execution requirements must then be reconciled without reclassifying ordinary compiler failure as an expectation. Auto is maximum required stage, run if no expectations, per spec. Explicit phase below required minimum is configuration error; a language rejection terminates only at the declared negative phase.

Introduce capability validation before build/execution: unsupported metadata combination, unsupported isolation, unsupported variadic policy or unavailable observer profile returns explicit error/blocked. A skipped case must not bypass malformed policy authentication. No guest startup for source-only parse/check test execution; toolchain/dependency admission may still be required.

### 6.5 Independent target implementation checklist

Proposed new RequestedTarget variant (exact name TBD): IndependentModuleTest carrying canonical module path; distinguish it from Test(TargetName) integration harness. Do not encode as a fake named manifest target. Audit is_development(), is_unit_test(), allows_dev_dependencies(), SelectedTarget.entry, BuildAction validation, source/development overlay selection, root entry validation and TestTargetRoleV2 conversion. Existing graph realization maps all RequestedTarget variants to callable test catalog roles; independent source case must not accidentally be assigned LibraryUnit or Integration and published as a callable. If the shared target type cannot be extended without schema changes, use a dedicated validated source-test request that feeds the same graph/check pipeline with explicit source authority; choose one after tracing validation, not both permanent paths.

Graph scope must be the selected entry plus ordinary reachable support dependencies under the admitted test world. Determine whether PackageCompilerImage::check_resolved_root currently checks all owned modules regardless of entry; if so, provide a legitimate selected-module capture scope and dependency closure in production compiler, not a temporary package with copied/edited source. Test nested-only roots, directory .telos identity and module with no main. Distinguish source discovery from successful compile: a syntax-invalid candidate may be a valid test case. A helper intentionally imported by negative case can supply diagnostics only according to explicit case scope; no unrelated negative module in positive suite.

### 6.6 Configuration propagation gap: actual observed call chain

~~~text
Archon Builder::run / assemble
  -> ResolvedBuildPlan.configuration
  -> validated plan
  -> core/toolchain/execute.rs::realize_graph
  -> ResolvedPackageGraph
  -> check_package_from_resolved_graph
  -> PackageCompilerImage::check_resolved_root
~~~

Observed graph struct does not contain effective configuration. check_package uses plan for graph realization but passes only graph, Universe, limits to check. execute.rs incremental profile currently includes compile_mode string; that is a cache namespace, not proof analysis respects it. Inspect package_image::check_resolved_root and capture/build options, then choose explicit parameter or graph field carrying resolved compiler configuration. Ensure check-only and compile/executable paths receive same settings. Reject prior semantic reuse unless its admitted profile and evidence match all requested observations; exact freshness alone is not a successful verification product.

Acceptance test should instrument or inspect actual selected analysis mode and emitted guard behavior, then run same source under debug/release/unchecked. Require actual metadata retention/stripping in class and impl paths. A display assertion on catalog.mode is insufficient. Distinct observation profile may share ordinary checked snapshot only when semantic settings and exact source/authority match. Keep ordinary artifact format unchanged if no product layout changes; otherwise explicit version and validation required. Do not place observed executable at production artifact destination.

### 6.7 First pull-request sized implementation sequence

- A1.0: retain original application identities and source digest; tests for repeated applications and offset/range; no new operational acceptance yet.
- A1.1: authenticate minimal framework registration/check policy against exact toolchain identities; spoof and stale tests; no direct request consumption.
- A1.2: admitted metadata projection, normal parser/interface agreement and inert roundtrip; malformed-body header remains independent.
- A3.0: canonical independent target, source root and dependency closure, positive/negative graph separation; check-only host probe.
- A4.0: carry supported effective configuration through check graph and analysis; initially reject unsupported policies.
- B1/B2 integration follows document 11; expand A2 families and A4 mode partitions incrementally without claiming all TE-01-05 complete.

Each tranche keeps normal build behavior and existing source fixtures intact. No broad Tuple or parser refactor merely to simplify testing-specific data plumbing.

