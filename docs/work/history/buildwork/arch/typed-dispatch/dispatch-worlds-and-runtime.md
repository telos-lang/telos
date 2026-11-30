# Dispatch Worlds and Typed-Dispatch Runtime

**Status:** architectural specification  
**Suite:** Telos Typed Dispatch Architecture  
**Semantic authority:** normative for live dispatch-world semantics, route-head execution, publication, lifetime, and cache correctness; concrete container/reference types are non-normative unless marked otherwise  
**Repository integration baseline:** `next` at `670be33f2866eb512e8804f2260a2a579b901377`  
**Supersedes:** `runtime-and-worlds.md`  
**Companion specifications:** `typed-dispatch-model.md`, `route-composition-and-application.md`, `typed-dispatch-artifacts-and-incrementality.md`, `typed-dispatch-lowering-and-planning.md`  
**Research rationale:** `research-report-typed-route-sets-and-static-dispatch-planning.md`

This specification defines the target live runtime model and the authority migration required from the audited VM. It distinguishes timeless runtime semantics from repository-specific transition mechanics. It does not redefine route formation, coherence, generic inference, coverage, or executable plan correctness.

The keywords **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** are normative in the usual RFC sense.

---

# Part I — Target runtime contract

## 1. Governing rule

**TD-WORLD-IMMUTABLE.** A live send executes against one immutable published behavior snapshot, its captured `DispatchWorld`.

Published behavior is never mutated in place while sends are executing. A behavior change is staged into a candidate world, validated, and atomically published. Failure leaves the previous world fully authoritative.

The runtime preserves one selector-entry model:

```text
receiver behavior + selector
            │
            ▼
    one runtime entry
       /          \
      /            \
ordinary Method   RuntimeRouteHead
                        │
                        ▼
                route selection plan
                        │
                        ▼
                 exact arm binding
                        │
                        ▼
                  method activation
```

Individual route arms never occupy independent selector dictionary rows.

---

## 2. Current-to-target authority migration

The audited runtime currently has:

```text
ClassObject.methods
ClassObject.rest_methods
ClassObject.base_names
        = live mutable behavior authority

VM.world_version
        = global cache invalidation epoch
```

The target architecture is:

```text
ClassObject
        = runtime identity/layout/hierarchy identity

DispatchWorld
        = live published behavior authority

world-local / world-keyed caches
        = derived performance state
```

**TD-WORLD-AUTHORITY-ONE.** Once dispatch worlds are active, there MUST be exactly one nominated live behavior authority for ordinary lookup, rest fallback, route heads, conditional behavior, trait-provided behavior, and behavior-sensitive reflection. Mutable `ClassObject` dictionaries MUST NOT remain an independently authoritative second database.

**TD-WORLD-LEGACY-EPOCH.** The existing `VM.world_version` is a mutation/cache epoch, not semantic world identity. It MAY be used as a migration aid, but target semantics MUST NOT derive world compatibility, extension, or ordering from its numeric value.

---

## 3. ClassObject responsibility

`ClassObject` remains authoritative for stable object-model facts that do not change the behavior selected by a live send, such as:

- runtime class identity;
- metaclass identity;
- immutable superclass identity, under the accepted hierarchy policy;
- field/static-slot layout;
- immutable-slot sets;
- native-representation facts;
- object-layout strata;
- other immutable runtime class metadata.

**TD-WORLD-CLASS-NO-BEHAVIOR-AUTHORITY.** `ClassObject::methods`, `rest_methods`, and `base_names` may survive temporarily as unpublished builders or compatibility mirrors, but live target dispatch MUST read behavior from the captured `DispatchWorld`.

---

## 4. DispatchWorld responsibility

A published `DispatchWorld` owns or immutably references every fact whose change can alter live dispatch behavior, including:

- exact selector entries;
- rest-family entries;
- route heads;
- exact route-arm executable bindings;
- conditional applicability execution data;
- trait/conformance executable witness behavior;
- proxy/interception behavior metadata used by dispatch;
- selector/base-name indexes used by behavior discovery;
- finality/route-contract facts needed by runtime guards;
- stable semantic-to-executable relocations required by frozen reflection.

A conceptual representation is:

```rust
// Illustrative shape only.
pub struct DispatchWorld {
    pub id: DispatchWorldId,
    pub compatibility: DispatchWorldCompatibilityFingerprint,
    pub class_tables: Box<[ClassDispatchTable]>,
    pub module_tables: Box<[ModuleDispatchTable]>,
    pub route_heads: Box<[RuntimeRouteHead]>,
    pub arm_bindings: Box<[RuntimeArmBinding]>,
    pub conditional: RuntimeConditionalAuthority,
    pub trait_behavior: RuntimeTraitBehaviorAuthority,
    pub proxy_behavior: RuntimeProxyBehaviorAuthority,
    pub stable_bindings: RuntimeStableBindingIndex,
    pub assumptions: RuntimeAssumptionIndex,
}
```

No particular `Box`, `Arc`, `Rc`, arena, or persistent-vector representation is normative.

---

## 5. World identity and compatibility

Use separate notions for process-local snapshot identity and semantic compatibility.

```rust
pub struct DispatchWorldId(/* opaque process-local identity */);
pub struct DispatchWorldCompatibilityFingerprint(pub Fingerprint128);
```

**TD-WORLD-ID-OPAQUE.** `DispatchWorldId` answers only “is this the same published runtime snapshot?” Its numeric or storage representation has no semantic ordering.

**TD-WORLD-COMPAT-SEPARATE.** Compatibility between a candidate world and loaded executable assumptions is established by explicit semantic evidence/fingerprints, not by comparing world IDs.

Thus:

```text
world 18 > world 17
```

never means:

```text
world 18 is a semantic extension/subtype of world 17
```

---

## 6. Class dispatch table

Each runtime class has one immutable behavior table within a world or one structurally shared immutable table referenced by the world.

```rust
// Illustrative shape.
pub struct ClassDispatchTable {
    pub class: ClassId,
    pub exact: FrozenSelectorMap<RuntimeDispatchEntry>,
    pub rest: FrozenBaseMap<RuntimeDispatchEntry>,
    pub base_names: FrozenBaseNameIndex,
}
```

**TD-WORLD-TABLE-IMMUTABLE.** A `ClassDispatchTable` reachable from a published world MUST NOT be mutated in place.

Tables MAY be preflattened across inheritance for faster lookup or may retain immutable parent links. Either representation MUST implement the same receiver-first lookup semantics.

### 6.1 Module dispatch table

Module functions are behavior entries too, but they do not have a receiver-class hierarchy and route sets never merge across module boundaries. A world therefore owns or immutably references module behavior entries as well as class behavior entries.

```rust
// Illustrative shape.
pub struct ModuleDispatchTable {
    pub module: RuntimeModuleId,
    pub exact: FrozenSelectorMap<RuntimeDispatchEntry>,
}
```

**TD-WORLD-MODULE-TABLE.** A live module-function route that can be invoked or reflected through current behavior MUST resolve through the captured world's module behavior authority (or a world-guarded exact relocation derived from it). It MUST NOT use a selector-only detached-method registry as a second mutable behavior authority. Static module linking still identifies exactly one module + selector entry; the world supplies that entry's current executable binding/route head.

---

## 7. Runtime dispatch entry

A selector resolves to one entry:

```rust
pub enum RuntimeDispatchEntry {
    Method(RuntimeMethodBinding),
    RouteHead(RuntimeRouteHeadId),
}
```

**TD-WORLD-ENTRY-ONE.** One exact selector key maps to at most one runtime entry in one receiver behavior table. A multi-arm route occupies one `RouteHead` entry, never N independent method entries.

**TD-WORLD-SINGLE-METHOD.** An unconditional one-arm route SHOULD be represented as `Method`, preserving ordinary dispatch and cache cost.

---

## 8. Runtime route head

A runtime route head is the executable projection of one effective route for one world/receiver behavior region.

Conceptually:

```rust
pub struct RuntimeRouteHead {
    pub entry: RuntimeStableDispatchEntryRef,
    pub contract: RouteContractFingerprint,
    pub plan: ExecutableDispatchPlanId,
    pub arms: RuntimeArmBindingRange,
    pub generic_contract: RuntimeGenericRouteContract,
}
```

The exact representation may live directly in world storage or may refer to immutable executable-semantic-pool records.

**TD-WORLD-HEAD-AUTHORITY.** A published route head MUST have one executable authority. The world MUST NOT retain a second independently mutable arm vector or alternate route-selection table that can diverge from it.

---

## 9. Exact route-arm binding

A route head maps route-local arm indices to exact executable targets.

```rust
pub struct RuntimeArmBinding {
    pub stable_arm: RuntimeStableRouteArmRef,
    pub target: RuntimeInvocationTarget,
    pub call_environment: RuntimeCallEnvironmentRecipe,
}
```

**TD-WORLD-EXACT-ARM.** Once a route plan selects an arm, the VM MUST invoke that arm through its exact binding. It MUST NOT perform selector lookup to recover the implementation.

**TD-WORLD-DIRECT-BINDING-LATEST.** Static proof that one `RouteArmId` is selected removes runtime arm discrimination but does not, by itself, authorize an old executable body after a newer world replaces that arm's body. A normal new send resolves the selected stable arm through the captured world's binding authority, or uses a cached/direct executable target guarded by an exact world/binding assumption. Frozen reflective `Method` invocation is the deliberate exception because its semantics are snapshot-exact rather than live-send lookup.

This is a hard target invariant. Multiple selected arm bodies intentionally share the same selector.

**TD-WORLD-ARM-NO-DICT.** Exact arm bindings are not independently discoverable as selector-table rows. They may be referenced by frozen exact `Method` reflection objects or executable metadata, but selector lookup returns the route head.

---

## 10. Ordinary one-arm behavior

**TD-WORLD-SINGLE-UNCHANGED.** An unconditional one-arm entry executes through the ordinary method path and does not pay multi-arm type-discrimination overhead.

A one-arm conditional entry may require conditional applicability selection, but once the condition is resolved it invokes one ordinary exact binding; it does not require an argument route plan.

This rule must hold for source methods, module functions lowered to ordinary exact callables, trait witnesses, and reconstructed source-free artifacts where their semantics reduce to one arm.

---

## 11. Send evaluation and world-capture timing

The previous architecture left capture timing relative to argument evaluation open. This specification closes it.

Telos evaluates the receiver and invocation arguments according to ordinary expression evaluation order before dispatch selection. Nested sends during that evaluation are independent sends and may observe newer published worlds.

**TD-WORLD-CAPTURE-AFTER-ARGS.** For an ordinary target send, the VM captures the send's `DispatchWorld` **after the receiver and all argument expressions have been evaluated exactly once, and immediately before the first behavior-sensitive target resolution step**.

This gives the following semantics:

```text
evaluate receiver
    ↓
evaluate arguments left-to-right
    ↓
capture latest published world W
    ↓
resolve entry in W
    ↓
conditional applicability in W
    ↓
route selection in W
    ↓
exact arm activation from W
```

Consequences:

1. if argument evaluation publishes a newer world, the outer send observes that newer world;
2. nested sends during argument evaluation capture their own worlds independently;
3. after the outer send captures `W`, publication of `W+1` cannot change any behavior-sensitive decision of that send.

This is the precise interpretation of “latest world at the send boundary” used by this suite.

---

## 12. One-send world pinning

**TD-WORLD-ONE-SEND.** Every behavior-sensitive step of one send MUST use the same captured world.

The implementation may represent the pin as:

- a frame-held world index;
- an epoch/hazard pin;
- an arena generation with retirement discipline;
- a non-owning pointer protected by VM retention;
- `Rc`/`Arc` ownership;
- another representation with equivalent lifetime guarantees.

**TD-WORLD-LEASE-ABSTRACT.** The semantic contract is lifetime and identity stability, not per-send reference counting. No specification consumer may assume that capturing a send performs an `Rc::clone()`.

---

## 13. World-threaded dispatch API discipline

Behavior-sensitive helpers must receive the captured world or an unforgeable lease/token identifying it.

Good:

```rust
fn resolve_entry(
    &mut self,
    world: &SendWorld,
    receiver: Value,
    selector: Symbol,
) -> RuntimeEntryResolution;
```

Bad:

```rust
fn resolve_entry(&mut self, receiver: Value, selector: Symbol) {
    let world = self.dispatch.current(); // may be newer than caller's send
    ...
}
```

**TD-WORLD-NO-RECAPTURE.** A helper participating in an already-started send MUST NOT silently recapture the current global world.

A nested language-level send is a new send and therefore captures the latest world at its own boundary.

---

## 14. Ordinary entry lookup

Conceptual path:

```text
captured W
    + receiver runtime class
    + exact selector
        ↓
W.class_table(receiver class)
        ↓
exact entry lookup
        ↓ miss
rest-family lookup when selector shape permits
        ↓ miss
same-world doesNotUnderstand resolution
```

**TD-WORLD-LOOKUP-SAME.** Exact lookup, rest fallback, and `doesNotUnderstand` fallback for one send MUST all consult the same captured world.

A superclass walk, flattened table, or persistent-parent-table lookup is a representation choice.

---

## 15. Rest-family behavior

The current VM performs rest fallback only after exact lookup fails and validates the accepting invocation shape.

**TD-WORLD-REST-ORDER.** Dispatch worlds MUST preserve exact-selector-before-rest fallback order and the language's invocation-layout acceptance rules.

Rest methods are one behavior entry per applicable base family in the world table. A rest route does not become a typed-route discriminator merely because the executable receives a variable argument pack; the typed-route model keeps rest regions fixed/non-discriminating.

---

## 16. doesNotUnderstand

`doesNotUnderstand` is a selector-miss fallback, not a route-arm fallback.

**TD-WORLD-DNU-DISTINCT.** If a selector entry exists but a dynamic typed-route invocation has no admitting arm, that route miss MUST NOT be converted into selector absence and forwarded to `doesNotUnderstand` unless the dynamic-send language contract explicitly defines that behavior.

Ordinary typed selecting sends cannot reach an admitted no-arm state after successful semantic coverage certification.

---

## 17. Conditional behavior

Conditional inherent applicability depends on exact receiver specialization and semantic evidence, not merely nominal class identity.

**TD-WORLD-CONDITIONAL-BEFORE-ARM.** Runtime conditional applicability is resolved before argument arm selection, preserving the semantic template → instantiation → application order.

A world may cache conditional verdicts by exact runtime receiver type/specialization and entry identity.

**TD-WORLD-CONDITIONAL-NO-DISCOVERY.** Runtime conditional machinery executes checker-produced applicability recipes/evidence. It MUST NOT rediscover impl applicability from source constraints.

---

## 18. Route plan execution

Runtime plan execution consumes:

- the captured world;
- one resolved route head;
- one fixed generic environment, or the dynamic inference result;
- reified runtime types for discriminating arguments;
- compact plan nodes/predicates;
- exact arm bindings.

**TD-WORLD-PLAN-REFERENCE.** Runtime plan execution MUST satisfy the planner specification's reference-selector correctness equation.

**TD-WORLD-PLAN-NO-ALLOC.** A warmed ordinary route selection SHOULD require no heap allocation. Predicate evaluation and plan traversal should operate on existing runtime type identities, stack values, and immutable plan storage.

---

## 19. Runtime type identities

Route caches and predicates require stable process-local identities for reified runtime types/specializations.

**TD-WORLD-RUNTIME-TYPE-ID.** Runtime type IDs used in route cache keys MUST distinguish every specialization whose distinction can change conditional applicability, generic inference, or arm admission.

Nominal `ClassId` alone is insufficient when two values of the same class can carry different reified generic specialization relevant to dispatch.

Runtime type IDs are process-local performance/runtime identities and are not portable artifact semantic IDs.

---

## 20. Dynamic generic inference

When a dynamic boundary lacks `G`, runtime performs the semantic dynamic inference algorithm before arm selection.

```text
runtime receiver/arguments
        ↓
shared generic inference
        ↓
one G
        ↓
route plan under G
```

**TD-WORLD-DYNAMIC-G-ONE.** Dynamic runtime generic inference MUST produce one `G` for the route family. It MUST NOT retry a different `G` per arm.

A world/runtime may cache inference results using exact runtime type inputs and route/generic contract identity.

---

## 21. Trait/conformance dispatch

Current trait runtime machinery may carry one method witness and may dynamically override it by selector lookup. Multi-arm requirements require route-valued witnesses.

**TD-WORLD-TRAIT-ROUTE.** A trait requirement whose selected conformance target is multi-arm MUST retain a route witness/head plus exact evidence sufficient to execute route selection. It MUST NOT be collapsed to one method before runtime argument selection.

**TD-WORLD-TRAIT-OVERRIDE.** Dynamic subclass/witness override logic MUST resolve the requirement's route entry in the captured world. If the result is a route head, subsequent arm selection uses that head; it MUST NOT search by selector after an arm has already been selected.

One-arm trait witnesses continue to use the ordinary method path.

---

## 22. Existential dispatch

An existential value carries conformance evidence for its erased trait surface.

**TD-WORLD-EXISTENTIAL-EVIDENCE.** Runtime existential dispatch MUST use the evidence packed with the existential value (or its validated runtime environment) to obtain the requirement's executable witness. A multi-arm witness remains a route head until runtime arm selection.

Existential result erasure and associated-type environment behavior remain governed by the trait/existential specifications; route planning does not redefine them.

---

## 23. Bilateral dispatch

Bilateral dispatch selects an outer candidate/receiver direction; the selected candidate may contain a typed route.

**TD-WORLD-BILATERAL-LAYERS.** The runtime MUST preserve the distinction between:

```text
bilateral unsupported/decline
```

and:

```text
route selector miss / dynamic route-arm miss / user exception
```

even when control flow is fused for performance.

A bilateral probe executes the selected route in the same captured world used for that probe's behavior-sensitive operations.

---

## 24. Proxy and interception behavior

Proxy/interception metadata that can alter target dispatch belongs to world authority.

**TD-WORLD-PROXY-SAME.** A send that enters proxy/interception resolution MUST use the same captured world for behavior-sensitive interception selection and for any direct target resolution that is semantically part of the same send.

If an interceptor performs a new language-level forwarded send/proceed operation defined as a new send, that operation captures the latest world at its own boundary according to its language semantics.

Planning may not bypass interception merely because it knows an eventual arm unless the interception specification proves that bypass observationally equivalent.

---

## 25. Super sends

A `super` send changes the receiver-entry lookup start region but does not change route-selection semantics.

**TD-WORLD-SUPER.** `super` lookup uses the captured world and begins from the semantically selected superclass behavior. If the selected superclass entry is a route head, ordinary typed route selection executes within that route.

`super` MUST NOT fall back to the subclass's route head after selecting its starting superclass region.

---

## 26. Module-function execution

Module route sets do not merge across modules. Link resolution identifies one module behavior entry; typed arm selection then occurs within that entry.

**TD-WORLD-MODULE-ENTRY.** Runtime/executable module-function route lookup MUST preserve module ownership and exact selector identity. Cross-module same-selector functions never become one runtime route head merely because they share spelling.

Direct source-free module-function arm bindings use `SourceCallableId`/stable source-callable relocation, not selector-only executable discovery.

---

## 27. Entry lookup cache

An immutable world permits simple entry caching.

A conceptual key:

```rust
pub struct EntryCacheKey {
    pub receiver_class: ClassId,
    pub selector: Symbol,
}
```

If the cache is physically owned by one world, world identity is implicit. If shared across worlds, `DispatchWorldId` or equivalent exact-world identity participates in the key.

**TD-WORLD-ENTRY-CACHE.** An entry-cache hit MUST be valid only for the captured world and exact receiver/selector semantics represented by its key.

Negative selector misses may be cached because a published world is immutable.

---

## 28. Conditional applicability cache

A conceptual key includes:

```text
exact runtime receiver specialization
entry identity
captured world if cache not world-owned
```

The value may be absent, ordinary method, or route head.

**TD-WORLD-CONDITIONAL-CACHE.** Nominal class identity MUST NOT be used as the sole key where generic specialization or evidence can change conditional applicability.

---

## 29. Route arm-selection cache

A route-selection cache may memoize:

```text
route head / executable plan
fixed G identity when relevant
exact runtime type IDs for discriminating slots
receiver specialization when not already fixed by head
```

with value:

```text
exact route-local arm index
```

**TD-WORLD-ARM-CACHE.** A route-selection cache hit MUST jump to the same exact arm binding that the executable plan/reference selector would choose.

**TD-WORLD-ARM-CACHE-NO-BROADEN.** Non-discriminating values MUST NOT be added to the key merely for convenience if doing so materially harms cache density; conversely, every semantic discriminator MUST be represented.

---

## 30. Dynamic generic-inference cache

A dynamic inference cache is separate from the arm-selection cache because inference and selection are distinct semantic stages.

**TD-WORLD-G-CACHE.** Cached generic inference MUST be keyed by every runtime type/evidence input on which the shared generic solver depends and by the route generic contract identity. The resulting `G` may then feed the ordinary arm cache/plan.

A failed dynamic inference MAY be cached when failure is stable in the immutable captured world.

---

## 31. Call-site PICs

A call-site polymorphic inline cache can cache frequent exact receiver/argument type states.

**TD-WORLD-PIC-DERIVED.** PICs are derived performance state. They never alter route semantics, never become artifact semantic authority, and may be dropped at any time.

A PIC may direct-jump to an exact arm binding only when its key and world/plan guard imply the same result as the route plan.

---

## 32. Ordinary cache footprint

**TD-WORLD-CACHE-SEPARATE.** Route-specific cache state MUST NOT require widening every ordinary method inline-cache slot. Ordinary calls and global accesses retain dedicated compact cache layouts; route calls pay route-cache memory only where needed.

This follows the audited `Chunk` design, which already separates method and global caches because a universal wider union would waste memory at unrelated sites.

---

## 33. Cache ownership and eviction

World-owned caches are attractive because immutability makes staleness simple: when the world retires, its caches retire.

Alternative shared caches are permitted if exact world identity is in the key/guard.

**TD-WORLD-CACHE-NONAUTH.** Cache mutation MUST NOT alter behavior authority. Every cache entry is evictable without semantic effect.

**TD-WORLD-CACHE-GC.** A cache that stores heap object handles must obey the same GC-root/weak-reference discipline as any other runtime holder. “Cache” is not an exemption from reachability correctness.

---

# Part II — World construction and publication

## 34. Candidate-world construction

Behavior updates are staged off to the side:

```text
published world W
    + validated new semantic/executable contributions
        ↓
candidate builder
        ↓
candidate world W'
        ↓
structural validation
        ↓
loaded-assumption compatibility
        ↓
atomic publish or reject
```

**TD-WORLD-CANDIDATE-UNPUBLISHED.** Mutable builder structures MAY be used while constructing a candidate, but they MUST NOT be visible to live sends until publication completes.

---

## 35. Structural sharing

Immutable worlds do not imply full copying.

A candidate SHOULD structurally share unchanged:

- class dispatch tables;
- selector maps;
- route heads;
- arm-binding blocks;
- executable plans;
- stable relocation tables;
- GC root segments;
- assumption indexes.

**TD-WORLD-SHARE-IMMUTABLE.** Shared state between worlds MUST itself be immutable or otherwise safely versioned so one world cannot observe another world's mutation.

**TD-WORLD-CANDIDATE-COST.** Candidate construction SHOULD scale primarily with changed/affected behavior rather than total loaded behavior when practical.

---

## 36. Candidate initialization

Candidate construction may require runtime initialization of method closures, native bindings, type environments, or class-side behavior.

**TD-WORLD-INIT-ISOLATED.** Initialization of a candidate MUST NOT mutate the published world's behavior authority.

If initialization executes Telos code, the specification of that initialization context must identify which world its sends observe. The safe default is that ordinary code executed before publication runs against the currently published world, while candidate-only construction uses explicit unpublished builder access rather than pretending the candidate is globally live.

**TD-WORLD-INIT-FAIL.** Initialization failure rejects the candidate and leaves the old published world unchanged.

---

## 37. Candidate validation

Before publication, validate:

1. selector-table uniqueness and shape;
2. exact arm-binding completeness;
3. route plan/contract fingerprints;
4. conditional executable recipes;
5. trait/conformance witness relocations;
6. finality constraints;
7. sealed hierarchy constraints;
8. loaded executable assumptions affected by the change;
9. GC-root ownership for every retained heap binding;
10. artifact/runtime relocation bounds.

**TD-WORLD-VALIDATE-NO-REPAIR.** Candidate validation may reject an incoherent/incompatible candidate but MUST NOT invent runtime tie-breaking or mutate route semantics to repair it.

---

## 38. Loaded dispatch assumptions

Optimized executable code may depend on facts such as:

```text
ExactReceiver(C)
SealedHierarchy(H, fingerprint)
FinalEntry(E)
RouteContract(E, fingerprint)
ConditionalApplicability(P)
StableTraitWitness(W)
```

These assumptions are explicit data, not inferred from machine-code shape.

**TD-WORLD-ASSUMPTION-EXPLICIT.** Every world-relative direct/guarded optimization whose validity can be broken by publication MUST register or otherwise expose the exact semantic assumption that must be checked.

---

## 39. Reverse assumption indexes

A naive candidate validator could scan every loaded assumption after every change. That is correct but scales poorly.

**TD-WORLD-ASSUMPTION-INDEX.** The target runtime SHOULD maintain reverse indexes from changed semantic keys to loaded assumptions that depend on them, for example:

```text
route entry -> loaded route-contract assumptions
sealed root -> loaded hierarchy assumptions
trait requirement/witness -> loaded witness assumptions
conditional domain -> loaded conditional assumptions
```

Candidate validation then walks affected assumptions rather than the entire loaded-code universe.

---

## 40. Route-contract compatibility

A candidate that changes a route entry used by loaded code must preserve the loaded code's semantic contract or invalidate/recompile that code before publication according to the runtime's code-management model.

**TD-WORLD-ROUTE-COMPAT.** Compatibility is evaluated using route semantic contracts/subtyping and the assumptions recorded by the executable, never by comparing method counts, selector-table addresses, or source declaration order.

Examples of potentially incompatible changes include:

- removing a required arm/domain;
- adding an arm that changes the least selected result over a loaded call region;
- changing a result so a loaded static result contract no longer holds;
- changing a generic route contract;
- changing conditional applicability in a region relied upon by loaded code.

An added disjoint arm may be compatible with some loaded call regions and incompatible with others; validation should be assumption-precise.

---

## 41. Sealed-hierarchy compatibility

**TD-WORLD-SEALED-COMPAT.** A candidate MUST reject or invalidate loaded code that relied on a sealed/exact receiver closure if the candidate would admit a new runtime receiver region outside the certified closure.

Open hierarchies do not gain closure merely because no new subclass is present in one candidate.

Finality and hierarchy closure remain separate axes.

---

## 42. Final-entry compatibility

**TD-WORLD-FINAL-COMPAT.** A final route entry cannot gain replacement/extension contributions in a candidate world in violation of its semantic finality contract.

A final receiver class does not automatically imply every route entry is final, and a final route entry does not make the receiver hierarchy closed. Candidate validation must preserve this separation.

---

## 43. Atomic publication

Publication changes the globally current world in one operation after all validation succeeds.

```rust
// Illustrative API.
fn publish_dispatch_world(candidate: ValidatedDispatchWorld) -> DispatchWorldId;
```

**TD-WORLD-ATOMIC-PUBLISH.** There MUST NOT be an observable intermediate state in which some class behavior comes from the candidate and other behavior comes from the old world.

**TD-WORLD-NO-DOUBLE-PUBLISH.** The architecture MUST NOT rely on a two-step “mutate live tables, then remember to increment an epoch/version” protocol. Publication itself is the authority transition.

---

## 44. Concurrent or re-entrant publication

Even in a primarily single-threaded VM, native re-entry, tooling, or future concurrency can make publication ordering relevant.

**TD-WORLD-PUBLISH-SERIALIZE.** Candidate publication MUST serialize competing publications against one nominated current-world state or use an equivalent compare-and-publish protocol. A candidate validated against `W` MUST NOT silently overwrite an intervening `W2` without revalidation/merging.

The exact synchronization primitive is implementation-specific.

---

# Part III — Lifetime, GC, and reflection

## 45. Old-world lifetime

A world cannot be reclaimed while any in-flight send, suspended activation, frozen reflective value, or other runtime object still semantically depends on it.

**TD-WORLD-LIFETIME.** Publication of a new world retires the old world from *new send capture* but does not invalidate existing leases/snapshots.

The implementation may reclaim a retired world when no remaining runtime root/lease can observe it.

---

## 46. Suspended fibers and continuations

A send's world lease need only survive the behavior-sensitive portion of that send unless an activation or reflective callable explicitly captures world-relative behavior for later use.

**TD-WORLD-SUSPEND.** If execution can suspend while a send still requires its captured world's behavior state, the lease/pin MUST survive suspension and resume.

Ordinary method activation after exact target selection need not keep the entire world alive merely because the callee code was selected there, provided the exact target and any required call environment are independently rooted and nested sends capture their own worlds.

This permits tighter world lifetimes than “every frame permanently owns its caller's world.”

---

## 47. GC rooting

The audited VM uses generational `ObjRef` arena handles and exhaustive VM root enumeration. A raw `ObjRef` retained in Rust data is not automatically a GC root.

**TD-WORLD-GC-ROOT.** Every heap object reachable only through a live `DispatchWorld`, route head, exact arm binding, frozen method/family snapshot, or world-owned cache MUST be traced/rooted or held through a runtime rooting abstraction that the collector recognizes.

**TD-WORLD-GC-NO-RC-FICTION.** Reference-counting a Rust wrapper around `ObjRef` does not by itself root the referenced heap object. Rust ownership lifetime and Telos GC reachability are distinct.

**TD-WORLD-GC-EXHAUSTIVE.** Adding world/runtime fields that can retain heap handles MUST participate in the VM's exhaustive root classification so omitted roots fail review/tests rather than becoming latent use-after-free corruption.

---

## 48. World root representation

A world may retain roots as:

- traced arrays of `ObjRef`;
- registered root sets;
- stable executable handles resolved through another rooted owner;
- segmented immutable root blocks shared among worlds;
- another collector-integrated representation.

**TD-WORLD-ROOT-SHARE.** Structural sharing of immutable world data SHOULD permit structural sharing of its GC root representation where safe, avoiding O(total methods) root-copy cost per publication.

---

## 49. Frozen Method semantics

A reified exact `Method` denotes one exact executable arm/method binding, not “whatever currently answers this selector.”

**TD-WORLD-METHOD-FROZEN.** Once captured, invoking a frozen exact `Method` MUST continue to invoke that exact method/arm according to the reflection specification, even after a newer world publishes a different selector entry, unless the language explicitly defines live method objects instead.

The current runtime already models bound method objects around exact method handles; typed routes extend the identity so a reflected arm remains exact even though its selector's live entry is a route head.

---

## 50. Frozen MethodFamily / route snapshot semantics

The current runtime has immutable `MethodFamilyObject` snapshots that copy exact methods/rest candidates at capture time. Typed routes require route-aware family snapshots.

**TD-WORLD-FAMILY-FROZEN.** A captured method family/route reflection value MUST preserve the route/member set it observed at capture. Later world publication does not mutate it in place.

The implementation does not have to retain the entire old `DispatchWorld`. It MAY compact the necessary slice into:

```text
route contract
stable arm identities
exact rooted executable arm bindings
reflection metadata
required type/conformance environment
```

**TD-WORLD-FAMILY-COMPACT.** Compact frozen route snapshots are preferred when they substantially reduce old-world retention and preserve all reflective semantics.

---

## 51. Live family values versus frozen snapshots

Telos distinguishes creating a live/bound family operation from capturing a reflective immutable family snapshot.

**TD-WORLD-FAMILY-CAPTURE.** Any operation documented as capture/snapshot uses one nominated world and freezes the resulting route/member set. Any operation documented as live invocation performs a new send and therefore captures the latest world at its send boundary.

The implementation must not blur these two modes merely because both use selector-family syntax internally.

---

## 52. Reflection without heap allocation for views

Reflection APIs may expose lists/maps of arms, methods, selectors, or metadata as immutable views rather than eagerly allocated language collections, provided their lifetime and world/frozen-snapshot semantics are well defined.

**TD-WORLD-REFLECTION-VIEW.** A zero-allocation reflective view over world/frozen data MUST pin or own exactly the immutable backing state it needs and MUST NOT expose mutable runtime tables.

This permits efficient `MethodFamily`/route inspection without making reflective observation a source of dispatch authority.

---

# Part IV — Complete behavior-path coverage

## 53. Ordinary Invoke

**TD-WORLD-PATH-INVOKE.** Ordinary instance/class sends resolve their entry and fallbacks in the captured world.

During migration, an ordinary cache may still use `world_version`; after world authority is established, cache validity should be tied directly to the captured world/table identity rather than global mutation epoch.

---

## 54. Rest fallback

**TD-WORLD-PATH-REST.** Rest-family lookup and acceptance run in the same captured world as the exact lookup that missed.

---

## 55. doesNotUnderstand

**TD-WORLD-PATH-DNU.** `doesNotUnderstand` lookup and override resolution use the same captured world as the failed send.

---

## 56. Super

**TD-WORLD-PATH-SUPER.** Super sends use the captured world and semantic superclass start point; they do not recapture after superclass resolution.

---

## 57. Dynamic packed sends

**TD-WORLD-PATH-DYNAMIC.** Dynamic selector/generic/route boundary checks for one target send execute against one captured world after the dynamic receiver/argument expressions are evaluated.

---

## 58. Trait witness override

**TD-WORLD-PATH-TRAIT.** Runtime trait-witness override/subclass resolution uses world-owned entry authority, not `ClassObject::methods`, and can return either ordinary method or route head.

---

## 59. Conditional invocation

**TD-WORLD-PATH-CONDITIONAL.** Conditional inherent invocation/override paths use world-owned conditional and entry authority.

---

## 60. Bilateral dispatch

**TD-WORLD-PATH-BILATERAL.** All behavior-sensitive candidate probes participating in one bilateral dispatch operation must obey the bilateral specification's world-capture contract and must not mix mutable legacy dictionaries with world-owned route heads.

If bilateral semantics define candidate probes as separate sends, each probe captures according to that definition; otherwise a shared operation world is threaded explicitly. The implementation must follow the language-level bilateral rule rather than accidental helper recapture.

---

## 61. Proxy/interception forwarding

**TD-WORLD-PATH-PROXY.** Proxy/interception behavior selection and any same-send target continuation use nominated world authority. Explicit new sends made by user/interceptor code capture independently.

---

## 62. Behavior-sensitive reflection

**TD-WORLD-PATH-REFLECTION.** Reflection that asks “what does this behavior currently expose?” must nominate/capture one world and produce a frozen or explicitly live view. It MUST NOT scan one mutable class dictionary while another thread/tool publishes route metadata elsewhere.

---

## 63. Module behavior

**TD-WORLD-PATH-MODULE.** Module behavior entry resolution uses the linked module entry identity and exact executable binding/route head produced for that module; it must not merge same-selector entries across modules at runtime.

---

## 64. Exact executable calls

**TD-WORLD-PATH-EXACT.** An already-resolved exact executable arm does not perform selector lookup. Any world guard needed to justify the exact call is validated before activation; nested sends in the method body capture their own worlds normally.

---

# Part V — Repository migration architecture

## 65. Mutable class dictionaries

At the audited baseline, `ClassObject` contains mutable:

```rust
methods: MethodsMap
rest_methods: HashMap<Symbol, ObjRef>
base_names: HashMap<Symbol, Vec<Symbol>>
```

and `add_method` mutates `methods` directly.

Target classification:

```text
before publication:
    allowed as candidate/bootstrap builder

after publication:
    compatibility mirror only, or removed from live dispatch
```

**TD-WORLD-MIGRATE-DICTIONARY.** No target live send path may read a mutable compatibility mirror as authoritative after the corresponding behavior has been published into a `DispatchWorld`.

---

## 66. world_version migration

The audited VM increments global `world_version` after method installation and stores it in every ordinary monomorphic `InlineCache`.

Target:

```text
publication changes current DispatchWorld identity
world-local or world-keyed caches validate directly against that identity
```

**TD-WORLD-MIGRATE-EPOCH.** `world_version` MAY temporarily invalidate legacy cache paths while they migrate, but candidate semantic validation and route-world identity MUST NOT be implemented as “bump the global version and trust it.”

---

## 67. install_method_binding migration

The current sequence is effectively:

```text
validate method
mutate ClassObject.methods
mutate rest map if needed
world_version += 1
```

Target sequence:

```text
validate/stage behavior contribution
build affected immutable table/route head
validate candidate world
publish candidate atomically
```

**TD-WORLD-MIGRATE-INSTALL.** Method installation APIs exposed to bootstrap, loader, REPL, or development tooling MUST eventually stage candidate-world updates instead of mutating published behavior directly.

---

## 68. Bootstrap and primordial universe

Bootstrap may need mutable construction because the world does not yet exist.

**TD-WORLD-BOOTSTRAP-BUILDER.** Primordial/native method installation MAY populate mutable unpublished builders. Before ordinary user/runtime sends begin, those builders MUST be frozen into the initial published `DispatchWorld`.

Bootstrap must not create an exception where route heads are stored in one authority and ordinary methods remain permanently authoritative in mutable class maps.

---

## 69. Native method registration

Native methods are exact executable bindings like bytecode methods.

**TD-WORLD-NATIVE.** Native registration participates in candidate/bootstrap world construction and exact arm binding. A native route arm is selected by semantic route identity and invokes its exact native target; selector recovery after arm selection remains forbidden.

---

## 70. Current MethodFamily snapshots

The audited runtime's `MethodFamilyObject` snapshots exact methods/rest candidates by scanning effective method dictionaries at capture.

**TD-WORLD-MIGRATE-FAMILY.** Route-aware family capture MUST move its source from mutable `ClassObject` dictionaries to one captured `DispatchWorld`, preserving exact capture order/semantics where externally observable and adding route-arm/family metadata required by typed dispatch.

---

## 71. Current trait witness override

The audited runtime's dynamic witness override can recover a subclass method by looking up the witness selector in the class hierarchy.

**TD-WORLD-MIGRATE-TRAIT.** This path must become route-entry aware: subclass override resolution may return an ordinary method or a route head, and exact arm execution thereafter is binding-based rather than selector-based.

---

## 72. Current GC root enumeration

The audited VM intentionally uses exhaustive `VM` destructuring in root collection so new retaining fields must be classified.

**TD-WORLD-MIGRATE-GC.** Adding current/retired world references, world-owned root blocks, route caches, or frozen route snapshots to the VM/runtime MUST update exhaustive root classification and forced-GC tests in the same change that introduces the retaining field.

---

# Part VI — Development updates and live evolution

## 73. Development-mode method replacement

Telos tooling may support replacing behavior in a running development environment.

**TD-WORLD-DEV-REPLACE.** Replacement is expressed as candidate-world construction and atomic publication. It is not in-place monkey patching of the currently published selector dictionary.

A replacement that violates finality, route coherence, loaded assumptions, or sealed hierarchy contracts is rejected or requires controlled invalidation/recompilation before publication.

---

## 74. Adding a route arm live

Adding an arm can change selection over existing argument regions even when it does not remove an old arm.

**TD-WORLD-DEV-ADD-ARM.** A live arm addition MUST be recertified as part of the candidate effective route and checked against loaded route-contract/result assumptions before publication.

The runtime MUST NOT append an arm to an existing published route-head vector in place.

---

## 75. Removing or changing an arm

**TD-WORLD-DEV-CHANGE-ARM.** Removing an arm, changing its domain, changing its result contract, or changing its conditional applicability constructs a new semantic/executable route version. Loaded assumptions depending on the old contract must be validated or invalidated before publication.

Body-only replacement of an arm may preserve semantic route contract identity while changing the exact executable binding in the candidate world. Frozen exact `Method` objects retain the old binding according to their snapshot semantics.

---

## 76. Package load/link updates

New package contributions may affect globally extensible impl routes.

**TD-WORLD-LOAD-RECERTIFY.** Link/load-time additions that can contribute route arms MUST run semantic composition/coherence and candidate-world compatibility before becoming live. The VM is not permitted to discover a late incoherence while executing a send.

---

# Part VII — Runtime failure semantics

## 77. Selector absence

Selector absence follows ordinary selector-miss behavior, including rest-family and `doesNotUnderstand` semantics as specified by the language.

## 78. Typed selecting route miss

**TD-WORLD-TYPED-NO-MISS.** A typed selecting send whose static application was certified covered cannot legitimately reach a no-admitting-arm runtime result for an admitted runtime state. If it does, the runtime reports an internal semantic/executable inconsistency rather than applying an arbitrary fallback.

## 79. Dynamic route miss

A dynamic send may have a selector entry but no arm admitting the reified runtime argument types.

**TD-WORLD-DYNAMIC-MISS.** This failure is distinct from selector absence and is reported according to the dynamic-call contract (typically a type/dispatch boundary failure), not silently converted into an unrelated arm or source-order fallback.

## 80. Runtime ambiguity

**TD-WORLD-NO-AMBIGUITY-REPAIR.** Runtime route selection MUST NOT contain tie-breaking semantics for two incomparable admitting least arms. A reachable ambiguity indicates invalid semantic certification/artifact corruption and is treated as an internal failure.

## 81. Predicate/runtime type failure

If an artifact claims an arm discriminator is executable but the runtime lacks the required predicate implementation, this is an executable compatibility/completeness error, not evidence that the type regions are disjoint.

---

# Part VIII — Performance architecture

## 82. Lookup cost targets

The target hot paths are:

```text
ordinary monomorphic one-arm send:
    tiny IC / world-keyed entry hit -> exact method

route PIC hit:
    key compare -> exact arm binding

route plan hit:
    compact type predicates -> leaf -> exact arm binding
```

**TD-WORLD-PERF-ONE-ARM.** The generalized route architecture MUST NOT regress the ordinary one-arm send into route-head allocation/selection.

**TD-WORLD-PERF-ROUTE.** Warm route selection SHOULD be allocation-free and proportional to the discriminating tests required by the optimized plan, not to total methods in the module/class universe.

---

## 83. World publication cost

**TD-WORLD-PERF-PUBLISH.** Publication SHOULD avoid O(total loaded behavior) copying and O(total loaded assumptions) validation when structural sharing and reverse dependency indexes can make work proportional to affected state.

Correctness comes first; a simple full validation may be an initial implementation, but the architecture must not encode full scans as a semantic requirement.

---

## 84. Old-world retention cost

**TD-WORLD-PERF-RETENTION.** Long-lived frozen reflection values SHOULD retain the smallest immutable snapshot sufficient for their semantics rather than pinning an entire historical world when practical.

Instrumentation should report retired-world count, retained bytes/root handles, and the major retention sources.

---

## 85. World/cache observability

Recommended counters:

```text
DispatchWorldPublished
DispatchWorldRejected
DispatchWorldRetired
DispatchWorldLiveRetired
DispatchWorldTablesShared
DispatchWorldTablesRebuilt
DispatchAssumptionsChecked
DispatchAssumptionIndexHits
EntryCacheHits / Misses
ConditionalCacheHits / Misses
RouteArmCacheHits / Misses
RoutePlanNodesExecuted
RouteDynamicGenericInferenceHits / Misses
RoutePICHits / Misses
FrozenRouteSnapshotBytes
```

**TD-WORLD-METRICS-NONSEMANTIC.** Performance counters are observational only and never feed semantic selection/fingerprints.

---

# Part IX — Verification

## 86. World-capture tests

Required behavioral tests include:

1. publish `W2` during argument evaluation of a send that began while `W1` was current; outer send MUST capture/use `W2` after arguments;
2. publish `W3` after the outer send captures `W2` but before route selection completes; outer send MUST remain on `W2`;
3. nested send during argument evaluation captures independently;
4. helper calls cannot recapture a newer world mid-send.

These directly verify **TD-WORLD-CAPTURE-AFTER-ARGS** and **TD-WORLD-ONE-SEND**.

---

## 87. Cache equivalence tests

For each cache layer:

```text
cold execution
cache fill
cache hit
cache eviction
world publication
post-publication execution
```

must produce the same selected exact arm/result/failure as uncached plan execution in the appropriate captured world.

**TD-WORLD-TEST-CACHE-EQUIV.** Cache state may change timing only.

---

## 88. Forced-GC tests

Forced GC must occur while live references exist only through:

- current world arm binding;
- retired-world in-flight send;
- frozen exact method;
- frozen method family/route snapshot;
- world-owned entry/arm cache if the cache intentionally holds strong handles;
- trait route witness environment.

**TD-WORLD-TEST-GC.** Every such reachable object MUST survive collection; after the final semantic root is released, it must become collectible according to ordinary GC rules.

---

## 89. Candidate rejection tests

Construct candidates that attempt:

- incoherent route arm addition;
- final-entry extension;
- sealed hierarchy extension;
- route result incompatibility with loaded assumptions;
- missing exact arm binding;
- invalid route plan relocation;
- initialization failure.

**TD-WORLD-TEST-REJECT-ATOMIC.** After each rejected candidate, the previous world MUST remain fully functional and byte-for-byte/identity-equivalent as the current published authority; no partial behavior mutation may leak.

---

## 90. Reflection snapshot tests

Capture a `Method`, route family, and bound family in `W1`; publish replacements/additions in `W2`; verify:

- frozen `W1` exact method still invokes its original binding;
- frozen `W1` family still exposes its captured members;
- a newly captured/live family in `W2` exposes `W2` behavior;
- GC keeps only the required old bindings/snapshot state alive.

---

## 91. Trait route tests

Verify:

- one-arm requirement uses ordinary witness path;
- multi-arm requirement carries route witness;
- subclass override can change route head in a newer world;
- exact selected arm never relooked up by selector;
- existential evidence selects the correct route witness;
- publication compatibility catches witness/route contract changes used by loaded code.

---

## 92. Source/source-free parity

**TD-WORLD-TEST-ARTIFACT-PARITY.** A runtime world constructed from source-free `.telosc` semantic/executable products must expose the same route contracts, selector entries, arm selection, reflection snapshots, and compatibility behavior as a corresponding fresh-source build.

Artifact reconstruction must not reverse-engineer semantic routes from runtime method dictionaries.

---

# Part X — Repository integration map

## 93. Audited baseline seams

This table is implementation mapping, not timeless semantics.

| Current seam | Target migration |
|---|---|
| `telos-core/src/heap/class.rs::ClassObject.methods` | unpublished builder/compatibility mirror; remove as live behavior authority |
| `ClassObject.rest_methods` | move published rest behavior into world-owned class table |
| `ClassObject.base_names` | world-owned behavior index or immutable shared projection |
| `ClassObject::add_method` | bootstrap/candidate staging only |
| linked/detached module function executable lookup | world-owned `ModuleDispatchTable` or exact world-guarded relocation |
| `VM.world_version` | legacy invalidation epoch; replace semantic role with `DispatchWorldId`/assumptions |
| `install_method_binding()` | stage + candidate validate + atomic publish |
| ordinary `InlineCache { class, method, version }` | preserve compact migration path; target world-aware compact cache |
| `lookup_method_in_hierarchy` | world-owned entry resolution |
| `lookup_rest_method` | world-owned same-world rest resolution |
| dynamic trait witness override by selector | route-aware world entry resolution |
| `MethodFamilyObject` dictionary scan snapshot | capture from one `DispatchWorld`; route-aware compact snapshot |
| `VM::collect_roots` exhaustive root enumeration | classify current/retired worlds, root blocks, route snapshots/caches |
| `ExecutableSemanticPool` route metadata | immutable executable plan/binding authority referenced by worlds |

---

## 94. Target runtime relationship graph

```text
VM
 │
 ├── current DispatchWorldId/ref
 ├── retired world retention registry
 ├── loaded dispatch assumption index
 └── runtime caches / executable pools

DispatchWorld
 │
 ├── immutable ClassDispatchTable[]
 │       ├── exact selector -> Method | RouteHead
 │       └── rest/base indexes
 │
 ├── immutable ModuleDispatchTable[]
 │       └── exact selector -> Method | RouteHead
 │
 ├── RuntimeRouteHead[]
 │       ├── executable plan
 │       └── arm binding range
 │
 ├── RuntimeArmBinding[]
 │       └── exact rooted executable targets
 │
 └── conditional/trait/proxy/stable binding authority
```

The representation may split or share these arrays; authority relationships are normative.

---

# Part XI — Normative invariants

## 95. Core runtime invariants

A conforming implementation preserves all of the following:

1. **TD-WORLD-IMMUTABLE** — published behavior is immutable.
2. **TD-WORLD-AUTHORITY-ONE** — one live behavior authority exists.
3. **TD-WORLD-ENTRY-ONE** — one selector maps to one entry.
4. **TD-WORLD-EXACT-ARM** — selected arms invoke exact bindings without selector recovery.
5. **TD-WORLD-SINGLE-UNCHANGED** — one-arm behavior stays ordinary.
6. **TD-WORLD-CAPTURE-AFTER-ARGS** — target world is captured after receiver/arguments, immediately before behavior-sensitive resolution.
7. **TD-WORLD-ONE-SEND** — one captured world governs one send.
8. **TD-WORLD-LEASE-ABSTRACT** — world pinning is semantic, not tied to `Rc`.
9. **TD-WORLD-CONDITIONAL-BEFORE-ARM** — receiver applicability precedes arm selection.
10. **TD-WORLD-DYNAMIC-G-ONE** — one dynamic `G` before arm selection.
11. **TD-WORLD-CACHE-NONAUTH** — caches are evictable derived state.
12. **TD-WORLD-ATOMIC-PUBLISH** — publication is all-or-nothing.
13. **TD-WORLD-NO-DOUBLE-PUBLISH** — no mutate-then-bump authority protocol.
14. **TD-WORLD-GC-ROOT** — world-held heap bindings are true GC roots or equivalent.
15. **TD-WORLD-FAMILY-FROZEN** — captured reflection is immutable across publication.
16. **TD-WORLD-NO-AMBIGUITY-REPAIR** — runtime never repairs semantic ambiguity.

---

# Part XII — Explicitly rejected runtime designs

## 96. Mutable arm vector under one selector

Rejected. A published route head and its arm bindings are immutable within a world.

## 97. One selector dictionary row per arm

Rejected. It destroys selector identity and introduces hidden/source-order dispatch semantics.

## 98. Global mutation epoch as the world model

Rejected. An epoch invalidates caches but does not provide immutable behavior snapshots, atomic compatibility validation, or old-world lifetime semantics.

## 99. Current heap as proof of hierarchy closure

Rejected. Lack of currently allocated/loaded subclasses is not semantic sealedness.

## 100. Selector recovery after arm selection

Rejected. Exact arm bindings are mandatory.

## 101. Per-send mandatory `Rc::clone()`

Rejected as a normative requirement. Implementations may use `Rc`, but world pinning can be cheaper and representation-neutral.

## 102. Capturing the world before argument evaluation

Rejected by this suite. It would allow argument-side publication to complete before the outer dispatch while forcing the outer send to use a stale pre-argument world, contrary to the chosen “latest at target send boundary” rule.

## 103. Helper recapture mid-send

Rejected. It permits one send to observe multiple worlds.

## 104. Cache handles treated as non-roots by default

Rejected. A strong cached heap handle is a reachability edge and must be traced/rooted or deliberately weak.

## 105. Full-world retention for every reflective route view

Rejected as the default architecture. It is permitted only when necessary; compact immutable route/family snapshots are preferred.

## 106. Runtime coherence repair

Rejected. World publication validates semantic route coherence; execution does not choose arbitrary winners.

## 107. Dynamic binder for all typed sends

Rejected. Typed selecting sends arrive with one fixed `G`; only dynamic boundaries lacking `G` run the runtime inference stage.

---

# Part XIII — Completion gate

## 108. Runtime architecture gate

The dispatch-world architecture is complete only when all of these are true:

```text
Authority
  ✓ published sends read DispatchWorld, not mutable ClassObject behavior
  ✓ ordinary methods and route heads share one selector-entry authority

Atomicity
  ✓ candidate built off-line/unpublished
  ✓ validation completes before publication
  ✓ rejected candidate leaves old world untouched

Send consistency
  ✓ receiver/arguments evaluated once
  ✓ latest world captured after argument evaluation
  ✓ one world threaded through lookup/conditional/route/dNU

Typed routes
  ✓ one-arm route uses ordinary method path
  ✓ multi-arm route uses one route head
  ✓ selected arm uses exact binding, never selector lookup
  ✓ one fixed G before arm selection

Traits / bilateral / proxy
  ✓ route-valued witnesses preserved
  ✓ all behavior paths use nominated world authority
  ✓ outer protocols remain semantically distinct

GC / lifetime
  ✓ current and retired world roots are collector-visible
  ✓ in-flight sends survive publication + forced GC
  ✓ frozen methods/families remain valid
  ✓ old world/snapshot data can retire when no longer referenced

Caches
  ✓ route caches separate from ordinary IC footprint
  ✓ cache hits equal uncached plan/reference selection
  ✓ caches are evictable non-authority

Artifacts
  ✓ source-free constructed worlds match fresh-source worlds
  ✓ malformed/mismatched plan/binding records cannot become published

Performance
  ✓ warmed one-arm path unchanged in shape
  ✓ warmed route selection allocation-free
  ✓ candidate construction and assumption validation can scale with affected state
```

The target is not merely “typed overloads run.” The target is one coherent dispatch architecture in which source semantics, executable planning, live publication, reflection, caches, GC, and dynamic evolution all agree on the same immutable route authority.
