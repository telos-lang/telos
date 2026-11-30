# BUILDWORK-P0.C1 — Architecture closure

> **Specification migration note (2026-11-16).** This historical checkpoint
> names the former `docs/work/history/buildwork/ratified/core-traits.md` and
> `core-errors.md` files. Their active destinations are now the
> [trait corpus](../../../spec/lang/traits/README.md) and
> [diagnostic corpus](../../../spec/lang/diagnostic/README.md), with unresolved
> migration residue recorded in each corpus's `migration-status.md`. Quoted
> historical paths/line numbers below are intentionally preserved as evidence.


- Status: BLOCKED
- Completion: IN_PROGRESS / PARTIAL
- Verification: UNVERIFIED
- Active plan: [P0 implementation plan](../../../work/history/buildwork/telos-buildwork-p0-implementation-plan.md), Phase 1 specification and architecture gate
- Baseline: `b350233aa86831ffc066c97c1214617826d48dac` on `main`; the supplied plan was untracked and unrelated `packages/state` changes were present.

## Objective and plan ledger

Close the seven P0 architecture issues in the future Buildwork proposal and implement the adopted runtime model. The supplied plan is the only plan in this checkpoint. This work has not adopted or implemented any P0 rule. Some corresponding current rules already exist: the current BoundMethod specification requires exact, stable binding.

## Baseline and evidence

- Buildwork decision log and route-set proposal were last changed in revision `c9757330e`; the route-set document says it was ratified within the future proposal on 2026-11-06. Proposal documents do not carry individual version numbers in the checked files; the baseline revision identifies their contents.
- [Buildwork's authority statement](../../../work/history/buildwork/README.md) says ratification is within a future proposal and adoption must be recorded in the owning current specification. [Specification authority](../../../spec/README.md) assigns semantic authority to `docs/specs`.
- The user supplied the previously missing [P0 requirements analysis](../../../work/history/buildwork/telos-buildwork-p0-requirements-analysis.md). Its repository baseline is historical; the current source and specifications remain authoritative for implementation.
- [Runtime reflection](../../../spec/lang/reflection/runtime-typing.md) prohibits inferring erased generic arguments from a runtime class; [type tests](../../../spec/lang/typing/type-tests.md) reject runtime-dependent applied-generic tests if the specialization and equivalent authoritative evidence are absent. The latter permits authoritative retained specialization evidence. The proposal requires exact ground receiver specialization for conditional dispatch; its adoption and evidence transport are cross-layer questions, not mechanical renames.
- The VM's `world_version` guards inline caches against method changes; it is not evidence of immutable `DispatchWorld` snapshots or atomic publication. `ordered_hash.rs` currently uses top-level numeric SameValueZero and otherwise sends equality.
- [Search inventory](baseline-inventory.md) records the requested baseline terms. It is a starting inventory, not an audited list of every consumer.
- No compiler or runtime tests were run; baseline test status is unknown. No implementation or normative specification was changed.

## Decision ledger

| Decision area | Proposal owner | Plan invariants | Status and tests | Superseded rules |
| --- | --- | --- | --- | --- |
| Dispatch world | `route-sets.md`, `typed-dispatch.md` | WORLD-* | BW-149 proposed; runtime unimplemented and untested | ROUTE-GLOBAL-ARMS clarified by world |
| Conditional dispatch | `surfaces.md`, `route-sets.md` | COND-* | Unadopted; untested | None yet |
| Dynamic generic inference | `route-sets.md`, `typed-dispatch.md` | DYN-G-* | BW-150 proposed; runtime unimplemented and untested | Per-arm Dynamic inference replaced in proposal |
| Hash key relation | `core-traits.md`, `class-tower.md` | KEY-* | Unadopted; untested | None yet |
| Proxy finality | `final-members.md`, `typed-interception.md` | FIN-* | Unadopted; untested | None yet |
| Proxy exact reification | `reified-types.md`, `reflection.md` | REIFY-EXACT, PX-TYPE-* | Unadopted; untested | None yet |
| Exact method binding | `methods.md`, `families.md` | BIND-* | Unadopted; untested | None yet |

The owners above are in `docs/work/history/buildwork/ratified/`; current-specification owners must be identified and updated during any adoption.

## Escalation and next action

A read-only architectural consultation found that retained specialization evidence is permitted by the current specification. Current BoundMethod rules already require exact, frozen binding. The supplied analysis resolves the missing source document. Adoption into current specifications and runtime still needs a migration contract; future-proposal ratification does not itself change current Telos.

The Phase 1 proposal specifies the world lifetime, publication, compatibility, cache and frozen/live rules under BW-149. BW-150 replaces per-arm Dynamic inference in the proposal with one set-level inference. BW-151 through BW-155 amend the remaining P0 proposal owners, including the advised conditional certificate rule, compositional key evidence, target finality, generated proxy identity and exact binding. These are specification edits; implementation and runtime gates remain open. No compiler or runtime tests were run for these prose changes.

The Phase 1 architectural consultation found a material representation and rooting gap. `VM::install_method_binding` mutates class exact/rest maps and advances an inline-cache counter per installation. Lookups read those maps directly, and `heap/trace.rs` traces methods in the current maps. An immutable candidate or old world holding `ObjRef`s therefore needs explicit GC roots, ownership, and lifetime; an `Rc` alone does not root the VM heap. `FinalizeClass` is not an adequate transaction boundary because impl installation can follow it. The design must cover bootstrap, class and impl installation, candidate initialization side effects, exact/rest indexes, reflection, active sends, frozen handles and compatibility evidence. Fail-closed publication needs actual loaded-contract evidence. This is a material plan amendment, not a counter rename. [Dispatch-world amendment](dispatch-world-amendment.md) records the recommended snapshot/rooting design and the unresolved initializer and transaction boundary.

The Phase 2 consultation found a separate semantic blocker. `route-sets.md` already records that a conditional capability proven for a covariant static type need not hold for an exact runtime subtype. The requirements analysis does not establish that implication. Current `docs/spec/lang/objects/impl.md` selects conditional inherent behavior from static evidence. Exact-receiver selection therefore needs an explicit sound bridge and current-specification migration. In particular, `Option<Circle> <: Option<Shape>`, absent conformance on `Circle`, `Option<Never>`, fallback arms and typed/Dynamic agreement need a defined outcome. Neither proof evidence carried into lowering nor nominal-class lookup resolves that mismatch. The follow-up advisory decision is recorded in [conditional-dispatch-amendment.md](conditional-dispatch-amendment.md): certify route contracts uniformly over exact subtypes, with unknown rejected. This deliberately narrows accepted source programs and still requires normative adoption, proof-product design and implementation.

Next for runtime adoption: define the world ownership/publication migration, prove and implement conditional certificates, and complete the focused runtime gates. Continue other independent specification work only where its dependencies and semantic authority are settled.
