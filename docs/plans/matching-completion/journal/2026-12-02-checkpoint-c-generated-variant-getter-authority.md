# Checkpoint C — generated variant getter authority and runtime coverage (2026-12-02)

Worktree: const-data; branch feat/const-data. No commits or staging.

## Implementation

- Enum behavior marks generated payload getters explicitly. Shared generated-callable publisher records EnumDeclaration ownership for signature and contract. Session replay protects source-generated enum products from stale baseline replay; removed generated getters retire without discarding source replacements.
- Six-revision regression verifies cold/warm signature, contract, fingerprint and dependency agreement across type changes, renaming, slot-only conversion, re-addition and owner deletion.
- LSP completion regression covers nested qualified products and type tests.
- R08 native empty-list specialization, missing evidence, existential unwrapping and exact native Option cases; R10/R11 keyed typed record remainder tests; R12 repeated traversal edges, exact-value costs and depth boundary. No expansion of total TestOf admission.

## Verification

- Canonical-image immutable-leaf fingerprint mismatch independently reproduced and fixed; 1/1 passes.
- Incremental getter regression 1/1; generated-callable filter 9/9; LSP nested completion 1/1; workspace check all targets succeeds.
- ADT semantic sweep 373 passed, 3 failed, 10 ignored. Failures: contextual_returns::bare_variant_without_an_independent_owner_remains_unresolved (AssociatedGenericUnderconstrained vs NameUnresolved); defaulted_properties::defaulted_data_body_property_is_published_as_a_value_component (parser rejects body brace); existentials::exact_case_elimination_reopens_hidden_locals_without_changing_canonical_case (constructor exact case absent). Baseline not isolated; no expectations changed.
- Core r08 filter 3/3; r12_runtime_certification 1/1.
- Full semantic library not rerun. No fresh Universe or G3/G4 certification.
- Remaining T15 issue: static query budget can exceed fixed runtime 65,536 certification steps; align per-root ceiling and accounting before broader admission. Runtime boundary tests do not prove static/runtime agreement. T14 exact-case metadata schema and T16 canonical intersection representation remain unratified. Source-denied structural coverage and substantial guest verification outstanding.
- Logs /tmp/telos-c1-{fingerprint-fix2,getter-incremental,adt-semantic,getter-regressions,lsp-completion,workspace-check-final,r08-cont,r12-cont}-20261202.log.
- Staged diff preserved: 17 entries; SHA256 af1a24fd2505b005dff30f78f1fc156f19e3f0e65106195ab9dddf3afc4cb4ee.

Additional broad membership rerun: direct test-binary invocation aborted with stack overflow (does not inherit Cargo config RUST_MIN_STACK=33554432); configured Cargo rerun showed 14 passes, six tests still running over 60 seconds. Stopped the rerun without a final suite result. Focused R08/R12 receipts remain valid. Logs /tmp/telos-c1-membership-{direct,cargo}-20261202.log.
