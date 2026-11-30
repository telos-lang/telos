---
id: LANG009.C1.P4
category: LANG
program: LANG009
checkpoint: LANG009.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
depends_on:
  - LANG009.C1.P2
  - LANG009.C1.P3
follows: LANG009.C1.P3
supersedes: null
---

# LANG009.C1.P4 — Presentation and Gate A census

## 0. Executor contract

Close the remaining Gate A presentation, lexical `Self` receiver, and
maintained-source inventory work. Adapt file-local details to the live tree,
preserve canonical semantic identities, and do not begin the Gate B selector migration. Do not add or run
tests/builds in this continuation. Record presentation changes as
`IMPLEMENTED` + `UNVERIFIED` unless separately authorized verification occurs.

## 1. Goal

Present class-side declarations using the accepted `Self.` syntax and establish
an exact, classified census of retired declaration attributes in maintained
source.

## 2. Checkpoint acceptance objective

This is one of the remaining plans for `LANG009.C1`, not full checkpoint
closure. It closes user-facing declaration presentation, supplies formal
class-object facts for `Self.` completion, and classifies the maintained-source
residue after P3's migration. P2 retired
`@class`, `@constructor`, and `@construct` as semantic authorities. P4 does not
change construction selectors or migrate `.new(...)` call sites.

## 3. Repository grounding

Prepared against:

```text
repository: /Users/altunhasanli/telos-lang/telos
branch: main
revision: 74d6ff508
inherited state: heavily modified shared worktree; preserve all dirty paths
```

Verified facts:

- P2 and P3 are recorded `COMPLETE / IMPLEMENTED / UNVERIFIED`; P2's
  walkthrough and handoff now exist.
- P3 migrated maintained declaration forms and left construction call sites
  for Gate B.
- The corrected live-tree scan reports 426 matches in 223 maintained `.telos`
  files (excluding archive/archived directories), including 413 active
  decorator positions in 220 files: 217 `@class`, 190 `@constructor`, and 6
  `@construct`. These are in `telos-core/tests` (327), `benchmarks` (69), and
  `telos-lsp/tests` (17); the other 13 are comments or inline mentions.
- A separate scan reports 384 retired-spelling matches in 73 Rust files.
  Three parser diagnostic strings and one comment are intentional; the
  remaining 380 are test/example sources and must be classified as embedded
  Telos or deliberate retired-syntax inputs.
- `ClassPresentation::render_virtual_source` already emits `Self.` for
  class-side methods and `Self` for class-side subscripts. Review it and other
  user-facing surfaces for gaps rather than replacing correct projections.
- No source formatter or LSP document-formatting provider is present in the
  live tree. The `telos-semantic/src/incremental/format.rs` path is not a
  source-formatting provider.
- P5 preserves initializer-local generic contracts; its focused tests remain
  unrun and are not evidence for P4.

Re-read named live paths before editing. Adapt mechanical drift locally. Treat
architecture, selector identity, or source-corpus scope drift as an escalation
condition.

## 4. Required reads before implementation

- `AGENTS.md` and `docs/workflow/implementation-record-lifecycle-convention.md`
- this checkpoint and P2/P3/P5 walkthroughs and handoffs
- `docs/decisions/accepted/0105-bounded-syntax-and-construction-model.md`
- `docs/spec/README.md`, `docs/spec/lang/objects/source-declarations.md`, and the relevant
  object/callable presentation specifications
- `telos-semantic/src/core_surface/presentation.rs`
- `telos-semantic/src/api_surface.rs`
- `telos-lsp/src/{hover,completion,selectors,semantic_tokens}.rs`
- current `.telos` corpus, excluding `packages/hypothesis/archive/**`

## 5. Normative authority

- TDR-0105 owns source syntax and the rule that member-side source intent maps
  to canonical semantic `DispatchSide`.
- The supplied LANG009 brief requires source-facing class-side presentation to
  use `Self.` and requires an exact maintained-source census.
- The language specifications own accepted source behavior. API side labels
  and serialized `DispatchSide::Class` values remain internal/domain metadata;
  they are not source spelling.
- No formatter contract or existing formatter implementation is present in
  the live tree. Do not infer one from Rust `Display` implementations or the
  semantic incremental format module.

## 6. Takeover state

| Concept | Current path/interface | Owner | Invariant |
|---|---|---|---|
| Class-side identity | `DispatchSide::Class` and canonical `CallableId` | Semantic layer | Keep identity and selector unchanged. |
| Source member placement | `MemberSideSyntax` and `Self.` declaration heads | AST/parser | Presentation reflects syntax; it does not reconstruct semantics. |
| Virtual core source | `ClassPresentation::render_virtual_source` | Semantic presentation | Class-side methods render as `Self.name`; class-side subscripts render as `Self[...]`. |
| Construction identity | `ConstructorInitializationProduct` | Semantic layer | Preserve product ownership; P4 does not migrate `.new`. |
| Lexical class object | `Expr::SelfClass` with a `TypeForm` of the applied declaration form | Semantic layer/source index | Keep declaration-owned binder identities and class-mode receiver; no LSP inference. |
| Legacy spellings | Targeted parser diagnostics only | AST/parser | They cannot contribute to semantic products. |

## 7. Architecture

```text
canonical semantic presentation facts
    ↓
source-facing renderers and LSP projections
    ↓
Self.foo(...) / Self[...] / init Self(...)
```

Presentation consumes canonical declaration side and construction products. It
must not scan attributes, infer construction from the name `new`, or create a
second public selector. `DispatchSide::Class` may remain in API metadata,
diagnostics, or internal labels where it denotes semantic side rather than
source text.

Expression `Self` is distinct from lowercase `self` and the lowercase `class`
reflection keyword. Its formal runtime value type remains the declaration's
canonical class-object type. Its semantic `TypeForm` denotation applies the
class declaration's existing generic binders; dispatch and completion consume
that same form.

The corpus census classifies all matches and migrates active declarations or
embedded positive examples. Historical comments and intentional negative parser
inputs must be recorded separately and must not be mechanically rewritten.

## 8. Ownership boundaries

### Owns

- Remaining source-facing class-side declaration rendering in semantic
  presentation and LSP.
- Exact classification and migration of retired spellings in maintained
  `.telos` files and embedded Telos test/example source.
- Formal class-object typing and source-index receiver classification for
  `Expr::SelfClass`, required by `Self.` completion.
- A concise statement of formatter availability and residual source-corpus
  exclusions.

### Does not own

- Canonical dispatch or construction identity.
- `.new(...)`, `super.new(...)`, generated constructor products, or `Class.new`
  compatibility; these belong to C2.
- General API wire-schema changes, doc-site architecture, or a new formatter.
- Structural data classes, general derives, or broader source rewrites.

| Fact | Canonical owner | Consumers | Forbidden duplicate |
|---|---|---|---|
| Member side | AST syntax projected once to semantic `DispatchSide` | semantic and LSP renderers | Attribute/name-based side inference |
| Construction | `ConstructorInitializationProduct` | declaration and API presentation | `new` spelling checks |
| Legacy attribute status | parser diagnostics plus no semantic variants | diagnostics/source corpus | Compatibility alias with semantic effect |

## 9. Global invariants

- `INV-01` — A class-side declaration is presented with the accepted `Self.`
  source head wherever a renderer claims to show Telos source.
- `INV-02` — Internal side identity remains `DispatchSide::Class` and callable
  identity remains owner + side + selector.
- `INV-03` — Presentation does not infer side or construction from attributes
  or selector spelling.
- `INV-04` — The census distinguishes actual legacy declaration syntax from
  comments, strings, documentation, negative tests, and historical/archive
  content.
- `INV-05` — Gate A leaves `.new(...)` call sites and ordinary methods named
  `new` unchanged.

## 10. Non-goals

- Add a source formatter, formatting LSP capability, or formatter dependency.
- Change API metadata schema, selector identity, class-side storage, or runtime
  behavior.
- Remove historical mentions, intentional negative inputs, or scoped
  migration fixtures just to reduce lexical counts.
- Migrate `Type.new(...)` or `super.new(...)` call sites.
- Run parser, semantic, LSP, workspace, or release tests/builds in this
  continuation.

## 11. Expected impact map

### Expected source areas

- `telos-semantic/src/core_surface/presentation.rs` — source-like class and
  member rendering.
- `telos-semantic/src/api_surface.rs` and documentation presentation — only
  where current source syntax is rendered.
- `telos-lsp/src/hover.rs`, `completion.rs`, `selectors.rs`, and
  `semantic_tokens.rs` — user-facing syntax text and current declaration
  classification.
- Maintained `*.telos` files and Rust test/example source — actual declarations
  or embedded source found by the classified census.
- `telos-ast/src/bin/c4_migrate.rs` — migration-only parsing of legacy fixture
  inputs; retired-attribute diagnostics remain errors in the production parser.
- C1 checkpoint and P4 walkthrough/handoff.

### Unexpected-touch rule

Do not modify metadata serialization, compiler/runtime construction, or
canonical class-object identity. P4's T3 authorizes the narrow semantic typing
and source-index work needed for `Expr::SelfClass`. Stop and consult before
changing generic ownership or runtime representation.

## 12. Implementer decision authority

### FIXED

- Preserve canonical `DispatchSide` and `CallableId` identity.
- Use `Self.` for class-side source heads and `init Self...` for initializer
  declarations where source is rendered.
- Keep P4 separate from C2's semantic `.new` migration.
- Do not introduce a formatter subsystem or a silent compatibility alias.

### MECHANICALLY FLEXIBLE

- Private presentation helper names and local string composition.
- Whether a renderer uses `Self.foo` or an equivalent canonical form already
  specified for that source surface.
- Local census scripts/commands, provided their results are reproducible and
  every hit category is accounted for.

### VERIFY-FIRST

| Assumption | Where to verify | If false |
|---|---|---|
| `render_virtual_source` is the only source-code renderer for the core API | Search semantic and LSP renderers | Extend only the existing owner; stop if a new subsystem is required. |
| Remaining `.telos` matches are non-declaration residue after P3 | Syntax-aware corpus classification | Migrate actual active declarations within this plan; stop if a new broad corpus is discovered. |
| No source formatter exists | `rg --files` and LSP formatting capability search | If one exists, inspect its owner and update source syntax there; do not invent one. |

## 13. Global STOP / CONSULT triggers

Stop and collect a focused consultation packet if presentation requires a
change to canonical identity, serialization, or semantic authority; if the
accepted source syntax conflicts with a current normative spec; if a current
`.telos` corpus remains ambiguous after classification; or if completing the
census requires a substantially broader source migration than P3. Also apply
all repository-mandated architectural escalation triggers.

## 14. Debugging budget

This plan is in BUILD MODE and has no test/build budget. For a mechanical
presentation issue, inspect the direct caller and make one cohesive correction
without running tests. If the observed display depends on semantic side or
constructor identity that is not available from a canonical product, stop and
consult rather than infer it from names or attributes.

## 15. Testing surface analysis

| Coverage ID | Dimension | Invariant | Evidence |
|---|---|---|---|
| `CV-01` | Source presentation and completion | `INV-01` | Review source-like renderers and resolve `Self.` completion through canonical formal receiver facts. |
| `CV-02` | Identity preservation | `INV-02`, `INV-03` | Inspect the diff and presentation inputs; no identity/side reconstruction is added. |
| `CV-03` | Negative migration surface | `INV-04` | Classify maintained-source and embedded-test hits as active source, comment, intentional retired-syntax diagnostic input, or documentation string. |
| `CV-04` | Gate boundary | `INV-05` | Confirm P4 edits do not change `.new` call sites or ordinary `new` methods. |

Tests are not necessary for the read-only census and were not requested for
this continuation. Existing tests may be inspected to locate presentation
contracts, but do not add or execute tests.

## 16. Verification execution budget

### BUILD MODE

- Inspect source, semantic/LSP display paths, and `.telos` census only.
- Run `git diff --check` only on scoped files if edits occur; this is whitespace
  evidence, not behavioral verification.

### STABILIZE MODE

- Not entered in this continuation.

### CERTIFY MODE

- Not entered; Gate A checkpoint certification is separate.

### Explicitly deferred / DO NOT RUN

- All Cargo tests/builds and language corpus runs.
- Workspace format, clippy, or release suites.
- C2 construction-selector validation.

## 17. Baseline / unrelated failure policy

No executable verification is planned, so do not investigate unrelated test or
build state. If source inspection exposes a clearly unrelated issue, record it
only when it blocks the census or current-syntax presentation.

## 18. Tasks

### T1 — Close source-facing presentation gaps

Purpose. Ensure source-like semantic and LSP presentations use current
class-side and initializer syntax.

Preconditions. P1–P3 AST and authority changes are present; TDR-0105 remains
the accepted source model.

Consumes. Canonical semantic side, initializer and property products.

Produces. Source-facing display text that reflects those products without
changing their identities.

Read.

- `telos-semantic/src/core_surface/presentation.rs`
- `telos-semantic/src/api_surface.rs`
- `telos-lsp/src/{hover,completion,selectors,semantic_tokens}.rs`
- Related existing assertions/fixtures, read-only

Modify. Only the existing presentation owners above and mechanically
required presentation fixtures. Do not alter semantic products or wire schemas.

Required shape.

- Any renderer that emits a Telos declaration uses `Self.foo(...)`,
  `Self.foo -> T`, `Self.foo=...`, or `Self[...]` according to the AST category.
- An initializer is shown as `init Self(...)` or `init Self.name(...)` only
  when the canonical initializer product is available to that presentation.
- API labels such as `class`, serialized side values, and internal names may
  remain when they describe semantic categories rather than source syntax.
- Existing `render_virtual_source` behavior that already satisfies these rules
  remains unchanged.

Forbidden. Reconstructing side from source attribute strings; treating
`new` as construction; adding a parallel formatter or identity cache.

Tests. Do not add or run tests. Update stale existing presentation
expectations only if the implementation directly changes their output.

Acceptance. Current source-like renderers do not display retired class-side
syntax; class-side identity and selector projection are unchanged.

Local STOP / CONSULT. If a presentation requires an identity or syntax fact
not present in canonical products, stop before adding a second source of truth.

Checkpoint update. Record durable presentation ownership or any limitation
that affects Gate A acceptance.

### T2 — Migrate active declarations and classify retained spellings

Purpose. Replace the inherited rough count with a reproducible account of
retired spellings, migrate every active declaration/example still using the
legacy form, and classify intentional diagnostic and migration-tool inputs.

Preconditions. T1 presentation review is complete; P3's maintained corpus
migration is present.

Consumes. Current worktree corpus and P3 exclusions.

Produces. Exact path/match totals and categorized residue; current syntax in
all active `.telos` sources and embedded Rust test/example source.

Read. Every matching `.telos` source line and Rust test/example match from
targeted inventories. Preserve unrelated source and historical prose.

Scope. Maintained `.telos` under the repository, excluding
`**/archive/**` and `**/archived/**`, plus Rust test/example source embedding
Telos. Separate active syntax from comments, negative/diagnostic input,
generated snapshots, and historical notes. Do not count `.new(...)` call sites
in this census.

Required shape.

- No active declaration or ordinary positive test/example input uses
  `@class`, `@constructor`, or `@construct`.
- Remaining negative/diagnostic source is intentional and exercises the
  targeted retired-syntax diagnostic; classify it explicitly.
- Pre-cutover text embedded as input/output in an independent migration-tool
  regression may remain when required to preserve that tool's test purpose.
  Classify it separately from current positive language source.
- Explanatory comments may remain when they document history accurately.
- Migrate source only after confirming its canonical AST meaning. Preserve
  unrelated source edits.

Forbidden. Regex-only source rewrites; changing `.new` call sites; deleting
negative diagnostic coverage or historical notes just to reach zero lexical
matches.

Tests. Do not add or run tests. Census evidence is static source inspection.

Acceptance. Report reproducible lexical counts and classification totals;
the count of active legacy declarations and ordinary positive inputs is zero.
Account for each remaining occurrence by path and category: targeted negative
diagnostics, source-index markers, independent migration-tool fixtures, or
historically accurate prose.

Local STOP / CONSULT. If a match's meaning cannot be determined from its
surrounding syntax, or if an overlooked maintained corpus makes the migration
materially broader, stop and return the exact paths and ambiguity.

Checkpoint update. Replace the rough baseline count with the classified
result and preserve any intentional negative-fixture exclusion.

### T3 — Publish lexical class-object semantics for `Self`

Purpose. Give expression-position `Self` a formal class-object value and
let `Self.` completion consume the same semantic receiver.

Preconditions. TDR-0105 is authoritative; `Expr::SelfClass` already exists
in the AST and compiler lowering; the generic-binder consultation below is
recorded in the checkpoint.

Consumes. The current class declaration metadata, its canonical
`GenericSignature`, and existing class-side receiver-specialization logic.

Produces. A formal `SelfClass` fact with the declaration's existing
`class_object_type` and a `TypeForm` denotation formed by applying the
declaration's canonical parameter identities.

Read.

- `telos-semantic/src/checker/context.rs` — `instance_type_of` and declaration
  generic metadata.
- `telos-semantic/src/checker/algebraic_declaration.rs` — canonical type and
  record-row `StaticArgument` formation.
- `telos-semantic/src/checker/expression.rs` — `SelfVar`, type-name
  denotation, `receiver_type_form`, and `specialize_class_side_target`.
- `telos-semantic/src/source_index/{scope,occurrence,builder}.rs` and
  `telos-semantic/src/editor.rs` — receiver registration and completion.
- `telos-semantic/src/{advisory/analyzer,phase_evidence,static_callable}.rs` —
  advisory and exhaustive expression traversal.

Required implementation shape.

1. Add a semantic helper that starts from `DeclarationTypeInfo.form` and
   applies every canonical declaration parameter. Use
   `StaticArgument::Term(store.parameter_form(parameter))` for term parameters
   and a parameter-tailed `RecordRow` for record-row parameters. Do not change
   `TypeData::ClassObject` identity or create a new generic owner.
2. Type `Expr::SelfClass` only from `ctx.current_class`. Preserve the runtime
   value type as `DeclarationTypeInfo.class_object_type`; attach the applied
   lexical class form as `SemanticDenotation::TypeForm`. Keep `SelfVar` as the
   dynamic/current receiver and lowercase `class` reflection semantics
   unchanged.
3. Record `SelfClass` in the source index as an implicit class-object
   receiver. `resolve_receiver_at` uses formal type/shape first and a
   class-mode lexical-owner fallback second. LSP code must not inspect the AST
   or infer class mode from the `Self` spelling.
4. Project `SelfClass` as `ValueShape::ClassObject` in advisory analysis only.
   Treat it as a leaf in phase-evidence and source-index visitors.
5. Static evaluation must not lower `SelfClass` to `ReadReceiver` unless the
   evaluator proves that the receiver is the lexical class object. With no
   class-object value representation, return the existing explicit unsupported
   result.

Files.

`telos-semantic/src/checker/context.rs`, `checker/expression.rs`,
`source_index/scope.rs`, `source_index/occurrence.rs`,
`source_index/builder.rs`, `editor.rs`, `advisory/analyzer.rs`,
`phase_evidence.rs`, and `static_callable.rs`.

Forbidden. Using the unsaturated declaration form as proof of generic
specialization; making class declaration parameters name-visible in
class-side bodies; converting `SelfClass` to `SelfVar`; using advisory shape to
establish a formal fact; adding LSP-side receiver inference; treating a
dynamic instance receiver as lexical `Self`; adding a new runtime class-object
identity.

Tests. Do not add or run tests/builds in this continuation. The verification
state remains `UNVERIFIED`.

Acceptance. `SelfClass` in instance- and class-side class bodies has
class-object value type plus a canonical applied lexical form; type and row
binders retain their declaration-owned identities; class-side target
specialization consumes that form; `Self.` completion resolves in class mode
from formal products, with a canonical source-index fallback for incomplete
input; `self` and `class` behavior stays unchanged.

Local STOP / CONSULT. If the helper cannot represent a generic parameter
kind already supported by the declaration signature, or if class-side binder
visibility appears necessary, stop before changing generic ownership or body
scope.

Checkpoint update. Record the helper contract and receiver kind as stable
interfaces once implemented. Do not mark Gate A accepted until T3 is reviewed.

## 19. Verification gates

### G1 — Presentation, `Self` receiver, and source-corpus review

Inspect the scoped diff and exact census output. Confirm `CV-01` through
`CV-04`. No tests/builds run. A whitespace check, if run, is recorded only as
such.

## 20. Final focused acceptance

P4 may be marked implemented only when:

- each source-like presentation path in scope is reviewed and uses current
  source syntax; `Self.` completion resolves through canonical semantic facts;
- the current `.telos` and embedded Rust-source inventories are classified;
  active declaration and ordinary positive fixture residue is zero;
- the no-formatter limitation is recorded without creating a formatter;
- `.new(...)` and ordinary `new` behavior remains untouched;
- checkpoint, walkthrough, and handoff record actual evidence and residuals.

No behavioral test result is implied by this inspection.

## 21. Performance/resource evidence

Not applicable.

## 22. Checkpoint bookkeeping

- At start, record P4 active and preserve the inherited dirty-tree baseline.
- During work, update only for presentation invariants, census results, or
  material deferred findings.
- At completion, set P4 status/completion/verification truthfully; update the
  Gate A census and next action; leave C2 inactive until C1 closes.

## 23. Walkthrough deliverable

Create `LANG009.C1.P4-walkthrough.md` documenting actual presentation changes,
corpus counts/categories, formatter availability, exact inspections, any
whitespace check, tests/builds deferred, and final classification.

## 24. Handoff deliverable

Create `LANG009.C1.P4-handoff.md` with the current revision, established
presentation/census state, residuals, and the next C1 or C2 action. Do not
claim C1 acceptance unless the checkpoint's other remaining obligations have
also closed.

## 25. Completion truth table

Source edits and inventory alone yield `IMPLEMENTED / UNVERIFIED`. A clean diff
or whitespace check does not promote verification. Gate A acceptance remains
separate from completion of this plan.

## 26. Plan self-review

- Presentation ownership stays in existing semantic/LSP projections.
- Identity, construction classification, and attribute authority have single
  owners.
- Census coverage is explicit; lexical counts are not mistaken for active
  declarations.
- No tests or broad checks are authorized in this continuation.
- C2 work and formatter creation are outside plan scope.

## 27. Plan amendment — close the incomplete P3 corpus migration

The initial P4 grounding treated the remaining `.telos` occurrences as
primarily comments and negative fixtures. The classified census disproved that
assumption: 413 active declaration positions remain in maintained source, and
380 of 384 Rust matches are embedded test/example source. P4 now includes
syntax-aware migration of these inputs. This is corrective closure for the
same Gate A source-corpus objective; it does not change TDR-0105, canonical
identity, or the Gate A/Gate B selector boundary.

## 28. Plan amendment — formal `SelfClass` receiver

Presentation review found that `Expr::SelfClass` was parsed and lowered by the
compiler but had no semantic typing or source-index receiver product. That
prevented formal `Self.` member completion and left semantic visitors
non-exhaustive. Generic review found the existing `instance_type_of` helper
applies only type-kind binders, so it cannot form every supported generic
class shape.

P4 now includes T3. It keeps class-object runtime identity declaration-based
and puts generic specialization in the semantic `TypeForm` denotation, using
the declaration's existing binder identities and the canonical
`StaticArgument` representation, including record rows. LSP consumes this
formal product; advisory class-object shape remains fallback only. Static
evaluation must preserve an explicit unsupported result unless it can produce
the lexical class object without confusing it with the dynamic receiver.

This amendment implements the accepted TDR-0105 `Self` expression contract. It
does not add a generic owner, expose class generic names in class-side bodies,
or change lowercase `self`/`class` behavior.

## 29. Plan amendment — retain independent migration-tool fixtures

The supplied migration brief's source-corpus gate explicitly excludes
intentionally retained migration and negative fixtures. Four Rust string
occurrences in `telos-ast/src/bin/c4_migrate.rs` are input/output fixtures for
the earlier C4 mutability migration. They keep legacy placement annotations so
the test can check that C4 edits its own syntax and preserves unrelated source.
They are not current positive language examples.

The parser now reports `attr.retired:` for those inputs. C4's migration-only
parse helper accepts those diagnostics as non-fatal while retaining the
resulting AST. The production parser still reports the targeted error, and the
retired annotations do not enter syntax or semantic products. T2's residual
classification and acceptance criteria include these independent migration
fixtures as an explicit exception.
