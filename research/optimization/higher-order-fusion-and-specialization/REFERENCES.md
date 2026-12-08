# Reference agenda

HOF-R001 OCaml Flambda; R002 MLton; R003 GHC fold/build; R004 GHC stream fusion; R005 Rust iterator specialization. Secondary Flambda2 (separate compiler generation), Swift SIL, Graal/HotSpot, Scala, Lean, Futhark. Pin each independently; reuse existing IASR GHC/Swift source studies where applicable.

- [OCaml Flambda manual](https://ocaml.org/manual/5.4/flambda.html)
- [MLton closure](https://www.mlton.org/Closure)
- [Stream Fusion](https://doi.org/10.1145/1291151.1291199)
- [Rust monomorphization guide](https://rustc-dev-guide.rust-lang.org/backend/monomorph.html)

## R001 pinned OCaml

OCaml 5.4.0 [907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16](https://github.com/ocaml/ocaml/tree/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16), [license](https://github.com/ocaml/ocaml/blob/907eec0b75c5bcf0fe6da5f4b9f11c5c22995a16/LICENSE); [source map and individual dossiers](01-literature/ocaml-flambda/README.md). Local installed 5.2.1 is not Flambda-enabled. No executable test evidence.

## R005 pinned Rust

[Rust af3d95584dbddcae597890340995509a7fb47a50](https://github.com/rust-lang/rust/tree/af3d95584dbddcae597890340995509a7fb47a50); same installed compiler revision, [MIT](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/LICENSE-MIT) / [Apache-2.0](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/LICENSE-APACHE). [Source dossiers](01-literature/rust/README.md) and [executable probe](05-experiments/HOF-E007-filter-map-fold/rust-iterator-probe.md).

## R002 pinned MLton

[MLton 4906345074e3d1c494c6772ca60a0acbcb31493e](https://github.com/MLton/mlton/tree/4906345074e3d1c494c6772ca60a0acbcb31493e), upstream master commit dated 2026-11-23; repository HPND-style LICENSE retained locally. Cached source corpus: 15 compiler files + license, 6,840 compiler-source lines, 320 KiB total cache. SHA-256 verification passed. [Source dossier](01-literature/mlton/README.md). No local MLton compiler, build, IR probe or runtime benchmark.

## R003/R004 GHC and stream fusion

- GHC 9.14.2 release, 2026-12-01: https://ghc.gitlab.haskell.org/homepage/blog/20261201-ghc-9.14.2-released.html
- GHC User Guide: rewrite rules, simplifier phases/ticks, specialization controls.
- GHC 9.14 series/base source: GHC.Internal.Base and GHC.Internal.List fold/build, mapFB and filterFB rules.
- Coutts, Leshchinskiy, Stewart, "Stream Fusion: From Lists to Streams to Nothing at All", ICFP 2007, DOI 10.1145/1291151.1291199.
- haskell/vector commit 313568c7ac1f078a385c6efadd7e1f85b2bbbfa9 (2026-11-02), vector-stream/src/Data/Stream/Monadic.hs, BSD-style license. Current implementation retains existential Stream state with Yield/Skip/Done.
