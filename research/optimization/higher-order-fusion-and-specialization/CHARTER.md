# HOF research charter

Mission: reverse-engineer proven implementations of closure elimination, devirtualization, higher-order specialization, collection fusion and deforestation to enable zero-avoidable-overhead functional composition in Telos.

Primary: callable-target analysis, captures, escape, environment elimination, lambda lifting, direct invocation, defunctionalization, specialized workers, producer-consumer fusion, stream/iterator/continuation lowering. Secondary: interprocedural summaries, bounded specialization, cross-package invalidation, effect and demand proofs, IASR integration. Start with linear single-consumer pipelines and exact known targets.

Compare existing eager semantics, explicitly lazy traversal and compiler-known contracts; do not silently change eagerness, effects, competing failures or termination. Measure against equivalent handwritten Telos loops and upstream workloads; parity is empirical. Deliver detailed source dossiers, live Telos correspondence, reproducible experiments and nonduplicative implementation handoff. No production IR, ABI, API or runtime replacement selected in advance.
