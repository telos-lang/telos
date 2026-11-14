# P6: Budgets are semantics

## Papers

| File | Source and version |
| --- | --- |
| `grigore-2017-java-generics-are-turing-complete-arxiv-1605.05274.pdf` | Radu Grigore, “Java Generics Are Turing Complete,” POPL 2017, pp. 73–85. The saved PDF is arXiv v2 (2016-11-07): [arXiv record](https://arxiv.org/abs/1605.05274), [v2 PDF](https://arxiv.org/pdf/1605.05274v2). Publication DOI: [10.1145/3009837.3009871](https://doi.org/10.1145/3009837.3009871). |
| `hammer-etal-2014-adapton-pldi2014-author-final-draft.pdf` | Matthew A. Hammer, Khoo Yit Phang, Michael Hicks, and Jeffrey S. Foster, “Adapton: Composable, Demand-Driven Incremental Computation,” PLDI 2014, pp. 156–166. Saved copy: author final draft. Publication record: [10.1145/2594291.2594324](https://doi.org/10.1145/2594291.2594324). |

## Budget and instantiation-limit sources

| File | Official source and pinned version |
| --- | --- |
| `zig-setEvalBranchQuota.source.txt` | Zig master at `738d2be9d6b6ef3ff3559130c05159ef53336224` (2025-11-27). Snapshot includes the language reference, builtin registration, semantic implementation, and example. [Reference](https://github.com/ziglang/zig/blob/738d2be9d6b6ef3ff3559130c05159ef53336224/doc/langref.html.in#L5329-L5345); [implementation](https://github.com/ziglang/zig/blob/738d2be9d6b6ef3ff3559130c05159ef53336224/src/Sema.zig#L5425-L5431). |
| `lean-maxHeartbeats.source.txt` | Lean 4 master at `62e0cf067af1febf28eee560a43bd4f72d23bfaa` (2026-11-13). Snapshot includes the option declaration and the user-facing/internal heartbeat scale. [Option declaration](https://github.com/leanprover/lean4/blob/62e0cf067af1febf28eee560a43bd4f72d23bfaa/src/Lean/CoreM.lean#L30-L33); [scale](https://github.com/leanprover/lean4/blob/62e0cf067af1febf28eee560a43bd4f72d23bfaa/src/Lean/CoreM.lean#L287-L288). |
| `ghc-reduction-depth.source.txt` | GHC master at `1543f834476ca41338df87e74dfa3477279486a9` (2026-11-12). Snapshot covers flag handling, the stored limit/default, and solver depth checks. [Flag](https://github.com/ghc/ghc/blob/1543f834476ca41338df87e74dfa3477279486a9/compiler/GHC/Driver/Session.hs#L1778-L1780); [depth check](https://github.com/ghc/ghc/blob/1543f834476ca41338df87e74dfa3477279486a9/compiler/GHC/Tc/Types/CtLoc.hs#L123-L125). |
| `rust-PR-103877.patch` and `rust-PR-103877.source.txt` | Official Rust PR [#103877](https://github.com/rust-lang/rust/pull/103877), “Replace const eval limit by a lint and add an exponential backoff warning.” The patch is the upstream PR diff; it was merged as `23f93a1266e0530445db590c15e0bb5c1c624eb6`. |
| `rust-1.72-release-notes.md` and `.source.txt` | The Version 1.72.0 section from the official Rust release notes, pinned to tag commit `5680fa18feaa87f3ff04063800aec256c3d4b4be` (2023-08-24). [Release notes](https://github.com/rust-lang/rust/blob/1.72.0/RELEASES.md#1.72.0-Language). |
| `typescript-instantiation-limit.source.txt` | Pointer to current TypeScript `main` at `2244019f63dd796034a86f4024b84685a442736b` (2026-11-13), `tsc/internal/checker/checker.go`. [Limit check](https://github.com/microsoft/TypeScript/blob/2244019f63dd796034a86f4024b84685a442736b/tsc/internal/checker/checker.go#L22820-L22831). |

## Unavailable items

No full copy of either optional book was found from an official or openly licensed source. The citations and source-access findings are in [`reference-books-optional`](../../reference-books-optional/README.md).
