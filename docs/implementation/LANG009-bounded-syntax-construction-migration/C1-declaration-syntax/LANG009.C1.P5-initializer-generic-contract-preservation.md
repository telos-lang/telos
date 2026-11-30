---
id: LANG009.C1.P5
category: LANG
program: LANG009
checkpoint: LANG009.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
depends_on:
  - LANG009.C1.P1
follows: LANG009.C1.P1
supersedes: null
---

# LANG009.C1.P5 — Preserve initializer-local generic contracts

## 0. Executor contract

Close the generic initializer compatibility gap discovered while implementing
LANG009.C1. Keep the factory callable as the sole owner of initializer-local
generic binders. The paired instance body consumes that factory contract
through the existing construction product. Do not create a second generic
identity or weaken field-initialization semantics. Do not run tests or builds
during this implementation pass; the user requested implementation, not
verification.

## 1. Goal

Preserve constructor-local generic binders and `where` constraints when the
legacy constructor declaration becomes `init Self(...)` or
`init Self.name(...)`.

## 2. Checkpoint acceptance objective

This is corrective work inside `LANG009.C1`, not a new checkpoint. Gate A must
retain existing callable-generic behavior while replacing constructor syntax
and attribute authority.

## 3. Repository grounding

Prepared against `/Users/altunhasanli/telos-lang/telos`, branch `main`, starting
revision `74d6ff508`. The tree was already heavily modified at takeover; preserve
all existing work. Verify live signatures before adapting this plan.

## 4. Normative authority

- TDR-0105 defines initializer declarations and construction-product identity.
- `docs/spec/lang/objects/classes.md` owns initializer syntax and lifecycle.
- `docs/spec/lang/typing/generic-constraints.md` owns callable-local generic constraints.
- Existing constructor-generic tests demonstrate the behavior this migration
  preserves; tests do not replace the normative contract.

## 5. Takeover state

- `InitializerDef` carries `generic_parameters` and `where_clause`.
- The parser accepts `init Self<U>(...) where ...` and the named equivalent.
- Existing method signature formation provides the callable-generic analogue.
- `ConstructorInitializationProduct` pairs public factory and hidden body IDs.
- The hidden body must use the factory's selected substitutions and evidence.
- Existing `.new(...)` generic-constructor call sites remain Gate B migration
  work; they do not change the Gate A source initializer's canonical `call(...)`
  identity.

## 6. Architecture

```text
initializer binder syntax
    -> GenericSignature owned by the factory CallableId
    -> factory parameter annotations and call inference
    -> ConstructorInitializationProduct pairing
    -> hidden initializer body checked under the same GenericSignature
```

Binder identity belongs to the public factory `CallableId`. The paired
instance-side callable may consume that signature for body checking, but must
not re-own or re-form the generic parameters.

## 7. Ownership boundaries

| Fact | Canonical owner | Consumers | Forbidden duplicate |
| --- | --- | --- | --- |
| Binder syntax | `InitializerDef` in `telos-ast` | parser, source index, formatter/LSP | reconstructed method attributes |
| Generic signature and evidence | factory `CallableId` in `telos-semantic` | call checker, paired body analysis, artifacts | second hidden-body binder set |
| Factory/body relation | `ConstructorInitializationProduct` | semantic body checker and compiler | selector-name inference |

## 8. Fixed, flexible, verify-first

### FIXED

- Initializer-local binders are callable-owned by the factory identity.
- `where` constraints use the ordinary callable constraint pipeline.
- Generic arguments do not alter selector identity.
- The paired initializer body receives the selected factory substitution and
  evidence.
- Preserve allocate-once, same-receiver initialization and field lifecycle.
- Resolve the hidden body to its public factory through
  `ConstructorInitializationProduct`; their selector spellings may differ.

### MECHANICALLY FLEXIBLE

- Private helpers and source-index collection structure.
- Presentation may follow ordinary method rendering while retaining the
  initializer source category.

### VERIFY-FIRST

- Which signature identity `CallableBodyQuery` consumes for an initializer
  body.
- Whether the direct hidden-body signature path activates constructor field
  and `super` context.
- Artifact export/import accepts the factory-owned generic signature on the
  paired body product without a new wire schema.

## 9. Expected impact

- `telos-ast/src/ast.rs`, `parser.rs`, and `structural_hash.rs`
- `telos-semantic/src/checker/declaration_signature.rs`
- `telos-semantic/src/session.rs`
- `telos-semantic/src/db/fingerprint.rs`
- `telos-semantic/src/source_index/builder.rs`
- `telos-lsp/src/completion.rs` and related presentation consumers
- `docs/spec/lang/objects/classes.md`, `generic-constraints.md`, TDR-0105, and
  `CHECKPOINT.md`
- Artifact paths only if exact identity evidence requires it; stop before
  architectural redesign.

## 10. Non-goals

- Migrating `Type.new(...)` or `super.new(...)`; those remain Gate B.
- Changing generic inference or constraint semantics for ordinary methods.
- Introducing explicit generic argument syntax or a new runtime
  representation.
- Re-owning generic parameters on the paired initializer body.
- Broad suite certification.

## 11. Debugging and consultation

Mechanical issues may receive up to three cause-based correction cycles.
Changes to generic ownership, callable/body identity, constructor field
lifecycle, artifact identity, or runtime reification require architectural
review before editing. Do not work around a mismatch by creating duplicate
canonical generic signatures.

## 12. Verification budget

No tests or builds during this pass. Record existing targeted tests as
acceptance evidence to run only when verification is requested or an explicit
stabilization gate begins. Source inspection and scoped diff review are allowed.

## 13. Acceptance

- `init Self<U>(...)` and `init Self.name<U>(...)` have parser/AST-owned
  binders and optional `where` constraints.
- Factory signatures use ordinary callable-generic formation and constraints.
- Parameter annotations can refer to initializer-local binders.
- Paired initializer body checking uses the factory-owned generic contract.
- Binder or constraint edits invalidate signature/body products and source
  navigation recognizes binder declarations and references.
- Tooling recognizes initializer binders in generic-kind positions.
- Normative specs and TDR-0105 state this contract.
- No test/build pass is claimed.

## 14. Current status

AST/parser support, structural hashing, declaration-signature formation,
session pairing, incremental fingerprinting, source-index collection, LSP
completion propagation, and explicit body-to-factory product mapping are
present in the shared tree. Plain initializer `<U>` declarations and references
now receive source-index targets. Body-to-factory signature selection reads the
factory identity from `ConstructorInitializationProduct`, and body analysis
records the owning construction product dependency. Compiler projection review
confirmed that the factory owns generic metadata and synthesized runtime
methods erase it under the current runtime model. No tests or builds were run;
verification remains `UNVERIFIED`. The `.new(...)` generic-constructor cases in
`capabilities/generic_conformance.rs` and `incremental/generic_contracts.rs` are
deferred to `LANG009.C2` call-site migration.

## 15. Completion records

See [walkthrough](./LANG009.C1.P5-walkthrough.md) and
[handoff](./LANG009.C1.P5-handoff.md).
