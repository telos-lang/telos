# Prototype B — correctness-contained local scalar replacement

## Question

Can current LANG005 be repaired around one coherent private-destination primitive while preserving its existing local Data wins?

## Scope

Implement only the conservative containment + direct local path:

C0:
- reserve virtual leaves under synthetic names;
- compile initializer;
- publish source name after success.

C1:
- child VirtualShapePlan offsets are relative to the child;
- parent owns child start offset.

C2:
- reject represented Data using snapshot-derived represented component constraints.

C3:
- reject general variants requiring retained constructor type/evidence environment.

C4:
- treat semantic-while source uses as synthetic capture and decline current virtualization.

No new alias, mutable, CFG or capture optimization in this cut.

## Structural assertions

E001:
- projection-only local remains virtual;
- ephemeral projection remains virtual.

E003:
- nonzero nested path writes/reads the correct slots.

E011:
- shadowing initializer resolves outer binding.

E009:
- represented Data emits canonical construction/read behavior.

E013:
- generic retained-environment variant remains canonical.

E010:
- while fallback never captures a virtual head leaf as a whole product.

## Success

The repaired default-enabled optimizer has no known source-confirmed semantic hazard and retains the ordinary E001 win.

## Falsification

If private publication cannot be expressed with existing Local/local_names metadata without runtime moves, revise the destination abstraction before T0147.
