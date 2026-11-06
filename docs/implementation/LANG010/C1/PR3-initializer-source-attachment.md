---
id: LANG010.C1.PR3
kind: prerequisite-plan
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# Canonical initializer-local source attachment

P2.T9 is blocked before provider construction because the canonical Universe
export cannot find a source attachment for `LineMap.init`'s local `sub`.
This prerequisite repairs the semantic source product independently of P2.
The starting revision is `04e600bb9b53ac38325e701e7276560ad1a21434`.

## Fixed boundaries

- A body-local binding needs exact canonical source authority before artifact
  export. Do not infer authority in export from a name or range and do not
  special-case `LineMap`.
- A callable's declaration signature owner and its lexical source owner are
  separate questions. An initializer's public factory may own its signature
  while its hidden initializer body owns lexical sites. Verify the live
  identities before changing their mapping; use canonical constructor products
  where applicable, not selector heuristics.
- Preserve generated receiver authority, existing source attachments, and the
  strict artifact checks. Leave `artifacts/universe.telosc` untouched.

## Work and gates

1. Reproduce the missing attachment in a minimal semantic initializer fixture.
   Inspect the initializer, factory, source owner, source callable and formal
   binding identities to establish the first mismatch.
2. Repair the owning source-index construction and cover ordinary instance and
   class method locals, primary and named initializer locals, parameters,
   shadowing, nested locals, and generated receivers. Assert exact attachment,
   not just successful export.
3. Add a focused artifact regression for an initializer with locals that
   exports and reconstructs formal binding authority. Run the minimal semantic
   and artifact tests, then record results and residual failures.
4. Only after this prerequisite is established, run P2.T9 once and classify
   any new failure by provider export/import, consumer specialization or
   projection, artifact publication/load, or runtime execution.

Escalate if the observed defect requires changing canonical identity,
artifact validation, or a cross-layer contract beyond the approved distinction
between source ownership and declaration signature ownership.
