# Implementation architecture verification

**Date:** 2026-12-11. **Inspected HEAD:** c444b3e76 (dirty worktree, not a full content snapshot).
**Authority:** ../spec/00-overview-and-authority.md through 09. This family defines implementation requirements; it is not implemented or qualified code.

## Disposition

| Concern | Source-confirmed foundation | Remaining requirement |
| --- | --- | --- |
| Module header | telos-ast Program.preamble.metadata, AtBang lexer token, parse_module_metadata_header; telos-modules ModuleMetadata | typed policy paths, recoverable prefix reader, authenticated early resolution |
| Attribute expressions | normal call-pack AST, static attribute construction query, privileged staging and publication | getter/factory construction expression and canonical identity throughout |
| Duration | NumericSuffix -> UnqualifiedCall; Duration signed Int nanoseconds and integer factories | canonical ordinary suffix functions, header admission and timeout conversion |
| Compile options | CompileMode, ResolvedCompilationConfiguration, configuration cache digest | propagate mode/metadata and partition test products; audit consumers that hardcode debug |
| Observations | CallableAnalysis expressions/bindings, SemanticSnapshot, existing static and runtime products | local doc attachment, isolated expected resolver, actual evidence extraction |
| Runtime | compile_expr_want, product optimization plan, Bytecode, frame generation, fiber-owned stacks, temp roots | observer-aware demand, instrumented execution profile, typed value/extent protocol |
| Output | VM RuntimeOutput, BufferedOutput, write_output, separate HostEventSink | per-fiber dynamic extent attribution, bounded capture, trusted host records |
| Test topology | Manifest.test_topology, EffectiveTestsWorld, Builder.overlay_plan, canonical resolver | explicit nested module-test discovery and independent target roots |
| Legacy | Archon source_test checker, corpus ProgramCompilationSession | preserve phase/outcome/precision obligations, shared verifier, migration |

Important corrections to earlier planning: @! is **already** implemented as inert metadata, not yet as typed testing policy. Ordinary duration suffix syntax **already** exists as binding-backed call sugar, not a dedicated duration literal. No new unit-literal lexer or independent module-header grammar should be designed. The existing candidate attribute spec explicitly requires ordinary suffix lexical resolution.

## Implementation slices

A: 01–03 (AST/metadata, ordinary attribute expression, duration), B: 04/05 (topology and configuration, header discovery and build plan), C: 06 (TelosDoc and semantic observation), D: 07/08 (runtime observation and output/error), E: 09 (integration/migration acceptance). A module-test diagnostic-only pilot can ship after A/B/C with typed diagnostic extraction, before runtime observation. No full corpus migration before E.

Reuse existing production authorities; add typed narrow products, not a parallel parser or runtime. This review is source inspection, not a compilation/test run. Proposed Rust records in subsequent documents are logical interfaces, not existing declarations. Exact crate dependency/codec inventory and live builds are prerequisites for implementing the affected slices.
