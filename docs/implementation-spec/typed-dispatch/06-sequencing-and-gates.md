# Sequencing and acceptance gates

Milestones are ordered by dependency. A milestone is done when its gate tests
pass and none are skipped without a recorded reason
(ARCH-VERIFY-SKIPS-EXPLICIT). Section numbers refer to
`docs/implementation-spec/architecture-history/typed-dispatch/verification.md`.

## M0 — Baseline and verification

Confirm every *verify* row of [01-gap-ledger.md](01-gap-ledger.md) and record
the result in that file (close, or keep with evidence).

- Build: `cargo build -j 2`; core and semantic test targets compile
  (G-VM11).
- G-VM9: test whether a two-class module load is observable half-published.
- G-VM10: list every subtype/membership/inference entry point in
  `telos-core/src/typing` and whether it calls `telos-semantic`.
- G-SEM3, G-SEM7, G-U13, G-ART1, G-REFL1: one grep or probe each.
- Decide whether `telos dev run` on Universe works; if not, every later gate
  uses `scripts/test.sh` targets only.

Gate: updated ledger committed.

## M1 — Evidence foundation (03)

IMPL-TD-SEM-IDENTITY, -SITE-RECORD, -CALL, -ARM-EVIDENCE, -SURFACE-OPS,
-MAP-RECIPE, -MAPPACK, -ADMISSION-ONE, -SELECTOR-POSITION, -SITE-R,
IMPL-TD-U-REKEY-DELETE, IMPL-TD-VM-RELATION-SHARED.

Gate: verification §3 (formation), §4 (relation parity), §5 (membership),
§6 (route admission and static coverage parity), §7 (generic fixing parity),
§8 (exact/rest resolution parity), §11 (proven versus checked: site records
carry proof kind and a static `R`).

## M2 — Root set, sends, Message (02, 03, 04)

IMPL-TD-U-ROOT-REMOVE, -ROOT-SEALED, -MESSAGE-G, -NO-DYNAMIC-CORE (for
`any.telos`, `message.telos`), IMPL-TD-SEM-ROOT-VALIDATE, -TYPED-SEND,
-MESSAGE-CTOR, -UNDERSTANDS, -BOUNDARY-CATALOGUE, -NO-OVERLOAD,
IMPL-TD-VM-PROVEN, -CHECKED, -SITE-R, -ROOT-PRIMITIVES, -MESSAGE, -UNDERSTANDS.

Depends on M1. Migration of every `respondsTo`/`understands(_)`/untyped
`send` caller in Universe, packages and tests lands in the same milestone.

Gate: §11, §15 (understands world guarding), §21 root half
(ARCH-VERIFY-ROOT-LOCAL, ARCH-VERIFY-NO-SACRED-REGISTRY), negatives for every
ROOT-SEALED selector, `Message.typeArguments` round-trip test for a generic
send through dNU, and a statement-position `Dynamic` send through dNU whose
`Message` carries `R = Dynamic` (MSG-CALLER-R-DEFAULT).

## M3 — World publication (04)

IMPL-TD-VM-WORLD-ATOMIC, -WORLD-LEASE, -PROOF-REGISTRY.

Can run in parallel with M2 (different files: `vm/dispatch_world.rs`,
`vm/send.rs` capture points).

Gate: §12 (atomicity, one world per send), §13 (persistent proof), §14
(capability lifetime), §33 (concurrency: no tearing), and a removal probe:
unloading a module whose arm a loaded proven site uses is validated against
the proof registry before exposure (WORLD-PROOF-REGISTERED).

## M4 — Generated mediation core (02, 04)

IMPL-TD-U-PROXY-NATIVE, -NO-PLACEHOLDER-BODY (attenuate), IMPL-TD-SEM-PROXY-INFER,
-PROXY-EVIDENCE, -PROXY-NO-DYNAMIC, -PROXY-NOT-CONST, IMPL-TD-GEN-RECIPE,
-SHAPE, -EXACT-BEFORE-REST, -ADMIT, -INSTANCE, -ROOT, -MISS,
-NO-FINAL-BYPASS, -SELECT-FIRST, -SITE, -DELIVER, -RESULT, -INVOCATION-VIEW,
-PROCEED, -FORWARD, -CONTROL, -ATTENUATE, -STACK, Universe `Invocation`,
`Proceed`, `Intercept` per 02.

Depends on M1, M2, M3. Attenuation (G-U1, S0) is the first deliverable of
this milestone because it is an authority leak today.

Gate: §19 (generated identity), §20 (logical arms versus trampolines), §21
finality half (ARCH-VERIFY-FINAL-MEDIATED), §22 (Site/Arm), §23 (proceed and
forward authority), §25 (attenuation confinement), §26 (non-escape, promote,
no dangling), §31 (no-op interceptor allocates nothing on the heap).

Required regression probes:

1. `Capability.attenuate<Reader>(file)` then `cap is File` is false and
   `(cap as Dynamic).write(...)` misses with dNU on the capability.
2. A target class with a `final` method: interceptor observes the call.
3. Two proxies, different target classes, same `S` and handler type: same
   generated type; different creators: same generated type, different
   authority behavior.
4. Proxy of `S` where the target has extra public methods: extras miss.
5. Handler conformance changes in a newer world: delivery follows the live
   conformance (ARCH-GEN-HANDLER-LIVE).
6. `S` with exact entry `get(_)` and symbolic rest `get(***)`: a `get(k)` send
   on the proxy reaches the exact stub (SEL-EXACT-FIRST).
7. `Proxy(x as Dynamic, handler)` and the transforming and attenuating forms,
   each with explicit `S`, are compile errors (PROXY-TARGET-NOT-DYNAMIC).
8. A `const` initializer that sends through a proxy is a compile error
   (PROXY-NOT-CONST).

## M5 — Transformers (02, 03, 04)

IMPL-TD-U-NO-PLACEHOLDER-BODY (transforming), Universe `MapPack`,
`Transformation`, `LowerArguments`, `TransformSend<S,FA,FR>`,
IMPL-TD-SEM-MAP-WF, -MAP-VARIANCE, -XFORM-ADMISSION, IMPL-TD-GEN-XFORM.

Depends on M4.

Gate: §24 (transformation correspondence), ARCH-VERIFY-XFORM-ADMISSION
negatives (covariant argument map over disjoint arms rejected at the call;
type-parameter `FR` without a premise rejected), one test per admission
discharge path, a conditional source arm staying conditional after mapping
(XFORM-COND-PRESERVED), an ordinary proxy over a transforming proxy seeing
only the mapped surface (PROXY-STACK-MAPPED),
the `Catching` and `LazyAsync` examples of `transformers.md` as executable
tests.

## M6 — Reflection and callables (05)

IMPL-TD-U-CALLABLES, -SURFACE-DESCRIPTOR, IMPL-TD-REFL-*.

Can start after M2; generated-arm reflection parts need M4.

Gate: §9 (direct versus reflective resolution), §10 (method identity versus
route heads, including `typed<H,Sel,F>()` rejecting a merely wider `F`
(MTH-DYNAMIC-TYPED-EXACT)), §16–18 (viewer/authority, descriptor non-execution, reflection
projection).

## M7 — Artifacts (05)

IMPL-TD-ART-*.

Depends on M1 for portable forms; generated recipes need M4/M5.

Gate: §28 (cross-process parity, source versus source-free), §29 (negative
and atomicity).

## M8 — Forwarding and bilateral parity

IMPL-TD-SEM-FORWARD; audit `telos-semantic/src/bilateral.rs` against
`bilateral-operators.md` (consumer of route kernel only, no second overload
relation).

Gate: §27 (bilateral parity), forwarding tests (ARCH-GEN-FORWARD-*), and
negatives for FORWARD-MEMBER-STATIC and FORWARD-INHERITED-CONFLICT.

## M9 — Closure

§2 (specification closure gate), §30–32 (cache transparency, hot-path allocation, performance equivalence),
§34 certification report, §35 closure matrix, and the completion definition
in [README.md](README.md), checked against §36 (architecture closure
criterion).

## Commands

```sh
scripts/test.sh core
scripts/test.sh lang <label>
scripts/test.sh invariants
scripts/test.sh workspace
RUST_TEST_THREADS=2 cargo test -j 2 -p telos-semantic
```

Test placement: semantic negatives under `telos-semantic/tests/semantic/`;
runtime mediation under `telos-core/tests/core/language/` (extend
`typed_interception.rs`, add `proxies.rs`, `attenuation.rs`,
`transformers.rs`); artifact parity under the artifact-compilation test
targets.
