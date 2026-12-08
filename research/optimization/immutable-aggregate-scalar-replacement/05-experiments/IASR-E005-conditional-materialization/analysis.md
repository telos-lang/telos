# E005 analysis

ProductUseSummary counts static whole-value use sites, not path frequency. One branch-local use remains eligible because the transparent-product policy allows one whole-value use.

Codegen materializes only when compiling the active virtual Var read at that use site. The bytecode should therefore place ConstructData inside the branch.

T0019 runtime site attribution should prove dynamic executions differ by condition even though static materialization-site count is one.

A loop-contained whole-value use is a different case: RepeatedLoopWholeUse can reject virtualization when the use loop depth exceeds creation depth.
