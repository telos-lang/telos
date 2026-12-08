# Measurement protocol

Reuse existing Telos observability and benchmark tooling; inspect docs/workflow/logs/opt and relevant plans first. Capture git revision, dirty diff fingerprint, binary hash, build profile/features, Universe and workload fingerprints, toolchain, OS/CPU, command, cache state and run order. Confirm the treatment binary actually includes the investigated change. Preserve existing expensive builds/caches.

Pair baseline and treatment under equivalent configurations. Separate cold, warm, incremental, runtime and compilation measurements; record warmups, repetitions, distributions, variability, allocation counts/bytes, relevant operation counts, artifact size and compiler overhead. Validate observable equivalence and inspect generated IR/code. For upstream parity compare equivalent workload, semantics, target and optimization mode; disclose non-equivalence. Do not invent measurement results or fixed thresholds before baselines.
