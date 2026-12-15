# Checked pack caller-frame and canonical provider qualification

Date: 2026-12-15. Branch: feat/stable-tuples-closure. Baseline checkpoint:
d1847940e (P5.5–P5.7), with subsequent concurrent proof changes. This is
an uncommitted working-tree continuation; head.txt is not a claim that the
new code is in HEAD. Existing V74 producer evidence remains a proposed
schema extension. No executable schema allocation or V47 compatibility
gate relaxation was performed.

## Implemented

- Source-derived nested template specialization: export actual checked
  complete-pack binders and runtime type roots, compile replay and complete,
  invoke one inner checked send from different concrete caller frames.
  Check binder owner/kind, physical values, ordered labels, result descriptor
  equivalence, and empty Unit.
- Qualified module-descriptor and selective-import forwarding: resolve a
  zero-fixed-prefix complete-rest capability and preserve caller binder
  identity. Existing selective-import resolution for other rest signatures
  remains separate from checked pack authority.
- Publish a CompilerGeneratedRead requirement for the canonical provider
  module; consume the finalized LinkedReadSpec::Module slot during lowering.
  No new linked read is invented by the compiler.
- Independently authenticate the actual receiver stack producer through
  scratch slots against the lexical module or exact canonical linked module
  read. Require exact registered module object, provider-owned direct
  complete-rest closure and retained callable metadata at runtime.

## Code locations

- telos-semantic/src/checker/expression.rs
- telos-semantic/src/phase_evidence.rs
- telos-semantic/tests/semantic/incremental/module_functions.rs
- telos-core/src/compiler/lib/expr.rs
- telos-core/src/vm/dispatch.rs
- telos-core/src/artifact/validate.rs
- telos-core/src/artifact/validate/tuple_flow.rs

## Receipts and limitations

Debug builds, existing sccache configuration, CARGO_INCREMENTAL=0,
RUST_MIN_STACK=33554432 for tests. No release build or shared Universe
artifact replacement.

- retry.log: source-derived local caller-frame witness, 1 passed.
- imported-semantic2.log: semantic symbolic-link witness, 1 passed.
- provider-check.log: debug library check succeeded.
- provider-artifact.log: 3 passed (direct independent P7 validator).
  This includes 11 local and 14 foreign-provider mutation cases plus
  the prior exact-literal/lane-projection witness. The foreign-provider
  test deliberately exercises P7 independently of the portable codec.
- provider-kernel2.log: 4 passed (closed-recipe capture, actual caller-frame
  substitution, real qualified/selective import forwarding using finalized
  two-module reads, forged provider receiver rejection).
- initial.log, imported-semantic.log: initial test compilation and legacy
  link-fixture failures, corrected. provider-kernel.log and
  provider-backtrace.log: kernel-only error wrapping panicked because the
  source-installed Error layout was absent. Negative-control fixture supplies
  the expected four slots; production error handling was not changed.

The two-module kernel witness finalizes only the provider/consumer runtime
requirements, not a complete Universe/package graph. It exercises genuine
source checking, metadata export, semantic lowering, canonical read
materialization and VM activation; it does not claim a source-denied
package round trip.

Executable V47 image validation still requires owner.module == source.module.
Cross-module executable wire admission therefore remains blocked pending
the single integration owner's compatibility/schema decision. The P7
candidate is not sufficient to bypass that gate. V74 remains pending
integration approval. No source-denied package execution or full tuple
corpus was run in this slice. Prior Universe bootstrap incompatibilities
are historical blockers, not fresh failures.

## Next

1. Coordinate executable cross-module compatibility with integration owner,
   preserving V47's local-only admission and adding strict provider read
   authority plus roundtrip/mutation tests under the assigned new profile.
2. Qualify composed getter + Range-slice operand evidence and immutable
   local binding producers; do not infer provenance from type equivalence.
3. Extend primitive literal producer controls beyond the integer witness.
4. Validate foreign provider aliases/re-exports and mixed scalar+expansion
   calls beyond the tested expansion-only complete-rest profile.
5. Run source-denied package fixture and corpus once compatible canonical
   Universe and metadata schema are available.

Keep unrelated working-tree changes intact. Do not stage this entire
mixed-owner worktree.

## Final regression rerun

After preserving ordinary selective-import rest resolution:
- module-regression.log: 10/10 module-function incremental tests passed.
- final-kernel.log: 4/4 passed.
- final-artifact.log: 3/3 passed.
All three commands exited successfully. The final artifact tests still
exercise P7 directly; they do not bypass or change portable V47 admission.

## Published integration candidate

The Tuple-owned hunks were extracted without touching the shared index.
Source checkpoint ea2038276e5f73b6af6a216bae9dc2771af5af7f and raw receipt
commit 096f9f12759721fde5528fcba62735c055488dd3 were pushed to
feat/stable-tuples-pack-authority-candidate. Both receipt manifests verify.
The isolated candidate checkout passes cargo check -p telos-core --lib
(see isolated-candidate-check.log). This is a compile check, not a rerun
of the previous shared-worktree test receipts. V74 is still a proposal.
