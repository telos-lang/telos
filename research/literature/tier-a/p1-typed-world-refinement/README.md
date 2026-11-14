# Tier A P1 — Typed world refinement

Downloaded papers and the Juliette artifact are stored in this folder. The
source links below identify the version saved.

## Downloaded

| File | Version and source |
| --- | --- |
| `BelyakovaEtAl_2020_WorldAgeInJulia_arXivExtended.pdf` | Extended version, [arXiv:2010.07516](https://arxiv.org/abs/2010.07516); OOPSLA 2020 [publication](https://doi.org/10.1145/3428275). |
| `BelyakovaEtAl_2020_JulietteWorldAgeFormalizationArtifact.zip` | Juliette Redex formalization and analysis code, [repository](https://github.com/prl-julia/juliette-wa), archive commit `1d1a2154e7b4e232ea2166fba485a3bf574ebd88`. |
| `PelenitsynEtAl_2021_TypeStabilityInJulia_arXivExtended.pdf` | Extended version of the OOPSLA 2021 paper, [arXiv:2109.01950](https://arxiv.org/abs/2109.01950); [OOPSLA publication](https://doi.org/10.1145/3485527). |
| `BiermanEtAl_2008_UpgradeJ_AuthorCopy.pdf` | Cambridge Computer Laboratory technical report UCAM-CL-TR-716, the authors' longer version of [UpgradeJ](https://doi.org/10.1007/978-3-540-70592-5_11); [report PDF](https://www.cl.cam.ac.uk/techreports/UCAM-CL-TR-716.pdf). |
| `BiermanEtAl_2003_FormalizingDynamicSoftwareUpdating_USE.pdf` | Authors' PostScript copy, converted to PDF; [original source](https://www.cl.cam.ac.uk/~pes20/formalUpdate.ps). |
| `MillsteinChambers_2002_ModularStaticallyTypedMultimethods_IandC.pdf` | Author manuscript, [source PDF](http://www.cs.ucla.edu/~todd/research/iandc.pdf), Information and Computation 175 (2002). |
| `CliftonEtAl_2000_MultiJava_OOPSLA.pdf` | Author-hosted OOPSLA 2000 paper, linked from the [UW Cecil Group paper page](https://www.cs.washington.edu/research/projects/cecil/www/Papers/oopsla00.html). |
| `StoyleEtAl_2005_MutatisMutandis_POPL.pdf` | Author-hosted POPL 2005 paper, linked from [Peter Sewell's dynamic-update publications page](https://www.cl.cam.ac.uk/users/pes20/papers/topics.html#dynamic_update). |
| `PalecznyVickClick_2001_TheJavaHotSpotServerCompiler_JVM.pdf` | Java Virtual Machine Research and Technology Symposium 2001 proceedings, [USENIX copy](https://www.usenix.org/legacy/event/jvm01/full_papers/paleczny/paleczny.pdf). |
| `WurthingerEtAl_2010_DynamicCodeEvolutionForJava_PPPJ.pdf` | Author manuscript, [source PDF](https://www.ssw.uni-linz.ac.at/Research/Papers/Wuerthinger10a/Wuerthinger10a.pdf), PPPJ 2010. |
| `ShcherbakZhereb_2026_ImplementationOfHotReloadingInCompiledLanguages.pdf` | Journal article, [DOI 10.15407/pp2026.02.077](https://doi.org/10.15407/pp2026.02.077). |
| `LiuZhong_2024_Meerkat_TypeSafeDistributedReactiveLiveUpdates_arXiv.pdf` | Four-page arXiv version, [arXiv:2407.06885](https://arxiv.org/abs/2407.06885). This concerns type-safe distributed reactive updates. |

## Not downloaded

These references did not yield a PDF from this environment. Their publication
pages are listed for retrieval where access is available.

| Paper | Source and result |
| --- | --- |
| Bezanson et al., *Julia: Dynamism and Performance Reconciled by Design* (OOPSLA 2018) | [ACM DOI 10.1145/3276490](https://doi.org/10.1145/3276490). ACM's PDF endpoint returned HTTP 403; OpenAIRE listed only that same endpoint, and an exact-title arXiv search found no result. Crossref lists the publisher version under CC BY 4.0. |
| Stoyle et al., *Mutatis Mutandis* (TOPLAS 2007) | [ACM DOI 10.1145/1255450.1255455](https://doi.org/10.1145/1255450.1255455). ACM returned HTTP 403; OpenAIRE marks it closed, and the indexed CiteSeerX copy returned HTTP 429. |
| Millstein, Reay, and Chambers, *Relaxed MultiJava* (OOPSLA 2003) | [ACM DOI 10.1145/949305.949325](https://doi.org/10.1145/949305.949325). The [UW Cecil Group page](https://www.cs.washington.edu/research/projects/cecil/www/Papers/oopsla03.html) links to an FTP host that did not resolve; the relative HTTPS PDF path returned HTTP 404. |
| Liang and Bracha, *Dynamic Class Loading in the Java Virtual Machine* (OOPSLA 1998) | [ACM DOI 10.1145/286936.286945](https://doi.org/10.1145/286936.286945). ACM returned HTTP 403; OpenAIRE marks it closed, and the indexed CiteSeerX copy returned HTTP 429. |
| Hölzle, Chambers, and Ungar, *Debugging Optimized Code with Dynamic Deoptimization* (PLDI 1992) | [ACM DOI 10.1145/143103.143114](https://doi.org/10.1145/143103.143114). ACM returned HTTP 403; OpenAIRE marks it closed, and the indexed CiteSeerX copy returned HTTP 429. |
| Castagna, Ghelli, and Longo, *A Calculus for Overloaded Functions with Subtyping* (Information and Computation 1995) | [DOI 10.1006/inco.1995.1033](https://doi.org/10.1006/inco.1995.1033). The [HAL record](https://ens.hal.science/hal-03316300v1) has no attached PDF; the Pisa handle and an OpenAIRE Elsevier mirror returned HTTP 403. |
| Chambers, *Object-Oriented Multi-Methods in Cecil* (ECOOP 1992) | [Springer DOI 10.1007/BFb0053029](https://doi.org/10.1007/BFb0053029). Springer redirected to an access page with a cookie error; the indexed CiteSeerX copies returned HTTP 429. |

## 2023–2026 search

The second pass queried OpenAlex for typed hot reload, type-safe hot reload,
and typed live updates from 2023 through 2026. It found Shcherbak and Zhereb's
2026 overview of hot reloading in compiled languages, saved above. It also
found *Meerkat* (2024), a type-safe language for distributed reactive updates.
Meerkat is adjacent work: its updates change reactive definitions and state,
rather than replacing running program code.
