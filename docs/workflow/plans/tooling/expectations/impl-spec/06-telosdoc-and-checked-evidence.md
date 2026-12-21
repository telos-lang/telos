# TelosDoc parsing, attachment and checked observations

**Implements:** ../spec/03, 04, 05. **Owns:** semantic observation integration.

## Existing paths

telos-doc/src/directive.rs has fixed DocDirectiveSyntax variants Param/TypeParam/Returns/Raises/See; parser, raw, normalize and diagnostic modules own comment parsing. telos-semantic/src/documentation.rs builds module/declaration docs, snapshot.documentation is immutable DocumentationIndex. Existing AST Statement::range and declaration_documentation_anchor support leading attribute attachments for declarations. Do not assume local initializer/direct expression attachment exists. telos-ast::parse returns recovered errors; scan_comment_trivia is fallible. Use source prefix extraction for invalid parser tests, not reconstructed doc comments.

SemanticSnapshot in telos-semantic/src/snapshot.rs retains sources, store, documentation, callable_analyses, module_products, source_index, static_definitions/constants/callable_programs/values/module_static_bindings, diagnostics, testing_registrations. checker/analysis.rs CallableAnalysis has body_source_owner, expressions: ExpressionAnalysisIndex, bindings: BindingAnalysisIndex, flow graph, unreachable_statements and status. Synthetic module body can use a distinct source owner. These are actual evidence seams. Range alone is not globally unique, and unreachable code may have no checked facts.

## Implementation

Extend DocDirectiveSyntax with typed expectation namespace path, options and payload syntax/spans; parse namespace and literal/multiline metadata without executing source. Keep unknown existing directive diagnostics intact. Verify normal docs can retain unverified expectation syntax without injecting checker obligations. Parse only complete payload; issue/link metadata and message association as spec03. Use existing type parser API (parse_type_annotation/type_form) with explicit end-of-input check and ordinary lexical context. For structural patterns implement a dedicated restricted AST or validated subset parser; do not interpret general Expr as executable expected value. Canonical names resolve against independent context.

Build observation attachment index by walking source statements and nested callable/block bodies with existing AST owner identities. Keep raw trivia and exact revision; through declaration attributes attach to declaration, then choose initializer or expression root. No text nearest-match. Determine module synthetic main body owner explicitly from semantic products. Associate with ExpressionId/BindingId in correct CallableAnalysis, using source range only for verified mapping. Handle implicit return and transparent grouping; unsupported assignment/desugared ambiguity fails rather than attaches to arbitrary child. Store exact namespace and execution owner; reject conflicting duplicates. No named location annotation.

Logical products:

~~~rust
struct ObservationSite {
    module: ModuleId,
    source_revision: SourceRevision,
    owner: ObservationOwner, // callable or synthetic module body
    expression: Option<ExpressionId>,
    binding: Option<BindingId>,
    range: SourceRange,
}
struct VerificationPlan {
    source_generation: SnapshotId,
    sites: Vec<ObservationSite>,
    // typed namespace, independently resolved oracle, required phase
}
~~~

Actual type from completed expression knowledge in checker index; binding type from binding analysis. Distinguish Known, invalid, unresolved/blocked; never fill Any. Resolve expected type in independent read-only/child semantic context with imported declarations and scoped generic binders, using ordinary type resolver. Need concrete isolated resolver API audit: snapshot alone may not retain all lexical environments. Preserve canonical binder identity, normalize and relocate between stores, never compare raw local TypeId across stores. If no legitimate lexical context is reconstructible add explicit retained evidence at ordinary check time, not inferred name map. Do not mutate solver/query graph used to establish actual facts.

Static value uses actual static evaluator product or ordinary authorized demand in verification context. Reuse static_constant_demand, static_eval and static_values where applicable; an arbitrary initializer may not have an existing static product. Missing product blocks; do not use runtime optimizer folds or evaluate expected expression. Tuple facts use admitted root lookup evidence (Stable Tuples 25/27/40), not reverse inference. Verify actual current Tuple implementation availability per gate; no fabricated slot/presence.

## Diagnostic adapter

Existing archon/source_test/extract.rs extracts only ProgramCompileError::Semantic into structured diagnostics, other errors ToolFailure. Extend from actual typed parser/semantic/lowering channels, preserving source module and range. Audit SyntaxErrorKind stable code mapping; where absent implement explicit code authority, not string guessed from display. Reuse current matcher one-to-one semantics but direct construct containment; source range and related label precision remains separately qualified in host tests. Do not treat doc/expectation/header errors as subject diagnostics. Parse negatives have header doc expectations and actual full parse errors.

Tests: generic R in proxy method, binding annotation vs expression, local shadowing, module main vs method source owner, local closure, dead site, duplicate/malformed directive, static product vs runtime fold, checked Tuple outer root, actual errors and diagnostic spans, comment-only edits, source-free authority and no ordinary semantic product contamination.
