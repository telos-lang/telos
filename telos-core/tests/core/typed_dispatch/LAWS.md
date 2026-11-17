# Typed-dispatch executable law catalogue

Status: initial certification spine for `next`.

This catalogue maps accepted typed-dispatch obligations to executable tests. It
does not redefine the language rules; expected semantics remain owned by
`docs/spec/lang/dispatch/*` and `docs/spec/arch/typed-dispatch/*`.

## Current tranche

| Test law | Owning architecture rule | Semantic differential | Runtime |
|---|---|---|---|
| `TD-TEST-UNIQUE-LEAST` | `ARCH-VERIFY-COVERAGE-SELECTION` / route-set unique least | `semantic::dispatch::differential::finite_diamond_selection_agrees_with_independent_oracle` | `typed_dispatch::runtime::runtime_dispatch_selects_the_explicit_diagonal_meet` |
| `TD-TEST-MEET` | route coherence / explicit meet | `missing_meet_rejection_agrees_with_independent_oracle` | diagonal runtime fixture |
| `TD-TEST-DUPLICATE` | route duplicate-domain rejection | `duplicate_domain_rejection_agrees_with_independent_oracle` | pending source negative |
| `TD-TEST-MONOTONE` | route result monotonicity | `non_monotone_result_rejection_agrees_with_independent_oracle` | n/a: rejected before runtime |
| `TD-TEST-COVERAGE` | `ARCH-VERIFY-COVERAGE-SELECTION` | `static_union_coverage_agrees_with_finite_oracle` | pending expanded union corpus |
| `TD-TEST-ORDER` | `ARCH-VERIFY-DETERMINISTIC` | `candidate_permutations_preserve_canonical_domains_and_selection` | `runtime_dispatch_is_independent_of_typed_arm_declaration_order` |
| `TD-TEST-STATIC-VIEW` | caller Site / runtime Arm separation | finite oracle selection | `runtime_dispatch_uses_runtime_arm_under_weaker_static_views` |

The independent reference model is
`telos-semantic/tests/semantic/dispatch/oracle.rs`. It intentionally uses
integer type identities and a tiny single-inheritance relation and must not call
production route formation, subtype, selection, or cache helpers.

## Existing production-kernel unit coverage

`telos-semantic/src/route_kernel.rs` already directly covers:

- first-admitting canonical selection and miss frontiers;
- fixed-`G` substitution;
- Dynamic-`G` inference and phase separation;
- declaration-order independence;
- exact selected-arm keys;
- monomorphic and generic route mismatch behavior.

Those tests remain implementation-level guards. The independent differential
suite above exists specifically so agreement among production helpers is not
treated as an oracle.

## Closure ledger

The following accepted verification families remain explicit gaps after this
initial tranche and must not be reported as certified:

- exact/rest cross-consumer parity;
- Dynamic/Message/Family/reflection route-selection differential;
- interception Site/Arm and checked-site result barriers;
- Proceed repeatability, escape and live world reselection;
- forwarding confused-deputy resistance;
- proxy shape/root/final-mediation/stacking/generated-arm identity;
- transformation provenance and collapsed-domain admission;
- capability attenuation confinement and authority-cache separation;
- DispatchWorld litmus matrix and persistent-proof publication;
- reflection descriptor-versus-executable authority;
- bilateral operator matrix;
- fresh-process artifact relocation and negative readmission;
- cache-key completeness, GC/escape and mediation allocation gates;
- mutation-kill matrix and performance equivalence.

A green current tranche is therefore evidence for the route-kernel slice only,
not full typed-dispatch architecture closure.
