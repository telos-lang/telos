---
ticket_code: T0182
legacy_id: ACQ-028
---

# opt.compile.archon.prepare-guarded-discovery-authority — Prepare immutable guarded-discovery authority

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Priority P1 semantic fixed cost; owner T0093/T0094; STRUCTURAL_VERIFIED; matched debug smoke passes, release gain unqualified. Replace ACQ-027's repeated selector discovery and structural surface hashing with a revision-local immutable map of nonempty selector/side fingerprints. Borrow exact trait surfaces and rule index; no mutable or persisted cache; empty keys computed directly. Preserve fingerprint input order, negative authority, publication/replay semantics. [Analysis](../../plans/optimization/compiler/archon/analysis/prepared-guarded-discovery-authority.md) · [Evidence](../../logs/planning/optimization/compiler/archon/evidence/acq-028-20261208/).

Final verification: 1/1 fingerprint parity, 19/19 incremental suite, semantic check, debug build, Ecom 4/4. Preparation 1.071/0.303 ms cold/warm, unchanged proof/body work counts, -1.85%/-0.34% single-sample debug wall; no qualified speedup.
