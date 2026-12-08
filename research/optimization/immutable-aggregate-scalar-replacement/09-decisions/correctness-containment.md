# Provisional IASR correctness containment

Status: RESEARCH DECISION / NOT IMPLEMENTATION AUTHORIZATION.

## Why containment precedes performance work

ProductOptimizationMode::Enabled is the ordinary compiler default, and VM bootstrap also initializes product optimization as Enabled.

Therefore the source-confirmed LANG005 hazards identified by this research are reachable production/default-mode risks, not only opt-in research behavior.

Runtime differential qualification remains valuable, but source-confirmed correctness containment should not wait on performance attribution.

## Containment sequence

### C0 — virtual-let publication / E011

Risk:
- virtual binding installs the new source symbol before compiling its initializer;
- nested shadowing can resolve an intended outer read to the new virtual head slot.

Minimal repair:
- reserve all virtual binding leaves under compiler-private symbols;
- compile constructor leaves;
- after successful completion, promote head Local.name/local_names to the source symbol;
- publish ActiveVirtualProduct only then.

Why first:
- small local compiler change;
- establishes the publication primitive needed by T0147 and later destination-driven lowering;
- affects all current virtual product kinds.

### C1 — nested relative coordinates / E003

Risk:
- recursive shape builder records nested offsets with root-relative state;
- consumers add parent offsets as if child offsets were subshape-relative;
- direct nested constructors at nonzero offsets can target wrong/out-of-range leaf slots.

Minimal repair:
- make every VirtualShapePlan's component offsets local to that shape;
- recursive child build starts at offset zero;
- parent alone owns the child's start offset;
- add direct nonzero nested constructor/projection/materialization tests.

Why early:
- every future alias/join/capture algorithm depends on trustworthy leaf coordinates.

### C2 — represented Data eligibility / E009

Risk:
- virtual construction/projection bypasses effectful StorageRepresentation.initialize/read.

Minimal repair:
- derive a cross-module-safe set of represented DataComponentId values from admitted semantic attribute publication;
- reject Data virtual shape construction when any component is represented;
- apply the gate to local binding, nested recursive shape and ephemeral projection.

Do not rely only on caller-local attribute plans.

### C3 — generic variant retained environment / E013

Risk:
- payload-only variant virtualization discards constructor type/evidence environment state;
- type-binding-only constructors can pass the current conformance-only gate;
- virtual match skips GetVariantPayload case-environment activation and CaseWitnessScope;
- checked case-dependent generic calls can become invalid/compiler-failing.

Minimal repair:
- reject general variant virtualization whenever construction requires retained constructor type/value bindings or conformance evidence;
- retain payload-only virtualization only for cases whose allowed match uses require no retained case environment.

Do not attempt a richer virtual case in this containment patch.

### C4 — semantic-while synthesized capture / E010

Risk:
- planner does not see compiler-synthesized fallback closure capture;
- fallback captures only head leaf and treats it as whole product if GuardBlock deoptimizes.

Minimal current repair:
- classify a virtual-product binding referenced from semantic while condition/body as synthetic-capture/captured for current LANG005;
- decline virtualization for that binding.

This is acceptable for current production because mutable product scalarization is not implemented yet. It may reduce existing immutable-loop optimization opportunities, but restores fallback correctness.

Future T0145 recovery:
- replace the conservative gate with the synthetic multi-leaf Value-upvalue bridge when mutable loop-carried products are authorized.

## Verification matrix

Each containment item needs enabled/disabled differential tests plus structural assertions.

E011:
- outer scalar shadowed by inner virtual Data;
- outer product shadowed by inner product;
- initializer failure leaves no published inner binding.

E003:
- nested product in component zero control;
- nested product at nonzero offset;
- deeper nesting;
- projection and whole-subshape materialization.

E009:
- same-module represented Data;
- imported/source-free represented Data;
- initialize/read side-effect counters;
- throwing initialize/read;
- add/remove representation invalidates consumer optimization facts.

E013:
- variant-local generic with type bindings and no conformance;
- generic checked case call in arm;
- conformance-bearing control remains canonical;
- nongeneric payload-only variant remains virtualizable.

E010:
- ordinary pristine while;
- forced Block sacred override/deopt;
- condition and body projections;
- fallback closure retention;
- enabled/disabled semantic equality.

## After containment

Only after C0-C4 are structurally and semantically qualified should the research proceed to:
1. T0019-class attribution;
2. M3 runtime baselines;
3. T0145/T0147/T0026 prioritization;
4. optional recovery of conservatively gated cases.

## Scope discipline

Containment should not:
- implement T0145 mutable scalarization;
- implement general T0152 virtual capture;
- optimize represented Data adapters;
- introduce SSA;
- introduce typed scalar locals;
- change public language semantics.