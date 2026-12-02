# Ecom runtime dispatch follow-up

## P0.1 verification

The local sum-root applicability patch at clean branch base `d78b8b663` leaves exact-case heads intact while matching sum-root impls against the enclosing application. The pinned Ecom runtime run selected 81 of 84 catalog entries: 61 passed, 20 failed, no binary crashes. Relative to the [52/29 baseline](ecom-attribute-pinned-result.txt), nine tests moved to passing and none moved to failing. The original receiver-head mismatch and missing `OrderField` method diagnostics disappeared. Five query cases now fail later in ordering. The dedicated semantic regression and four neighboring unit tests passed.

I repeated `cargo test -p telos-semantic --test semantic conditional` on a fresh export of `d78b8b663` with no source patch: 53 passed, 2 failed, identical to the patched suite. Both failures predate the P0.1 patch:

- `conditional_selected_call_capability_publishes_impl_binding_and_proof`: missing required owner binding in `Probe.capture`.
- `exact_case_conditional_precedence_shadows_root_requirement`: no published conditional dispatch selection.

## P0.2 diagnostic

A separate runtime build traced the exact V2 entries from the already-published P0.1 artifact. It validated the artifact and the selected catalog entries and used the same pinned Testkit and Hypothesis artifacts. The trace did not change the working branch.

All five `UnresolvableBound` cases hit the same direct `measure.quantity.quantity.Quantity.*(_)` candidate. The formal argument is displayed as `Quantity<T0, T1>`; the actual is an applied `MassTariff<<value>>` with a different nominal constructor. The receiver environment is present. Constructor mismatch yields no observation of the callable's parameter at position zero. Its only fallback is a trait bound; runtime existential fallback is unavailable. The failure is raised before bound validation or entry into the direct method body. This evidence does not implicate missing composed trait proof authority in these five first failures.

The artifact's bilateral sequence has a `TryInvokeExact` direct probe and a specialized reflected candidate. The VM probe recognizes private decline, but the dynamic generic-inference failure escapes as an ordinary runtime error. Per [the bilateral specification](../../../../../spec/lang/dispatch/bilateral-operators.md), a proven pre-entry non-applicability may decline; unresolved evidence and a failure after actual call entry may not be converted to fallback.

The representative comparison failure reaches `Money.>(_)` without passing through this inference failure boundary. `Money` declares a `PartialOrd` witness for `<=>(_)`; the artifact for `matchesOrder` contains ordinary and resolved-associated calls but no trait invocation opcodes. Inspect the case-local `PartialOrd` evidence and comparison lowering separately.

## Scratch counterfactual

A fixture-specific probe in the scratch runtime translated only the reproduced pre-entry direct mismatch to private decline. With the probe limited to `MassTariff`, three entries completed and the two production profiles progressed to the identical mismatch with `LaborTariff`. Allowing the probe for both observed nominal operands made all five selected entries complete. The `Money.>(_)` comparison still failed. The probe used explicit fixture names and is not suitable for production; it isolates the admission boundary without changing the published artifact or the active source tree.

Evidence: `/tmp/telos-p02.8pdYTW/{counterfactual-run,counterfactual-two-run}.log`. These were six selected executions per run, not a full-slice or full-suite pass.

## Repair decision

Prefer a typed, canonical pre-entry non-applicability result when the exact operand and rigid nominal parameter head are proved disjoint. Only the bilateral candidate boundary may turn that result into private decline. Do not swallow arbitrary `UnresolvableBound`, widen argument types, retry another arm, bypass evidence checks, or fall back after entering a body. The alternative is to prove an orientation impossible in the checker and lower that proof; this only covers statically closed sites and cannot replace correct runtime candidate admission. Review the shared entry/probe contract before changing it.

Required regressions: a cross-package portable `Quantity * MassTariff` call reaches the reflected candidate; a valid direct `Quantity * Quantity` still infers and uses its direct binder; an explicit send still reports failure; a genuinely undecidable binder or entered-body error remains terminal. Verify that both orientations use the one captured world.

Scratch evidence: `/tmp/telos-p01.tuWjrF/repinned-fresh-full.log` and `/tmp/telos-p02.8pdYTW/{baseline-semantic,diagnostic-run}.log`. The latter scratch directory contains the diagnostic runner and instrumentation.

## Local P0.2 correction

The residual bilateral probe now checks a unary generic member's declared, rigid applied product head against the operand's runtime product class before inference. Only a proven mismatch declines. The check runs in `TryInvokeExact`, retains the captured world, and does not run for a certified call recipe or for an ordinary explicit send. Visibility is still checked before declining. No changes were made to the generic solver or to its errors.

With the scratch-only name-based probe removed, the resulting runtime passed all five selected Ecom entries against the same authenticated P0.1 package artifact and dependencies. The sixth control still failed at the independent `Money.>(_)` comparison. This was not a new full Ecom qualification run. The raw outcomes are in `/tmp/telos-p02.8pdYTW/production-run.log`.

A reduced, fully typed toy expression selected a different lowering path and returned the direct body's value despite its disjoint formal. The executable Ecom regression remains the positive oracle for the residual `TryInvokeExact` path; do not conflate the toy's selected-call issue with this fix.

The native decline integration suite passed 21/21, including the valid direct generic product call and the explicit-send type error. The test run used the isolated Universe artifact in strict mode and did not regenerate the tracked Universe.
