# Lean/Koka reuse reference audit — IASR-R008

Classification: EXTERNAL-CONFIRMED checked-in test expectations and inputs, not new execution. Pinned Lean c424912319b52b861827f510a0299e9071272ebe; Koka a73c1c107e6371bcc7afa1167e0c50a75bc1df40; acquisition 2026-12-08. No lean, lake or koka executable found on local PATH. No installation or build attempted.

| Fixture | Expected evidence / intent |
|---|---|
| [Lean simple_reuse.lean](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/tests/elab/simple_reuse.lean) | guard_msgs expects borrowed Option argument in inferBorrow trace; not a direct reuse count |
| [Lean reusebug.lean](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/tests/compile/reusebug.lean) / [output](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/tests/compile/reusebug.lean.out.expected) | Expression reassociation with shared variable; output (1 + ((2 * x) + x)) |
| [Koka reuse1.kk](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/test/parc/reuse1.kk) | Unzip list into two accumulators; input only |
| [Koka reuse-spec1.kk](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/test/parc/reuse-spec1.kk) | Tree balancing; input only |
| [Koka parc-closure-reuse.kk.out](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/test/parc/parc-closure-reuse.kk.out) | Transformed Core drops closure f then constructs Pt; negative reuse expectation because capture layout not established |

Future reproduction requires pinned source-built compilers and matching test harnesses. Capture optimized LCNF/Core and generated C, compare reuse-enabled and disabled treatments, verify semantic results and measure allocation counts and field stores separately. Exact build/dump flags not validated. No passing-run, dynamic reuse, performance or parity claim.

See [dossier](../01-literature/lean-and-koka-reuse.md).
