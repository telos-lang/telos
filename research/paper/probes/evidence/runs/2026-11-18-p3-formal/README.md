# 2026-11-18 P3 formal certification run

Revision: `f81ecd894` plus the uncommitted `formal/` changes digested in
`source-manifest.txt`. Re-run `formal/gate-p3.sh all` at the commit SHA that
contains these changes to freeze the record at a clean revision.

Tooling: Coq 8.20.1 (OCaml 5.2.1, opam switch `telos-coq`), python3.

| Log | Command | Observed |
|---|---|---|
| `coq-gate-base.log` | `formal/gate.sh` | 8/8 compile, 217/217 closed, exit 0 |
| `coq-gate-p3-core.log` | `formal/gate-p3.sh core` | 11/11 compile, 143/143 closed, exit 0 |
| `coq-gate-p3-ext.log` | `formal/gate-p3.sh ext` | 16/16 compile, 29/29 extension items closed, exit 0 |
| `coq-gate-p3-all.log` | `formal/gate-p3.sh all` | 16/16 compile, 172/172 closed, exit 0 |

## State before this run

At `f81ecd894` the P3 chain did not compile: `TypedInterceptionMachine.v`,
`TypedInterceptionFiniteBridge.v` and `TypedInterceptionAuthority.v` failed,
and six downstream files could not load their imports. Every P3 proof row was
therefore unchecked source, not `AUTHORED_NOT_RUN` evidence of a valid proof.

## Repairs (proof scripts; statements unchanged except where noted)

- Machine: hypothesis-name-dependent scripts rewritten; `classic` (axiom
  `Classical_Prop.classic`) replaced by Section premise `target_final_dec`.
  **Statement change**: `fixed_machine_progress` now carries the decidability
  of finality as a premise. Finality is a declaration flag, so this is the
  intended model, but it is a visible premise.
- Machine: `mapped_handler_return_preserves_caller_contract` binders typed
  (unused binders were uninferable). No semantic change.
- FiniteBridge: `Bool` import; `remember`/`destruct` goal shape; `repeat split`
  no longer unfolds `SelectedLeast`; reflexivity step made explicit.
- Downstream imports: files wrap a `Module` with the file's own name, so
  `Import X.` masked instead of importing; now `Import X.X.`. Missing
  `Require` of `TypedInterceptionMachine` / `ExactCallEncoding` added.
- FiniteStack, TransformedStack: induction hypotheses generalized correctly.
- TransformedStack: `TransformedResumeBoundaries` fixpoint made structurally
  recursive via `as` patterns. Same clauses.
- LiveProceed: `Bool` import; dependency instantiated explicitly.
- Authority: `/` typo for `\/` in `CapabilityProvenance` (the stated intent);
  reach induction generalized.

## New theorems (`TypedInterceptionCharacterization.v`)

- TI-N1 `DualInstance.dual_site_only_unsound`: admitted source family,
  admitted mapped family (`map_preserves_route_monotone`), mixed pair derived
  from `Dual`, site-only rule refuted.
  `DualInstance.dual_defeats_every_site_only_rule`: for every caller upper bound.
- TI-N2 `site_only_safe_iff_preserves_join` (exact join),
  `site_only_safe_at_upper_bound_forces_join` (any upper bound: one direction
  only, per theorem-plan), `join_failure_defeats_every_site_only_rule`,
  `arm_indexed_always_safe`.
- TI-N3 `index_must_separate_mapped_results`,
  `arm_identity_index_is_sound_and_full`,
  `constant_index_collapses_mapped_results`.

## Premise inventory (Section hypotheses discharged into statements)

| File | Premises |
|---|---|
| Characterization / JoinBoundary | `sub` reflexive, transitive; `join` is a finite least upper bound |
| Characterization / SemanticWitness | `sub` sound for `denotes` |
| Characterization / IndexPrecision | `sub` transitive |
| Machine | `subtype` reflexive, transitive; `target_final_dec`; `final_direct_progress` (entry target directly selectable and accepted when final) |
| Seed | `subtype` transitive |

No `Axiom`, `Parameter`, `Admitted`, `admit`, `Abort`, or top-level
`Variable`/`Hypothesis` in any audited library. Audit negative controls
(scratch, not kept): a lemma using `Classical_Prop.classic` fails the audit;
an `Admitted` lemma fails the escape scan.

## Exclusions

No production, model, trace, mutation or benchmark evidence was acquired.
`final_direct_progress` in the abstract Machine is not discharged by any
finite bridge: `fixed_machine_progress` is conditional on it (TI-P5 progress
open item: derive it from `FiniteDispatchCore` direct selection plus caller
acceptance of the entry target result). Production finality transport remains
BLOCKED (TI-P10).
