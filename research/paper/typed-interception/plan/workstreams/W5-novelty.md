# W5. Novelty and related work

**Goal:** a defensible verdict on what is new, based on reading the papers and not their abstracts.
**Due:** M1. **Depends on:** nothing. **This workstream can end the project.**

## The question

Does any prior work establish, in an equivalent form, that mediating a **runtime-selected overload** with a **result-changing** handler requires an index that separates the selected branches?

## Tasks

### W5.1 Complete the library
Seven papers and one specification are in [p3-arm-indexed-interception](../../../../literature/tier-b/p3-arm-indexed-interception/README.md). Add these:

| Work | Why | Status |
|---|---|---|
| Bodden, Tanter, Inostroza, *Join Point Interfaces for Safe and Flexible Decoupling of Aspects*, TOSEM 2014 | Main threat: typed around advice with multimethod-like dispatch on join point types | [PDF available](https://repositorio.uchile.cl/xmlui/bitstream/handle/2250/126984/Join-point-interfaces-for-safe-and-flexible-decoupling-of-aspects.pdf?sequence=1) |
| Jagadeesan, Jeffrey, Riely, typed parametric polymorphism for aspects, SCP 2006 | Typed `proceed` | Download failed earlier; retry or use a library copy |
| AspectML and related polymorphic, type-analyzing advice | Advice that inspects types, close to reified `Site::Result` | To locate |
| Castagna, Ghelli, Longo, λ& | Result covariance for runtime-selected overloads | To locate |
| Cecil or MultiJava typing | Typed multimethods and next-method calls | To locate |
| Typed operation algebras: higher-kinded data, handlers as natural transformations | The closest functional analogue of `FR` over an operation index | To locate |

### W5.2 Fill the comparison matrix
One row per work, each cell backed by a section or theorem number:

| Column | Question |
|---|---|
| Selection | Is the operation's type chosen at run time from an open family? |
| Two views | Are the caller's type and the selected type kept apart? |
| Result change | Can the handler return a different type than the target? |
| Index | What indexes the handler's result type? |
| Boundary | Is there a theorem about when the caller's view is enough? |
| Enforcement | Static, dynamic or none? |

Save it as `related-work-matrix.md` beside [paper.md](../../paper.md).

### W5.3 Try to encode the result elsewhere
Try to express the TI-N1 example in Join Point Interfaces and in one functional encoding with a type-indexed operation family. For each, record whether the unsound handler is rejected, and by which rule. If a known rule already rejects it for the same reason, the contribution is the application to open overloads, and the paper must say that.

### W5.4 Search for later work
Cover OOPSLA, ECOOP, POPL, PLDI and ICFP from 2014 to 2026: typed proxies, membranes, interposition, typed advice and handler typing. The lists in [recent-work-to-watch](../../../../literature/recent-work-to-watch/README.md) are a start.

### W5.5 Write the verdict
One page: what is new, what is an application of known ideas, what is withdrawn. Update C1 in [claims.md](../claims.md) to match.

*Done when:* someone who did not write the paper has tried to refute the verdict from the matrix.
