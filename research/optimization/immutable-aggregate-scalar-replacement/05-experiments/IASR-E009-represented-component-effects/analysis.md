# E009 source analysis

## Representation authority

StorageRepresentation methods are ordinary Telos methods. Existing runtime tests mutate Stats counters from initialize/read/write and assert their values; other tests throw from read and verify control cleanup. Runtime errors are explicitly ordinary semantics.

Represented Data construction calls activate_represented_data_component_init for each represented slot and waits for the returned Physical value before final Data allocation. Represented Data projection mints a StorageCell and activates the Read witness.

## LANG005 path

Virtual-shape discovery only consumes AssociatedLoweringSpec::ConstructData and its argument/component map. It does not consult lowering.attribute_plans, represented_slots, StorageRepresentation evidence, or any effect summary.

Virtual construction compiles each logical argument directly into leaf locals. Direct scalar projection emits GetLocal. Therefore the representation adapter path is bypassed.

## Classification

This is stronger than an optimization-design caveat. Under the live effectful StorageRepresentation contract, current represented Data virtualization has a source-confirmed soundness hazard.

The minimal conservative correctness policy is to make represented Data ineligible for LANG005 until one of these exists:

- a proof that the relevant representation adapters are optimizer-elidable/pure under a revised normative contract;
- virtual lowering that executes initialize/read with equivalent timing and control behavior;
- a representation-aware logical/physical state model that can prove the required adapter effects have already occurred.

Do not “fix” this research workspace by editing product_opt. Production remediation requires explicit authorization and should be reconciled with the owning LANG005/T0025 workflow.
