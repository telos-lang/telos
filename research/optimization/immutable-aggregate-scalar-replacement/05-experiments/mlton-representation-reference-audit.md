# MLton representation regression reference audit — IASR-R007

Classification: EXTERNAL-CONFIRMED checked-in functional regression expectations, not newly executed tests or optimized IR. Pinned MLton 4906345074e3d1c494c6772ca60a0acbcb31493e, 2026-12-08. Neither mlton nor sml was found on local shell PATH. No installation or build attempted.

| Source | Expected output | Coverage |
|---|---|---|
| [deep-flatten.sml](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/regression/deep-flatten.sml) / [reference](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/regression/deep-flatten.ok) | 5 6 | Ref to pair, reassignment, recursive call, projections |
| [useless-string.sml](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/regression/useless-string.sml) / [reference](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/regression/useless-string.ok) | Empty | Conditional string selection and length, default no arguments |

These expected outputs establish test intent, not allocation counts or proof that a named pass fires. To reproduce, build a matching MLton compiler and use its regression harness. For structural qualification separately compare SSA/SSA2/RSSA dumps and a pass-enabled/pass-disabled pair with identical configuration. Exact dump flags and build commands not validated here. Measure native allocation and runtime independently. No speedup asserted.

Source cache: .artifacts/mlton-source/. See [dossier](../01-literature/mlton-representation-analysis.md).
