# Ecom runtime dispatch follow-up

## P0.1 verification

The local sum-root applicability patch at clean branch base `d78b8b663` leaves exact-case heads intact while matching sum-root impls against the enclosing application. The pinned Ecom runtime run selected 81 of 84 catalog entries: 61 passed, 20 failed, no binary crashes. Relative to the [52/29 baseline](ecom-attribute-pinned-result.txt), nine tests moved to passing and none moved to failing. The original receiver-head mismatch and missing `OrderField` method diagnostics disappeared. Five query cases now fail later in ordering. The dedicated semantic regression and four neighboring unit tests passed.

I repeated `cargo test -p telos-semantic --test semantic conditional` on a fresh export of `d78b8b663` with no source patch: 53 passed, 2 failed, identical to the patched suite. Both failures predate the P0.1 patch:

- `conditional_selected_call_capability_publishes_impl_binding_and_proof`: missing required owner binding in `Probe.capture`.
- `exact_case_conditional_precedence_shadows_root_requirement`: no published conditional dispatch selection.

## P0.2 diagnostic

A separate runtime build traced the exact V2 entries from the already-published P0.1 artifact. It validated the artifact and the selected catalog entries and used the same pinned Testkit and Hypothesis artifacts. The trace did not change the working branch.

All five `UnresolvableBound` cases hit the same direct `measure.quantity.quantity.Quantity.*(_)` candidate. The formal argument is displayed as `Quantity<T0, T1>`; the actual is an applied `MassTariff<<value>>` with a different nominal constructor. The receiver environment is present. Constructor mismatch yields no observation of the callable's parameter at position zero. Its only fallback is a trait bound; runtime existential fallback is unavailable. The failure is raised before bound validation or entry into the direct method body. This evidence does not implicate missing composed trait proof authority in these five first failures.

The artifact's bilateral sequence has a `TryInvokeExact` direct probe and a specialized reflected candidate. The VM probe recognizes private decline, but the dynamic generic-inference failure escapes as an ordinary runtime error. Per [the bilateral specification](../../../../../../../../spec/lang/dispatch/bilateral-operators.md), a proven pre-entry non-applicability may decline; unresolved evidence and a failure after actual call entry may not be converted to fallback.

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

## Case-local ordering continuation

At `62ed4d6e7`, the focused semantic publication test reproduced the lost constructor constraint: an arm opening returned zero constraints for `where U |= Evidence<U>`. The semantic proof now retains the conformance subject, trait declaration, and ordered local arguments across case opening, branch proof, freezing, fingerprinting, and artifact relocation. Semantic-world V46 adds the conformance tag; older tags keep their encoding. The new obligation is not an executable witness and must not be added to a callable's ordinary generic evidence layout.

The fresh Archon attempt selected zero tests after the cached dependencies changed. This is not a pass. The preserved catalog artifact and matching framework digests reproduced the actual `Money.>(_)` failure through the validated direct-entry runner, while the five tariff cases still passed. See `/tmp/telos-case-evidence.Yw4ZqK/authenticated-baseline.log`.

Next checkpoint: attach the selected constructor witness to each heap case instance and give the match arm an explicit case-owned access path. `Predicate` does not retain its hidden element parameter in the sum specialization: keying evidence by the sum, variant descriptor, or caller's generic slot alone could confuse Money and OrderTime. Reuse the runtime conformance environment interner and constructor recipe authentication; validate recipe ownership and slot provenance against the matched variant. Do not infer witness authority from this V46 proof record alone.

Resolve before wiring dispatch: whether a legal witness-bearing zero-payload case can use immediate representation, and whether an escaping closure may capture case evidence through an explicit lifetime-safe representation. Absent that contract, keep executable case witness use inside the owning arm and do not forward it through caller slots. Verify different witness-bearing cases with the same canonical sum type in a single source-denied program and preserve old Universe readers and artifacts.

## Direct constructor witness retention

The constructor checker discharged GADT bounds but skipped call specialization publication because its structural target has no behavioral callable. It now publishes the checked bindings and evidence under the canonical variant-constructor identity, without turning construction into a send. The focused semantic regression went from no publications to one exact and one forwarded witness.

Direct `ConstructVariant` now materializes the checked recipe in the current captured world before removing payload values from the stack. Only the allocated heap case carries the resulting environment ID. The runtime regression verifies that two instances of the same variant and sum specialization keep distinct method handles, including through a generic forwarding call and a forced collection.

Executable schema V29 uses the existing resolved-environment side table for these sites; it does not change the opcode encoding. The loader checks that the recipe names the class-side constructor of that exact variant. The writer selects V29 only for images with constructor evidence sites.

The source-denied regression builds and loads both exact and forwarded constructor recipes, rejects a wrong-owner recipe, and rejects downgrading the image to V28. The neighboring V28 associated family round-trip still passes. The tracked Universe artifact was not changed.

Match arms still cannot consume that environment. The next step is an explicit arm-owned lookup with independently verified slot provenance, then comparison lowering for `Money.>(_)`. The match lowering also has a virtual-product fast path with no case object; it must not elide a case whose arm needs stored evidence. This change does not implement witness-bearing singleton or native representations, indirect constructor activation, or escaping case evidence.

## Match-arm witness provenance

The match checker intersected canonical proofs across alternatives but copied the first alternative's localized constraints. A mixed `Checked(_) | Unchecked(_)` arm consequently retained `Checked`'s conformance. The regression failed before the fix even though each pattern was valid. A conformance fact survives the join only when every alternative contains the exact same localized fact; alpha-similar binders from independently opened cases do not count. Single-case proofs are unchanged. This is semantic filtering, not runtime witness authorization.

Two scratch reductions against the existing CLI distinguish the ordering failures. With direct payloads `left: X` and `right: X`, `left > right` reports an existential result escape because the ordinary send has no selected requirement to establish a closed `Bool` result. With Ecom-shaped `Operand<X>` payloads and a generic `evaluate` call on each operand, checking succeeds but execution reaches ordinary `Price.>(_)`. Neither is a passing Ecom qualification run. The portable regression also checks that a direct construction immediately consumed by a match keeps its evidence site; that fixture already passed before the arm-scope change, so it does not show that scalar replacement was active.

For the first executable case-witness consumer:

1. Select the canonical trait requirement in the checker using the opened subject and the argument contract. Verify that both operands have the same case-local subject for a `Self` parameter, including after generic `evaluate` substitution. Start with an unambiguous top-level constructor pattern; do not infer an executable owner from a nested or joined constraint.
2. Publish the exact match/arm, constructor identity, conformance key, and requirement without allocating a caller generic evidence slot. Derive the case slot using the same ordered layout as constructor materialization. Trait names, selector spellings, and matching numbers alone are not evidence.
3. Lower a distinct case-owned operation using the already evaluated scrutinee. The authenticated loader must prove that its case operand comes from the successful arm and that its slot belongs to the required conformance. The VM checks the variant and reads that instance's environment. A virtual match must not remove the value when a consumer needs it. Do not fall back to an ordinary send when a certified case witness is missing.
4. Check both scratch shapes, distinct witnesses on the same variant with different outcomes, wrong-case rejection, and source-denied execution. Then rebuild the affected Ecom package against authenticated pinned dependencies and rerun the selected ordering entries.

## Source-only match-arm ordering

The checker now selects an instance ordering requirement only for two operands of the same opened constructor parameter, in an unambiguous top-level variant arm and the same activation. It verifies the requirement's `Self` parameter and declared `Bool` result. The resulting lowering edge carries the exact match, arm, variant, constructor parameter, trait, requirement, and slot. It is not a caller-slot assumption. This also repairs the false escape diagnostic for direct payload comparisons.

Generic calls had been carrying the whole localized `Operand<X>` but looking up the result by an erased canonical type. No entry associated that result with the nested rigid. While checking an order operand, the bounded repair transports the rigid through the declared argument position of a checked unary invariant `F<T> -> T` call with no explicit type arguments. It does not reverse-map a shared erased type to a rigid or assume that a covariant input fixes the binder.

The source compiler records the live scrutinee local and emits `InvokeCaseTraitRequirement`. The VM verifies the value's exact variant and uses its stored conformance environment without changing the caller frame's environment. Evidence-bearing constructor sites cannot be scalar-replaced. Portable capture explicitly refuses this new instruction pending loader authentication; it must not discard the case operand, encode it as a caller-slot invoke, or fall back to ordinary dispatch. Source-denied Ecom ordering has not been qualified.

The reduced source fixture returns `true` for `Price` and `false` for `Rank` with identical payload numbers, both directly and through `evaluate`. The vertical GADT suite passed 5/5 and the VM ADT suite passed 6/6. A package test verifies that the source-only comparison is refused rather than exported as caller-slot dispatch; the V29 constructor-only source-denied test still passes. No tracked Universe artifact was modified.
