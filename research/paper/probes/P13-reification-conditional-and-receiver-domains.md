# P13 — Exact runtime admission and complete receiver domains

**Status:** NOT RUN. Finite cases can be represented in P01; full Telos tests await exact descriptor support.

## Hypothesis and reasoning

The runtime observation used for dispatch must distinguish every exact specialization that can change applicability or arm choice. A nominal-class-only cache or descriptor can collapse `Box<Int>` and `Box<Text>` and defeat an otherwise sound publication proof. Static subtyping also must not restrict the call domain to one annotated receiver when runtime subtypes are admitted.

## Matrix

Use each receiver with a general typed view and its exact dynamic descriptor:

- `Box<Int>` versus `Box<Text>` sharing one physical class but differing in a conditional member.
- Covariant `Container<Dog> <: Container<Animal>` where a condition on `Animal` alone does not imply the condition on `Dog`.
- Inhabited `Option<Never>::None` versus the uninhabited `Never` value domain.
- Trait existential carrying a runtime witness; selection must use the underlying value/evidence as specified.
- Proxy exact generated type versus its target nominal type; a promise of a protocol does not make the proxy a target instance.
- Same-spelled types in distinct modules; equal spelling is not equality.
- Two exact generic environments whose inferred `G` differs, and two runtime arguments for which a single family-level `G` must be used.

For each, compare typed and dynamic sends on identical values in the same captured world. They must select the same arm whenever both are admitted. Changing a source annotation or adding an unrelated import must not change runtime selection.

## Adversarial candidate

Strengthen a conditional guard so that one exact receiver previously covered loses its entry. Check the whole static receiver domain, including unallocated values and subclasses. Provide a fallback arm in a positive control; its presence can preserve the contract if the effective family and result bounds remain valid. `Unknown` guard evaluation must refuse publication, not act as a false guard that removes an inconvenient region.

## Acceptance and artifacts

PASS requires exact descriptor recovery, correct canonical substitution and witness use, uniform coverage of every admitted receiver, and typed/dynamic agreement. Save descriptor structure, canonical type identities, actual exact tags, guard recipes, certificates, selections, and minimized failures. A missing exact generic descriptor is UNAVAILABLE for the full claim; substituting a nominal tag or `Any` invalidates the experiment.

The finite model may encode these types as distinct atoms to test the validator. That does not prove Telos can recover those atoms from real values. Record representation conformance separately from semantic selection.
