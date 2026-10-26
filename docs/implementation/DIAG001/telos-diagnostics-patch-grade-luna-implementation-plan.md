---
id: DIAG001.C1.P1
category: DIAG
program: DIAG001
checkpoint: DIAG001.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
requires: []
---

# Telos Diagnostics Modernization — Patch-Grade Luna Implementation Plan

**Status:** completed implementation; see the checkpoint walkthrough for delivered changes and verified evidence.
**Repository:** `aureat/phalcom-lang`  
**Audited authority:** remote `main`  
**Audited revision:** `862941cad98318de4c2c6d299a2c181eedc635c5`  
**Primary objective:** complete the repository's existing “one styler, many consumers” diagnostics architecture, eliminate double reporting, preserve typed diagnostic evidence end-to-end, and give each failure family a rich presentation aligned with the runtime diagnostic visual language without forcing runtime-traceback layout onto non-runtime failures.

---

## 0. Executive implementation brief

The repository does **not** need a new diagnostics framework. It already has the correct architectural pieces:

- `phalcom-diagnostics/src/style.rs` — semantic visual roles, color policy, glyph policy, `RenderConfig`;
- `phalcom-diagnostics/src/snippet.rs` — the canonical source/caret renderer;
- `phalcom-diagnostics/src/report.rs` — protocol-neutral report assembly;
- `phalcom-core/src/diagnostics/traceback.rs` — the mature runtime-specific renderer;
- `phalcom-semantic/src/diagnostic.rs` — structured semantic diagnostics;
- `phalcom-semantic/src/diagnostic_presentation.rs` — semantic evidence presentation;
- `phalcom-semantic/src/explain/*` — formal explanation/proof graph;
- `phalcom-lsp/src/diagnostics.rs` — an existing consumer of the shared semantic presenter;
- `phalcom-core/bin/phalcom/cli.rs` — a partially connected rich semantic terminal path.

The primary defect is **information loss and output ownership** across package compilation, portable executable construction, incremental build publication, and frontend wrapping.

The motivating `archon build` failure:

```text
error: Fields can only be accessed within a class: _high
archon: uuid: compilation failed: portable executable validation error: Fields can only be accessed within a class: _high
```

is produced by a concrete chain:

```text
compiler / VM materialization
    │
    ├─ currently prints through VM::compiler_error()
    │
    ▼
package executable construction
    │
    ├─ executable_error(error: impl Display)
    │     -> TeloscArtifactError::Executable(error.to_string())
    ▼
incremental build engine
    │
    ├─ compiler callback returns Result<CompiledArtifact, String>
    │     -> BuildError::Compilation(String)
    ▼
Archon
    │
    └─ eprintln!("archon: {error}")
```

The implementation must therefore proceed **bottom-up**:

1. stop compiler/library layers from printing user diagnostics;
2. preserve typed errors through package executable construction;
3. preserve typed compilation failures through incremental publication;
4. centralize terminal ownership at Telos / Archon / REPL boundaries;
5. extract the existing rich semantic renderer into reusable code;
6. enrich family-specific presentation while retaining the existing visual design system;
7. add transport/single-emission tests before broad renderer polish.

The implementation agent must **not** begin by redesigning `phalcom-diagnostics`, changing colors, adopting a third-party renderer, or creating a universal “all errors” struct. The first milestone is lossless transport and single emission.

---

# 1. Architectural decisions locked by this plan

## 1.1 Preserve “one styler, many consumers”

The accepted architecture remains authoritative:

```text
domain evidence
    │
    ▼
family-specific presenter
    │
    ▼
shared phalcom-diagnostics primitives
    │
    ▼
frontend-owned output sink
```

Runtime diagnostics remain runtime-specific. Type, parser, module, compiler, artifact, and toolchain diagnostics each receive presentations appropriate to their evidence.

Shared visual infrastructure is:

```text
Role / Styler
RenderConfig
GlyphSet
Snippet / Label
source location formatting
report/block primitives
```

Do not force every diagnostic through the runtime traceback layout.

## 1.2 No new report-rendering dependency

`TDR-0066` remains binding.

Do not add:

- `miette`;
- `ariadne`;
- another terminal diagnostic renderer;
- raw ANSI production outside the existing style layer.

All terminal styling continues through `Styler::paint`.

## 1.3 `Display` is not a transport protocol

This is the most important new enforcement rule.

Typed failures may use `Display` for logging, tests, debugging, or a final fallback presentation. They must not be converted to `String` while crossing a compiler/toolchain boundary if structured evidence still exists.

The following patterns are migration targets:

```rust
error.to_string()
format!("{error}")
SomeError::Foo(String)
Result<T, String>
```

when used to transport compiler, semantic, parser, executable, artifact, or toolchain failures between subsystems.

## 1.4 Frontends own user-visible emission

Library/subsystem code may construct diagnostic presentation data, but it does not print user-facing failures.

Terminal owners are:

- `telos`;
- `archon`;
- the REPL;
- explicit embedding hosts that opt into rendering.

Compiler, semantic, package, artifact, incremental, and VM materialization layers return structured failures.

Runtime traceback construction may remain close to VM state, but rendering must become callable without mandatory `stderr` side effects.

## 1.5 Default detail is `Explain`

Keep the existing policy:

```text
compact
explain  <- default
trace
```

`Explain` means: show the minimum meaningful evidence needed to answer “why did the compiler conclude this?”

It does **not** mean dumping the formal explanation graph.

`Trace` is for internal derivation metadata, evidence node IDs, origins, statuses, solver/query detail, and compiler debugging.

---

# 2. Repository starting protocol

The implementation is based on audited remote `main` at:

```text
862941cad98318de4c2c6d299a2c181eedc635c5
```

Before editing:

```bash
git switch main
git pull --ff-only
git status --short
git rev-parse HEAD
```

If `HEAD` differs from the audited revision, perform a drift check before coding:

```bash
git diff --name-only \
  862941cad98318de4c2c6d299a2c181eedc635c5..HEAD -- \
  phalcom-diagnostics \
  phalcom-semantic/src/diagnostic.rs \
  phalcom-semantic/src/diagnostic_presentation.rs \
  phalcom-semantic/src/explain \
  phalcom-core/bin/phalcom/cli.rs \
  phalcom-core/src/diagnostics \
  phalcom-core/src/vm/dispatch.rs \
  phalcom-core/src/modules/materialize.rs \
  phalcom-core/src/modules/package_executable.rs \
  phalcom-core/src/modules/canonical_artifact.rs \
  phalcom-core/src/incremental \
  phalcom-core/src/toolchain \
  phalcom-modules/src/diagnostic.rs \
  phalcom-ast/src/error.rs \
  phalcom-lsp/src/diagnostics.rs \
  phalcom-repl \
  telos-cli \
  archon
```

If those files changed, re-read only the changed seams and adjust line-level implementation details. Do **not** reopen the architecture unless a new change invalidates an explicit dependency or ownership assumption.

The implementation should occur on a dedicated branch, e.g.:

```bash
git switch -c feat/diagnostics-unified-presentation
```

---

# 3. Current-state facts the implementer must preserve

## 3.1 Visual design authority

`phalcom-diagnostics/src/style.rs` currently owns semantic roles:

```rust
SeverityError
SeverityWarn
SeverityHelp
Location
Identifier
Rail
LineNumber
Source
SpanPrimary
SpanSecondary
Label
Elision
Chain
```

The current palette and weights are intentional.

Do not change these during transport slices.

## 3.2 Source rendering authority

`phalcom-diagnostics/src/snippet.rs` already handles:

- UTF-8 source ranges;
- 1-based line/column presentation;
- tabs;
- combining characters;
- wide characters;
- source windowing;
- long-line elision;
- multiline ranges;
- primary/secondary spans;
- Unicode and ASCII glyph sets.

No new source-caret implementation is permitted in Archon, Telos CLI, semantic, parser, or compiler presenter code.

## 3.3 Runtime design reference

`phalcom-core/src/diagnostics/traceback.rs` demonstrates the intended design direction:

- visually strong headline/error marker;
- restrained semantic color;
- source evidence where useful;
- subordinate contextual data;
- actionable help;
- domain-specific composition.

Its layout is runtime-specific and must not become a universal report template.

## 3.4 Semantic evidence already exists

`phalcom-semantic/src/diagnostic.rs`, `diagnostic_presentation.rs`, and `explain/node.rs` already retain structured facts including:

- declared types;
- required types;
- actual/proven/assumed knowledge;
- type relation outcomes;
- callable selection;
- callable return types;
- `Self` specialization;
- argument checks;
- call-shape failures;
- generic constraints;
- generic solutions;
- generic conflicts;
- flow refinements;
- branch/loop joins;
- iteration element evidence;
- return checks;
- dynamic/unknown boundaries;
- source spans;
- evidence origin/status;
- parent derivation edges.

Do not reproduce semantic reasoning in a terminal renderer.

## 3.5 LSP already uses the shared semantic presenter

`phalcom-lsp/src/diagnostics.rs` is precedent:

```text
SemanticDiagnostic
 -> DiagnosticPresenter
 -> PresentedDiagnostic
 -> LSP projection
```

Terminal and toolchain paths should converge on the same semantic presenter.

## 3.6 Direct compiler CLI has reusable rich code trapped in the binary

`phalcom-core/bin/phalcom/cli.rs` currently contains rich semantic helpers such as:

- `presented_semantic_text`;
- `print_rich_semantic_text`;
- `print_rich_semantic_json`;
- semantic source resolution helpers;
- semantic severity mapping.

These must be extracted into reusable library code rather than copied into Telos and Archon.

## 3.7 Compiler errors already carry much more source evidence than the legacy renderer assumes

`phalcom-core/src/compiler/lib/error.rs` includes many `SourceRange`-carrying variants and multiple two-span variants.

Examples of multi-span evidence include:

- `ClassAlreadyDefined`;
- `DuplicateSelector`;
- `DuplicateField`;
- `DuplicateArgumentLabel`;
- `DuplicateRestMethodFamily`.

The current `VM::compiler_error()` manually recognizes only a subset and discards secondary spans.

The new compiler presenter must derive evidence from `CompilerError` centrally.

---

# 4. End-state architecture

## 4.1 Ownership diagram

```text
┌──────────────────────────────── DOMAIN AUTHORITIES ───────────────────────────────┐
│                                                                                  │
│  phalcom-ast       phalcom-modules      phalcom-semantic       compiler/artifact │
│  SyntaxError       ModuleDiagnostic     SemanticDiagnostic     typed failures     │
│                                             │                                    │
│                                      ExplanationArena                             │
└───────────────┬──────────────┬───────────────┬───────────────────┬────────────────┘
                │              │               │                   │
                ▼              ▼               ▼                   ▼
         SyntaxPresenter  ModulePresenter  SemanticPresenter  Compiler/Artifact
                                                                  Presenters
                └──────────────┬───────────────┬───────────────────┘
                               ▼
                    ┌────────────────────────┐
                    │ phalcom-diagnostics    │
                    │ style / snippet /      │
                    │ report/block primitives│
                    └────────────┬───────────┘
                                 ▼
                    ┌────────────────────────┐
                    │ terminal / JSON sinks  │
                    │ telos / archon / REPL │
                    └────────────────────────┘
```

## 4.2 Crate dependency rule

Do not introduce a dependency from `phalcom-semantic` on `phalcom-diagnostics` unless the existing crate graph already supports it without a cycle.

Preferred adapter ownership:

```text
phalcom-core::diagnostics::semantic
```

because `phalcom-core` already consumes both semantic data and diagnostics rendering.

The semantic crate continues to own protocol-neutral `PresentedDiagnostic`.

The LSP continues to consume it directly.

## 4.3 Suggested diagnostics module layout

Target layout:

```text
phalcom-core/src/diagnostics/
  mod.rs
  semantic.rs
  syntax.rs
  module.rs
  compiler.rs
  artifact.rs
  toolchain.rs
  traceback.rs
  suggest.rs
```

`phalcom-diagnostics` remains the lower-level renderer crate.

Do not move runtime VM reasoning into `phalcom-diagnostics`.

---

# 5. Global invariants

These invariants are acceptance requirements, not guidelines.

## DIAG-INV-01 — one logical failure, one user-visible report

A failure can be wrapped with build/package context, but wrapper layers do not print an additional error.

## DIAG-INV-02 — no typed-to-string loss before the final fallback renderer

Compiler/semantic/artifact errors remain typed through package compilation and incremental publication.

## DIAG-INV-03 — frontend output ownership

No package/compiler/incremental/materialization path writes the primary user diagnostic directly to stderr.

## DIAG-INV-04 — semantic reasoning remains semantic-owned

Terminal renderers never recompute assignability, generic inference, call selection, trait resolution, flow analysis, or semantic explanations.

## DIAG-INV-05 — family-specific presentation

Different diagnostic families may use different layout blocks.

## DIAG-INV-06 — shared visual substrate

All human terminal diagnostics use `RenderConfig`, `Styler`, canonical glyphs, and canonical source snippets.

## DIAG-INV-07 — evidence visible by default when explanatory

Required vs. proven, declared vs. inferred, expected vs. found, and candidate vs. rejected evidence is normal `Explain` detail.

## DIAG-INV-08 — trace metadata is opt-in

Node IDs, query identities, internal origins, and solver details remain under `Trace`.

## DIAG-INV-09 — related source renders as source when available

Cross-module evidence should not degrade to raw byte offsets if source can be resolved.

## DIAG-INV-10 — compiler defects identify themselves

An internal lowering/invariant failure must not masquerade as invalid source.

## DIAG-INV-11 — JSON and terminal derive from the same presentation facts

Machine output does not parse the rendered terminal string.

## DIAG-INV-12 — no raw ANSI outside `Styler`

Any new escape sequence outside the style module is a review failure.

---

# 6. Patch program overview

Implement in the following order.

| Slice | Purpose | Risk | Primary result |
|---|---|---:|---|
| P0 | Baseline + focused regression fixtures | Low | Locks motivating behavior and renderer baseline |
| P1 | Make compile error reporting pure / eliminate nested emission | Medium | First source of double reporting removed |
| P2 | Preserve typed package executable errors | High | Stop `Display -> String` loss |
| P3 | Preserve typed compilation errors through incremental builder | High | Root compiler failure survives publication |
| P4 | Shared frontend diagnostic reporter | Medium | Telos/Archon become single output owners |
| P5 | Extract reusable semantic terminal presenter | Medium | Existing rich semantic diagnostics become toolchain-wide |
| P6 | Rich semantic presentation polish | Medium | Required/proven, multi-source, evidence blocks |
| P7 | Syntax/module/compiler presenters | Medium | Domain-specific static diagnostics |
| P8 | Artifact/executable/toolchain presenters | Medium | Correct non-source presentation |
| P9 | JSON parity + instrumentation + cleanup | Medium | Stable machine diagnostics and no legacy side effects |
| P10 | Broad verification | Low/expensive | Final integration certification |

P1–P4 are the architectural core. Do not skip directly to presentation polish.

---

# 7. P0 — baseline, reproduction, and fast guardrails

## Goal

Capture the current failure behavior and create tests that can prove the architectural migration without relying on a full workspace build.

## Read first

```text
archon/src/cli.rs
archon/src/build.rs
telos-cli/src/lib.rs
telos-cli/src/error.rs
phalcom-core/src/modules/package_executable.rs
phalcom-core/src/incremental/engine.rs
phalcom-core/src/toolchain/execute.rs
phalcom-core/src/vm/dispatch.rs
phalcom-core/src/modules/materialize.rs
phalcom-core/bin/phalcom/cli.rs
```

## Add focused tests

Prefer pure or narrow integration tests.

Suggested new test files:

```text
phalcom-core/tests/diagnostic_transport.rs
archon/tests/diagnostics.rs
telos-cli/tests/diagnostics.rs
```

If existing test harnesses already provide binary execution helpers, use them instead of adding a new process-testing dependency.

## Required baseline cases

### B0.1 — typed semantic failure retains snapshot

Construct or reuse a `ProgramCompileError::Semantic` and assert:

```rust
diags.snapshot.is_some()
```

before any package/executable wrapping.

### B0.2 — motivating failure is currently duplicated

Capture stderr for the smallest practical package-build fixture that triggers a compiler error during executable materialization.

Do not make the test depend specifically on `_high` if that source defect is unstable. The important behavior is:

```text
inner compiler reporter writes once
outer Archon wrapper writes again
```

The test may initially be ignored or marked expected-failure until P1/P4.

### B0.3 — current renderer baseline

Keep existing `phalcom-diagnostics` source geometry tests green.

Do not rewrite snapshots during transport patches unless expected text ownership changes.

## Fast gates

```bash
cargo check -p phalcom-diagnostics
cargo check -p phalcom-semantic
cargo check -p phalcom-core
cargo check -p telos-cli
cargo check -p archon
```

Run these separately if parallel Cargo invocations create memory pressure.

## Commit

Suggested:

```text
test(diagnostics): lock transport and single-emission regressions
```

---

# 8. P1 — remove nested compiler diagnostic emission

## Goal

A compiler failure must propagate without printing while package/materialization code is executing.

This is the first mandatory architectural fix.

## Current problematic seam

`phalcom-core/src/modules/materialize.rs` contains a compile path similar to:

```rust
.inspect_err(|err| {
    let source_id = ...;
    self.compiler_error(err, obj_ref, source_id);
})?
```

`VM::compiler_error()` in:

```text
phalcom-core/src/vm/dispatch.rs
```

then emits terminal output.

The failure continues propagating after emission.

## Target design

Compiler presentation must be a pure operation.

Replace the conceptual API:

```rust
VM::compiler_error(&mut self, err, module, source_id) -> ()
```

with one of the following pure forms.

Preferred:

```rust
pub fn present_compiler_error(
    &self,
    err: &CompilerError,
    module: ObjRef,
    source_id: u32,
    config: &RenderConfig,
) -> CompilerDiagnosticPresentation
```

or, as a minimal migration step:

```rust
pub fn render_compiler_error(
    &self,
    err: &CompilerError,
    module: ObjRef,
    source_id: u32,
    config: &RenderConfig,
) -> String
```

The final architecture should prefer a presentation value, but returning `String` is acceptable for the first pure transition because the original typed `CompilerError` still exists at the call site.

### Critical rule

`materialize.rs` must not call the presenter merely because compilation failed.

It must return the error.

The REPL and direct interactive execution path may call the presenter because they are terminal owners.

## Exact write-set

Primary:

```text
phalcom-core/src/vm/dispatch.rs
phalcom-core/src/modules/materialize.rs
phalcom-core/src/interpret.rs
phalcom-repl/src/repl.rs
phalcom-core/src/diagnostics/mod.rs
```

Possible:

```text
phalcom-core/src/diagnostics/compiler.rs   # new
```

## Migration steps

1. Extract compiler-error-to-source-label logic from `VM::compiler_error()`.
2. Do not preserve its manual incomplete variant list as the final abstraction.
3. Introduce a `CompilerDiagnosticEvidence` helper that can carry:
   - primary span;
   - optional secondary spans;
   - code;
   - title/message;
   - classification;
   - optional help/note.
4. Map all currently recognized variants.
5. Immediately add missing source-carrying variants discovered by compiler exhaustiveness review.
6. For multi-span variants, preserve both ranges.
7. Delete or deprecate side-effecting `VM::compiler_error()`.
8. Remove `inspect_err(...compiler_error...)` from materialization.
9. Update REPL/direct-run callers to explicitly render after receiving the error.

## Recommended code shape

```rust
pub enum CompilerDiagnosticClass {
    UserSource,
    UnsupportedLowering,
    InternalCompiler,
    RepresentationLimit,
}

pub struct CompilerDiagnosticEvidence {
    pub code: &'static str,
    pub class: CompilerDiagnosticClass,
    pub title: String,
    pub primary: Option<SourceRange>,
    pub related: Vec<CompilerRelatedSpan>,
    pub help: Vec<String>,
    pub notes: Vec<String>,
}
```

Do not store rendered ANSI text in this structure.

## Stable code accessor

Add:

```rust
impl CompilerError {
    pub fn diagnostic_code(&self) -> &'static str;
    pub fn diagnostic_class(&self) -> CompilerDiagnosticClass;
}
```

Do not rely on message prefixes like:

```text
class.already_defined:
compiler.semantic_pool_overflow:
```

as the stable code source.

The human message should not need to repeat the code.

## Required tests

### P1.T1 — materialization does not write stderr

Exercise the materialization compiler failure path through a pure test seam if possible.

If stderr capture is difficult inside unit tests, assert the relevant function no longer invokes any printing function and add an end-to-end single-emission test at P4.

### P1.T2 — two-span compiler variant preserves both ranges

Use `DuplicateArgumentLabel` or another stable two-span variant.

Assert both ranges enter `CompilerDiagnosticEvidence`.

### P1.T3 — source-less compiler error remains renderable

A variant without a span must still produce:

```text
error[code]: message
```

without a bogus source block.

## Fast gates

```bash
cargo check -p phalcom-core
cargo check -p phalcom-repl
cargo test -p phalcom-core --lib compiler_error
cargo test -p phalcom-core --test diagnostic_transport
```

Use substring filters as appropriate.

## Exit gate

No package/materialization compiler failure path emits a user diagnostic before returning `Err`.

## Commit

```text
refactor(diagnostics): make compiler failures pure and single-owner
```

---

# 9. P2 — preserve typed package executable failures

## Goal

Delete the largest typed-information choke point:

```rust
fn executable_error(error: impl Display) -> TeloscArtifactError {
    TeloscArtifactError::Executable(error.to_string())
}
```

## Current write-set

```text
phalcom-core/src/modules/package_executable.rs
phalcom-core/src/modules/canonical_artifact.rs
phalcom-core/src/modules/package_image.rs
phalcom-core/src/artifact/validate.rs
phalcom-core/src/error.rs               # only if conversions require it
```

## Required error taxonomy

`TeloscArtifactError` must stop using one `Executable(String)` bucket for unrelated domains.

At minimum preserve these distinctions:

```text
program/source compilation
VM bootstrap/materialization
portable executable capture
portable executable validation
artifact container/transport
metadata
canonical image
capability/policy
allocation budget
I/O
```

## Recommended shape

Use exact existing error types when dependency cycles permit.

Conceptually:

```rust
pub enum TeloscArtifactError {
    Artifact(phalcom_compiler_artifact::ArtifactError),
    Io(std::io::Error),
    Metadata(MetadataTransportError),
    CanonicalImage(CanonicalImageError),

    ProgramCompile(Box<ProgramCompileError>),
    VmBootstrap(Box<VmBootstrapError>),

    ExecutableCapture(Box<ExecutableCaptureError>),
    ExecutableValidation(Box<ExecutableValidationError>),

    Capability(&'static str),
    BudgetExceeded { limit_bytes: usize },
}
```

The exact capture error type may differ in the current tree. If the existing capture/staging API exposes only a broader structured type, retain that structured type instead.

### If a concrete error cannot be stored directly

Do **not** fall back to `String`.

Introduce a local structured wrapper with typed fields sufficient for presentation.

For example:

```rust
pub struct ExecutableCaptureFailure {
    pub phase: ExecutablePhase,
    pub module: Option<ModuleId>,
    pub source: Option<SourceRange>,
    pub kind: ExecutableCaptureFailureKind,
}
```

Only use a textual leaf for genuinely unstructured third-party/internal details.

## Migration map

Audit every `map_err(executable_error)` in `package_executable.rs`.

Classify each call:

| Site | Target variant |
|---|---|
| `PackageCompilerImage::capture_*` | preserve `PackageCompilerImageError` or its `ProgramCompileError` cause |
| `universe.new_vm()` | `VmBootstrap` |
| `prefix.install_into()` | structured package-install/materialization error |
| `capture_package_executable()` | `ExecutableCapture` |
| `validate_package_executable_image()` | `ExecutableValidation` |
| `vm.materialize_program()` | preserve underlying compile/materialization error |
| `compile_program_module_closure()` | preserve `CompilerError` / `PhError` |
| staged section encode/decode | artifact/staging typed error |

Do not label every one of these “portable executable validation error.”

## `PackageCompilerImageError`

Where it wraps `ProgramCompileError` transparently, retain the typed cause.

Do not call `.to_string()` before entering `TeloscArtifactError`.

## Required tests

### P2.T1 — semantic failure survives package image capture

Given a source semantic error:

```text
ProgramCompileError::Semantic
```

assert the package/executable error chain still contains `ProgramCompileError::Semantic` and its snapshot.

### P2.T2 — executable validator failure is distinguishable

Construct a validator failure and assert it is:

```text
TeloscArtifactError::ExecutableValidation(...)
```

not `ProgramCompile`.

### P2.T3 — VM bootstrap failure is distinguishable

If a focused fixture is practical, prove it does not become `ExecutableValidation`.

## Fast gates

```bash
cargo check -p phalcom-core
cargo test -p phalcom-core --test diagnostic_transport
cargo test -p phalcom-core --lib package_executable
```

Do not run full canonical artifact suites during inner-loop edits unless a changed type forces it.

## Exit gate

No `ProgramCompileError`, VM bootstrap error, or executable validation error is converted through `Display` during package executable construction.

## Commit

```text
refactor(artifact): preserve typed executable build failures
```

---

# 10. P3 — typed compilation failure through incremental publication

## Goal

The package compiler closure used by the incremental engine must return the real typed build failure.

Current API forces:

```rust
Result<CompiledArtifact, String>
```

and then:

```rust
BuildError::Compilation(String)
```

This must be repaired without unnecessarily destabilizing generic incremental users.

## Preferred minimally disruptive design

Make only the compilation payload generic.

Recommended:

```rust
#[derive(Debug, Error)]
pub enum BuildError<E = String> {
    #[error("state error: {0}")]
    State(#[from] StateDirError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("compilation failed: {0}")]
    Compilation(E),

    #[error("candidate artifact invalid: {0}")]
    Validation(String),

    #[error("injected failpoint crash: {0:?}")]
    InjectedCrash(FailPoint),
}
```

Then generalize compiler-bearing methods:

```rust
pub fn build_with_incremental_compiler<F, E>(
    ...
) -> Result<BuildReport, BuildError<E>>
where
    F: FnOnce(...) -> Result<CompiledArtifact, E>,
    E: std::fmt::Display,
```

and similarly for:

```text
build_with_validated_incremental_compiler
build_with_compiler_output
build_inner
```

Keep cache-rejection explanation strings as strings where they are **nonfatal advisory reasons** and the engine falls back to cold compilation.

### Why generic only on compilation

The user-facing root failure that must survive is normally the compiler/build failure.

`prior_rejection` is deliberately observability/context:

```text
why the previous generation could not be reused
```

It is not normally the terminal error.

Do not unnecessarily genericize all incremental metadata in this patch.

## Toolchain integration

In:

```text
phalcom-core/src/toolchain/execute.rs
```

the compiler closure should now return:

```rust
Result<CompiledArtifact, TeloscArtifactError>
```

rather than `String`.

`PlanExecutionError` should preserve the typed incremental error:

```rust
Incremental(#[from] BuildError<TeloscArtifactError>)
```

or a named type alias:

```rust
pub type PackageBuildError = BuildError<TeloscArtifactError>;
```

## Audit `.to_string()` calls

Within `build_package_artifact_incremental`:

### Must be removed from fatal compilation path

```text
build_full_package_telosc_from_resolved_graph(...)
load_package_telosc_from_bytes(...) when validating newly built candidate
TeloscContainerView::parse(...) when fatal after compilation
```

### May remain textual only for warm-start rejection explanation

Example:

```text
prior package source provenance disagrees with its manifest
package-owned mutable query reconstruction is not yet available
```

If a typed cached-artifact failure is converted to a reason string solely to explain a cold fallback, that is acceptable.

The final cold build failure still must remain typed.

## Required tests

### P3.T1 — typed error survives incremental builder

Use a synthetic custom error type in the incremental engine unit test:

```rust
struct SentinelError(u32);
```

Return it from the compiler closure and assert:

```rust
matches!(result, Err(BuildError::Compilation(SentinelError(42))))
```

This proves the incremental engine itself is lossless.

### P3.T2 — real `TeloscArtifactError::ProgramCompile` survives plan execution

Use a small package fixture and assert the exact cause variant after `build_package_artifact_incremental`.

### P3.T3 — failed build remains transactional

Keep existing failed-publication guarantees green.

Typed errors must not disturb publication semantics.

## Fast gates

```bash
cargo check -p phalcom-core
cargo test -p phalcom-core --test incremental -- compilation
cargo test -p phalcom-core --test diagnostic_transport
```

Avoid the long full incremental suite during each edit.

## Exit gate

At the end of P3, Archon may still print a plain wrapper, but the typed root failure must remain inspectable all the way to `BuildError::Compile`.

## Commit

```text
refactor(incremental): preserve typed compiler failures
```

---

# 11. P4 — establish frontend-owned diagnostic reporting

## Goal

`archon` and `telos` become the sole terminal owners for non-REPL command failures.

Remove generic:

```rust
eprintln!("archon: {error}");
eprintln!("telos: {error}");
```

for errors that have structured diagnostic presentation.

## New shared reporter seam

Add a reusable core reporter layer, preferably:

```text
phalcom-core/src/diagnostics/toolchain.rs
```

It should accept typed core/toolchain failures plus context and return terminal text.

Suggested context:

```rust
pub struct ToolchainDiagnosticContext<'a> {
    pub package: Option<&'a str>,
    pub target: Option<&'a str>,
    pub phase: Option<ToolchainPhase>,
    pub artifact: Option<&'a Path>,
}
```

Do not put Archon dependency-graph types into `phalcom-core`.

Archon converts its own context to this neutral structure.

## Suggested API

```rust
pub fn render_plan_execution_error(
    error: &PlanExecutionError,
    context: &ToolchainDiagnosticContext<'_>,
    config: &RenderConfig,
    detail: DiagnosticDetail,
) -> String
```

A later richer API may return a presentation IR, but a pure string-returning reporter is acceptable initially if it delegates semantic/compiler/artifact presentation correctly.

## Archon

Modify:

```text
archon/src/cli.rs
archon/src/build.rs
```

Add diagnostic CLI options matching Telos compiler behavior:

```text
--color=auto|always|never
--plain
--diagnostic-detail=compact|explain|trace
--diagnostic-format=text|json
```

If command-level clap structure already has global options, integrate there.

`BuildError::Compile { package, error }` should:

1. pass `package` as context;
2. delegate rendering of the typed cause;
3. write the rendered diagnostic exactly once;
4. choose exit status based on the root failure class.

For non-diagnostic infrastructure errors that have no rich presenter yet, use a single generic frontend fallback:

```text
error: ...
```

Do not prefix a second `archon:` if the tool identity is already obvious from context.

## Telos CLI

Modify:

```text
telos-cli/src/lib.rs
telos-cli/src/error.rs
telos-cli/src/input.rs
```

Add:

```text
telos-cli/src/diagnostics.rs
```

or delegate directly to the core toolchain reporter.

Preserve the existing exit-class mapping.

## Single-emission acceptance test

The motivating class of failure must produce exactly one error heading.

Example expected shape:

```text
error[compiler....]: ...

   ╭─[...]
...
   ╰────

  context: while building `uuid`
```

Forbidden:

```text
error: ...
archon: uuid: compilation failed: ...
```

## Required tests

### P4.T1 — Archon single emission

Capture stderr and assert:

```text
count("error") == one logical heading
```

Prefer matching the exact diagnostic code rather than the word `error`, which may occur in help text.

### P4.T2 — package context is present but subordinate

Assert the package name appears as context and is not a second error sentence.

### P4.T3 — Telos and Archon root presentation parity

For the same core build failure, normalize context-only fields and assert the rendered root diagnostic body is equivalent.

## Fast gates

```bash
cargo check -p phalcom-core
cargo check -p telos-cli
cargo check -p archon
cargo test -p archon --test diagnostics
cargo test -p telos-cli --test diagnostics
```

## Exit gate

The original double-report architecture is eliminated.

## Commit

```text
feat(diagnostics): centralize toolchain error reporting
```

---

# 12. P5 — extract the reusable semantic terminal presenter

## Goal

Move the rich semantic terminal logic out of:

```text
phalcom-core/bin/phalcom/cli.rs
```

into reusable library code consumed by:

- direct compiler CLI;
- Telos;
- Archon build/check;
- REPL where semantic program compilation applies.

## New module

Preferred:

```text
phalcom-core/src/diagnostics/semantic.rs
```

Move/adapt:

```text
semantic_report_severity
semantic source resolution
presented_semantic_text
rich semantic JSON projection helpers
```

Do not move semantic reasoning itself.

## API shape

```rust
pub struct SemanticDiagnosticSources<'a> {
    pub sources: &'a BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
}

pub fn render_semantic_diagnostic(
    diag: &SemanticDiagnostic,
    snapshot: &SemanticSnapshot,
    sources: &SemanticDiagnosticSources<'_>,
    detail: DiagnosticDetail,
    config: &RenderConfig,
) -> String
```

For JSON:

```rust
pub fn semantic_diagnostic_json(
    ...
) -> serde_json::Value
```

If `phalcom-core` should avoid exposing `serde_json::Value` from a public API, keep this crate-private and let frontends serialize a shared protocol-neutral DTO.

## Remove duplicated fallback logic

`phalcom-core/bin/phalcom/cli.rs` currently has separate rich and plain semantic paths.

After extraction:

```text
if snapshot exists -> rich presenter
if snapshot absent -> structured diagnostic fallback with source if available
```

Do not keep two independent formatting implementations.

If a `ProgramSemanticDiagnostics` has no snapshot, render its structured fields without inventing proof evidence.

## Required tests

### P5.T1 — direct CLI output unchanged or intentionally improved

Use a stable semantic mismatch fixture.

### P5.T2 — Archon can render `ProgramCompileError::Semantic`

No stringification.

### P5.T3 — LSP remains unaffected

No semantic crate behavior change should be required.

## Fast gates

```bash
cargo check -p phalcom-core
cargo check -p phalcom-lsp
cargo test -p phalcom-semantic --test semantic diagnostic_presentation
cargo test -p phalcom-core --test diagnostic_transport
```

## Commit

```text
refactor(diagnostics): share semantic terminal presentation
```

---

# 13. P6 — semantic presentation polish

## Goal

Use the semantic evidence already present to produce first-class type/inference diagnostics aligned with the runtime visual design.

This slice may modify presentation structures, but it must not modify type-checking semantics.

## 13.1 Preserve semantic label roles

Current terminal adapter collapses:

```text
Required
Established
Supporting
```

into generic `Secondary`.

Fix that.

### Recommended `phalcom-diagnostics` extension

Evolve:

```rust
LabelKind {
    Primary,
    Secondary,
}
```

toward either:

```rust
LabelKind {
    Primary,
    Secondary(LabelSemanticRole),
}
```

or:

```rust
pub enum LabelRole {
    Primary,
    Supporting,
    Required,
    Established,
    Assumed,
    Declaration,
    Origin,
}
```

Keep current palette mapping conservative.

The important requirement is that semantic roles survive to the presentation layer.

## 13.2 Multiple source snippets

The report renderer already accepts multiple snippets.

The semantic adapter must resolve all `PresentedLabel`s whose source module is available.

Do not emit:

```text
related [module] byte_offset: message
```

when the source can be rendered.

Ordering:

1. primary source snippet;
2. related declaration/source snippets sorted deterministically by module/display path and range;
3. evidence blocks.

Cap related source blocks to a reasonable default if pathological diagnostics can contain many labels. If a cap is required, indicate omitted related locations.

## 13.3 Type comparison block

Introduce a reusable block or family-specific formatting helper for:

```text
required
proven
assumed
declared
inferred
```

Example target:

```text
  required  String
  proven    Int
```

This is more legible than burying both facts in prose.

## 13.4 Evidence path

For `Explain`, select the shortest meaningful causal path from existing explanation data.

Do not dump every node.

Preferred output:

```text
  because:
    `calculate()` resolves to `calculate()`
    its declared result is `Int`
    this binding requires `String`
    `Int` is not assignable to `String`
```

For `Trace`, retain node metadata:

```text
[e17] callable_selection established/declaration_semantics ...
```

## 13.5 Generic inference presentation

Use structured nodes:

```text
GenericConstraint
GenericSolution
GenericConflict
```

to present constraints grouped by type parameter.

Default:

```text
  inference for T:
    argument 1  -> Int
    argument 2  -> String
```

Trace may include exact derivation refs.

## 13.6 Call-shape presentation

Use:

```text
CallShapeExplanation
```

to distinguish:

- missing required parameter;
- unexpected positional;
- unknown label;
- duplicate label;
- duplicate parameter.

Do not reduce these to one generic “call mismatch.”

## 13.7 Internal semantic blocked/dynamic state

When a user-visible error is actually due to:

```text
InternalBlocked
BudgetExceeded
UnknownBoundary
DynamicBoundary
```

present that distinction.

Do not falsely claim a disproven type relation if analysis was actually incomplete/blocked.

## Suggested `phalcom-diagnostics` report evolution

Do not replace `format_diagnostic()` immediately.

Add richer composable blocks alongside it:

```rust
pub enum ReportBlock {
    Snippet(...),
    Comparison(...),
    Evidence(...),
    Steps(...),
    Fields(...),
    Note(...),
    Help(...),
    Trace(...),
}
```

The current generic `ReportSection` may remain for simple cases.

## Required tests

Add golden/plain-text tests for:

1. binding initializer mismatch;
2. argument type mismatch;
3. return mismatch;
4. generic conflict;
5. call-shape error;
6. cross-module related declaration;
7. `Compact`, `Explain`, `Trace`;
8. color disabled;
9. ASCII `--plain`.

Use plain text fixtures as the primary structural assertions. Color tests should verify semantic styling separately.

## Fast gates

```bash
cargo check -p phalcom-diagnostics
cargo check -p phalcom-semantic
cargo check -p phalcom-core
cargo test -p phalcom-diagnostics --lib
cargo test -p phalcom-semantic --test semantic diagnostic_presentation
```

## Commit

```text
feat(diagnostics): render semantic evidence and type comparisons
```

---

# 14. P7 — syntax, module, and compiler family presenters

## Goal

Complete rich static diagnostics outside the semantic type system.

---

## 14.1 Syntax presenter

### Authority

```text
phalcom-ast/src/error.rs
```

### Add stable code coverage

`RestParameterErrorKind` already has stable codes.

Extend stable `code()` coverage to `SyntaxErrorKind`.

Suggested namespace:

```text
syntax.extra_input
syntax.invalid_token
syntax.return_in_initializer
syntax.return_outside_function
syntax.super_outside_class
syntax.super_without_superclass
syntax.self_outside_class
syntax.unexpected_input
syntax.unexpected_eof
syntax.unrecognized_token
syntax.numeric_literal
syntax.invalid_integer
syntax.invalid_float
syntax.unterminated_string
...
```

Do not derive codes from `Display`.

### Presenter output

For `UnrecognizedToken` / EOF:

```text
error[syntax.unrecognized_token]: expected `)` before `;`

   ╭─[src/main.ph:8:23]
 8 │ let value = compute(a, b;
   ·                     ─
   ·                     ╰── expected `)`
   ╰────

  found:    `;`
  expected: `)`
```

If opening-delimiter provenance exists later, add a related span. Do not fabricate one now.

### Remove parser duplication

Converge direct run/check parser formatting through one syntax presenter.

---

## 14.2 Module presenter

### Authority

```text
phalcom-modules/src/diagnostic.rs
```

Existing stable codes are a good base:

```text
module.import.unresolved
module.exposure.rejected
module.export.missing
module.relative.invalid_root
module.link.failed
module.interface.failed
module.runtime_cycle
```

### Enrich with structured fields

Where `ModuleDiagnosticKind` already carries:

```text
module
name
path
project
cycle
components
runtime dependency edges
```

render them structurally.

Example non-exported import:

```text
error[module.export.missing]: `Token` is not exported by `parser`

   <import source snippet>

   <declaration source snippet if resolvable>

  help: export `Token` from `parser`, or remove the import
```

Runtime cycles should use a domain-specific cycle presentation rather than a type-style explanation.

Example:

```text
error[module.runtime_cycle]: module initialization contains a cycle

  cycle:
    app.main
      -> storage.cache
      -> app.main
```

Add source evidence for dependency edges if available.

---

## 14.3 Compiler presenter

### Authority

```text
phalcom-core/src/compiler/lib/error.rs
```

The presenter introduced in P1 becomes complete here.

### Exhaustive evidence function

Implement one exhaustive match:

```rust
impl CompilerError {
    pub fn diagnostic_evidence(&self) -> CompilerDiagnosticEvidence;
}
```

or equivalent.

The compiler presenter itself should not have another partial variant match.

### Classification

Every variant must classify as one of:

```text
UserSource
UnsupportedLowering
InternalCompiler
RepresentationLimit
```

Examples:

**UserSource**
- duplicate argument label;
- arity limit;
- immutable assignment;
- invalid assignment;
- reserved class name.

**UnsupportedLowering**
- explicitly deferred but user-reachable language features.

**InternalCompiler**
- missing lowering semantics;
- ambiguous lowering attachment;
- unmaterialized executable target;
- impossible staging state.

**RepresentationLimit**
- operand width/count overflow.

### Internal compiler presentation

Must contain wording equivalent to:

```text
note: this is a compiler defect, not invalid Telos source
```

when the variant is classified internal.

Do not use `help:` to tell the user to modify valid source unless a real workaround exists.

### Multi-span evidence

Render all preserved spans for duplicate declarations/labels.

Example:

```text
error[class.duplicate_field]: field `_id` is already declared

   <second declaration snippet, primary>

   <first declaration snippet, related>
```

No “first declared at 14:3” text should be necessary when source is available.

Retain textual fallback when source cannot be resolved.

## Fast gates

```bash
cargo check -p phalcom-ast
cargo check -p phalcom-modules
cargo check -p phalcom-core
cargo test -p phalcom-core --test diagnostic_transport
```

## Commit

```text
feat(diagnostics): add syntax module and compiler presenters
```

---

# 15. P8 — artifact, executable, and toolchain presenters

## Goal

Give non-source failures rich domain-specific layouts instead of pretending they are compiler source errors.

## 15.1 Artifact presenter

Authority includes:

```text
phalcom-core/src/modules/canonical_artifact.rs
phalcom-compiler-artifact/src/error.rs
phalcom-core/src/artifact/validate.rs
```

Present fields such as:

```text
artifact path
section
schema version
expected/found ABI
digest
package identity
module/prototype index
capability
allocation limit
```

when the structured source error provides them.

Example:

```text
error[artifact.executable.schema]: executable section is incompatible

  artifact: .telos/build/debug/uuid-0.1.0.telosc
  section:  executable

  expected schema  2
  found schema     1

  help: rebuild the package with the selected toolchain
```

No source snippet is necessary unless the validator can map the invalid executable back to Telos source.

## 15.2 Compiler-generated invalid artifact

This is a distinct failure class.

If freshly generated executable bytes fail validation in the same build:

```text
error[compiler.executable.invalid]: compiler generated an invalid executable image
```

Context may include validator evidence.

It should explicitly identify a compiler/toolchain defect.

Do not tell the user that their stored artifact is corrupt if the compiler just created it.

## 15.3 External corrupt/incompatible artifact

When loading an existing dependency artifact, use:

```text
artifact.invalid
artifact.incompatible
artifact.digest_mismatch
artifact.capability_missing
```

with path/package context.

## 15.4 Toolchain/Archon context

Archon enriches root failures with context:

```text
package
target
phase
dependency
registry/source authority
```

Context should be subordinate.

For a source diagnostic:

```text
  context: while building `uuid`
```

For a dependency resolution error, Archon is itself the domain authority and can use a fuller toolchain layout.

## 15.5 Phase taxonomy

Introduce stable phase identifiers rather than free-form strings where practical:

```rust
pub enum ToolchainPhase {
    Resolve,
    Parse,
    Link,
    Semantic,
    Lower,
    CaptureExecutable,
    ValidateArtifact,
    Publish,
    Execute,
}
```

These are presentation/observability context, not compiler semantics.

## Tests

1. schema mismatch;
2. digest mismatch;
3. allocation budget exceeded;
4. generated executable validation failure;
5. dependency artifact incompatible;
6. source compiler failure nested under package context.

## Commit

```text
feat(diagnostics): add artifact and toolchain presentations
```

---

# 16. P9 — JSON parity, instrumentation, and legacy cleanup

## Goal

Finish the migration by ensuring the same evidence can be consumed by tooling and no obsolete side-effecting diagnostic path remains.

---

## 16.1 Protocol-neutral diagnostic DTO

Do not serialize terminal strings.

Create or consolidate a structured presentation DTO.

Conceptually:

```rust
pub struct PresentedToolDiagnostic {
    pub code: String,
    pub severity: Severity,
    pub headline: String,
    pub family: DiagnosticFamily,
    pub primary: Option<PresentedLocation>,
    pub related: Vec<PresentedLocation>,
    pub fields: Vec<PresentedField>,
    pub evidence: Vec<PresentedEvidence>,
    pub guidance: Vec<String>,
    pub fixes: Vec<PresentedFix>,
    pub context: Vec<PresentedContext>,
    pub trace: Vec<PresentedTraceNode>,
}
```

Do not force semantic-specific types into all families. Optional fields or family-specific enums are acceptable.

The DTO may initially be crate-private if stabilizing a public schema is premature.

## 16.2 JSON contract

`--diagnostic-format=json` should emit one structured object per logical diagnostic.

Required baseline fields:

```text
severity
code
message/headline
family
source/range where applicable
related locations
context
```

Semantic family additionally carries:

```text
label role
required type
established/assumed type
explanation
guidance
fixes
trace when requested
```

Artifact family carries:

```text
artifact
section
schema
expected/found
digest/capability where applicable
```

## 16.3 Instrumentation

Do not add normal stderr tracing.

Preferred instrumentation:

- use existing observability infrastructure if available;
- counters are optional, but if added, use semantic categories:
  - diagnostic family rendered;
  - presentation detail level;
  - source resolution miss;
  - related-source elision count.

Do **not** record full user source, type text, or error messages in performance counters.

For debugging transport, a feature-gated or environment-gated trace may record only variant names and phase transitions.

Example:

```text
diagnostic transport: ProgramCompile::Semantic -> TeloscArtifact::ProgramCompile -> Incremental::Compilation -> Archon
```

No source contents.

## 16.4 Delete legacy paths

Audit and remove/deprecate:

```text
print_compile
duplicated print_parse paths
VM::compiler_error side effects
manual semantic text fallback
archon: {error} generic wrapping for structured failures
telos: {error} generic wrapping for structured failures
Executable(String) transport
Compilation(String) for typed package builds
```

Keep generic string variants only where they are truly generic APIs and not used by the typed toolchain path.

## 16.5 Search gates

Run:

```bash
rg -n 'error\.to_string\(\)|format!\("\{error\}"\)|eprintln!|eprint!|print_compile|print_parse|compiler_error|Executable\(String\)|Compilation\(String\)|Result<[^>]+,\s*String>' \
  phalcom-core phalcom-semantic phalcom-modules phalcom-ast telos-cli archon phalcom-repl
```

Classify every hit.

The goal is not zero `to_string()`. The goal is zero **unjustified typed diagnostic destruction**.

## Commit

```text
refactor(diagnostics): unify structured output and retire legacy reporting
```

---

# 17. Diagnostic family specifications

This section is normative for presentation behavior.

## 17.1 Runtime

Use the existing traceback design.

Required evidence:

- exception/error message;
- frame sequence;
- source location where available;
- innermost source excerpt;
- fiber/cause boundaries;
- native frame where applicable;
- runtime help.

Do not add type-checker proof sections to runtime errors.

## 17.2 Type mismatch

Default `Explain`:

```text
headline
primary source
related declared source if useful
required type
proven/assumed type
short cause path
guidance/fix
```

Required distinction:

```text
proven
assumed
dynamic
unknown/blocked
```

must not collapse into “actual.”

## 17.3 Generic inference

Default:

```text
failing call/source
type parameter
constraints grouped by origin
solution or conflict
guidance
```

Trace:

```text
formal constraint/evidence node IDs and origins
```

## 17.4 Call shape

Default:

```text
call source
selected/candidate callable signature if known
specific shape failure
fix
```

Do not describe missing required and unknown label cases with one generic sentence.

## 17.5 Trait/conformance

Default:

```text
requirement
receiver/type
candidate outcome
relevant declaration/conformance source
guidance
```

Ambiguity should list candidates.

Missing conformance should not list irrelevant search internals.

## 17.6 Parser

Default:

```text
syntax code
source
found token / EOF
expected token(s)
specific help where deterministic
```

No proof trace.

## 17.7 Module

Default:

```text
module relationship
primary source
related module source if available
target/export/exposure facts
help
```

Runtime initialization cycles use a path/cycle block.

## 17.8 Compiler

Default depends on classification.

**UserSource**

```text
source + clear rule + help
```

**RepresentationLimit**

```text
source + found vs limit
```

**UnsupportedLowering**

```text
source + feature boundary + current support state
```

**InternalCompiler**

```text
source if available + compiler phase + preserved semantic facts + defect note
```

## 17.9 Artifact

Use structured field blocks, not fake source snippets.

## 17.10 Toolchain

Toolchain diagnostics own:

- dependency resolution;
- package selection;
- registry/local source authority;
- build target selection;
- publication/output path failures.

When wrapping a lower-level domain diagnostic, toolchain context is subordinate and does not replace the root diagnostic code.

---

# 18. Special handling for the motivating `_high` failure

The implementation agent must **not** hardcode `_high`.

Use the actual error type and source evidence.

When reproducing the `packages/uuid` issue, determine which of these is true:

## Case A — source really violates a compiler rule

Then render it as a source/compiler diagnostic with correct span and explanation.

## Case B — semantic analysis proves the access valid, later compiler lowering rejects it

Then classify it as an internal compiler/lowering diagnostic.

Target shape:

```text
error[compiler.lowering.field_context]: compiler lost field-owner context during lowering

   ╭─[...]
...│ value._high
   ·       ─────
   ·       ╰── resolves to `UUID._high`
   ╰────

  semantic evidence:
    receiver     proven `UUID`
    field owner  `UUID`
    field        `_high`

  compiler phase:
    portable executable lowering

  note: this is a compiler defect, not invalid Telos source
```

Only show semantic evidence that is already available in compiler/lowering inputs. Do not run a second semantic analysis inside the renderer.

## Acceptance

Regardless of classification:

- one diagnostic only;
- source span if known;
- correct failure family;
- no misleading `portable executable validation error` wrapper if the actual cause is compiler lowering.

---

# 19. Source resolution requirements

A shared presenter needs a way to resolve source identities without inventing a new source identity system.

## Preferred rule

Adapters use existing domain identities:

- `ModuleId`;
- `ParsedModuleUnit`;
- semantic source index;
- VM module/source ID;
- artifact source map if present.

The diagnostics layer receives already resolved:

```rust
ResolvedDiagnosticSource {
    display_path,
    source_text,
}
```

or a resolver callback/trait.

## Suggested trait

```rust
pub trait DiagnosticSourceResolver {
    fn resolve_module(
        &self,
        module: &ModuleId,
    ) -> Option<ResolvedDiagnosticSource<'_>>;
}
```

Keep it narrow.

Do not make the renderer fetch files from disk itself.

## Source-miss behavior

If source cannot be resolved:

- keep the structured location identity;
- render the message and fields;
- never panic;
- never fabricate a path.

Trace mode may state:

```text
source unavailable for related location
```

if useful.

---

# 20. Stable diagnostic code program

Rich diagnostics become much more useful once codes are stable across frontends.

## Existing strong areas

Semantic diagnostics already have `DiagnosticCode`.

Module diagnostics already have `ModuleDiagnosticCode`.

Some syntax/compiler messages embed pseudo-codes.

## Required migration

Provide typed code accessors for:

```text
SyntaxErrorKind
CompilerError
TeloscArtifactError / executable validator categories
PlanExecutionError / toolchain errors where user-facing
```

Use namespaces:

```text
syntax.*
module.*
type.*
compiler.*
artifact.*
toolchain.*
runtime.*
```

Do not encode package name, source path, or type text into the code.

## Compatibility

If changing current visible codes breaks fixtures, preserve aliases in JSON or a compatibility map during migration, but do not retain message-prefix parsing.

---

# 21. Exit-code policy

Presentation and process status are separate concerns.

Preserve established compiler/runtime classes where possible:

```text
0   success
64  usage
65  compile/static diagnostic failure
66  missing input
70  runtime error
74  I/O
1   generic tool/infrastructure failure
```

Archon currently returns `1` broadly.

Improve exit classification after typed failures reach the frontend.

Suggested mapping:

```text
syntax/semantic/compiler-source errors -> 65
missing input/artifact path            -> 66 where semantically appropriate
runtime execution                      -> 70
I/O                                    -> 74
dependency resolution/tool config      -> 1 or existing Archon-specific contract
internal compiler/tool defect          -> 1
```

Do not change exit codes in the same patch as P1/P2 unless tests require it. Apply after typed classification is available.

---

# 22. Testing matrix

## 22.1 Pure rendering tests

Every family presenter needs no-color golden tests.

Required:

| Family | Cases |
|---|---|
| semantic | mismatch, generic conflict, call shape, multi-source |
| syntax | unexpected token, EOF |
| module | non-exported import, runtime cycle |
| compiler | one-span, two-span, internal compiler |
| artifact | schema mismatch, digest mismatch |
| toolchain | dependency resolution, wrapped package context |
| runtime | existing traceback corpus |

## 22.2 Transport tests

More important than snapshots.

Required chains:

### T-TRANSPORT-1

```text
SemanticDiagnostic
 -> ProgramCompileError::Semantic
 -> PackageCompilerImageError
 -> TeloscArtifactError typed variant
 -> BuildError<TeloscArtifactError>
 -> PlanExecutionError
 -> Archon BuildError
```

Assert semantic snapshot and diagnostic code survive.

### T-TRANSPORT-2

```text
CompilerError(two spans)
 -> package executable path
 -> frontend presenter
```

Assert both spans survive.

### T-TRANSPORT-3

```text
ExecutableValidationError
 -> TeloscArtifactError::ExecutableValidation
 -> toolchain reporter
```

Assert it does not become compiler-source failure.

## 22.3 Single-emission tests

For Archon and Telos:

```text
one logical diagnostic code occurrence
one primary error heading
no duplicated root message wrapper
```

## 22.4 Detail-level tests

For one semantic mismatch:

**Compact**

```text
headline + essential source
```

**Explain**

```text
required/proven + short evidence
```

**Trace**

```text
formal derivation metadata
```

## 22.5 Color/plain parity

Every semantic distinction must survive:

```text
--color=never
--plain
```

Color is never the only carrier of meaning.

## 22.6 Incremental parity

Same source failure on:

```text
cold build
warm build that falls back to cold
```

must produce the same root diagnostic.

Warm-start rejection context may differ.

## 22.7 LSP parity

No regression in:

```text
code
primary range
related information
semantic headline
```

Terminal presentation improvements do not change semantic meaning.

---

# 23. Fast verification strategy for Luna

The implementation should be optimized for rapid structural work.

## Inner loop

After editing a crate:

```bash
cargo check -p <crate>
```

Prefer checks over broad tests.

## After each architectural slice

Run only directly affected crates:

```bash
cargo check -p phalcom-diagnostics
cargo check -p phalcom-semantic
cargo check -p phalcom-core
cargo check -p phalcom-repl
cargo check -p telos-cli
cargo check -p archon
```

Do not repeatedly run all of them if only one crate changed.

## Focused tests

Use substring selection aggressively:

```bash
cargo test -p phalcom-diagnostics --lib report
cargo test -p phalcom-diagnostics --lib snippet
cargo test -p phalcom-semantic --test semantic diagnostic_presentation
cargo test -p phalcom-core --test diagnostic_transport
cargo test -p phalcom-core --test incremental -- compilation
cargo test -p archon --test diagnostics
cargo test -p telos-cli --test diagnostics
```

## Avoid during implementation

Unless necessary to resolve a regression, do not spend Luna time on:

```text
full workspace test
long canonical universe rebuild tests
long source-free execution acceptance
large artifact compatibility suites
release builds
benchmarks
```

Those belong to final certification.

## Final certification only

After P9 is stable:

```bash
cargo check --workspace
```

Then run relevant broader diagnostics/toolchain suites and the `packages/uuid` reproduction.

Only run full workspace tests if the repository's normal merge gate requires it and time permits.

---

# 24. Failure and rollback boundaries

Each slice must be independently revertible.

## P1 rollback

Restores side-effecting compiler reporting but does not alter error types.

## P2 rollback

Restores `TeloscArtifactError::Executable(String)` only if downstream conversion work is also reverted.

Do not partially revert typed variants while P3 depends on them.

## P3 rollback

Can restore string incremental compilation transport while leaving P2 typed internally, but toolchain will lose structure again. Treat as a temporary fallback only.

## P4 rollback

Restores generic frontend output, but P1–P3 remain valuable and should normally be retained.

## P5–P8 rollback

Presentation changes can be reverted independently if transport remains typed.

This is intentional: transport correctness is more important than any specific pretty layout.

---

# 25. “Do not do” list

The implementation agent must not:

1. re-add `miette`;
2. introduce a second source snippet renderer;
3. create a giant universal error enum spanning all crates;
4. move semantic reasoning into `phalcom-diagnostics`;
5. stringify `ProgramCompileError` merely to simplify an API signature;
6. parse diagnostic codes from human messages;
7. add `eprintln!` in compiler/package/incremental layers;
8. print once in a library and again in the frontend;
9. classify all executable-generation failures as artifact validation;
10. duplicate the rich semantic presenter in Archon or Telos;
11. make color carry unique semantic meaning;
12. dump full explanation traces by default;
13. perform a second semantic analysis solely for rendering;
14. fetch source files from disk inside the generic renderer;
15. make broad output-format changes during P1–P3 unless required by ownership changes;
16. run long full-suite builds after every patch.

---

# 26. Suggested commit sequence

Use small architecture-preserving commits.

```text
test(diagnostics): lock transport and single-emission regressions

refactor(diagnostics): make compiler failures pure and single-owner

refactor(artifact): preserve typed executable build failures

refactor(incremental): preserve typed compiler failures

feat(diagnostics): centralize toolchain error reporting

refactor(diagnostics): share semantic terminal presentation

feat(diagnostics): render semantic evidence and type comparisons

feat(diagnostics): add syntax module and compiler presenters

feat(diagnostics): add artifact and toolchain presentations

refactor(diagnostics): unify structured output and retire legacy reporting
```

Do not squash architectural slices while implementing. The commit boundaries make regressions and bisection much easier.

---

# 27. Patch review checklist

Before each commit:

## Transport

- [x] Typed errors stay structured until the frontend presentation boundary.
- [x] New wrappers preserve their source/cause variant.
- [x] Source and diagnostic evidence remain available at the frontend.

## Output ownership

- [x] Each failure has one automatic output owner.
- [x] Reusable compiler and toolchain paths do not print user failures.
- [x] The frontend renders each failure once.

## Presentation

- [x] The implementation uses the presenter for the evidence family.
- [x] Presenters reuse the existing snippet renderer.
- [x] No-color output remains understandable.
- [x] Default evidence is useful without excessive detail.
- [x] Internal/compiler defects are clearly identified.

## Tests

- [x] Changed crates and all targets compile (workspace all-target Clippy passed).
- [x] Focused unit/integration tests pass.
- [x] No long suite was run unnecessarily.
- [x] Intentionally changed output has a structural assertion.

---

# 28. Completion acceptance criteria

The diagnostics modernization is complete when all of the following are true.

## Architecture

- [x] Compiler/package/incremental layers do not own primary terminal output.
- [x] Root compiler/semantic failures survive package and incremental transport typed.
- [x] `Display` is not used as the compiler/toolchain transport representation.
- [x] Telos and Archon own terminal emission.
- [x] REPL explicitly renders its own failures.

## Rich static diagnostics

- [x] Semantic type mismatches show required and proven/assumed evidence by default.
- [x] Generic conflicts show relevant constraints.
- [x] Cross-module related evidence renders as source when available.
- [x] Parser errors show expected/found structure.
- [x] Module diagnostics show module relationship evidence.
- [x] Compiler multi-span errors preserve all spans.
- [x] Internal compiler failures are clearly identified as tool defects.

## Artifact/toolchain diagnostics

- [x] Artifact validation failures are distinguishable from source/compiler failures.
- [x] Fresh compiler-generated invalid executable failures are identified as compiler/tool defects.
- [x] Archon build context enriches rather than duplicates root errors.

## Rendering

- [x] Existing runtime design language is preserved.
- [x] All terminal surfaces use the shared style/snippet substrate.
- [x] `--plain` and no-color output remain structurally meaningful.
- [x] Actual terminal width is explicitly left as the known renderer polish follow-up.

## Structured output

- [x] JSON is generated from structured facts, not terminal text.
- [ ] LSP semantic behavior remains correct for JSON-RPC publication; presentation tests pass, but the type-mismatch publication test remains unresolved (see C1-F1).
- [x] Diagnostic codes are stable for all migrated families.

## Motivating regression

Running the `packages/uuid` build failure produces **one** rich diagnostic.

There is no second:

```text
archon: uuid: compilation failed: portable executable validation error: ...
```

wrapper after the root diagnostic.

---

# 29. Final Luna handoff

The fastest correct implementation path is:

```text
P1 nested emission
 -> P2 typed Telosc error
 -> P3 typed incremental error
 -> P4 frontend reporter
```

Do those four before spending substantial time on pretty formatting.

The repository already contains enough rich semantic and rendering machinery that the first visible quality jump should come from **connecting existing data correctly**, not from building new rendering infrastructure.

After single-emission typed transport is established, move the existing rich semantic path out of `phalcom-core/bin/phalcom/cli.rs` and make it the shared static-diagnostic presenter. Only then expand the report vocabulary for type comparisons, evidence paths, module relationships, compiler phases, and artifact fields.

For every design decision during implementation, use this priority order:

1. preserve structured evidence;
2. preserve subsystem ownership;
3. ensure one output owner;
4. reuse existing renderer primitives;
5. improve family-specific presentation;
6. optimize formatting details last.

If a change makes the terminal output prettier but forces a structured compiler error through `String`, reject that change.

If a change keeps a typed failure intact but temporarily renders it with a simpler fallback, accept it and continue to the next slice.

That ordering is the difference between a durable diagnostics architecture and another layer of formatting wrappers.

# 30. Implementation amendments and completion

## Source-backed UUID field diagnostic

The motivating `packages/uuid` failure showed that a successful semantic package analysis did not imply that the compiler could resolve `_high` outside class context. The implementation adds a typed `FieldRequiresClassContext` compiler error carrying the field name and source span. The presenter classifies that evidence as a user-source error and renders the source location in text and JSON. It does not special-case the UUID package name, parse formatted text, or run semantic analysis again.

## Workspace-wide format and Clippy scope

The task was expanded to format the entire workspace and resolve all workspace Clippy warnings. `cargo fmt --all` was applied, and the full all-target workspace Clippy gate passed with warnings denied and a four-job build cap. Large diagnostic error payloads were boxed at their owning error types to keep typed causes while avoiding oversized `Result` errors. Retained staged artifact-import contracts use narrow, reasoned dead-code allowances where the adjacent atomic import workflow intentionally owns them.

## Legacy stderr helpers

The existing public `print_parse`, `print_compile`, and `print_line_information` functions remain as deprecated compatibility sinks for embedding hosts that explicitly own output. New compiler and toolchain paths do not call them. Removing them would break downstream APIs, while changing their existing signatures to return text could silently suppress output for callers that ignore a new return value.

## Verification boundary

Focused renderer, semantic presentation, compiler presenter, package transport, incremental transport, Telos, and Archon diagnostic tests passed before and after merge. Workspace formatting and all-target Clippy passed. The dedicated LSP semantic-presentation tests passed; one LSP JSON-RPC test timed out with an empty diagnostic list after snapshot publication and remains unclear/nonblocking (see `C1-rich-diagnostics/CHECKPOINT.md`, C1-F1). Full workspace tests and release certification were not run; the implementation is `FOCUSED_TESTED`, not `RELEASE_COMPLETE`. Terminal-width-aware snippet sizing remains renderer polish.
