# Tier A P2 — Conditional members under subtyping

## Papers

| File | Version and source |
| --- | --- |
| `igarashi-pierce-wadler_2001_featherweight-java_toplas.pdf` | 55-page TOPLAS paper, including the GJ extension; [Penn author copy](https://www.cis.upenn.edu/~bcpierce/papers/fj-toplas.pdf). |
| `igarashi-viroli_2006_variant-parametric-types_toplas.pdf` | TOPLAS 2006 version; [Zenodo copy](https://zenodo.org/api/records/14305107/files/fulltext.pdf/content). |
| `scherer-remy_2013_gadts-meet-subtyping_esop.pdf` | ESOP 2013 author copy; [arXiv:1301.2903](https://arxiv.org/abs/1301.2903). |
| `scherer-remy_2012_gadt-meet-subtyping_inria-rr8114.pdf` | Extended INRIA technical report RR-8114; [arXiv:1210.5935](https://arxiv.org/abs/1210.5935). |
| `bruce-cardelli-castagna-etal_1995_on-binary-methods_tapos.pdf` | Penn author PostScript converted to PDF; [source](https://www.cis.upenn.edu/~bcpierce/papers/binary.ps). |
| `wadler-blott_1989_how-to-make-ad-hoc-polymorphism-less-ad-hoc_popl.pdf` | Wadler author PostScript converted to PDF; [source](https://homepages.inf.ed.ac.uk/wadler/papers/class/class.ps). The copy is dated October 1988. |
| `bottu-etal_2019_coherence-of-type-class-resolution_icfp.pdf` | [arXiv:1907.00844](https://arxiv.org/abs/1907.00844). |
| `oliveira-etal_2010_type-classes-as-objects-and-implicits_oopsla.pdf` | EPFL repository copy; [source](https://infoscience.epfl.ch/bitstreams/aa4aca97-f310-447a-b12f-7e9232e30c02/download). |
| `kennedy-pierce_2007_on-decidability-of-nominal-subtyping-with-variance_fool-wood.pdf` | Penn author copy; [source](https://www.cis.upenn.edu/~bcpierce/papers/variance.pdf). |
| `muehlboeck-tate_2017_sound-gradual-typing-is-nominally-alive-and-well_oopsla.pdf` | ANU repository copy; [source](https://openresearch-repository.anu.edu.au/bitstreams/d4c08fb5-0b9d-47ad-a51d-75d22c5b0e87/download). |
| `zappa-nardelli-etal_2018_julia-subtyping-a-rational-reconstruction_oopsla.pdf` | HAL author copy; [source](https://inria.hal.science/hal-01882137/file/paper.pdf). |
| `bruzzone-cazzola_2026_meta-monomorphizing-specializations_arxiv.pdf` | Federico Bruzzone and Walter Cazzola, “Meta-Monomorphizing Specializations,” arXiv v2; [arXiv:2602.12973](https://arxiv.org/abs/2602.12973). Citation details are in `bruzzone-cazzola_2026_meta-monomorphizing-specializations.source.txt`. |
| `racordona-flesselle-pham_2026_state-of-coherence-in-the-land-of-type-classes_programming-journal.pdf` | Dimi Racordona, Eugene Flesselle, and Cao Nguyen Pham, “On the State of Coherence in the Land of Type Classes,” [Programming Journal 10(15)](https://doi.org/10.22152/programming-journal.org/2026/10/15); [arXiv:2502.20546](https://arxiv.org/abs/2502.20546). Citation details are in `racordona-flesselle-pham_2026_state-of-coherence-in-the-land-of-type-classes.source.txt`. |

Not downloaded:

- Igarashi and Viroli, *Variant Parametric Types* (ECOOP 2002): the Springer record is titled “On Variance-Based Subtyping for Parametric Types”; [Springer page](https://link.springer.com/chapter/10.1007/3-540-47993-7_19) reports access unavailable, and no repository copy was found.
- Kennedy and Syme, *Design and Implementation of Generics for the .NET CLR* (PLDI 2001): the [ACM PDF](https://dl.acm.org/doi/pdf/10.1145/378795.378797) returned HTTP 403; repository metadata reports closed access, and no open author copy was found.

## Language and implementation sources

| File | Source |
| --- | --- |
| `rust-1210-impl-specialization-rfc.md` | [RFC 1210](https://github.com/rust-lang/rfcs/blob/master/text/1210-impl-specialization.md). |
| `rust-2017-shipping-specialization.md` | Aaron Turon, “[Shipping specialization: a story of soundness](https://aturon.github.io/tech/2017/07/08/lifetime-dispatch/).” |
| `rust-2018-sound-ergonomic-specialization.md` | Aaron Turon, “[Sound and ergonomic specialization for Rust](https://aturon.github.io/tech/2018/04/05/sound-specialization/).” |
| `rust-2018-maximally-minimal-specialization.html` | Niko Matsakis, “[Maximally minimal specialization: always applicable impls](https://smallcultfollowing.com/babysteps/blog/2018/02/09/maximally-minimal-specialization-always-applicable-impls/).” |
| `rust-issue-31844-specialization.html` | Rust tracking issue [#31844](https://github.com/rust-lang/rust/issues/31844). |
| `rustc-min-specialization-unstable-book.html` | Rust Unstable Book, [`min_specialization`](https://doc.rust-lang.org/nightly/unstable-book/language-features/min-specialization.html). |
| `rust-2026-specialization-project-goal.html` | Rust 2026 [specialization goal](https://goals.rust-lang.org/2026/specialization.html). |
| `swift-se0143-conditional-conformances.md` | Swift evolution [SE-0143](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0143-conditional-conformances.md). |
| `swift-dynamic-casting.md` | Swift repository [`DynamicCasting.md`](https://github.com/swiftlang/swift/blob/main/docs/DynamicCasting.md). |
| `swift-protocol-extension-dispatch.md` | Swift book, [Protocols](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/protocols/). |
| `swift-wwdc24-explore-swift-performance.html` | Apple WWDC24, [Explore Swift performance](https://developer.apple.com/videos/play/wwdc2024/10217/); transcript compares dynamic dispatch for requirements with static dispatch for protocol-extension declarations. |
| `scala3-given-instances.html` | Scala 3 [Given Instances](https://docs.scala-lang.org/scala3/reference/contextual/givens.html). |
| `scala3-implicit-resolution.html` | Scala 3 [Changes in Implicit Resolution](https://docs.scala-lang.org/scala3/reference/changed-features/implicit-resolution.html). |
| `kotlin-keep-0367-context-parameters.md` | Kotlin KEEP [0367](https://github.com/Kotlin/KEEP/blob/main/proposals/KEEP-0367-context-parameters.md). |

A focused search found no formal paper specifically on Swift conditional-conformance semantics. “Optimization of Swift protocols” (2019) concerns dispatch and performance instead, so it was not added as a match.
