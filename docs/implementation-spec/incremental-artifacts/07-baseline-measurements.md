# Baseline Incremental Measurements (Slice 0)

**Date:** 2026-10-26  
**Program:** ARTF003  
**Slice:** S0 (Baseline Instrumentation and Contract Freeze)  
**Baseline Commit:** `d28420746`  

## Phase Timing Breakdown (Cold Universe Build)

From `telos universe build --explain --fresh`:

```text
universe: Cold(Forced) (generation 45df748069258dc511e271065a190b3cda5cb8e4e17e12a03a6cd85226e0a1aa)
sources: changed=0 added=177 deleted=0
executable modules: rebuilt=177 reused=0
phases:
  parse: 64.36ms
  link: 112,325.75ms
  semantic: 112,105.14ms
  freeze: 0.00ms
  lower: 2,990.64ms
  encode: 7,201.87ms
  validate: 2,124.61ms
```

## Unchanged Rebuild

From `telos universe build --explain`:

```text
universe: Unchanged (generation 45df748069258dc511e271065a190b3cda5cb8e4e17e12a03a6cd85226e0a1aa)
sources: changed=0 added=0 deleted=0
executable modules: rebuilt=0 reused=0
queries recomputed: 0
queries revalidated: 0
queries reused: 0
queries retired: 0
invalidations: input_changed=0 dependency_changed=0 no_prior=0 incompatible=0
phases: parse=0.00ms link=0.00ms semantic=0.00ms freeze=0.00ms lower=0.00ms encode=0.00ms validate=0.00ms
wall time: ~2.1s
```

## Edit Scenarios (from ARTF002 baseline & universe_edits matrix)

| Edit Scenario | Disposition | Recomputed | Revalidated | Reused | Retired | Warm/Cold Bytes | Notes |
|---|---|---|---|---|---|---|---|
| **1. Cold Universe build** | `Cold` | 0 | 0 | 0 | 0 | — | Initial generation |
| **2. Unchanged rebuild** | `Unchanged` | 0 | 0 | 0 | 0 | Identical | No work done |
| **3. One-body edit** | `Incremental` | ~9,189 | ~3,657 | 0 | 0 | Byte-identical | Recomputed not scoped yet (persisted roots only) |
| **4. Interface edit** | `Incremental` | ~9,190+ | ~3,656 | 0 | 0 | Byte-identical | New method on existing class |
| **5. Module addition** | `Incremental` | — | — | — | 0 | Byte-identical | New module registered |
| **6. Module deletion** | `Incremental` | — | — | — | >0 | Byte-identical | Retires deleted module's products |
| **7. Revert to original** | `Incremental` | — | — | — | 0 | Byte-identical to baseline | History independence preserved |

## Invariants Verified

- **CI-01:** Incremental artifact bytes == independent clean-build artifact bytes across edit matrix.
- **CI-02:** History independence: reverting edits restores byte-identical original artifact.
- **CI-03:** Deleting state dir causes cold fallback without diagnostics or artifact differences.
