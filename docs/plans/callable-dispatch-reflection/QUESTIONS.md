# Open questions and escalation

| ID | Question | Gate |
|---|---|---|
| Q1 | Current authoritative callable files do not spell out a Family.restrict<P>() API or a named MethodSource type. Project discussion refers to both; reconcile with current specs before introducing signatures. | C0/C3 |
| Q2 | Frozen builder include/exclude/instrument is conceptual; exact names, signature, error behavior and ownership need ratification. Minimum frozen acquisition and immutable authorized composition are mandatory, do not invent public builder spelling. | C4 |
| Q3 | Universe currently exports legacy MethodFamily/BoundMethodFamily and Behavior >>; which external packages need temporary migration adapters, and what is the removal window? No executable legacy reflection leak during transition. | C0/C5 |
| Q4 | How much caller A/R proof must be materialized for each proven site to preserve Site independently from Arm without artifact bloat? Measure sparse versus full encoding; semantic contract fixed. | C2/C7 |
| Q5 | Determine whether source-free proxy generation, static generative identity, and exact handles with captured environments can be represented in current schema; fail closed on unsupported persistence, not on ordinary runtime usage. | C6/C7 |
| Q6 | Are intrinsic trait syntax, projection syntax, and internal intrinsic data constructors supported on this exact branch? Probe before changing Universe; temporary compatibility syntax only with explicit tracking. | C0/C1 |
| Q8 | callables/functions.md §29 and reflection/metadata.md disagree on Module.exports; reconcile selector-aware ModuleExport vs accepted live ExportTable without dropping either contract by accident. | C0/C5 |
| Q7 | Metadata and structural descriptor authority: confirm viewer-token representation, public vs private projections, generated-type persistent identity and canonicalization constraints before extending caches. | C5 |
