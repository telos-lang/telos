# Implementation order and qualification plan

**Implements:** ../spec/09-migration-and-qualification.md. **Owns:** concrete work packages and gate evidence.

## Work packages

| ID | Change | Primary seams | Acceptance |
| --- | --- | --- | --- |
| TE-01 | Recoverable header + structured member paths | telos-ast parser/ast/lexer/structural_hash, telos-modules metadata/interface/codec | existing inert metadata parity, valid header with broken body |
| TE-02 | Getter/factory attribute expression | attribute_analysis, staging, publication, core lowering | getter distinct from variant, static conformance, all old attribute tests |
| TE-03 | Canonical suffix/time policy | Universe time exports, testkit registration, testing_attribute | ordinary suffix resolution and header exact nanos parity |
| TE-04 | Test-world discovery and policy preflight | telos-modules testing/project, Archon target/build | nested-only module test, grouped target, negative isolation |
| TE-05 | Effective compile configuration | build.rs, toolchain plan/validate/execute, core compile/artifact/VM | release/debug/unchecked and metadata parity, partition/cache rejection |
| TE-06 | Doc grammar and checked attachment | telos-doc, semantic documentation/source_index/checker | dotted namespaces, scoped generic, no contextual influence |
| TE-07 | Diagnostic module-test pilot | source_test extraction/matcher, test plan/catalog | exact phase/code, host failure separation, no VM on check |
| TE-08 | Static and semantic observation extraction | SemanticSnapshot, static evaluator, Tuple checked products | canonical actual type/product, missing evidence blocks |
| TE-09 | Runtime value observer | core compiler/bytecode/VM/optimizer/GC, executable validation | single evaluation, nonvacuous counts, disabled profile |
| TE-10 | Output/error scopes and runtime suite integration | VM output/control/fiber, harness/supervisor | correct capture and failure channels |
| TE-11 | Shared reports/catalog/cache, migration pilot | Archon CLI/test_plan, Rust corpus support | equivalent case outcomes and stable selection |
| TE-12 | Full corpus conversion/retirement | existing fixture registrations/readers/scripts | complete reviewed disposition and full qualification |

IDs are local work package labels, not opened issue tickets. TE-01/02 can proceed independently on separate parser components with coordinated AST schema; TE-03 depends on header admission and ordinary static construction; TE-04/05 must settle configuration before module execution; TE-06 can start separately; TE-07 is first vertical milestone; TE-08/09 follow ordinary checked site identity; TE-10/11/12 require previous evidence. Do not schedule broad migration concurrently with unknown observation semantics.

## First vertical slice

Minimal @!test @!phase.parse, module-level diagnostic code and malformed body; next @!phase.check with construct-local semantic diagnostic; then positive type-only test. Use actual stable diagnostic codes extracted from code registries, no illustrative guessed codes. Existing source lane and Rust corpus stay untouched until new path has same intended outcome. Extend existing Rust test targets rather than invent new build tooling.

## Qualification commands (planned, not executed)

Use targeted cargo tests for telos-ast, telos-modules, telos-doc, telos-semantic, telos-core and archon with actual target/filter names confirmed from manifests. Existing corpus command cargo test -p telos-core --test language-corpus and existing archon/tests/source_tests.rs regression target are relevant. Prefer existing release toolchain and configured Universe authority; no unnecessary Universe refresh. Capture exact revisions and dirty content hashes, actual test counts and resource limits. Duration/testkit changes require coherent canonical Universe/testkit artifact refresh when actually implemented.

Coverage includes legacy metadata and ordinary attributes, header parsing recovery, source identity, suffix lexical semantics, attribute publication/artifact roundtrip, target graph admission, configuration fingerprints, doc attachment, type/static facts, observation runtime and output controls, structured failure, selection/history/shard/isolation, and full migration coverage. Physical Stable Tuples gates remain independent and uninstrumented.

## Open investigations before writing implementation code

- Exact Parser::new lexer failure recovery and prefix boundary; current public parse API is not enough by itself.
- Static evaluator admission for class-side const getter returning attribute, and exact source form for variadic tag storage.
- Ordinary suffix export/import placement and canonical early binding table; no new global unit semantics.
- Complete artifact/config consumer audit (including package executable/freeze, incremental keys, dependency modes).
- Isolated expected-type resolver with lexical binder context and precise static observation demand.
- Full interpreter/bytecode validation and optimizer control-flow hooks; observation profile format and transport.
- Synchronous cross-fiber causal attribution and concrete library-only target admission; independent resource/isolation enforcement.

These are bounded design/implementation tasks, not completed verification. Keep source changes, test runs and evidence in their corresponding work package logs. No legacy fixture retirement until replacement and transferred exact diagnostic-location regressions pass.
