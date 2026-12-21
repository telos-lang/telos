# TE-06-08 continuation: diagnostics and checked observations

**Authority:** spec/03-05, 07, 08 and impl-spec/06, 08, 09. Proposed interfaces, not compiled Rust.

## Ownership
telos-doc depends on ast/common; semantic on doc; core on semantic; Archon on core/test-support; test-support on ast/common. Put syntax in doc, attachment and checked products in semantic or reusable AST utility, shared host verifier requiring semantic/VM APIs in core, orchestration in Archon. Both core corpus and Archon call same verifier. No dependency cycle, second checker, source rewrite or shell-per-case runner.

## B1: grammar, attachment and activation
telos-doc/src/directive.rs currently has no expectation variant. Extend parser.rs parse_documentation/parse_directive, syntax.rs DocDocumentSyntax, raw.rs/normalize.rs exact spans; audit semantic documentation and doc-site consumers. Closed namespace/options registry from spec/03; @expect alias value, dotted names only, explicitly selected migration reader for old Tuple syntax. Start diagnostic namespace, then semantic/runtime; unimplemented active namespace explicit unsupported. Separate verification diagnostics from ordinary language acceptance. Recognize only actual directive boundaries outside fences/literal text. Typed options and payloads, complete consumption, actual literal/type grammar; diagnostic String, not Symbol. Multiline delimiters and exact triple-quoted normalization per spec (prefix/optional space/common indentation; final empty interior line = LF). No interpolation. @msg attaches preceding expectation in same block; no orphan/duplicate. @issue inert Markdown link, no fetch. No anchors.

Attachment via original trivia/AST and owner identity; semantic/documentation.rs, source index, snapshot.rs, checker/analysis.rs. Inner doc module, outer contiguous block following supported construct in same lexical region through attributes; no blank/scope drift. Recover module docs before malformed body; no guessed AST. Initializer/return operand/direct or final expression uses outer checked root; binding type actual binding product; Tuple evidence exact root after transparent grouping. Site binds canonical module, body/source owner, exact checked expression/statement, revision and occurrence ordinal. Range presentation, not sole identity. Payload digest separate. Generic body once in lexical context. No synthetic vars.

Independent module activates entry/test-owned graph, not production/dependency docs; suite case lexical callable/local closures, not arbitrary helpers. Case-level callable output/error allowed; suite module behavioral docs invalid initially. Auto max stage, run when no expectations; explicit phase compatible. Error terminates at intended phase; warning requires continuation. Missing required earlier evidence blocked. Parse-negative uses module docs if no construct. Metadata/discovery/bootstrap error never subject diagnostic.

## B2: first real Archon module test
~~~telos
@!test
@!phase.check

/// @expect.diagnostic "class.not_base"
class MyNone is None {}
~~~

class.not_base confirmed semantic/diagnostic.rs:426,631. Use real admitted tests world/independent root, ordinary checker and Archon command; no marker stripping or temporary wrapper. archon/src/source_test/extract.rs check_materialized, extract_plan_error, extract_program_compile_error, flatten_semantic_diagnostics and matcher.rs ActualDiagnostic/ActualLocation/ActualResult offer extraction patterns. Reuse core/toolchain/execute.rs check_package[_with_state]; extract shared typed adapter from legacy marker translation. If successful warnings unavailable, add verification-specific processing result. Do not reuse legacy anchor matcher or stderr scraping.

~~~rust
enum ProcessingOutcome {
    Reached(ProcessingStage),
    SubjectRejected { phase: ProcessingStage, diagnostics: Vec<DiagnosticEvidence> },
    InfrastructureFailed(VerificationFailure),
    Cancelled,
    Exhausted,
}
struct DiagnosticEvidence {
    phase: DiagnosticPhase,
    code: DiagnosticCode,
    severity: DiagnosticSeverity,
    owner: FrozenSourceIdentity,
    primary: SourceRange,
    related: Vec<RelatedLocation>,
    rendered_message: Option<String>,
}
~~~

Adapt to actual diagnostic APIs. Exact code/phase/severity/optional exact message, same owner and revision; construct-local primary containment, most specific nested construct. One-to-one deterministic matching, avoid greedy ambiguity when overlapping constraints (bounded matching). Unmatched expected error fails even if allowed; surplus errors only explicit allowErrors in intended negative; strict unmatched warnings fail. Wrong range/code/phase, unrelated dependency, unexpected success/rejection, setup/bootstrap/host fail or block, never pass. Report unmatched and actual related locations. Preserve precise secondary ranges as host regression. Expected rejection passing case is not successful compilation.

Archon ordinary command, list/filter/exact ID for initial module; source module identity distinct from callable executable entry. No VM guest execution on check. Integration tests in actual Archon target (source_tests.rs seam) and shared core tests; confirm manifests. Keep legacy reader.

## B3: parse-negative and compile stages
Recover valid header and inner docs, ordinary full parser produces structured diagnostic. Inspect actual parser stable code, implement typed extraction if absent. Template only:
~~~telos
//! @expect.diagnostic(phase: parse) "<verified parser code>"
@!test
@!phase.parse

let x =
~~~
Test malformed body and unterminated string after valid header; malformed header config failure. Wrong code/phase, unexpected successful parse fail. No VM. Extend lowering diagnostics when actual codes/outcomes qualified. Positive check-only without expectations passes phase; release-positive test must prove actual contract semantics.

## C1: checked and binding type
Resolve expected type independently with actual grammar/lexical and generic binders after actual product exists, isolated read-only/child context. Never feed expectation into inference or ordinary dependency cache. Exact canonical normalized/relocated type identity, not names/subtyping/mutual admission. Expected unresolved verification error; unavailable actual blocked. Snapshot/checker owner/site/revision. Initializer vs binding may differ: choose expected from ordinary semantics, not forced context. Scoped generic T binder not arbitrary ground specialization. Test aliases, same-name packages, closures/shadowing, contextual annotation and identical inference without expectations. Runtime type separate.

## C2: static and Tuple
Actual admitted static value or ordinary authorized static provider in verification-only context under same owner/revision/budget. No runtime folding or reevaluation oracle. Distinguish nonstatic, failed, exhausted, unavailable, known; missing != None. Structural static pattern not typed static identity; retain host precision tests. Start primitives, qualified Tuple/Option. Tuple presence/slot consume exact admitted checked root from G3-G5, no reconstruction from displayed type; None slot proven lack of coordinate not absent product. Symbolic/missing block, imports validated/relocated. Primitive diagnostics/types do not wait for full Tuple gates.

## Qualification
Observation Pass/Fail/Blocked/NotRun, expected/actual, exact owner/site/range, stage and counts. Case passes iff required phase/outcome and all obligations pass. Test doc parity, dotted/options/spans/fences/multiline, attachment/activation, wrong diagnostic code/range/phase/surplus/missing/bootstrap/stale, parse-negative without VM, canonical generic/type/binding, no inference influence, static missing vs None, Tuple exact root and symbolic controls. Do not count proposed tests as executed.


---

## 7. Source-grounded grammar and diagnostic integration details

### 7.1 Actual TelosDoc parser constraints

telos-doc/src/parser.rs::DocParser::parse currently iterates normalized lines, tracks fenced blocks, clears directive lines from body Markdown, then calls directive_segments and parse_directive. directive_segments has a fixed seven-tag array (@param, @typeparam, @returns, @return, @raises, @throws, @see); it scans whitespace-preceded '@' without knowledge of new quoted payload grammar. Merely adding an Expect enum variant would not safely implement expectations: a literal containing an old tag could be split incorrectly, dotted head recognition could fail, and multiline payloads may be treated as prose or fences.

Implement a bounded directive scanner sharing existing fence state. Recognize a full head with dot-separated identifier segments and proper terminator. For recognized expectation, scan balanced option delimiters with quote/escape state and complete payload according to namespace; a multiline literal owns its continuation lines before fence or directive recognition. Preserve legacy multi-directive behavior for existing tags where compatible. Do not extend raw string splitting to quote-aware constructs without regressions for legacy docs. Unknown namespace/options must retain source span and become active verification diagnostics, not ordinary source semantic rejection. Document whether multiple new directives on one physical line are admitted by existing grammar; do not silently invent syntax. First support canonical one-per-line forms.

RawDocLine stores source_range, content_range and normalized_range; RawDocBlock stores kind, normalized text, original range and per-line map (telos-doc/src/raw.rs). Keep byte mapping, not character counts. Avoid a second strip of prefix/indentation already performed by normalize.rs. Triple-quoted payload normalization must apply exactly once. Map option, namespace, payload and full directive ranges back to original bytes, including non-ASCII source and CRLF. Test directive-looking content inside quotes, Markdown fences, issue URLs, multiline body and literal trailing empty line; no ordinary semantic rejection due to inactive verification errors.

Recommended syntax split: retain typed ExpectationSyntax with namespace, spanned options and operand syntax (not a resolved semantic value); keep VerificationDiagnostic separate from existing DocDiagnostic severity used by ordinary docs. Audit semantic/documentation.rs and telos-doc-site exhaustive matches. Use real type-fragment grammar with complete consumption, not string-based name resolution. If parser exposes no suitable fragment entry point, factor a public bounded entry point over existing grammar; no wrapper program or synthetic declaration. Do not implement arbitrary expression evaluation for value patterns.

### 7.2 Diagnostic extraction: confirmed limitations of current APIs

| API | Observed behavior | Required extension |
|---|---|---|
| Archon source_test/extract.rs::check_materialized | Builds temporary fixture and runs BuildAction::Check | Reuse production graph/check path, not materialization/marker translation for new module source |
| extract_plan_error | Unwraps Build and Incremental::Compilation errors | Preserve typed provenance of wrapper and subject boundary |
| extract_program_compile_error | Only Semantic becomes ActualResult::Failure; all other errors ToolFailure | Add source-attributed parse and later lowering outcomes, not generic conversion of all errors |
| flatten_semantic_diagnostics | Converts canonical ModuleId and offsets into fixture-relative files/line-column, loses message in ActualDiagnostic | Shared verifier must preserve canonical owner, raw range, exact message and related records before presentation |
| ProgramSemanticDiagnostics | by_module, optional snapshot, from_snapshot, has_errors | Reuse structured diagnostics; successful snapshot may provide warnings |
| ProgramCompileError::Parse | SyntaxError without a ModuleId in variant | Carry exact failing source identity at parser/load boundary; do not infer source from requested entry |
| SyntaxError | kind and half-open byte range, zero-width EOF possible | Stable code mapping from actual SyntaxErrorKind; preserve span, never derive code from Display |
| check_package[_with_state] | Result<(), PlanExecutionError>, exact prior may early-return | Verification-specific result must retain required evidence; no bare success for warning/type/static expectations |

Core should expose a verification-specific typed processing API sharing existing production capture/analyze internals. Keep existing check APIs for ordinary callers, where Result<()> is valid. A candidate result carries selected subject identity, requested/reached stage, actual diagnostics, optional admitted analyzed snapshot and explicit failure origin. On rejection, retain only actually available earlier evidence and its generation. InternalSemanticIncident in SemanticSnapshot/CallableAnalysis is not a subject-language diagnostic. Inspect fatal/cancel/exhausted channels rather than flattening them to ordinary errors. Existing ProgramCompileError::Link/Interface/ModuleLoad need explicit origin classification; some errors may be legitimate source errors under a defined phase, others infrastructure. Until typed and qualified, block unsupported domains. Do not reclassify arbitrary linker or artifact failure as expected rejection.

For parse-negative tests, run the ordinary recoverable full parser on the frozen source with exact module identity, obtaining all relevant SyntaxError records. The current ProgramCompileError::Parse wraps one error and loses owner context; a new verification adapter must retain this at source parser boundary, not turn the entire error tree into a successful parse-negative. Define stable codes as exhaustive mapping from SyntaxErrorKind (including UnrecognizedToken, UnrecognizedEof, UnterminatedString, rest-parameter categories, generic Message fallback only if intentionally specified). Actual code spellings require design/review before advertising. No guessed syntax.unexpected_token fixture. Keep old Display text and ordinary parser behavior unchanged.

### 7.3 Diagnostic matcher algorithm

1. Partition actual records by origin and admitted case source identity. Infrastructure/setup, dependency and internal incident records are never eligible for matching subject expectations; report separately. Root/module scope as specified, construct scope exact module/revision.
2. Determine ownership of each actual primary span among attached supported constructs by most-specific containment. Use half-open bytes; for zero-width EOF use module scope when reliable construct attachment unavailable. For zero-width boundaries between constructs resolve from actual AST/diagnostic ownership or block ambiguity, not nearest textual guess.
3. Construct bipartite candidate graph (expected occurrence -> actual diagnostic occurrence). Candidate iff phase, code, severity, optional exact message and scope match. Module-wide expectations must not steal a diagnostic assigned to a more specific required construct. Preserve actual duplicates as distinct records.
4. Find deterministic maximum matching within the eligible ownership partition (augmenting paths suffices; stable expected/actual sort order). Budget candidate comparisons and traversal. If resource limit hit, report blocked, not partial pass. Example: one expectation constrains code only and another same code + exact message; two actual records differ message. Greedy first match can fail spuriously; maximum matching must satisfy both when possible.
5. Fail unmatched required expectations. Fail surplus error except admitted allowErrors of intended negative phase; unmatched warnings fail strict policy. Allowed surplus cannot discharge required expectation. Check intended rejection vs actual stage independently.
6. Report all mismatch categories deterministically, including expected source span, actual primary/related spans, code and rendered message. Convert to line/column only for display. Preserve phase and actual compiler outcome.

Decision table:

| Expected contract | Actual processing | Verdict |
|---|---|---|
| Positive check | Reached check; no unmatched errors | Pass if all active obligations pass |
| Error in check | Subject rejected check; exact matches | Pass; compiler outcome remains rejected |
| Error in check | Reached check | Fail unexpected success |
| Error in check | Subject rejected parse | Fail wrong phase |
| Warning in check | Reached required stage; warning matches | Pass if all obligations pass |
| Warning only | Subject rejected | Fail unexpected rejection |
| Any | Framework/artifact/setup failure | Blocked/infrastructure, not pass |
| Any | Cancel/exhausted | Explicit cancelled/blocked, not pass |
| Negative | Required code missing but allowErrors matches another | Fail |

### 7.4 Exact checked site identities already exist

Observed telos-semantic/src/identity.rs:832 SourceOwner::Module/Callable; SourceSiteId { owner, local }; SourceSiteRef binds SnapshotId and validates only against that snapshot. ExpressionId { owner: BodyId, local: LocalExpressionId }, BindingId body-local. Do not invent a parallel ID namespace for facts when these existing products suffice.

SemanticSnapshot (snapshot.rs:336) already contains id, generation, store, sources, documentation, diagnostics, callable_analyses, source_index, formal_projection, internal incidents and typed testing registrations. Existing APIs at snapshot.rs:1145 onward:
- formal_expression(callable, expression) -> ExpressionAnalysis
- formal_binding(callable, binding) -> BindingState
- resolve_site_ref(SourceSiteRef), source_site(SourceSiteId)
- formal_expression_at(SourceSiteId), formal_binding_at(SourceSiteId)
- formal_fact_for_site through the formal projection

These are useful acquisition APIs but source_site_at(offset) is not by itself an attachment proof. Establish exact outer AST root first, then verify its source site and corresponding formal fact. The formal expression may be absent because an expression is unreachable or incomplete; this is not a default type. CallableAnalysis has body_source_owner for synthetic module bodies, expressions/bindings, unreachable_statements, semantic dependencies and status. Preserve canonical owner for top-level expressions even if checker uses synthetic <main>; do not invent executable entry for module test. Nested closures may have different callable body owner; map the selected lexical test's activation to the actual checked owner.

Proposed bound plan:
~~~rust
// Logical, not compiled code.
struct BoundObservation {
    source: FrozenSourceIdentity,
    attachment: SourceSiteRef,
    actual: BoundFact,
    oracle: ResolvedOracle,
    obligation: ObservationKind,
}
enum BoundFact {
    Expression { callable: CallableId, expression: ExpressionId },
    Binding { callable: CallableId, binding: BindingId },
    ConstructDiagnostic { source: FrozenSourceIdentity, range: SourceRange },
    ModuleOutcome,
}
~~~
Bind generation and source revision, not raw numeric IDs across snapshots. Stable reporting ID may derive canonical logical owner + structural occurrence path; that ID is not an executable capability. Cross-generation use must rebind through authenticated relocation or reject stale plan. An imported expression analysis alone does not prove source attachment without validated identity mapping.

### 7.5 Checked evidence acquisition and oracle isolation

ExpressionAnalysis holds knowledge: TypeKnowledge, status: AnalysisStatus, causal_invalidity, callable and checked call products. Read actual completed ordinary type through existing semantic APIs; distinguish unknown, Dynamic (when actual legitimate type), symbolic, rejected and exhausted. Never blanket treat legitimate Dynamic as missing; exact comparison depends on actual canonical type and normative namespace. For binding use actual BindingState and identity, not initializer type. For generic T, resolve expected T in exact lexical binder owner, not a display-string lookup. Resolve oracle in child verification context with read-only access to checked environment; if normalization interns new TypeIds, compare in a compatible store or relocate canonically, not raw IDs from unrelated stores. Verify oracle resolution does not change original store/query dependency fingerprints or checked result. Test contextual inference with and without comment; raw source digests can legitimately differ, so compare semantic facts and dependencies rather than demanding identical raw snapshot ID.

Static observation may acquire ordinary static provider product in verification context with exact owner and budget, not execute guest subject again. Distinguish source StaticConstant dependency-only evidence and reusable query roots. Structural pattern comparison is separate from typed static identity. For Tuple lookup, use actual checker-issued root operation product once G4/G5 qualifies; calculus LookupFacts from a standalone query is not proof that the actual call selected that authority. Do not use TypeKnowledge to fabricate presence/slot. Missing, symbolic, budget-exhausted, unsupported and admitted None are separate cases.

### 7.6 Minimal B2 implementation test plan

Start with fixture package using existing Archon integration harness (archon/tests/source_tests.rs and existing fixture helpers). Add one admitted module negative and positive sibling, plus same-code wrong scope and stale source. Verify actual compiler rejection and actual Archon pass separately, then CLI exit and case count. A host test may invoke shared verifier directly but cannot replace CLI integration. Keep source-only check path free of subject guest startup and executable emission. Confirm expected parser code and run B3 only after typed extraction. Add successful warning control before declaring diagnostics.strict operational. Keep existing legacy exact related-label checks in host tests.

