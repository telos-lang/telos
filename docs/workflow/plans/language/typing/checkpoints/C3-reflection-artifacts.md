# C3 — Reflection and artifacts

## Objective

Make intersection and TypeForm identity portable through semantic metadata, proof artifacts, reflection, descriptor projection, and relocation.

## Semantic artifact requirements

For `TypeV1::Intersection`:

- round trip canonical `TypeData::Intersection`;
- validate proper-type member kinds;
- reject invalid references;
- reject nested/noncanonical multi-member forms when the wire contract requires canonical encoding;
- reject duplicate members;
- reject `Any`/`Never` inside canonical multi-member intersections;
- preserve deterministic member identity/order;
- verify schema/version behavior.

## Proof/local artifact requirements

Close `LocalType::Intersection` export/import/root traversal and any proof-wire tag/version requirement discovered in C0.

## Relocation

Test import into a differently populated type store so local numeric IDs change. Verify:

- semantic equality;
- hash equality;
- relation;
- descriptor materialization;
- membership;
- root/lifetime integrity.

## Reflection

Audit:

```text
TypeNode::Intersection
  -> DescriptorPlan::Intersection
  -> TypeDescriptor.Intersection
  -> validated reverse projection
  -> RuntimeOverlayTypeNode::Intersection
```

Define reverse projection policy:

- closedness;
- authority/viewer filtering;
- normalization vs rejection of noncanonical input;
- member count/size/depth budgets;
- nominal root retention.

## Stable fingerprints/order

Confirm durable fingerprints and canonical member order do not use:

- process-local IDs;
- pointer addresses;
- source order;
- display text;
- binder spelling.

## Exit criteria

Canonical type identity survives semantic artifact and descriptor round trips, including relocation, and malformed/unsupported inputs fail closed.
