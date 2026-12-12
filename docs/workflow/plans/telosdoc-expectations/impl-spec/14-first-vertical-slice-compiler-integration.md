# 14. First vertical slice: resolved compiler integration decisions

**Date:** 2026-12-11. **Applies to:** A1.0-A4.0, B1-B3, C1. **Authority:** normative spec/00-09; refines impl-spec/10-13. This is source-grounded planning, not implementation or qualification. Checkout HEAD c444b3e76. No production caller of decode_module_test_policy_request or expectation directive was found on this inspection.

## 1. Summary of newly established facts

The previous continuation documents identified gaps at external interfaces. This pass traces the underlying implementation and resolves the preferred first-slice architecture.

| Finding | Direct source evidence | Implementation consequence |
| --- | --- | --- |
| Capture always seeds selected entry and package root | core/modules/package_image.rs::capture_resolved_root_in_mode | Entry selection alone cannot isolate a test |
| Discovery includes ancestors and exposed children | core/modules/compile.rs:2162 discover_reachable_dependencies | Root package publication closure differs from independent case closure |
| Capture performs executable link finalization even for CheckOnly | compile.rs link_analyze_finalize_in_session; package_image.rs capture | Preserve real stage boundary and inspect errors before executable-only requirements |
| Ordinary package capture hardcodes Debug | compile.rs:2268 link_analyze_finalize_for_package_image | Actual semantic attribute execution mode ignores proposed plan mode at this seam |
| Artifact projection reconstructs AnalyzedProgram in Debug | package_artifact.rs:234 | Carry effective mode in image and projection, not just plan/cache |
| Imported compiled program also constructed in Debug | package_executable.rs:1286 | Audit admitted artifact execution mode; do not simply overwrite dependency mode |
| CheckOnly requests no source semantic index or formal projection | semantic/request.rs:90 check_minimal | Add verification-specific product request; check snapshot alone insufficient |
| CheckOnly discards snapshot after owned-error/terminal checks | package_image.rs capture mode branch | Retain verified result, not entire publishing image |
| ModuleLoadError::Parse already carries module and path | modules/error.rs:132; resolver.rs::load_parsed | Prior concern about missing owner applies to naked ProgramCompileError::Parse only; preserve nested typed origin |
| Resolver retains first parser error only | resolver.rs:715 load_parsed | Multi-diagnostic parse cases require full recovered parser result |
| Existing test registration supports callable target and rejects module owner | testkit/registration.telos; semantic/testing_attribute.rs:1229 | Do not fake callable registration to authenticate module tests |

No compilation defect has been reproduced in this pass. The hardcoded paths and closure behavior are observed source facts; operational consequences require tests.

## 2. Independent source closure vs package publication

### 2.1 What existing discovery actually does

capture_resolved_root_in_mode builds ModuleId::resolved(project, entry_path), creates PackageOwnedSourceProvider, initializes pending with entry and root, then invokes discover_reachable_dependencies. The latter tracks visited, loads parsed and interface products, adds every ancestor of each resolved owned module, adds all exposed children of the root project, then resolves imports and enqueues source-backed targets. Imported external authority prevents source loading. PackageOwnedSourceProvider denies foreign projects and source outside canonical root. Keep that safety boundary.

For normal publishing this is correct: every exposed public child must be in the emitted package. It is not equivalent to selecting a single independent test module. If tests/.telos exposes valid and intentionally invalid siblings, current expansion can parse/check both. Removing just the root seed cannot fix the problem, because ancestor loading reintroduces root and its exposed children.

### 2.2 Recommended design: explicit discovery purpose

Introduce a private checked discovery setting with two purposes (names proposed):

~~~rust
enum DiscoveryPurpose {
    PublishPackage,
    VerifyIndependentModule {
        entry: ModuleId,
        world: AdmittedTestWorldId,
    },
}
~~~

Do not globally weaken discovery or visibility. Use existing resolver, interface loader and import resolution; the purpose controls eager expansion, not whether actual imports may reach exposed modules. In VerifyIndependentModule:
- Seed selected entry and required namespace ancestors through normal module semantics.
- Load ancestors for visibility/namespace/import authority, and include actual required imports/re-exports. Do not automatically traverse unrelated exposed descendants merely because parent exposes them.
- If an actual reference/import legally demands an exposed child, resolve it through existing authority and add it to required closure. Investigate qualified module references that do not appear as ordinary import surfaces; do not drop their needed dependencies.
- Distinguish namespace support, checked subject/support, and runtime initialization ownership. Whether ancestor initializers are required must follow ordinary execution semantics; never suppress effects to make negative tests pass.
- Preserve exposed_children in the interface; do not rewrite .telos or hide names. If linker expects every exposed child interface, factor purpose-aware link projection or lazy resolution, rather than removing source declarations.
- The closure must be closed over every actual semantic/runtime dependency and remain within admitted world. External dependency source remains denied. A genuine explicit import of invalid sibling must still reject; independent negative case excluded only from unrelated eager publication discovery.

Do not publish the partial verification closure as complete package artifact under the ordinary package identity. The ordinary package compiler image promises complete exposed public surface; a selected verification product has different scope and purpose. First B2 needs no artifact publication. Later runtime module test should use an ephemeral or distinctly identified executable produced from validated selected closure, not pretend to be a production package.

### 2.3 Selection authority and graph shape

Current plan.rs::RequestedTarget has Test(TargetName) for harness; SelectedTarget contains owner/target/entry. execute.rs::realize_graph uses source realization entry. Introduce validated source-module target/selection, or a narrow private verification request reusing the validated plan graph, with agreement of canonical entry, root source authority and admitted world. Prefer a private verification extension until artifact/CLI schema requirements are known; no permanent second compiler or duplicated resolver.

Validate source selection before capture. Do not use ProgramAnalyzer::EntrySelection::Module(path) as a substitute for development world admission; standalone path rules may reject sibling imports, lose dev dependencies and ignore trusted artifacts. The actual ModuleId and resolved project graph must be preserved.

Qualification:
| Fixture | Expected closure |
| --- | --- |
| two sibling tests, one semantic-negative | positive case does not check unrelated negative |
| two siblings, negative explicitly imported by positive | ordinary subject/dependency rejection; no silent exclusion |
| exposed child used via qualified resolution | included through ordinary authority |
| nested test, .telos ancestors | legitimate namespace resolution and imports preserved |
| library-only project with dev dependency | no fake main/callable; admitted development graph |
| unrelated package-owned public child in ordinary build | still eagerly included for package publication |
| foreign source denied | existing capability error; no fallback |

## 3. Carry configuration through actual compiler paths

### 3.1 Confirmed source chain

~~~text
Archon Builder::assemble (build.rs:309; Debug at :370)
  -> ResolvedBuildPlan.configuration (plan.rs:256)
  -> realize_graph (execute.rs)
  -> ResolvedPackageGraph (no configuration)
  -> admit_and_register_root / ResolvedPackageRoot
  -> capture_resolved_root_in_mode
  -> link_analyze_finalize_for_package_image
       SemanticAnalysisSettings { compile_mode: Debug }
  -> SemanticWorkspaceInput.with_attribute_execution_mode(...)
  -> retained PackageCompilerImage
  -> package_artifact.rs:234 AnalyzedProgram { compile_mode: Debug }
  -> ProgramCompiler::project_analyzed_for_package_image
  -> executable publication/admission
~~~

PackageBuildOptions currently contains only documentation retention. Its comment explicitly excludes it from semantic and executable identity. Do not add semantic configuration there as if presentation-only.

### 3.2 Proposed implementation edits (not compile-ready)

1. Normalize compile mode at plan assembly from authenticated policy or existing default. Add explicit contract metadata axis with normalized mode default; keep observational code profile distinct.
2. Carry normalized configuration through ResolvedPackageGraph and ResolvedPackageRoot or explicit capture parameter. Prefer one typed capture settings object including purpose, configuration and product demand. Existing public entry points wrap default settings; avoid optional fields silently defaulting in verification.
3. Add compile_mode argument to link_analyze_finalize_for_package_image; set SemanticAnalysisSettings from capture config, not Debug. Existing semantic_attribute_execution_mode already maps Debug/Release/Unchecked correctly.
4. Store effective config in retained image; use same mode when reconstructing AnalyzedProgram for lowering at package_artifact.rs:234. Audit ProgramCompilationOptions and compiler/attributes/class_decl/impl_decl retention and runtime guard options. Configuration must not be altered after analysis to pretend lowering matches.
5. Separate artifact producer settings from dependency admission. package_executable.rs:1286 currently constructs CompiledProgram Debug on imported generation; determine whether runtime behavior relies on already emitted instructions or this mode field. Where mode is meaningful, read authenticated artifact metadata, validate compatibility; do not apply subject mode to dependencies. If old artifact schema only supports Debug, preserve legacy contract explicitly and reject unsupported imports until versioned.
6. Audit every ResolvedCompilationConfiguration consumer and validation fingerprint, incremental request/profile and prior admission, image identity, dependency fingerprints, artifact/executable metadata and placement. Do not assume configuration string in profile proves product equivalence. Audit whether stable package declaration identity intentionally remains mode-independent; product identity must distinguish configurations without gratuitously changing declaration identity. Use existing producer/ABI identity conventions.
7. Test all supported mode pairs on actual behavior. Same source under debug/release/unchecked produces correct semantic attribute execution and guard behavior; release retains metadata by default. Explicit metadata combinations reject until qualified. Old normal default remains debug; no accidental change in ordinary package hashes solely from test purpose.

### 3.3 Cache and product identity

Logical test identity = stable project/world/module (or callable), independent of mode and current source revision. Verification plan identity binds exact source closure, configuration, framework/Universe authority, selected obligations and admitted product generation. Compilation product identity binds actual semantic and executable requirements. Observation payload is not ordinary semantic inference input; source edits may still invalidate raw source digest.

Conservative first slice: no incremental prior shortcut for verification unless required evidence and exact scope/config are available and authenticated. Ordinary check retains its existing fast path. Do not disable incremental globally. Distinct cache directories/product namespaces for selected-module verification; a complete ordinary package prior cannot prove a selected test scope or provide missing facts merely because root sources match.

## 4. Verification processing product and stage boundary

### 4.1 Existing capture internals

PackageCaptureMode currently CheckOnly or CompilerImage. check_minimal publishes formal semantic results/diagnostics but explicitly omits source semantic index, formal projection, presentation/advisory and canonical static programs. canonical_compiler_image requests compiler-required source semantics and canonical static programs. Capture calls link_analyze_finalize_for_package_image, computes package identity/world, freezes query image, rejects owned terminals, computes dependency fingerprints, rejects owned errors, then returns None for CheckOnly. CompilerImage builds documentation and portable incremental graph. This is a package-publication-oriented pipeline, not a minimal verification product API.

Do not obtain a whole publishable compiler image solely to read one checked Int. Do not skip terminal checks to return a partially checked success.

### 4.2 Refactor shared semantic stage from executable finalization

Proposed internal products:

~~~rust
struct SemanticStageResult {
    // Existing semantic linked program, admitted sources and snapshot.
    // Retain session/query authority until required evidence validated.
}
struct VerifiedCheckResult {
    source_scope: VerifiedSourceScope,
    configuration: ResolvedCompilationConfiguration,
    diagnostics: Vec<DiagnosticEvidence>,
    checked: Option<VerifiedCheckedGeneration>,
    outcome: ProcessingOutcome,
}
~~~

Factor existing link_analyze_finalize_in_session at the boundary after update_with_budget_and_cancel().snapshot and before finalize_analyzed_link_with_availability. Preserve ordinary link/analyze/finalize wrapper and its behavior. Verification check consumes real semantic outcome, verifies terminal/resource conditions and owned diagnostics, retains only necessary evidence. Actual semantic rejection must not be masked by a later executable-finalization error. Conversely, no verification pass may hide a semantic internal incident, query terminal or invalid authority. Classify stage-specific link/interface errors with explicit typed provenance; unsupported domain blocked.

Initially keep existing query freeze/terminal validation where needed to establish correctness; do not invent a shortcut based on snapshot presence. Determine whether terminal validation can consume the same query state without constructing a full portable image. If not, use conservative shared validation and measure. Package publication still requires executable finalization, dependency fingerprint aggregation, world and full image. Check-only ordinary API wrapper stays Result<()>; verification-specific product is separate consumer of same compiler internals.

### 4.3 Product demand matrix

| Observation | Minimum ordinary stage | Required retained evidence |
| --- | --- | --- |
| parse diagnostic | Parse | exact frozen source + full recovered parser diagnostics |
| semantic diagnostic | Check | owned typed diagnostics, real outcome, terminal validity |
| type/binding | Check | ordinary formal products + exact source index/formal attachment |
| value.static | Check | actual static product/provider authority under same generation |
| tuple lookup facts | Check | checked operation product, exact root |
| runtime value/type/class | Run | checked sites + validated observed executable and runtime evidence |

Introduce a verification product request selecting source_semantics CompilerRequired when exact checked attachment requires it; keep advisory and full presentation off. Verify that CompilerRequired actually indexes needed selected source sites and formal projection; if not add bounded test-site coverage, not full editor product indiscriminately. Do not request canonical static programs by default for every diagnostic. Source-denied or static provider use may require them; request on actual capability need. Documentation may be parsed from frozen trivia, avoiding full package documentation index for diagnostic-only tests. Expected-type resolution remains isolated from ordinary semantic inputs.

## 5. Policy registration: exact first declaration strategy

Observed packages/testkit/src/registration.telos already has const data test(), impl Attribute for test, and RegistrationDerive<NullaryMethodTarget/CallableTarget> hooks. isolate getters use valid syntax:
~~~telos
impl isolate {
  const Self.inProcess -> isolate = isolate(TestIsolation::InProcess)
  const Self.virtualMachine -> isolate = isolate(TestIsolation::VirtualMachine)
  const Self.subprocess -> isolate = isolate(TestIsolation::Subprocess)
}
~~~

The existing semantic testing collector explicitly treats AttributeOwnerId::Module as non-callable owner issue. Thus reuse test marker canonical declaration/value for header registration only under dedicated header context, not by submitting a fake callable to RegistrationDerive. Header authority checks canonical marker owner and admissible construction; a verified typed module contribution is a core-owned distinct product. No change to callable registration semantics. The exact module-target publication mechanism may later become a general language facility; first slice does not need a broad new guest RegistrationDerive target abstraction.

Proposed phase source sketch following actual isolate pattern (not compiled; verify names/export and type admission):
~~~telos
const data TestProcessingPhase {
  Auto,
  Parse,
  Check,
  Compile,
  Run,
}

const data phase(_ value: TestProcessingPhase)
impl Attribute for phase {}

impl phase {
  const Self.auto -> phase = phase(TestProcessingPhase::Auto)
  const Self.parse -> phase = phase(TestProcessingPhase::Parse)
  const Self.check -> phase = phase(TestProcessingPhase::Check)
  const Self.compile -> phase = phase(TestProcessingPhase::Compile)
  const Self.run -> phase = phase(TestProcessingPhase::Run)
}
~~~

Internal choice may be a variant; public phase.check is an ordinary getter, just like mode.release. Export canonical policy type/family through actual testkit module exports. Registry authenticates returned phase value and canonical variant identity; does not grant a capability from source spelling. Use existing static callable program/authority machinery (static_eval/machine.rs with_static_call_authority and with_callable_programs are observed entry points for investigation); do not invoke the low-level machine with fabricated authority. Determine actual admitted application provider that resolves and executes constructor/getter under checked canonical definitions. If source-free execution of the minimal phase getter fails, record actual G2/static provider blocker and qualify it; do not substitute a trusted string map.

A1 minimal scope can support only @!test and @!phase.check (and parse when B3); other recognized policy requests must return explicit unsupported until implemented. No silent default. Reconcile ordinary parsed applications with canonical admission without treating test marker as inert or callable target. Both malformed body and valid body should use same header authority.

## 6. Parse-negative ownership correction and source snapshot

Previous doc 11 noted ProgramCompileError::Parse lacks module identity. Actual resolver already wraps source parse failures as ModuleLoadError::Parse { module, source, error }, exposed via ProgramCompileError::ModuleLoad. Preserve that typed wrapper; no need to replace all parser errors with a new global error tree. Naked Parse remains insufficient to match without verified origin. resolver::load_parsed reads source and calls telos_ast::parse, then retains only errors[0] in cache and discards recovered program on error.

For first parse-negative module, use admitted frozen source and ordinary telos_ast::parse directly within verification parse stage, capturing all SyntaxError records plus module/revision. Do not call full package checker to verify phase.parse. Header recovery owns header errors; full parse owns body syntax. Source setup/authority errors are not subject failures. A successful parse-only case does not need semantic/link or executable products. If later parse expectation applies to support graph, specify actual admitted scope and preserve typed resolver origin; do not use a subject-root label for unrelated errors.

Frozen provider requirement: discover header from exact bytes, then ensure resolver/check reads same generation. PackageOwnedSourceProvider already owns filesystem scope and denies outside root. Proposed wrapper pins admitted test source bytes per SourceId and validates source revision/identity on access, reusing existing locate/containment. Freeze selected entry before policy admission; freeze support graph as discovered under policy and bind resulting digest. Recheck at handoff to later stages. Do not rely solely on timestamps or mutate source. Race control: edit between header and interface, same source bytes different module, symlink outside root, stale revision between check and lower. No successful plan if generation disagrees.

## 7. Implementation handoff and blocking controls

1. R0 qualify focused existing getter and header tests under coherent toolchain; coordinate concurrent Tuple work. No new builds in this planning pass.
2. A1.0 retain header/source identity; A1.1 canonical test/check authority and proposed phase declaration; A1.2 admitted metadata projection. Test malformed body, forged framework and changed getter.
3. A3.0 implement purpose-aware discovery and selected scope using existing resolver. First positive/negative sibling test and explicit-import control are mandatory before claiming independent root.
4. A4.0 propagate configuration through graph, capture, semantic settings and image lowering. Initial B2 can use verified Debug only, reject other requests until mode qualification.
5. B1.0/1.1 add diagnostic syntax and exact attachment; B2.0 use shared semantic stage and structured processing result; B2.1 run actual Archon module test. Require no subject VM startup and no publishable executable.
6. B3 parse stage uses full recovered parser errors with stable code and frozen source; C1 uses bounded checked product demand. Release/metadata, static and runtime follow existing gates.

Remaining bounded investigations: linker assumptions about omitted exposed children, exact static application admission provider and portable phase getter execution, internal terminal checks in minimal verification capture, mode persistence and imported runtime semantics, stable parser code spelling, source snapshot provider integration. These are not settled by the pseudocode above. Record actual test evidence in logs; no claimed implementation completion.

