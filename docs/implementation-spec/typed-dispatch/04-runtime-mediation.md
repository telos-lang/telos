# Runtime and generated mediation requirements (`telos-core`)

## One relation, one world

- **IMPL-TD-VM-RELATION-SHARED.** Audit `telos-core/src/typing/relation.rs`,
  `membership.rs`, `generic_inference.rs`, `environment.rs`, `overlay.rs`.
  Every subtype, membership and generic-inference answer must come from the
  `telos-semantic` kernel (or a mechanically shared module with identical
  rules). Delete any runtime-only reimplementation; keep only adapters that
  map runtime values to ground semantic inputs.
  *Owners:* ARCH-ONE-RELATION, ARCH-RELATION-NO-VM-FORK, ARCH-RUNTIME-GROUND.
  *Done when:* relation parity tests (verification.md §4–5) pass with the
  runtime calling the shared kernel; no `CallKey`/`Rekey` reasoning remains in
  `typing/environment.rs` or `typing/overlay.rs` beyond projection of lowered
  evidence.
- **IMPL-TD-VM-WORLD-ATOMIC.** Behavior changes (module load, class
  definition batch, generated type admission, conditional contribution) build
  a private candidate `DispatchWorld`, validate route admission on it, then
  publish by one atomic swap. Replace per-class `publish_dispatch_class` as the
  publication unit with a candidate builder; per-class recapture may remain an
  internal step of building the candidate.
  *Owners:* ARCH-WORLD-CANDIDATE-PRIVATE, ARCH-WORLD-PUBLISH-ATOMIC,
  ARCH-WORLD-FAIL-PRESERVES.
- **IMPL-TD-VM-WORLD-LEASE.** Each live send takes one world lease at entry;
  lookup, generic fixing, selection, access check and activation use it.
  Nested sends (including `proceed`, handler delivery and `Message#send`) take
  a fresh lease. No mid-send refresh.
  *Owners:* DSP-ONE-WORLD, ARCH-WORLD-LEASE-PER-SEND, ARCH-WORLD-NESTED-NEW.

- **IMPL-TD-VM-PROOF-REGISTRY.** A proof-dependency registry records every
  persistent proof dependency at the moment the proof is established (load,
  lowering, generated-type admission, capability creation), exactly or as a
  conservative over-approximation. Candidate validation in
  IMPL-TD-VM-WORLD-ATOMIC checks the candidate against the registry for every
  change kind, including removal (module unload, conditional contribution
  off, arm withdrawn), and applies a compatibility strategy before exposure.
  *Owners:* WORLD-PROOF-REGISTERED, WORLD-PUBLISH-VALIDATES-PROOFS,
  ARCH-PROOF-DEPENDENCY-EXPLICIT, ARCH-PROOF-NO-INVISIBLE-ASSUMPTION,
  ARCH-WORLD-COMPAT-BEFORE-EXPOSE, ARCH-WORLD-NO-PROOF-DEGRADE,
  ARCH-ART-PROOF-DEPS-VALIDATED.
  *Done when:* removing an arm that a loaded proven site depends on is
  rejected (or handled by a named strategy) before any send observes it; a
  debug assertion fails when a proven site runs against a dependency that is
  absent from the registry.

## Sends and boundaries

- **IMPL-TD-VM-PROVEN.** A proven site executes with no argument membership
  check and no result check; it trusts the lowered site record
  (ARCH-PROVEN-NO-REDUNDANT-BOUNDARY). Fixed `G` from the record is used
  verbatim; the VM never re-infers it (ARCH-EXEC-G-TRANSITION-ONCE).
- **IMPL-TD-VM-CHECKED.** A checked site performs exactly the entry and result
  checks its boundary kind names, against the caller's retained contract, and
  fails with the catalogued error. Checks run through the shared membership
  kernel.
  *Owners:* ARCH-CHECKED-CALLER-RETAINED, ARCH-CHECKED-RESULT-BARRIER,
  ARCH-CHECKED-NO-FORGED-PROOF.
- **IMPL-TD-VM-SITE-R.** The VM reads `R` only from the lowered site record
  (IMPL-TD-SEM-SITE-R). No VM path derives `R` from a selected arm, a dNU
  override or a runtime value; Message construction, checked result barriers
  and `Site` projection use the record's `R`.
  *Owners:* MSG-CALLER-R-DEFAULT, MSG-CALLER-TYPED, DNU-RESULT-TYPED.
  *Done when:* `rg` finds no arm-result fallback when building a VM `Message`.
- **IMPL-TD-VM-ROOT-PRIMITIVES.** Remove runtime primitives for `respondsTo`,
  `understands` (method form), untyped `send` and `send(message:)` from
  `primitive/object.rs` and the native surface generator. Implement typed
  `send(_, with)` as the ordinary proven send path (no separate gateway).
  Implement `methodFor(_)` returning `Option<MethodDescriptor>`; selector-only
  multi-arm ambiguity returns `None`.
- **IMPL-TD-VM-MESSAGE.** `Message` instances carry `typeArguments`.
  `Message#send(to:)` is one checked boundary: it selects once in the
  receiver's captured world and performs no second dispatch
  (ARCH-MESSAGE-DIRECT-BOUNDARY, ARCH-MESSAGE-NO-DOUBLE-DISPATCH).
  dNU builds `Message<TSel, A, R>` with the caller's static `TSel/A/R` and `G`
  (ARCH-MESSAGE-CALLER-FACTS).
- **IMPL-TD-VM-UNDERSTANDS.** Runtime evaluation of the `understands`
  predicate resolves against the send's captured world and the viewer
  recorded in the site, never by calling a routed method.

## Generated mediation pipeline

Replace `vm/proxy.rs` and `vm/interception.rs` internals with this pipeline.
One pipeline serves interception, transformation and attenuation; they differ
only in delivery mode.

- **IMPL-TD-GEN-RECIPE.** The generated-type cache key is the semantic recipe
  `(mode, S, FA, FR, handler requirement identity)` where `mode ∈ {Intercept,
  Transform, Attenuate}` and `FA`, `FR` are canonical map recipes (identity map
  for non-transforming modes). Remove `access_class`, `access_origin`, target
  method `ObjRef`s and target class from `ProxyTypeKey`. The generated type
  name is derived from the recipe, not the target class.
  *Owners:* ARCH-GEN-TYPE-RECIPE, ARCH-GEN-TYPE-NO-INSTANCE,
  ARCH-GEN-TYPE-NO-WORLD, ARCH-GEN-TYPE-NO-AUTHORITY, ARCH-GEN-REGISTRY-SEMANTIC.
  *Done when:* two proxies of different target classes and different creators
  over the same recipe share one generated type; ARCH-VERIFY-GENERATED-RECIPE-ID
  passes.
- **IMPL-TD-GEN-SHAPE.** The stub shape is the set of `S`'s **required,
  non-reserved** entries (exact entries plus at most one rest-capable entry per
  symbolic rest declaration), computed from the semantic surface row at
  generation time and frozen with the type. Optional entries get no stub;
  reservedness is decided by exact selector identity against the closed root
  set. The target's class dictionary is never consulted for shape.
  *Owners:* ARCH-GEN-TARGET-DICT-NOT-SHAPE, ARCH-GEN-SHAPE-FROZEN,
  ARCH-GEN-NO-SHAPE-EXPANSION, ARCH-GEN-REST-SYMBOLIC, ROOT-RESERVED-SET,
  PROXY-SHAPE-FROM-S, PROXY-STUB-PER-ENTRY, PROXY-REST-SYMBOLIC,
  PROXY-OPTIONAL-ABSENT, PROXY-ROOT-LOCAL. Exact stubs precede rest stubs.
- **IMPL-TD-GEN-EXACT-BEFORE-REST.** Stub dispatch on a generated type
  resolves an exact stub before any rest stub, as declared dispatch does
  (exact entry, then compatible rest declaration). A mapped rest pack keeps
  its lane and lane kind.
  *Owners:* PROXY-REST-SYMBOLIC, TMAP-MAPPACK-SYMBOLIC, SEL-EXACT-FIRST,
  SURF-REST-ORDER.
  *Done when:* regression probe 6 in M4 passes.
- **IMPL-TD-GEN-ADMIT.** A generated type is admitted into a candidate world by
  the same route admission as declared classes before the first instance is
  constructed. Its logical arms are one per arm of `S` (or of the mapped
  surface for transforms); physical trampolines are one per entry and are
  hidden from reflection.
  *Owners:* ARCH-GEN-ORDINARY-BEHAVIOR, ARCH-GEN-ADMIT-BEFORE-CONSTRUCT,
  ARCH-GEN-ARM-PER-ARM, ARCH-GEN-TRAMPOLINE-PER-ENTRY, ARCH-GEN-TRAMPOLINE-HIDDEN.
- **IMPL-TD-GEN-INSTANCE.** A generated instance holds: target, handler (or
  transformer), and the creator's authority token. Authority lives only on the
  instance; it is opaque and immutable.
  *Owners:* ARCH-PROXY-AUTH-INSTANCE, ARCH-AUTH-PROVENANCE-OPAQUE.
- **IMPL-TD-GEN-ROOT.** Reserved selectors on a generated value run the root
  implementations on the generated value itself (`class` reports the generated
  type, `methodFor` reports generated logical arms). No stub, no forwarding, no
  interception for reserved selectors.
  *Owners:* ROOT-PROXY-LOCAL, ROOT-NO-UNWRAP, ARCH-GEN-ROOT-LOCAL,
  ARCH-GEN-ROOT-NO-STUB.
- **IMPL-TD-GEN-MISS.** A send to a selector outside the shape (including a
  missing optional entry) is an ordinary miss on the generated value: dNU with
  the generated value as receiver. It never reaches the target.
  *Owners:* ARCH-GEN-MISS-CONFINED.
- **IMPL-TD-GEN-NO-FINAL-BYPASS.** Delete `proxy_target_entry_is_final` and the
  bypass branch in `activate_proxy_stub`. Target finality has no effect on
  mediation.
  *Owners:* ARCH-GEN-NO-FINAL-BYPASS, ARCH-GEN-FINAL-MEDIATED,
  ARCH-GEN-FINAL-NOT-SHAPE.

## Delivery

- **IMPL-TD-GEN-SELECT-FIRST.** A trampoline first selects the least admitting
  logical arm of the generated type for the incoming arguments (exposed arm for
  transforms), using the shared selection kernel, then delivers. Site and arm
  are distinct values in the delivery record.
  *Owners:* ARCH-GEN-INTERCEPT-AFTER-SELECT, ARCH-GEN-SITE-ARM-SEPARATE,
  ARCH-MEDIATION-AFTER-SELECTION.
- **IMPL-TD-GEN-SITE.** For a proven caller, `Site` is the caller's lowered call
  key. For a caller entering through a checked boundary, the boundary's entry
  check and arm selection run first and `Site` is the selected arm's key; the
  caller's own result check runs when the trampoline returns.
  *Owners:* interception.md site rules, ARCH-MEDIATION-SITE-ARM-SEPARATE.
- **IMPL-TD-GEN-DELIVER.** Handler delivery is a live proven send of the
  handler requirement (`Intercept<S>.intercept(around:)` or
  `TransformSend<S,FA,FR>.transformSend(around:)`) identified by requirement
  identity, resolved in the current world against the handler's actual
  conformance. Delete `INTERCEPT_SELECTOR`, `proxy_creator_handler_witness`,
  `drive_witness_interception_handler` and every selector-text lookup.
  *Owners:* ARCH-GEN-HANDLER-REQUIREMENT, ARCH-GEN-HANDLER-LIVE,
  ARCH-GEN-HANDLER-NOT-SHAPE-AUTHORITY.
- **IMPL-TD-GEN-RESULT.** The handler's return value is accepted without a
  runtime check when the handler entry is proven; it is checked against
  `Arm::Result` (or `ExposedArm::Result`) only where the handler was reached
  through a checked boundary.

## Invocation, Proceed, forward

- **IMPL-TD-GEN-INVOCATION-VIEW.** `Invocation`/`Transformation` are virtual
  views over the trampoline frame (arguments read lazily, `message` built on
  demand). A handler that does not let the view escape performs no heap
  allocation; escape (store, return, capture, `continuation`) promotes the view
  to a heap object with copied arguments before the frame dies.
  *Owners:* representation.md, ARCH-GEN-NONESCAPE-VIRTUAL,
  ARCH-GEN-ESCAPE-PROMOTE, ARCH-GEN-NO-DEAD-STACK-REF,
  ARCH-GEN-NOOP-NO-HEAP-REQUIRED, ARCH-GEN-MESSAGE-LAZY.
- **IMPL-TD-GEN-PROCEED.** `proceed()` / `proceed(with:)` / `continuation.call`
  perform a fresh live selection on the hidden target with `G` fixed from the
  arm, under the creator authority stored on the instance; repeatable; never
  reuse a cached verdict as the contract.
  *Owners:* ARCH-PROCEED-RESELECT, ARCH-GEN-PROCEED-LIVE,
  ARCH-GEN-PROCEED-G-STABLE, ARCH-GEN-PROCEED-AUTH-BOUNDED,
  ARCH-GEN-PROCEED-REPEATABLE, ARCH-PROCEED-HIDDEN-AUTH.
- **IMPL-TD-GEN-FORWARD.** `forward(to:)` / `forward(to:with:)` send to the
  explicit target with the handler's own authority, never the creator's.
  *Owners:* ARCH-FORWARD-RESELECT, ARCH-FORWARD-NO-DEPUTY,
  ARCH-PROCEED-FORWARD-AUTH-SEPARATE.
- **IMPL-TD-GEN-CONTROL.** Non-local control (return, break, exceptions) through
  handler and proceed uses the VM's internal control channels, not values or
  errors.
  *Owners:* ARCH-CONTROL-NOT-VALUE, ARCH-CONTROL-NOT-ERROR.

## Transforming delivery

- **IMPL-TD-GEN-XFORM.** Add `ProxyStubDelivery::Transform`. The trampoline
  selects the exposed arm of `TransformedSurface<S,FA,FR>`, records its
  `Source` arm (one-to-one, guaranteed by IMPL-TD-SEM-MAP-WF), and delivers
  `Transformation` to `transformSend`. Arguments are never lowered implicitly;
  `lowered(using:)` calls `LowerArguments.lower<T>` per slot in slot order with
  `T` the source slot type.
  *Owners:* ARCH-GEN-XFORM-EXPOSED-FIRST, ARCH-GEN-XFORM-SOURCE-PROVENANCE,
  ARCH-GEN-XFORM-NO-IMPLICIT-LOWER, ARCH-GEN-XFORM-MAPS-IN-TYPE-RECIPE.

## Attenuation

- **IMPL-TD-GEN-ATTENUATE.** `Capability.attenuate` synthesizes an
  `Attenuate`-mode generated type for `S::Closed`: forwarding trampolines only
  for `S`'s required non-reserved entries, live target sends under the
  creator's authority, nothing else reachable. Type tests on the capability
  see only the generated type; no reflection or `is` test recovers the target.
  *Owners:* capabilities.md, CAP-NO-RECOVER, ARCH-GEN-ATTENUATION-CLOSED,
  ARCH-GEN-ATTENUATION-NO-EXTRA, ARCH-GEN-ATTENUATION-LIVE-TARGET,
  DSP-CAPABILITY-NO-UNWRAP.
  *Done when:* ARCH-VERIFY-ATTENUATION-CLOSED and
  ARCH-VERIFY-ATTENUATION-DYNAMIC-CONFINED pass, including `cap is Target`
  returning false, `cap as Target` failing, a type pattern on the target class
  not matching, and a `Dynamic` send of a non-`S` selector missing.

## Stacking

- **IMPL-TD-GEN-STACK.** A proxy whose target is a proxy is ordinary: the outer
  `proceed` is a proven send to the inner generated value, which runs its own
  selection and delivery in a fresh world lease. No flattening or special case.
  An outer layer over a transforming proxy sees only the exposed mapped
  surface.
  *Owners:* PROXY-STACK-MAPPED, ARCH-GEN-STACK-ORDINARY,
  ARCH-GEN-STACK-SITE-LOCAL, ARCH-GEN-STACK-WORLD-LOCAL.
