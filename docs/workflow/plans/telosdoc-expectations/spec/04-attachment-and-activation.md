# Attachment, activation and phase requirements

**Depends on:** 01, 03. **Owns:** source sites and observation responsibility.

A contiguous outer doc block attaches to the immediately following supported syntactic construct in the same lexical region, including through that construct's declaration attributes. An inner module doc block attaches to the module. The attachment is established from original trivia, AST and exact ranges; not a text scan for the next let or a name lookup. No drift across unrelated statements, scope boundaries or separated blocks. Unsupported or ambiguous targets fail verification.

| Construct | Observation root |
| --- | --- |
| let/var/const with initializer | checked initializer root, not binding name |
| direct expression statement or implicit final expression | expression root |
| return with operand | returned expression root |
| assignment | checked statement or its value root only where semantics define it |
| declaration without evaluated expression | diagnostic; no runtime value by default |
| module docs | whole-case output, diagnostic and failure contract |

For type.binding only, a binding declaration's canonical binding product is the root. Other type observations use the actual checked expression under ordinary language context, including an explicit annotation or return context if present; expectations themselves add none. Tuple evidence attaches to the exact outer checked root, after transparent grouping only. Do not search descendants for matching evidence. A call to System.print observes the call result for value, not its argument; output is a separate observation.

Use owner-qualified canonical module, declaration/body identity and expression/statement identity, source revision and source range. Occurrence identity must distinguish shadowing, closures, same-line expressions, generic bodies and repeated runtime executions. Store observation ID independently of payload content for reporting; source and checked-product generations must agree. No source rewrite, synthetic variable or assertion call. Source syntax recovery must not attach an expectation to a guessed construct.

## Activation

Ordinary compilation recognizes docs without expectation execution; no default test registration. An independently selected module test activates the expectations in its entry module and the test-owned support graph, excluding shared production/dependency expectations unless an explicit verification context selects them. The case must declare or derive a successful processing contract even with zero expectations. A suite case activates semantic/runtime expectations lexically owned by its selected callable (including local closures). Shared suite helper expectations can be exercised explicitly in a separate module test or dedicated verification context; mere transitive invocation does not make every other helper expectation a required observation. This is a deliberately conservative initial ownership rule. An independent module test may use generic helper bodies anywhere in its owned graph; all active runtime sites must execute. Selected/deselected case boundaries must remain independent. Shared suite initializer output is not silently attributed to each callable.

Semantic checks observe generic declaration context once per canonical body, not one arbitrary runtime specialization. Runtime occurrences retain execution identity; every executed active occurrence must match and at least one must execute. A required site that cannot execute in the selected case is not successful; split tests or change activation explicitly. No implicit optional or sampled observation.

Module-wide output/error expectations are supported for independent module tests; a suite module has no single case boundary, so module-wide behavioral expectations on suites are invalid initially. Case-level docs on a callable can describe its case-wide output/error, with the existing runtime harness still enforcing its outcome. Negative compiler diagnostics belong to independent module tests, not a callable in a suite that must compile successfully.

## Phase calculation

| Contract | Minimum stage |
| --- | --- |
| parse diagnostic | parse |
| semantic diagnostic, type, binding type, static product, Tuple fact | check |
| lowering diagnostic | compile |
| value, runtime type, class, stdout, stderr, error | run |

Auto selects the maximum required stage, or run if no expectations. Explicit phase must satisfy every required observation; contradictory requirements are configuration errors. Expected rejection has one intended terminating phase; a warning is not rejection. No runtime observation can pass in a compile-negative case. Earlier successful semantic observations may coexist with an expected later failure only if the actual evidence exists. For a rejected body, required checked facts unavailable due to rejection remain blocked; never claim success from partial absence.

Positive migrated runtime fixtures explicitly retain phase.run even if enrichment adds only type observations. Source parse negatives use module-level directives and valid headers. Static-only tests need no VM startup. Scope-limited activation and artifact profile identities must be established before lowering.
