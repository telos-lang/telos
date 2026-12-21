# Compilation configuration and suite partitioning

**Implements:** ../spec/02, 08 (see numbered file names). **Owns:** plan identity, mode propagation and policy partitions.

## Findings

archon/src/build.rs Builder::assemble currently creates ResolvedBuildPlan.configuration with CompileMode::Debug. ResolvedCompilationConfiguration (telos-core/src/toolchain/plan.rs) has only compile_mode. BuildRequest selects one target, OutputRequest separates check/freeze/executable. Builder artifact_path and dependency dirs include debug; unit_test_plan and overlay_plan share assemble. telos-core/src/toolchain/execute.rs computes configuration digest and profile string from mode + target; this is a usable cache boundary, but not proof every consumer respects mode. Core modules/compile.rs has analyze_entry_selection_with_mode, compile_entry_selection_with_mode; compile_session.rs has compile_fixture_with_mode. package_artifact.rs, package_executable.rs and canonical_universe.rs have explicit debug sites; audit each for intent and replace only inappropriate hardcoding. Current metadata policy is VM-side strip_contract_metadata flag; class_decl.rs chooses Debug=false, Release=flag, Unchecked=true; impl_decl has different debug handling. Release retains metadata default.

## Normalized request

Extend normalized compiler configuration with explicit effective metadata policy (retain/strip), using default resolution once at the plan boundary. Include observation profile as separate lowering/executable configuration, not an inference input. Diagnostic acceptance policy and phase are test-runner obligations; do not change ordinary diagnostic production or semantic cache identity solely because matcher allows warnings. Use exact configuration through Builder, validation, compiler check/lowering, VM setup, artifact generation and cache identities. No mutate global VM policy after compilation expecting it to reconstruct woven code. Audit configuration serialization, cache state dirs, dependency artifact paths, incremental reuse and output placement; incompatible products cannot share a destination. Do not inadvertently rebuild canonical Universe under each test policy or propagate caller policy to prebuilt dependencies. Establish root compilation scope and report actual dependency modes; dependencies that must vary require explicit separately authorized builds.

Logical key:

~~~rust
struct TestCompilationKey {
    target: CanonicalTargetIdentity,
    source_graph_revision: GraphRevision,
    toolchain: ToolchainIdentity,
    universe: UniverseIdentity,
    mode: CompileMode,
    contract_metadata: EffectiveMetadataPolicy,
    observation_profile: ObservationProfileIdentity,
}
~~~

Split source/semantic products from executable products where actual identity proves compatibility. Mode already participates in analysis (contract guard context), so do not assume all modes can share checked results. A test-specific observer profile can share ordinary checked facts if exact generation and semantic policy match.

## Partition algorithm

1. Recover headers and canonical graph membership before compiling body; independent @!test has own graph root and mode.
2. For conventional suite target discover module policies; group registered suite modules by effective compile mode/metadata. Because compiler mode is currently whole compilation unit, a partition is a separate compilation of the required target graph with its assigned mode and selection of owning suite cases. Do not merge different modes into one VM/executable. Module suite policy governs its registered tests; for graph containing other suite modules, their registration may be present but is deselected in this partition. Shared code in that graph is compiled under the partition's effective mode. Explicit policy on a helper that requires incompatible compilation semantics is a configuration conflict, not a per-module override.
3. Compile/check each distinct key using production plan; generate catalog and map callable stable logical IDs to the artifact-specific entry IDs. Freeze selected cases against exact partition catalog; duplicates across variants are not duplicate logical tests.
4. Preserve deterministic selection/shard/history semantics over logical cases before execution. Some callable IDs only known after compiler catalog; build catalogs as needed per partition; no arbitrary runtime discovery. If partition membership cannot be resolved safely in initial implementation, reject mixed policies explicitly (never first-wins).
5. Execute each selected case under effective timeout/isolation/skip; apply matcher policy to diagnostics per case/compilation scope. If shared target warning contracts conflict, strict per owning case can compare same diagnostic evidence, or partition runner obligations; do not hide global compiler errors.

Initial positive targets with differing mode policies must have tests proving actual guard and metadata behavior in each product. Debug-strip/unchecked-retain are target semantics requiring correction across class and impl declaration paths; reject until qualified. Preserve legacy release-stripped and unchecked metadata tests. Test cache-key mutation, stale plan, same target multiple artifact destinations, dependency authority, no silent debug fallback, parse/check-only no VM, and --changed keyed by relevant source/expectation/compilation identity rather than last unrelated artifact.
