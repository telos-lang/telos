# Reconciled native qualification — 2026-12-15

Branch feat/interception-isolated. The active Stable Tuples worktree was not changed.
The prior 21-file verified upstream reconciliation is recorded in
../upstream-reconcile-20261215.json. Debug CLI build completed in 4m21s
(build.log), but canonical Universe construction failed with
UnknownType(InferenceBlocked). Source-mode checking independently reproduced
that availability-contract failure (source-check.jsonl). No new Universe
artifact was admitted or substituted.

Two new artifact-independent VM kernel tests passed (kernel-mapping.log):
fixed_mapping_kernel_preserves_paired_source_contract and
fixed_mapping_kernel_rejects_collapsed_domains. They exercise permutation,
physical positional/labeled lane correspondence, distinct source/exposed
contracts, definite miss, count/routability mismatch, and collapsed domains
with equal or distinct mapped results. These are kernel tests, not end-to-end
mapper execution or proof of arbitrary nominal surface synthesis.

Broader regression: nine passed, one blocked at source compilation by the
same Universe availability failure (kernel-regression-stack-config.log).
The initial direct binary invocation omitted the configured test stack size
and overflowed; preserved as kernel-regression.log. Repeating with
RUST_MIN_STACK=33554432 reached the actual source compilation failure.

Independent benchmark: ../mediated-pilot-01/results.json records 54 validated
samples across Java, Python, and actual native Telos result transformation,
using the preserved compiler/artifact pair. No input drift or failed samples.
This is a short debug-build pilot on a shared host, not release evidence.
The new nominal mapping and typed lowering traversal have not been qualified
end to end. Keep the existing application gateway unchanged until they pass.

Next: reconcile the Universe semantic availability fix from upstream; build
an isolated Universe and run qualify-native.sh with a fresh evidence path.
Then qualify generic lowering, forced GC, nested mediation, nominal overloads,
and replace the checked application bridge only after passing those gates.
