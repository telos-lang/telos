# HOF-R003/R004 - GHC fold/build and stream fusion

Checkpoint 2026-12-08.

Primary compiler reference: GHC 9.14.2, released 2026-12-01. R003 studies the current foldr/build list-fusion architecture; R004 studies stream fusion via the original ICFP 2007 implementation paper and the current haskell/vector stream library.

Current vector reference: haskell/vector master commit 313568c7ac1f078a385c6efadd7e1f85b2bbbfa9 (2026-11-02), vector-stream/src/Data/Stream/Monadic.hs.

No local GHC experiment has been run. Evidence is source/document/paper level.

R003 asks whether fusion can remain a library contract plus general simplifier transformations. R004 asks when an explicit internal state-machine exposes more cases, especially filters, left folds, zips and nested pipelines.

See foldr-build-fusion.md, rewrite-rule-engine.md, phase-ordering.md, simplifier-interactions.md and stream-fusion.md.
