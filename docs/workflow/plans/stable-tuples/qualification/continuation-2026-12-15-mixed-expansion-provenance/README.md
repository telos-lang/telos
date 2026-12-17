# Mixed complete-expansion provenance continuation

Branch feat/stable-tuples-closure; baseline HEAD 50f88bba8. Dirty shared worktree, concurrent semantic builds observed. Debug builds only, configured Rust flags and sccache retained, CARGO_INCREMENTAL=0 for compilation. No staging, commits, pushes, release build, or artifact regeneration in this tranche.

## Implementation

Extend the previous sole-complete-expansion source transfer to a final complete Tuple contribution after scalar prefixes. CompleteTupleSource records its Value plus positional and labeled starting offsets before copying. Later builder writes revoke it. GC traces the original source while builder-owned; InvokePack roots it during dispatch. Rest reshaping checks checked-add lane census, ordered suffix labels and raw operand identity before modifying the stack. Only residual lanes wholly covered by the authenticated source may project a view; other captures retain existing value-derived construction. This does not claim general mixed/multiple-expansion component authority, scalar argument type authority, virtual window provenance, native or attributed forwarding, or portable recipe admission.

## Qualification

- Strict runtime tests: three relevant regressions pass. The initial broad filter also selected a pre-existing descriptor test that needs source bootstrap and failed under TELOS_DENY_SOURCE_BOOTSTRAP; exact relevant tests rerun independently and pass.
- Dedicated mixed-expansion.telos witness: passes in both ProductOptimizationMode values, via stable_tuple_mixed_expansion_preserves_checked_source_in_both_modes. Initial witness used invalid syntax (complete expansion after a labeled argument); corrected to legal positional-prefix expansion and reran on the same debug test binary. The independent two-lane offset/mismatch control is in the runtime unit test.
- Original corpus: 54 passed, 8 failed; same four fixtures in both modes as previous baseline. The corpus.log includes the initial invalid independent witness, which is superseded by strict-corrected-witness.log; canonical corpus counts exclude that witness.
- Migration check: 38 fixtures, 527 canonical directives, zero drift. git diff --check passed.
- These are worktree-level results, not isolated A/B evidence. Pinned Universe freshness, full G8 and source-free artifact qualification remain open.

## Next step

Introduce a distinct checker-issued actual argument contribution product for scalar entries. Do not use ProvenSendContract.arguments (the admitted callable contract). Inspect apply_non_generic_callable, apply_generic_callable_in_context, ApplicationArgument::checked_source_expression, the expression publication and invalidation paths in checker/context.rs, and the existing CallerArgumentSlots/CheckedCaseCallArgumentBinding models. Export exact per-producer type recipes, attach to validated executable send/assembly sites, preserve physical lane mapping and instantiated generic context, and consume only authenticated residual components. Distinguish unavailable evidence from checked Any. Then extend to arbitrary mixed contributions and virtual windows, qualify direct Bool vs singleton identity, nested forwarding and artifact mutations. The four remaining fixture failures are unchanged. See the previous continuation report and impl-spec/06, specs 16–18, 24, 27, 29–30, 36, 38.
