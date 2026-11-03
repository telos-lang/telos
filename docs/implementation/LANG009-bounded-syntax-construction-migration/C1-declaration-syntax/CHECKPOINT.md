---
id: LANG009.C1
program: LANG009
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# LANG009.C1 — declaration syntax and semantic authority

## Objective and ownership boundary

Establish `Self.` class-side heads, `self(...)` and `Self(...)`, explicit
initializer declarations, expression-bodied members, first-class stored
properties and fused `via`, header `deriving`, and product/record punning.
Semantic products must derive from syntax and canonical identity. Retire
`@class`, `@constructor`, and `@construct` as semantic authorities and migrate
maintained source and user-facing declaration presentation.

Primary `init Self(...)` declarations publish the target class-side `call(...)`
identity, and ordinary `Self(...)` declarations collide with them under that
same identity. This follows TDR-0105's canonical source model. Gate A does not
migrate existing `.new(...)` construction call sites. The `DataPrimary` and
`DefaultOnly` generated products and the core `Class.new` path remain explicit
transition surfaces for Gate B; source-initializer tests that still invoke
`.new(...)` belong to that cutover and are not Gate A verification evidence. A
user-defined `new` selector remains ordinary behavior.

## Plan ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
| --- | --- | --- | --- | --- | --- |
| `LANG009.C1.P1` | AST/parser foundation and initial cross-crate consumers | COMPLETE | IMPLEMENTED | UNVERIFIED | AST, semantic, compiler, artifact, and specification foundation landed in the shared tree; no final tests/builds were run. See walkthrough and handoff. |
| `LANG009.C1.P2` | Retire declaration-attribute authority | COMPLETE | IMPLEMENTED | UNVERIFIED | AST/compiler/semantic attribute authority is retired; targeted parser diagnostics and unrelated attributes remain. No tests/builds were run. |
| `LANG009.C1.P3` | Maintained declaration-source migration | COMPLETE | IMPLEMENTED | UNVERIFIED | Migrated maintained declaration syntax and preserved `.new(...)` call sites for Gate B. See walkthrough and handoff. |
| `LANG009.C1.P4` | Presentation and Gate A census | COMPLETE | IMPLEMENTED | UNVERIFIED | Source-presentation review, exact corpus classification, and formal lexical `Self` receiver work are complete. No tests/builds were run. See walkthrough and handoff. |
| `LANG009.C1.P5` | Preserve initializer-local generic contracts | COMPLETE | IMPLEMENTED | UNVERIFIED | Factory-owned binders and constraints reach paired-body analysis, incremental products, source navigation, and LSP completion. No tests/builds were run. |
| `LANG009.C1.P6` | Single-line expression bodies | COMPLETE | IMPLEMENTED | UNVERIFIED | Completed the same-line expression-body migration. The final residual sweep converted 178 `.telos` bodies and 50 embedded Rust-source declarations; see the P6 walkthrough for scope and exclusions. |
| `LANG009.C1.P7` | Explicit callable signatures and inferred stored-property heads | IN_PROGRESS | PARTIAL | UNVERIFIED | Parser and semantic layer classify bare `name = expr` as a stored property whose type is inferred from its initializer through the canonical field-signature query. Acyclic property dependencies evaluate dependency-first; cyclic inferred properties stay unknown; untyped implicit properties without an initializer are rejected. Methods, getters, index accessors, and top-level module functions require explicit typed signatures (AMEND-07). Maintained source is reconciled and Gate B `.new(...)` call sites are preserved. C1 is not accepted; no tests or builds were run. See the P7 walkthrough and handoff. |

## Established invariants

- `telos-ast` owns syntax-side identity and does not depend on semantic types.
- Syntax member side converts once to semantic `DispatchSide`.
- Callable identity remains owner + dispatch side + selector; construction is
  metadata attached to that identity, not a second selector space.
- A stored property publishes one semantic product tying its canonical backing
  `FieldId` to getter and optional setter `CallableId`s.
- An implicitly backed property without an explicit type requires an
  initializer; a property exposing existing storage may use that field's
  canonical type.
- Existing `ConstructorInitializationProduct` remains the construction
  authority; no parallel constructor identity is introduced.
- Callable-local initializer binders belong to the canonical factory
  `CallableId`; the paired instance body consumes that same generic contract.
- The construction product is the source of the factory/body association;
  initializer body selector spelling is not a pairing rule.
- `=` is interpreted only after the parser establishes declaration category.
- Inferred property initializer analysis consumes canonical field, callable,
  data, enum, associated-family, and dispatch products. Acyclic property
  dependencies are evaluated dependency-first; cyclic inferred-property
  components remain unknown. Intra-cycle field edges are omitted from the
  query graph; dependency-only analysis retains each cycle member's external
  semantic dependencies, and dirty field work rebuilds the source-derived
  dependency graph to schedule newly acyclic dependents.
- Methods require typed parameters and an explicit result type. Getters and
  index getters require explicit result types; index parameters are typed.
  Top-level module functions require typed parameters and explicit result
  types, including getter-form and bodyless native/intrinsic declarations.
  Setter syntax remains a separate callable category. Local closure inference
  and the initializer's class-result contract are separate rules.

## Stable interface / takeover map

| Concept | Expected interface | Owner | Invariant |
| --- | --- | --- | --- |
| Member placement | `MemberSideSyntax::{Instance,Class}` | `telos-ast` | Syntax-owned; semantic layer maps to `DispatchSide`. |
| Initializer source | `ClassMember::Initializer(InitializerDef)` | `telos-ast` | Class-only, block-bodied, no authored return type. |
| Stored property source | `StoredPropertyDef` with `Implicit`, `Existing`, or `Fused` backing | `telos-ast` | Existing storage is never mutated by a property declaration. |
| Property semantic fact | `StoredPropertyProduct` | `telos-semantic` | One backing field and canonical accessor identities. |
| Construction semantic fact | `ConstructorInitializationProduct` | `telos-semantic` | Paired factory/initializer identities and field mappings. |

Names above are the agreed design surface; verify exact live signatures before
downstream edits.

## Verification ledger

No tests have been run. During initial integration, the AST agent attempted
`cargo check -p telos-ast`; its first pass exposed a parser-local
`attach_attrs` exhaustiveness error, which was fixed. The next pass exited 101
with remaining errors confined to the then-incomplete AST structural hashing
and selector integration. Those files have since been updated, but the check
has not been rerun. Verification remains `UNVERIFIED`.

## Deferred / baseline issue ledger

| Decision | Resolution |
| --- | --- |
| Gate boundary for primary source initializers | Source `init Self(...)` and `deriving Init` products use canonical class-side `call(...)` identities. Gate A leaves old `.new(...)` call-site spelling and the remaining `DataPrimary`, `DefaultOnly`, and core `Class.new` compatibility paths for Gate B. Gate B normalizes those products, migrates semantically resolved construction calls (including `super.new(...)`), and removes `Class.new` constructor privilege. |
| Initializer-local generic contracts | Existing constructor-local generic behavior is preserved. `init Self<U>(...) where ...` uses ordinary callable-generic semantics; the factory owns the binders and the paired body shares the selected environment. TDR-0105 and the owning specifications now state this contract. |
| Generic-constructor `.new(...)` fixtures | `telos-semantic/tests/semantic/capabilities/generic_conformance.rs` and `telos-semantic/tests/semantic/incremental/generic_contracts.rs` still invoke source initializers through `.new(...)`. Keep those call sites for Gate B migration; do not treat them as evidence that initializer generics are unsupported or as Gate A acceptance evidence. |
| Maintained-source census | Final tracked-source scan (excluding `**/archive/**` and `**/archived/**`) finds 4 spellings in 4 `.telos` files and 7 in 2 Rust files. `.telos`: 2 targeted parser-negative fixtures, 1 LSP source-index comment marker, and 1 historically accurate prose reference. Rust: 3 targeted parser diagnostic strings and 4 input/output strings retained by the independent C4 mutability migration tests. No active declaration or ordinary positive language input remains. |

## Consultation / amendment ledger

| Incident | Plan/task | Trigger | Decision | Amendment / status |
|---|---|---|---|---|
| `INC-01` | `LANG009.C1.P4.T3` | `Expr::SelfClass` had no formal semantic/source-index path; generic specialization and receiver ownership were unclear. | Keep runtime class-object identity as declaration-based `class_object_type`; pair it with one applied lexical `TypeForm` built from canonical declaration binders, including row binders. Source indexing records a class-mode receiver; formal facts lead, advisory shape is fallback only. Do not expose class generic names in class-side bodies or treat `SelfClass` as `SelfVar`/`ReadReceiver`. | P4 amended with T3. Static evaluation stays explicitly unsupported unless it can represent the lexical class object. No tests/builds run; `UNVERIFIED`. |
| `AMEND-02` | `LANG009.C1.P4.T2` | Four embedded C4 fixture strings retained retired spellings even though the parser now emits `attr.retired:`. | Keep them as intentional independent migration fixtures under the supplied brief's explicit migration/negative-fixture exclusion. The C4-only parse helper tolerates this diagnostic namespace; no production syntax or semantic authority is restored. | P4 amended to classify migration-tool fixtures separately; no tests/builds run. |
| `AMEND-03` | `LANG009.C1.P6` | The user requested migration of same-line `{ expression }` member bodies to the accepted `= expression` form. | Use the one-line shape only to discover candidates. Convert only a flat, single expression after confirming member category; preserve modifiers, head, and expression. Keep initializer blocks and ambiguous syntax unchanged. | P6 added. Work is split by disjoint source roots. No tests/builds run. |
| `AMEND-04` | `LANG009.C1.P7` | The user clarified that omitting a property type means initializer inference, callable members need public signatures, and an implicitly backed property with neither type nor initializer is invalid. This conflicts with the prior bare-getter rule and optional callable results. | At member position, `name = expr` / `Self.name = expr` is an inferred stored property; `name: T` with an optional initializer is typed storage; `name -> T = expr` is a getter; methods require typed parameters and `-> T`. An implicit property without type requires a declaration initializer; a `via` property may use its canonical backing-field type. | Parser/spec rule and canonical initializer inference are implemented, including acyclic dependency ordering, unknown cyclic results, and rejection of untyped implicit storage without an initializer. Maintained-source reconciliation is active; no tests/builds run and verification remains `UNVERIFIED`. |
| `AMEND-05` | `LANG009.C1.P7` | Initializer inference before data/enum publication could not resolve constructor calls, and a single source-order pass made forward property references order-dependent. | Run initializer analysis only after current data/enum products and associated constructor surfaces are ready. Discover field dependencies without publishing provisional field products, process acyclic strongly connected components dependency-first, and keep cyclic components unknown. Include consumed field/callable table facts in field-query input identity so cache reuse matches the table view actually analyzed. | P7 plan amended. No tests/builds run; `UNVERIFIED`. |
| `AMEND-06` | `LANG009.C1.P7` | Recording field dependencies inside a recursive property component would make the query dependency graph cyclic, while omitting all initializer dependencies would miss future invalidation. | Keep recursive component types unknown but analyze their initializers for dependencies. Do not record field-query edges within the same component; record dependencies on external canonical facts. When field-signature work exists, rebuild the source-derived inferred-property graph and schedule its dependent closure, allowing a source edit to break a prior cycle without iteration-order inference. | P7 amended. Documentation and implementation updated; no tests/builds run; `UNVERIFIED`. |
| `AMEND-07` | `LANG009.C1.P7` | The user confirmed that the explicit public-callable-signature rule also covers top-level `fn` module functions; the live function grammar still allowed omitted parameter and result types. | Require an explicit type on every module-function parameter and `-> T` on every module function/getter form, including bodyless native and intrinsic declarations. Keep local closure inference and initializer result semantics separate. | Parser, the normative function specification, and maintained-source migration are updated. No tests or builds were run; verification remains `UNVERIFIED`. |

## Active plan and next action

- `LANG009.C1.P2`, `LANG009.C1.P4`, `LANG009.C1.P5`, and `LANG009.C1.P6` are complete as
  `IMPLEMENTED` + `UNVERIFIED`; no tests or builds were run. P2 and P4
  walkthroughs and handoffs are present. P6's walkthrough and handoff record
  the final residual sweep. Gate A remains unaccepted pending its later
  stabilization and verification gate. P7 is active because the user refined
  the declaration-category rule after P6: bare assignment heads now denote
  inferred stored properties, and executable callable members and module
  functions require explicit signatures. P7 is IN_PROGRESS / PARTIAL / UNVERIFIED: the
  parser, canonical inference, module-function rule, and maintained-source
  reconciliation are implemented; open items are listed in the P7 handoff.
- Starting revision: `74d6ff508` on `main`. The shared worktree was already
  heavily modified at takeover; no branch switch, cleanup, or reset was
  performed.
- P1's initial `cargo check -p telos-ast` attempt failed during incomplete
  structural-hash/selector integration and was not rerun after those edits.
  No tests or build checks were run after final edits; verification remains
  `UNVERIFIED`.
- P3 migrated maintained declaration syntax before retiring the old authority.
  Its `.new(...)` call sites remain for Gate B. Archived Hypothesis sources and
  historical type-design documents remain excluded from the maintained source
  census.
- The tree was already heavily modified at takeover; preserve every existing
  dirty path and do not assume all of it belongs to this corrective plan.
- P5 closed the initializer-generic preservation gap. Factory signatures own
  the callable-local binders; paired body signature selection uses the
  construction product, and plain `<U>` binder/reference navigation is
  indexed. Focused semantic tests remain unrun by the plan's explicit budget.
- The body-to-factory path now selects its factory through
  `ConstructorInitializationProduct`, including the distinct hidden body
  selector, and records the owner product dependency for incremental
  invalidation. Compiler projection review found no need to retain generic
  metadata on synthesized runtime methods; the factory owns the generic
  contract, while runtime binders are erased under the current model.
- P2 removed the old attribute variants and compiler expanders, kept targeted
  parser migration diagnostics, removed the last compiler test-oracle fallback,
  and migrated semantic fixtures. Its tests remain unrun.
- P4 planning confirmed there is no source formatter or LSP document-formatting
  provider in the live tree. Canonical virtual source already has a direct
  `Self.` projection; P4 closes any remaining presentation gaps and records the
  formatter limitation rather than introducing a new subsystem.
- P4's final tracked-source census reports four `.telos` matches and seven Rust
  matches, all categorized in the row above. The C4 fixtures remain migration
  inputs; C4 parsing tolerates only the targeted `attr.retired:` diagnostic
  namespace, while the production parser still rejects the old spellings.
- P4 reviewed the existing source-facing projections. The canonical virtual
  source already emits `Self.` for class-side methods and `Self` for
  class-side subscripts. No source formatter or LSP document-formatting
  provider exists in the live tree.
- P4 added formal `SelfClass` typing and receiver indexing. Generic
  specialization uses the declaration's canonical binders, including row
  binders; the runtime class-object identity remains declaration-based. Two
  read-only reviews found no architecture or receiver-resolution issue.
- P6 converted the final residual set of 178 `.telos` bodies and 50 embedded
  Rust-source declarations. The tracked-source scan found no remaining direct
  same-line expression-body candidate; remaining matches are explicit-return
  bodies, constructors or statement bodies, record/variant syntax, and the
  separately retained C4 migration inputs. `git diff --check` passed; no tests
  or builds ran, so P6 remains `UNVERIFIED`.
- Next: define Gate A stabilization and verification work. C1 is not accepted
  and C2 remains proposed. Keep C2/Gate B
  inactive until C1 closes; preserve `.new(...)` call-site migration for that
  gate.
