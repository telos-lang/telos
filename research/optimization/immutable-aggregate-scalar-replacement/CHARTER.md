# Research charter

**Goal:** establish how immutable aggregate materialization can be eliminated in Telos and how comparable production implementations attain their performance.

**Primary scope:** immutable data products, tuples and records; local construction, projection and destructuring; nested aggregates. **Secondary scope:** control-flow joins, loop-carried values and conditional materialization. **Exploratory:** callable parameters/results, generics and ownership/lifetime boundaries.

Distinguish scalar replacement from compact/inline storage, stack allocation, constant folding, static materialization and storage reuse. GC replacement, native backend implementation and general collection layout are outside the initial scope.

Deliver source-level reference dossiers, Telos lifecycle and gap audit, measurement provenance, candidate algorithm/invariants, controlled experiments, comparative cost analysis and an evidence-backed implementation specification. The minimum experiment must eliminate an eligible local aggregate without altering observable behavior; performance parity remains an empirical target, not a premise.
