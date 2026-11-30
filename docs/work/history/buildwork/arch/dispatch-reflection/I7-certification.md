# I7 — Certification and Closure

**Status:** Proposed final certification specification.
**Prerequisites:** I1–I6 acceptance gates complete; open decisions required for public/API/artifact freeze resolved.
**Purpose:** Prove semantic agreement, authority safety, allocation behavior, artifact stability, and performance before declaring the refinement complete.

## 1. Certification principle

Passing ordinary unit tests is insufficient because this program deliberately unifies previously overlapping authorities.

Certification must demonstrate **agreement across views of the same semantic operation**:

```text
static route typing
live runtime dispatch
Dynamic runtime dispatch
proxy exposed-arm selection
executable reflection
CallKey/route descriptors
```

where each domain overlaps.

## 2. C1 — capability evidence certification

Verify exhaustively across representative route shapes:

```text
valid CallKey                   |= Call
exact declared arm key          |= RouteArm
handler-eligible exact arm      |= Intercepted
arbitrary covered call key      may !|= RouteArm
non-interceptable arm           !|= Intercepted
```

Negative compilation tests must prove user code cannot implement/fabricate `RouteArm` or `Intercepted` evidence. Add `C-PROCEED-SEAL`: ordinary user source attempting `impl Proceed<S,Arm>` must be rejected, while generic code consuming `P |= Proceed<S,Arm>` remains legal.

## 3. C2 — static/runtime route agreement

For each fixture, record checker-expected route/result and runtime selected arm:

- monomorphic route;
- two disjoint nominal arms;
- subtype hierarchy arms;
- union caller applications;
- generic arms;
- generic bounds;
- rest-backed exact selector;
- inherited arms;
- impl/trait-provided arms;
- conditional arms;
- bilateral operator candidates where route sets participate;
- Dynamic calls.

Verify route result covariance and runtime result checks agree with static caller contract.

## 4. C3 — dispatch/reflection differential certification

For one frozen world and exact argument descriptors:

```text
runtime planner selected ResolvedRouteArmKey
    ==
DynamicRoute selected method's semantic ResolvedRouteArmKey
```

For Dynamic resolution also verify inferred `G` equality.

### C-FIXED-G-PHASE — resolution phase separation

Test phase distinctions:

```text
absent selector
GenericInstantiationFailure   // explicit fixed G invalid
GenericInferenceFailure       // Dynamic G inference failed
NoAdmittingArm               // route valid, arguments admit no arm
Selected
```

Reflection must not collapse them.

## 5. C4 — static versus executable reflection separation

Construct examples where:

- protocol has `RouteSetDescriptor` but no method;
- two arm descriptors share one native body;
- two `DynamicRoute`s from different worlds have equal semantic route descriptors but different captured implementations;
- `Method` exact invocation remains frozen while nested ordinary sends remain live.

Verify no API accidentally equates descriptor identity with method identity.

### C-HEAD-HIDDEN — synthetic route head invisibility

For a multi-arm route, prove the compiler-owned route head is absent from `DynamicRoute.methods`, method-family enumeration, implementation-kind reflection, and method counts. Only exact executable arms are reflected.

## 6. C5 — world semantics certification

### Frozen executable reflection

```text
W17 acquire MethodTable / DynamicRoute / Method
publish compatible W18
old handles retain W17 captured implementation identity
new reflection observes W18
```

### Live proceed

```text
W17 acquire/escape Proceed capability
call before publication → W17 target behavior
publish compatible W18
call after publication → W18 target behavior
```

The contrast is required.

## 7. C6 — stacked interception certification

Use at least two proxy layers and multiple arm widths.

Verify:

- outer `Site` matches original caller application;
- outer `Arm` is exact selected outer route arm;
- outer `proceed` creates a new inner `Site` from `OuterArm` contract;
- inner `Site` is not automatically original `Site0`;
- inner handler selects its own exact `Arm`;
- caller result contract remains sound through all layers;
- no `Message` is built unless requested;
- adding extra ordinary `intercept` overloads/arms to the handler type does not change proxy delivery: the exact `Intercept`/`Transform` conformance witness is invoked and no second arm selection occurs.

## 8. C7 — target reselection certification

Construct a proxy source arm broader than a target arm chosen at proceed time.

Verify:

```text
proxy selects ArmBroad
handler proceeds
current target selects ArmNarrow
ArmNarrow::Result <: ArmBroad::Result
```

Then prove exact `Method` invocation of the proxy-selected method does **not** perform this reselection, demonstrating the semantic distinction.

## 9. C8 — finality certification

Test:

- source arm `Intercepted` evidence exists;
- exact target entry is final in one world;
- handler is bypassed;
- compatible world publication preserves finality assumptions required by existing proxies or is rejected;
- nonfinal target reaches handler;
- protocol/view mapping cannot erase finality;
- sacred selectors remain unstubbed.

## 10. C9 — reflection authority certification

### C-ORIGIN-AUTHORITY — canonicality versus provenance


Use at least two viewers with different access.

Verify weaker viewer cannot learn through cached/shared views:

- private selector existence;
- hidden arm count;
- private route origin;
- private method identity;
- proxy target;
- interceptor/transformer object;
- proceed target/captures/world pointer.

Verify privileged canonical backing reused internally does not amplify authority. Also verify two viewers with different origin visibility receive the same canonical `RouteArmDescriptor`/`RouteSetDescriptor` for the same visible contract while `SurfaceEntry.origins` differs only by permitted provenance.

## 11. C10 — descriptor canonicalization certification

Verify:

- equal ground CallKeys reify identically/canonically;
- alpha-renaming generic source binders does not change descriptor identity;
- exact selector survives rest-backed resolution;
- `RouteSetDescriptor.type` is Callable for one arm and Routes for multiple;
- arm order is canonical;
- runtime world/method addresses do not affect semantic descriptor equality;
- `Rekey` normalizes before reification rather than gaining its own descriptor case.

## 12. C11 — artifact certification

Run:

- source compile → artifact → load → reflection equivalence;
- source compile → artifact → load → dispatch selection equivalence;
- deterministic rebuild comparison where expected;
- portability validation for origin/project/session identities;
- invalid/corrupted route/call-key record rejection;
- cross-version behavior according to I6 policy.

Inspect artifact bytes/decoded structures for forbidden runtime identities.

## 13. C12 — allocation certification

Instrument allocations attributable to these operations.

### Must permit zero mandatory heap allocation on warm/nonescaping path

```text
fixed-G route selection cache hit
RouteSetDescriptor arm count/index
SurfaceEntryView count/index
DynamicRoute method count/index
Invocation.selector
Invocation.typeArguments view when backing exists
Invocation.arguments nonescaping view
no-op nonescaping Intercept handler
proceed capability before downstream operation itself allocates
```

### Allocation permitted/expected

```text
first descriptor/cache materialization
explicit conversion to concrete List/Pack/Map
Invocation.message materialization
escape promotion
snapshot wrapper/pin acquisition where necessary
```

Report actual counts, not only pass/fail.

## 14. C13 — GC/escape certification

Stress:

- escaping invocation stored globally;
- escaping proceed stored in object/closure;
- GC between interception and later proceed;
- GC during nested guest call before proceed;
- target only reachable through promoted capability;
- argument only reachable through promoted capability;
- repeated proceed after multiple collections;
- world publication between repeats.

No stale stack pointer/index or lost root is acceptable.

## 15. C14 — performance certification

Run existing:

```text
scripts/bench.sh vm
Wren comparison benchmarks
```

with special attention to:

- `Int + Int`;
- `Int + Float`;
- ordinary monomorphic sends;
- multi-arm sends;
- megamorphic receiver sends;
- Dynamic sends.

Add/report microbenchmarks for:

```text
single no-op proxy pass-through
stacked two-proxy pass-through
intercept + proceed
intercept + proceed(with:)
DynamicRoute fixed-G resolve
DynamicRoute Dynamic-G resolve
Method exact invoke versus ordinary send
route descriptor enumeration
```

Record baseline, new median/dispersion, and accepted regression threshold. Any regression beyond threshold requires root-cause disposition rather than silent acceptance.

## 16. C15 — source/API migration certification

Search the full repository for stale unintended forms:

```text
RouteDescriptor
SurfaceEntry.routes
Interceptor<
Transformer<
around< / handler around selector
old primitive Proceed class references
old flat MethodTable route assumptions
```

Allow only intentionally retained compatibility references documented by I6.

## 17. C16 — documentation consistency certification

Run a spec-lint pass checking:

- every invariant ID unique within this packet unless intentionally restated as a cross-reference;
- every newly introduced public name has one normative owner;
- architecture docs do not contradict amendment docs;
- closed decisions are not described elsewhere as open, and remaining open decisions are not described as settled;
- `Proceed` never described as exact method invocation;
- `DynamicRoute` never described as structural type reflection;
- `RouteSetDescriptor` never described as executable method identity;
- `Intercepted` never described as guaranteed runtime delivery;
- forwarding placement remains explicitly resolved/preserved.

## 18. Closure report

The final implementation report must include:

```text
revision / branch
implemented document versions
open decisions and their final dispositions
test commands + results
artifact regeneration/validation result
allocation measurements
benchmark measurements
known nonblocking follow-ups
confirmation that no parallel route-selection authority remains
```

## 19. Final acceptance

The program is certified only if all C1–C16 gates pass or have explicit, ratified waivers. A focused passing unit-test subset is not sufficient evidence for closure.
