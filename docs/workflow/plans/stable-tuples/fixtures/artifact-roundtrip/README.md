# Cross-package Tuple authority qualification

The provider and consumer are separate Archon packages. These sources exercise
exported open shapes, static constants, generic At projections, named
projection, and visible suffix results.

The eventual harness must qualify at least:
1. Cold provider + consumer source check and run.
2. Provider artifact publication, independent validation, and consumer
   compilation/execution using the authenticated provider artifact.
3. Compare all consumer expectations and canonical checked evidence between
   source and artifact-backed paths (not process-local TypeId equality).
4. Repeat with unchanged interface / changed body and with changed shape
   interface; assert correct semantic reuse and invalidation.
5. Add host-level corruption cases for forged receiver, key, operation,
   payload, presence, slot, label identity, and incompatible runtime recipes.

This directory supplies source inputs, not an artifact harness or serialized
corruption fixtures. The exact artifact-only installation and validation
commands are intentionally deferred to implementation qualification. No
claim of artifact parity is made by parsing these files.

## Qualification authority

Spec 41 owns the complete isolation, receiving validation, mutation/rollback
and incremental cold-control protocol. The existing G1f production test
for ordered membership is scoped prior evidence, not this entire harness.
