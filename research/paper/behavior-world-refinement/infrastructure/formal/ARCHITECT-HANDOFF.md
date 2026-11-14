# Architect handoff: formal probes and mixed-world proofs

Purpose: verify the current formal source, correct proof failures without weakening the claims, then complete the remaining semantic and operational probes.

## Starting point

- Worktree: `/Users/altunhasanli/telos-lang/.worktrees/next`
- Branch: `next`
- Starting HEAD: `e5aaccbdcb56741414a603411a714a47fd7be2ec`
- The worktree was clean at initial inspection. A concurrent modification appeared in `telos-semantic/src/checker/call.rs` while this handoff was being prepared; it is outside this formalization task. Recheck status before editing and preserve that work.
- Formal sources: `research/paper/probes/formal/`
- Coq is available through opam switch `telos-coq`. Running `opam exec --switch=telos-coq -- coqc --version` reports Coq 8.20.1 compiled with OCaml 5.2.1. A plain shell does not put `coqc` on `PATH` until the switch environment is activated.

Work from the `next` worktree above. The current desktop directory may be the separate `main` checkout.

## Evidence and current status

The latest recorded successful five-file check and assumption audit were for an earlier source snapshot at `1f291d1e7823361924e75ea733ee975002ac6b47`. That run copied source into a temporary directory and included local proof repairs in four files. It is historical evidence, not certification of the current tree.

After that gate, commits `c01bc950e`, `d2b6d7ce5`, `05e2731d2`, `f3d4fdfdb`, and `d59811cc9` authored additional projection lemmas and correspondence theorems. Those proof scripts have not been run through Coq. The current source also includes `semantic_world_validb_sound` in `FiniteDispatchCore.v` and the theorem-backed example `first_result_projected_world_call_correspondence` in `FirstResults.v`; neither is certified at the current HEAD until the chain is rerun.

The exact projection work awaiting verification includes:

- `project_world_selected_row`
- `project_world_resolve_sound` and `project_world_resolve_complete`
- `projected_call_point_correspondence`
- `projected_forallb_correspondence`
- `project_world_cert_domain_correspondence`
- `project_world_call_correspondence`

`projection_domain_exact` also has a proof script. `project_world` remains success-conditioned on a finite exact-call list. The correspondence results use the row emitted for that call and the unique-key invariant; they do not establish global injectivity of `encode_exact_call`.

Older status prose in `README.md` and `MACHINE-OBLIGATIONS.md` predates some of this source. Reconcile it against the actual run at the revision being certified. Keep historical results distinct from current results in `FIRST-RESULTS.md`.

## First action: compile the current chain

Run the chain in dependency order with the recorded switch. Keep generated Coq artifacts out of the shared worktree by copying the five source files to a temporary directory first. Stop at the first failure and preserve its complete diagnostic.

```sh
cd /Users/altunhasanli/telos-lang/.worktrees/next/research/paper/probes/formal
eval "$(opam env --switch=telos-coq --set-switch)"
coqc --version
ocamlc --version

probe_dir="$(mktemp -d)"
cp FiniteDispatchCore.v BehaviorWorldSeed.v SemanticProjection.v \
  MixedWorldMachineOutline.v FirstResults.v "$probe_dir/"
cd "$probe_dir"

coqc FiniteDispatchCore.v
coqc BehaviorWorldSeed.v
coqc SemanticProjection.v
coqc MixedWorldMachineOutline.v
coqc FirstResults.v
```

If a proof fails, inspect the current goal and hypotheses before editing. Make a local proof-script correction when the proposition remains sound. If the statement or model premise appears wrong, record the counterevidence and resolve that architectural issue before changing the proposition. Do not use `Axiom`, `Admitted`, or a stronger premise that assumes the desired safety result.

## Remaining acceptance work

1. Certify the authored projection slice. Get the five-file chain through Coq 8.20.1 at the current revision. Repair each concrete proof failure and rerun from the first file. Preserve theorem statements and semantic behavior.
2. Audit assumptions. Run `Print Assumptions` for each theorem used in the results and each newly checked projection, checker, and machine theorem. Confirm the output is closed under the global context; report any assumption that remains. Check the exact live namespaces rather than copying stale audit commands.
3. Check the examples. Compile every existing positive and negative example in `FirstResults.v`, including the theorem-backed projection correspondence. Add an example only if the current corpus lacks the needed evidence. The expected negative controls include result widening, ambiguous selection, and failed projection.
4. Close the remaining finite-model and checker obligations. `semantic_world_validb_sound`, `finite_types_eqb_exact`, `generate_call_domain_exact`, and the forward selected-least theorem already have source proofs; certify them. Review the still-open converse/encoding and dependency-registry correspondence obligations. Prove body and world-link checker soundness where those proof scripts are absent or incomplete.
5. Continue the operational probes. Establish evaluation and generated-domain facts needed by capture and invocation; prove each program transition preserves `TypedConfiguration`; prove publication preservation and retained historical-link facts; then prove `ProgramProgressObligation` and `MixedWorldSafetyObligation`. The current machine source names these as goals, but a named obligation is not a proof.
6. Record the result. Update `FIRST-RESULTS.md`, `README.md`, and `MACHINE-OBLIGATIONS.md` with the exact checked HEAD, Coq/OCaml versions, commands, complete diagnostics or success transcript, audited assumptions, completed goals, and still-open claims. Keep finite-model results separate from production Telos/compiler correspondence.

## Invariants to preserve

- Keep the finite nominal subtype relation shared by semantic calls, resolved-row certificates, and machine value typing. Do not reintroduce numeric result ranking.
- Keep projection scoped to an explicit finite exact-call domain. Do not claim global encoding injectivity or general production correspondence from the current theorems.
- Preserve the capture boundary: capture selects against the current world; invocation uses its retained lease; later sends in a body remain live against the then-current world.
- Publication is atomic in the model and must retain old bodies and historical links used by captured sends. `S_ReturnToCaller` must derive the promised result bound from typing and linkage rather than assume it.
- `ProgramProgressObligation` quantifies over `ProgramStep`; publication must not count as progress for a stuck computation.
- Keep theorem propositions and negative controls intact. If a required invariant cannot follow from the current model, stop and document the architectural decision instead of adding an oracle or making the goal vacuous.

## Claims that remain outside this gate

Even a successful chain and assumption audit do not establish general `encode_exact_call` injectivity, all production route semantics, compiler/runtime correspondence, actual publication concurrency or linearizability, reclamation safety, termination, or fairness. State any such result as open unless a separate formal and implementation correspondence proof supports it.
