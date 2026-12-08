# E001 analysis

Current planner policy accepts transparent Data with at least one projection and at most one whole-value use, subject to the other legality gates.

Direct Data property chains are the strongest current path because ProductPlanner recognizes GetDataComponent semantic lowering and records DataProjection.

Ephemeral direct constructor projection uses product_plan.ephemeral_projections and short-lived scratch leaves.

E001 must be rerun after E003/E009/E011 containment because those fixes alter shape coordinates, eligibility and publication without changing the basic projection optimization contract.
