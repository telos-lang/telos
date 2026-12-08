# IASR reference agenda

Priority source investigations (not yet audited or revision-pinned): LLVM SROA; GHC Constructed Product Result and worker/wrapper; Swift SIL aggregate and ownership transformations; OCaml Flambda unboxing; Graal partial escape analysis and virtual objects; MLton representation analysis. Lean and Koka constructor reuse provide adjacent comparison.

Record immutable primary-source links, revision, paths/symbols, license and study status as each is inspected. Reuse shared language dossiers under ../references/.

## Pinned LLVM implementation — IASR-R001

- Revision: [57539418bae45e3c972e8f4f0a88577f807e8697](https://github.com/llvm/llvm-project/tree/57539418bae45e3c972e8f4f0a88577f807e8697); accessed 2026-12-08; Apache-2.0 WITH LLVM-exception.
- [SROA.cpp](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp), [SROA.h](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/include/llvm/Transforms/Scalar/SROA.h), [mem2reg implementation](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Utils/PromoteMemoryToRegister.cpp), [pass pipeline](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Passes/PassBuilderPipelines.cpp), [basictest](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/basictest.ll), [phi-and-select](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/phi-and-select.ll).
- Study: [llvm-sroa.md](01-literature/llvm-sroa.md), first source-audit checkpoint; deeper branch analysis and test execution pending.
- Local ignored source cache: .artifacts/llvm-source/llvm/.

## Pinned GHC implementation — IASR-R002/R003

- GHC 9.12.2 release peeled commit [383be28ffdddf65b57b7b111bfc89808b4229ebc](https://github.com/ghc/ghc/tree/383be28ffdddf65b57b7b111bfc89808b4229ebc); [license](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/LICENSE).
- [CprAnal.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs), [Types/Cpr.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Types/Cpr.hs), [WorkWrap.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap.hs), [WorkWrap/Utils.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs), [Pipeline.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/Pipeline.hs).
- Original CPR paper: [DOI 10.1017/S0956796803004751](https://doi.org/10.1017/S0956796803004751) (source reference, full paper audit pending).
- Studies: [CPR](01-literature/ghc-constructed-product-result.md), [worker/wrapper](01-literature/ghc-worker-wrapper.md).
- Independent locally installed GHC 9.14.1 [Core probe](05-experiments/ghc-cpr-core-probe.md); not a pinned-version execution or performance benchmark.

## Pinned Swift implementation — IASR-R004

- Swift 6.2.3 release [484e622d1c0afcae5b12a31c090a74ad0901e44f](https://github.com/swiftlang/swift/tree/484e622d1c0afcae5b12a31c090a74ad0901e44f); [license](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/LICENSE.txt).
- [SILSROA](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILSROA.cpp), [SILMem2Reg](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILMem2Reg.cpp), [PredictableMemOpt](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Mandatory/PredictableMemOpt.cpp), [Ownership](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/docs/SIL/Ownership.md), [SimplifyInstruction](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Analysis/SimplifyInstruction.cpp), [pipeline](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/PassManager/PassPipeline.cpp).
- [SROA OSSA regressions](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/sroa_ossa.sil), [mem2reg nontrivial OSSA regressions](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/mem2reg_ossa_nontrivial.sil).
- [Study](01-literature/swift-aggregate-optimization.md); [Apple Swift 6.3.2 independent IR probe](05-experiments/swift-aggregate-ir-probe.md).

## Pinned OxCaml / Flambda2 implementation — IASR-R005

- [Source snapshot 530620aa29a063f3867016eddc3e06be4a43d485](https://github.com/ocaml-flambda/flambda-backend/tree/530620aa29a063f3867016eddc3e06be4a43d485); [license](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/LICENSE).
- Primary source inventory and immutable line anchors in [ocaml-unboxing.md](01-literature/ocaml-unboxing.md).
- [Regression reference audit](05-experiments/flambda2-unboxing-reference-audit.md); expected dumps inspected, not executed.

## Pinned Graal implementation — IASR-R006

- [Source snapshot 8644eaea776711e02bc319e81a9c4416495f2e80](https://github.com/oracle/graal/tree/8644eaea776711e02bc319e81a9c4416495f2e80); [license](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/LICENSE).
- [Stadler et al., CGO 2014](https://research.jku.at/en/publications/partial-escape-analysis-and-scalar-replacement-for-java/), [Oracle publication summary](https://labs.oracle.com/pls/apex/f?p=94065%3A10%3A3604903697731%3A4467), [Stadler thesis landing page](https://ssw.jku.at/Research/Papers/Stadler14PhD/).
- [Source dossier](01-literature/graal-partial-escape-analysis.md), [reference audit](05-experiments/graal-pea-reference-audit.md). Tests inspected, not run.

## Pinned MLton implementation — IASR-R007

- [Source snapshot 4906345074e3d1c494c6772ca60a0acbcb31493e](https://github.com/MLton/mlton/tree/4906345074e3d1c494c6772ca60a0acbcb31493e); [repository LICENSE](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/LICENSE).
- [LocalFlatten](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/local-flatten.fun), [Flatten](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/flatten.fun), [Useless](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/useless.fun), [DeepFlatten](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/deep-flatten.fun), [PackedRepresentation](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/packed-representation.fun), [Monomorphise](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/xml/monomorphise.fun).
- [Dossier](01-literature/mlton-representation-analysis.md), [regression reference audit](05-experiments/mlton-representation-reference-audit.md). No local test execution.

## Pinned Lean and Koka implementations — IASR-R008

- [Lean snapshot c424912319b52b861827f510a0299e9071272ebe](https://github.com/leanprover/lean4/tree/c424912319b52b861827f510a0299e9071272ebe); [LICENSE](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/LICENSE).
- [Koka snapshot a73c1c107e6371bcc7afa1167e0c50a75bc1df40](https://github.com/koka-lang/koka/tree/a73c1c107e6371bcc7afa1167e0c50a75bc1df40); [LICENSE](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/LICENSE).
- [Counting Immutable Beans (IFL 2019)](https://arxiv.org/abs/1908.05647); [Perceus (PLDI 2021)](https://doi.org/10.1145/3453483.3454032).
- [Source dossier](01-literature/lean-and-koka-reuse.md), [reference audit](05-experiments/lean-koka-reuse-reference-audit.md). No upstream test execution.
