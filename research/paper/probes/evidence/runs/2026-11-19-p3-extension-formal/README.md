# 2026-11-19 P3 formal run: post-ratification extensions

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | mechanized proof (Coq gate + assumption audit + mutation controls) |
| claim_id | TI-P1/TI-P5C evidence roles, SOUND-XFORM-LOWER-SHAPE, TI-P2h generic-family commutation, TI-P11 explicit-forward rule; regression of every earlier P3 and base library |
| revision | `d7daf6457` plus the uncommitted `formal/` changes listed below; digests in `source-manifest.txt` |
| tool/runtime | Coq 8.20.1 (OCaml 5.2.1, opam switch `telos-coq`), python3, macOS (Darwin 25.5.0) |
| acquired | 2026-11-19 |
| status | all gates pass; every mutation control is rejected |

Supersedes the AUTHORED_NOT_RUN status of the four post-ratification libraries. It
does not supersede `../2026-11-18-p3-ratified/` for the libraries that run
certified, which re-check unchanged here.

## Logs

| Log | Command | Observed |
|---|---|---|
| `coq-gate-p3-core.log` | `formal/gate-p3.sh core` | 14/14 compile, 192/192 closed, exit 0 |
| `coq-gate-p3-ext.log` | `formal/gate-p3.sh ext` | 22/22 compile, 44/44 extension items closed, exit 0 |
| `coq-gate-p3-all.log` | `formal/gate-p3.sh all` | 22/22 compile, 236/236 closed across 20 audited libraries, exit 0 |
| `coq-gate-base.log` | `formal/gate.sh` | 8/8 compile, 217/217 closed, exit 0 |
| `mutation-controls.log` | scratch copies, see below | every mutant fails to compile; injected axiom fails the audit |

The logs are force-added because `*.log` is ignored repo-wide.

## Why this run exists

`TypedInterceptionEvidenceRoles.v`, `TypedInterceptionLowerArguments.v`,
`TypedInterceptionGenericFamilies.v` and `TypedInterceptionForwardAuthority.v`
were authored on 2026-11-19 and registered in `gate-p3.sh` without a run.
Running the gate on the committed tree (`d7daf6457`) failed:

```text
File "./TypedInterceptionGenericFamilies.v", line 71, characters 2-45:
Error: Found no subterm matching
"map instantiate_type (map map_parameter ?M1359)" in the current goal.
P3 GATE FAIL at TypedInterceptionGenericFamilies (rc=1)
```

Compiling the rest by hand also showed:

```text
File "./TypedInterceptionForwardAuthority.v", line 130, characters 4-24:
Error: Found no subterm matching "?M1107 =? ?M1107" in the current goal.
```

Both were tactic-script defects. The statements did not change.

## Changes

- `TypedInterceptionGenericFamilies.v`, `instantiate_uniform_map_arm_commutes`:
  `simpl` does not unfold `instantiate_arm` and `uniform_map_arm`, so the
  rewrite had no redex. It now uses `unfold instantiate_arm, uniform_map_arm; simpl.`
- `TypedInterceptionForwardAuthority.v`, `explicit_forward_requires_explicit_grant`:
  `simpl` reduced `Nat.eqb explicit explicit` before `rewrite Nat.eqb_refl`.
  It now uses `unfold grant_for_target, is_explicit_target_grant; cbn [grant_target grant_origin].`
- `TypedInterceptionLowerArguments.v`: `map_length` (deprecated since 8.20)
  renamed to `length_map`.
- The four status headers point to this run.

## Mutation controls

Each mutant is applied to a scratch copy. It must fail to compile, or compile
and fail `audit_p3.py`.

| Mutant | Change | Observed |
|---|---|---|
| M-FA1 | `forward_authority` filters by target only (drops the `ExplicitTargetGrant` origin test): the confused-deputy rule | `explicit_forward_never_uses_hidden_creator_grant` fails (line 76) |
| M-GF1 | drop the FR/instantiation commutation premise | `instantiate_uniform_map_arm_commutes` fails (line 72) |
| M-LA1 | lowering erases labels (`Labeled _` becomes `Positional`) | `lower_slot_shape` fails (line 111) |
| M-AX | append `Axiom injected_false : False.` | compiles; audit reports the escape and fails |

## Scope

These are scoped lemmas, not the kernel's generic machinery.
`GenericFamilies` proves commutation under explicit pointwise FA/FR
premises. `ForwardAuthority` is a list-filter model over `nat` target
identities. `LowerArguments` proves shape, label, rest, assigned-lane and
typing preservation, not a value-level inverse law. `EvidenceRoles` is a
role-separation regression model. None of them is a production
correspondence result.
