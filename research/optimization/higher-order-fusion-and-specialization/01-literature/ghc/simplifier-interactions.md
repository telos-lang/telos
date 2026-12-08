# GHC simplifier interactions

The GHC architecture divides responsibility.

Library code exposes composition in a fusible representation. Rewrite/inlining removes conversion boundaries. General optimization then eliminates constructors, helper calls and representation debris.

This argues against one Telos pass attempting target discovery, closure elimination, fusion, IASR and final lowering simultaneously.

Preferred layering remains:

```text
semantic/advisory callable facts
 -> selected/specialized callable lowering
 -> traversal-contract lowering
 -> IASR/value simplification
 -> ordinary bytecode/native optimization
```

Cross-module rules/unfoldings in GHC are also deliberately controlled because aggressive imported specialization can cause large code growth. Telos should apply the same discipline to portable HOF summaries.
