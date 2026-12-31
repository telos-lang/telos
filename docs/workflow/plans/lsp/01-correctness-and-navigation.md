# 01 — Correctness, Navigation & Structural Features

**Priority:** M0 / M1 (P0-11, P0-12) / M4 (Navigation & Structural Providers)  
**Primary Files:** `telos-semantic/src/session.rs`, `telos-semantic/src/resolver.rs`, `telos-modules/src/session.rs`, `telos-semantic/src/source_index/{builder,occurrence,scope,mod,reference}.rs`, `telos-lsp/src/backend.rs`

---

## 1. P0 Correctness Blockers (Surfaced in Live Manual IDE Testing)

### 1.1 `P0-11` — Cross-Module Function Imports Fail in LSP (`name.unresolved` + `match.analysis.blocked`)

#### Observed Failure (`packages/cli/src/cli.telos`)
`cli.telos` imports three functions alongside types using selector-arity syntax:
```telos
from .completion import CompletionItem, completionItems(_)
from .help import renderHelp(_,_)
from .scanner import ScanResult, SpecialRequest, scanWithEnvAndWarnings(_,_,env:_,warnings:_)
```
In `telos-lsp`, `CompletionItem`, `ScanResult`, and `SpecialRequest` resolve cleanly, while all four calls to the imported functions emit false diagnostics:
- `cli.telos(99, 20)` & `(257, 45)`: `telos-typecheck(name.unresolved)` on `renderHelp`
- `cli.telos(100, 41)`: `telos-typecheck(name.unresolved)` on `completionItems`
- `cli.telos(226, 11)`: `telos-typecheck(name.unresolved)` on `scanWithEnvAndWarnings`
- `cli.telos(226, 5)`: `telos-typecheck(match.analysis.blocked)` (downstream cascade because `scanWithEnvAndWarnings(...)` synthesizes `TypedExpression::unknown(UnknownReason::UnresolvedName)` as the `match` scrutinee)

#### Exact Root Cause
1. `telos-lsp/src/analysis_service.rs:856` updates the semantic session via `SemanticWorkspaceSession::apply_module_mutations_with_cancel` (and `prepare_workspace_roots` at startup).
2. Both paths delegate to `update_module_workspace_with_budget_and_cancel` (`telos-semantic/src/session.rs:2343-2351`), which calls `update_module_workspace_with_link_and_budget(..., None, cancel)` — hardcoding **`semantic_linked: None`**. Only `update_executable_module_workspace` (`session.rs:2355`, used by CLI `build`/`test`) passes `Some(semantic_linked)`.
3. `WorkspaceModuleUpdate` (`telos-modules/src/session.rs:186`) publishes `linked: Arc<LinkedProgram>` but not `semantic_linked: Arc<SemanticLinkedProgram>`.
4. `LinkedTypeResolver::resolve_imported_capability` (`telos-semantic/src/resolver.rs:559-571`) **only** consults `self.semantic_linked` (`sem_mod.imports.capability(name, selector)`). Unlike `resolve_type_name` and `resolve_module_alias`, it has no fallback to `self.linked`.
5. Additionally, `checker/body.rs:319` (`ctx.seed_symbolic_module_values`) only runs when `semantic_linked_module` is `Some(...)`.

#### Target Architectural Fix
1. **Primary Fix (Single Source of Truth — Zero CLI/LSP Parity Drift):**
   - Extend `WorkspaceModuleUpdate` (`telos-modules/src/session.rs`) to also publish `semantic_linked: Arc<SemanticLinkedProgram>` (produced incrementally alongside `linked: Arc<LinkedProgram>` inside `WorkspaceModuleSession`).
   - Pass `Some(update.semantic_linked)` from `update_module_workspace_with_budget_and_cancel` (`telos-semantic/src/session.rs:2350`) so `telos-lsp` and `telos build/test` execute the exact same symbolic import table (`SemanticLinkedProgram`), fixing both `resolve_imported_capability` and `seed_symbolic_module_values` in one stroke.
2. **Defense-in-Depth Fallback:**
   - Add a `LinkedProgram` fallback in `LinkedTypeResolver::resolve_imported_capability` (if `self.semantic_linked` is `None` in isolated unit-test harnesses) or make `SemanticWorkspaceInput.semantic_linked` non-optional for workspace sessions so silent `None` regressions cannot recur.
3. **Regression Test:**
   - Open `packages/cli/src/cli.telos` (plus a minimal multi-module fixture with `from .helper import fn(_, label:_)` + `match` scrutinee) in `telos-lsp/tests/ide_experience_regression.rs` and assert zero `name.unresolved` and zero `match.analysis.blocked` diagnostics, plus Go-to-Definition on `renderHelp`, `completionItems`, and `scanWithEnvAndWarnings`.

---

### 1.2 `P0-12` — Systemic Definition & Occurrence Coverage Matrix (`value.telos` & Beyond)

#### Observed Failure (`packages/cli/src/value.telos` Lines 158–163)
```telos
158: impl CliValue for Bool {
159:   Self.parseCli(_ source: String) -> Result<Bool, String> {
160:     match Bool.parse(source) {
161:       Result::Ok(value) => Result::Ok(value)
162:       Result::Error(error) => Result::Error(error.message)
163:     }
164:   }
```
Go-to-Definition fails on `Bool` (line 160), `Result` and its variants (lines 161–162), and signature types inside conformance `impl` blocks (line 159), even though `Bool` and `Result` resolve cleanly in top-level type annotations elsewhere.

#### Complete Systemic Definition-Coverage Gap Matrix (`G1`–`G11`)

A full audit of `telos-semantic/src/source_index/{builder,occurrence,scope,mod}.rs` reveals **11 structural gaps** where AST positions either never emit a `SemanticOccurrence` or never receive a `SemanticTargetId`:

| Gap | AST Construct / Example | Exact Fault Location | Why It Fails | Target Fix |
|---|---|---|---|---|
| **G1** | **Prelude / implicit types in expression position** (`Bool.parse(source)` line 160, `Result::Ok(value)` line 161 RHS, `Int.parse`, `String.fromBytes`, `Option::Some`, `List<T>()`) | `scope.rs:295-317` (`resolve_name`), `occurrence.rs:575-583`, `mod.rs:315-360` | `Bool` / `Result` are `Expr::Var`, not `TypeAnnotation`. `SourceScopeIndex::resolve_name` only searches lexical bindings, local classes, and imported modules (no Universe prelude lookup), and `CallableSourceAttachment` never projects `SemanticTargetId::Declaration` onto type-as-value `Expr::Var` expressions. | Record resolved type-form / declaration targets for `Expr::Var` (either via `SourceIndexContext` prelude/type-value map or `ExpressionAnalysis.declaration_target`) and project `SemanticTargetId::Declaration` onto `(OccurrenceKind::Binding, OccurrenceRole::Read/Reference)` when `resolve_name` is `Unresolved`. |
| **G2** | **All pattern type & variant references** (`Result::Ok(value)` line 161 LHS, `Result::Error(error)` line 162 LHS, `if let Option::Some(x)`, `while let`, `Pattern::QualifiedProduct`) | `occurrence.rs:844-852` (`Expr::Match`), `occurrence.rs:648-655` (`IfLet`/`WhileLet`/`Let`), `builder.rs:2185-2200` (`declare_pattern_with_annotation`) | `occurrence.rs` **never visits `arm.pattern`** (or `if_let.pattern` / `while_let.pattern` / `let_expr.pattern`). `builder.rs` visits `Pattern::Variant` only to declare payload bindings (`value`, `error`), never allocating sites or targets for the enum (`Result`) or variant (`Ok`/`Error`). | Add `fn pattern(&mut self, pattern: &Pattern)` in `occurrence.rs` and resolve enum + variant + qualified-product targets from checker match/pattern resolution facts (or `SourceIndexContext`) for `Pattern::Variant`, `Pattern::QualifiedProduct`, and `Pattern::TypeTest`. |
| **G3** | **Conformance `impl` member signatures & generic headers** (`Self.parseCli(_ source: String) -> Result<Bool, String>` line 159, `impl Foo<Bar> for List<String>`) | `builder.rs:398-400` (`if matches!(impl_def.kind, Conformance { .. }) { return; }`), `builder.rs:1278-1288` (`visit_impl`) | Hard early `return;` skips **every** method, getter, setter, index, and type member inside every `impl Trait for Target` during `collect_source_type_targets`. `visit_impl` also records only the outer `trait_ref` / `impl_def.target` range instead of calling `visit_annotation_projection_targets` on generic arguments. | Remove the early `return;` at `builder.rs:398-400` so conformance impl members are collected identically to inherent impls; call `visit_annotation_projection_targets` on `trait_ref`, `impl_def.target`, and associated-type bindings in `visit_impl`. |
| **G4** | **Type annotations inside function, method & block bodies** (`let x: CliError = ...`, `if let Some(x): Option<Int>`, closure param/return annotations) | `builder.rs:460-466` (`collect_source_type_targets`), `builder.rs:2286-2331` (`visit_expr`) | `collect_source_type_targets` only walks top-level `Statement::Let` and declaration headers — it never descends into `MemberBody`, `Statement::Return`/`Expr`/`For`, `Expr::LexicalBlock`, `Expr::Let`, `Expr::IfLet`, `Expr::WhileLet`, `Expr::Match`, or closures. | Descend into callable bodies and nested statements/expressions in `collect_source_type_targets` (using the enclosing `BoundTypeParameters` so in-scope generic type params like `T` also resolve!), and visit `.annotation` on `IfLet`, `WhileLet`, `Let`, and closure params/returns. |
| **G5** | **`Expr::TypeTest` (`x is MyType`) & `Expr::TypeForm`** | `builder.rs:2341, 2458`, `occurrence.rs:843, 875` | Explicitly skipped (`// The target is a static type form, not a value read.`), leaving `MyType` in `x is MyType` unclickable. | Collect `test.target` and `Expr::TypeForm` in `collect_source_type_targets` and call `visit_annotation_projection_targets` in `builder.rs`. |
| **G6** | **Explicit generic type arguments on calls & constructors** (`List<CompletionItem>()`, `foo<Bar>(x)`) | `builder.rs:2342-2346`, `occurrence.rs:657-696` | `Expr::UnqualifiedCall` and `Expr::MethodCall` never visit `call.type_arguments`. | Collect and visit `call.type_arguments` in both `collect_source_type_targets` and `visit_expr`. |
| **G7** | **Module-qualified `Expr::RecordConstruction`** (`mod.Rec { ... }`) | `occurrence.rs:854` | `if rc.target.is_bare()` skips qualified module/type paths. | Record occurrences for both the module prefix and the final type name in qualified `RecordConstruction` targets. |
| **G8** | **Top-level `Statement::Function` declaration site** | `occurrence.rs:455-462` | Records `target: None` for the function's own name declaration, breaking "Find References" / "Hover" when cursor is on the `fn` name in some paths. | Attach the canonical `SemanticTargetId::Callable(module_callable_id)` to the function declaration occurrence. |
| **G9** | **`ClassMember::Delegation`** | `builder.rs:284`, `occurrence.rs:489` | Completely no-op in both passes. | Collect delegated trait/target type annotations and field/expression references. |
| **G10** | **`Statement::Trait` & `Statement::Protocol` default method bodies** | `occurrence.rs:516-517` | `Statement::Trait(_) | Statement::Protocol(_) => {}` skips occurrences inside default method/getter/setter bodies. | Walk `member_body` for all default behavior implementations inside `Statement::Trait` and `Statement::Protocol`. |
| **G11** | **Operator & subscript tokens** (`+`, `==`, `!=`, `<=>`, `list[0]`, `map[k] = v`) | `occurrence.rs:564-570, 725-733` | `Expr::Binary`, `Expr::Unary`, `Expr::Index`, `Expr::SetIndex` never emit operator/bracket occurrences, so `Cmd+Click` / hover on operators and `[]` cannot attach `expression.callable`. | Emit `OccurrenceKind::Operator` for operator spans (and bracket spans for `Index`/`SetIndex`) so `from_structure_and_attachments` attaches `SemanticTargetId::Callable` (or `bilateral_dispatch` target). |

#### Architectural Principle (No Ad-Hoc Patches)
Every fix above must stay **compiler-owned inside `telos-semantic/src/source_index/`**:
- Never add string-matching fallbacks in `telos-lsp` to paper over missing occurrences.
- Add a single invariant test (`source_index_coverage_matrix`) that parses a fixture exercising **all 11 constructs (`G1`–`G11`)** and asserts that `editor.target_at(module, offset)` returns `Some(expected_target)` at every single token, so future AST additions cannot silently drop Go-to-Definition or Hover coverage.

---

## 2. Universe & Cross-Module Navigation Hardening

1. **Navigation Inside Opened `telos://universe/...` Tabs**
   - Clicking a type, superclass, trait, or method reference *inside* `telos://universe/string` (e.g., `Object`, `Comparable`, `Iterable`, `Int`, `Option`) must resolve to the corresponding `telos://universe/...` URI and exact declaration span.
   - Verify `RequestContext` and `module_for_uri` treat open `telos://universe/...` buffers as read-only modules without triggering re-analysis mutations or losing their `ModuleSourceIndex`.
2. **Universe Source Sync & Drift Prevention (`P1-11`)**
   - `telos/sourceText` (`telos-lsp/src/backend.rs:virtual_source_text`) currently instantiates `UniverseSourceProvider::new().source_text(&module)` instead of reading the active `SemanticSnapshot::presentation_sources`.
   - **Fix:** Serve `telos/sourceText` directly from `active_snapshot.presentation_sources.get(&module)` (falling back to `UniverseSourceProvider` only before initial snapshot publication) so `goto_definition` line/column offsets can never drift from the virtual tab's displayed text.
3. **Static / Class-Side Factory Methods**
   - Verify Go-to-Definition on `String.fromBytes(...)`, `Int.parse(...)`, `Bool.parse(...)`, `List.of(...)`, and user `Self.make(...)` / `init Self(...)` calls (`DispatchSide::Class` callables attached to the member identifier token).
4. **Trait Requirements vs Concrete Implementations & Re-Exports**
   - Clicking a trait method called on a generic type parameter (`T: Comparable`) jumps to the trait requirement; clicking on a concrete receiver (`"a".compareTo("b")`) jumps to the concrete `impl` method; `textDocument/implementation` bridges trait requirement <-> concrete impls.
   - Re-exported symbols (`export Foo`, `expose bar`) jump cleanly to their defining declaration.

---

## 3. Standard Navigation & Structure Providers (`P1-8`)

### A. `textDocument/documentSymbol` (Outline, Breadcrumbs, `Cmd+Shift+O`)
- **Capability:** `document_symbol_provider: Some(OneOf::Left(true))`
- **Response:** `DocumentSymbolResponse::Nested(Vec<DocumentSymbol>)`
- **Data Source:** Latest parsed AST (`DocumentStore` / `SourceScopeIndex`) so Outline and breadcrumbs respond in < 1 ms even while semantic checking is in progress.
- **Hierarchy & `SymbolKind` Mapping:**
  - `class` -> `CLASS` (children: `init` -> `CONSTRUCTOR`, methods -> `METHOD`, getters/setters -> `PROPERTY`, fields/stored properties -> `FIELD`, nested `typeData` -> `ENUM`)
  - `data` (product) -> `STRUCT` (children: components -> `FIELD`), `data` (sum) -> `ENUM` (children: variants -> `ENUM_MEMBER`)
  - `trait` / `protocol` -> `INTERFACE` (children: associated types -> `TYPE_PARAMETER`, requirements -> `METHOD`/`PROPERTY`)
  - `impl Trait for Type` / `impl Type` -> `NAMESPACE` or `OBJECT` (name: `"impl CliValue for Bool"`, children: methods/getters/setters/associated type bindings)
  - Top-level `fn` -> `FUNCTION`, `type` alias -> `TYPE_PARAMETER` / `INTERFACE`, module `let`/`const` -> `VARIABLE`/`CONSTANT`
- **LSP Invariant:** `selection_range` MUST strictly cover the identifier/selector span and be contained within `range` (full declaration span including attributes/body).

### B. `textDocument/typeDefinition`
- **Capability:** `type_definition_provider: Some(TypeDefinitionProviderCapability::Simple(true))`
- **Resolution:** Look up the expression or binding under the cursor -> query its formal `TypeId` via `FormalFact` -> unwrap nominal head declaration(s) (following `TypeAlias` or union members `A | B`) -> return all constituent declaration `Location`s via `SnapshotLocationMapper`.

### C. `textDocument/implementation`
- **Capability:** `implementation_provider: Some(ImplementationProviderCapability::Simple(true))`
- **Resolution:**
  - On a `trait` declaration -> all `impl Trait for ...` declarations across the workspace.
  - On a trait method requirement -> all concrete implementing `CallableId`s across conforming types.
  - On a base `class` or overridable method -> subclasses / overriding methods.
  - On a typed route selector -> all `RouteArm.source_callable` locations in `EffectiveRouteSet`.

### D. `textDocument/documentHighlight`
- **Capability:** `document_highlight_provider: Some(OneOf::Left(true))`
- **Resolution:** `editor.target_at(module, offset)` -> `editor.reference_sites(&target)` + `definition_sites(&target)` filtered to the current module. Classify definitions, `OccurrenceRole::Write`, and mutable assignment targets as `DocumentHighlightKind::WRITE`; all other reads/calls/type refs as `DocumentHighlightKind::READ`.

### E. `textDocument/foldingRange` & `textDocument/selectionRange`
- **`foldingRange`:** AST-backed ranges for multi-line declarations (`class`, `data`, `trait`, `impl`, `fn`), `match` / control-flow blocks, contiguous `import`/`from` runs (`FoldingRangeKind::Imports`), and contiguous `///` / `//!` / `/* ... */` blocks (`FoldingRangeKind::Comment`).
- **`selectionRange`:** Walk enclosing AST / `SourceSite` spans from innermost token -> expression -> statement -> block -> member -> declaration -> module for smooth `Expand Selection` (`Shift+Alt+Right`).

---

## 4. References & Rename Hardening (`P1-9`)

1. **Universe Guard in `prepare_rename` & `rename`:**
   - Reject any target whose definition resides in `ProjectIdentity::Universe` (`telos://universe/...`) in `prepare_rename` (returning `Ok(None)` or a clear refusal) so the user never sees a rename box that produces invalid edits against read-only virtual files.
2. **Getter / Setter Pair Safety:**
   - When renaming a property/getter `foo` that has a paired setter `foo=(_ v: T)`, either rename both consistently (preserving the trailing `=`) or refuse with an explicit message if selector-arity rename would break callers.
3. **Label Punning (`_: name`) & Labeled Calls:**
   - When renaming a local binding `name` used in a punned argument `foo(_: name)`, expand to `foo(name: newName)` so the external selector label stays intact and call dispatch does not silently break.
   - When renaming a labeled method parameter, distinguish external selector label vs internal local parameter name.

---

## 5. Acceptance Criteria

- [ ] **P0-11:** `packages/cli/src/cli.telos` produces zero `name.unresolved` and zero `match.analysis.blocked` diagnostics in `telos-lsp`, matching `telos test` parity.
- [ ] **P0-12:** `packages/cli/src/value.telos` resolves Go-to-Definition and Hover on `Bool` (lines 158, 159, 160), `Result` (lines 159, 161, 162), `Ok` / `Error` (lines 161–162 both pattern & expression sides), and `String` (lines 159, 166).
- [ ] **Coverage Matrix:** Automated `source_index_coverage_matrix` test passes for all 11 constructs (`G1`–`G11`).
- [ ] **Universe Sync:** `telos/sourceText` reads from active `SemanticSnapshot::presentation_sources`.
- [ ] **Navigation Providers:** `documentSymbol`, `typeDefinition`, `implementation`, `documentHighlight`, `foldingRange`, and `selectionRange` are advertised and integration-tested.
- [ ] **Rename Safety:** `prepare_rename` refuses Universe symbols and preserves selector labels on punned arguments.
