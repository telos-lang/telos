# Evaluate Data optimization status

Status: **SKELETON CREATED / ALL TICKETS PLANNED**  
Branch snapshot: `feat/const-data` @ `5a6818fb6814a84ac621a6ba1797d87e70eea74e`  
Updated: 2026-12-06

## Current phase

Decomposition and evidence planning. No `opt.*` ticket in this plan is authorized merely by being listed.

## Current facts

- LANG005 product scalar replacement/allocation sinking is production-enabled.
- Data construction/component bytecodes already exist.
- opt.data.component-field-access-specialization (slice A) already bounds ordinary materialized Data projection work to one classification/descriptor/mapping pass.
- Immediate-Int RIF lanes already cover implemented arithmetic slices.
- The high-value hypothesis is that call/capability boundaries and conservative whole-value observations still force avoidable materialization.

## Next boundary

Start with ranks 1–3: scratch-free intrinsic hits, store/pop fusion, and materialization attribution. Do not authorize compact Data or an unboxed product ABI before the attribution report and the rank-10 re-profile gate.
