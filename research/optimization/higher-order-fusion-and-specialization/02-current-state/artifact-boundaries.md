# HOF source-free and cross-package artifact boundaries

Source-confirmed against feat/const-data HEAD 89fa9338f45d, 2026-12-08.

General CallableBody query products are open-world rather than portable closed compiler-image products.

Telos does persist StaticCallableProgramV1 / StaticCallableBodyRecordV1 for restricted static/const evaluation lanes. Those records are useful serialization precedent but are not general runtime callable bodies and must not be silently repurposed for arbitrary HOF inlining.

The advisory subsystem has callable/module query kinds, summaries and fingerprints, but artifact import currently reconstructs an empty AdvisoryWorkspace. Advisory callable/module facts are therefore not portable downstream facts today.

Cross-package HOF must choose explicitly:
1. persist a compact versioned optimization-summary projection; or
2. restrict optimization to facts reconstructible from existing canonical artifact products.

A future summary should carry only needed optimization facts, e.g. stable target/set identity, capture/environment class, effect/control requirements, optional body projection/fingerprint and representation contract. No artifact schema is ratified yet.
