# Telos implementation correspondence requirements

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


The mechanized calculus proves a language rule only if the compiler/runtime actually constructs the evidence assumed by that rule. This document defines the bridge.

## 1. Compiler obligations

For every typed call that can enter an interceptable generated stub, the compiler must preserve enough information to identify:

- requested source surface `S`;
- exact selector;
- fixed ground generic descriptor `G`;
- caller static argument pack `A`;
- caller static result bound;
- the routable exact entry or symbolic rest declaration that generated the stub.

The compiler must not specialize a proxy stub in a way that drops the caller Site key when runtime arm selection remains open.

## 2. Runtime selection obligations

The runtime constructs `Arm` only after ordinary route selection. The recorded Arm must identify the actual selected declared arm, not merely:

- the broad route family;
- the first admitting arm;
- the statically expected arm;
- the target arm selected by a later Proceed call;
- a rest pseudo-selector.

Construction must validate or derive `Arm.Result <: Site.Result` from the same route laws used by ordinary typed dispatch.

## 3. Invocation capability

`Invocation<S,Site,Arm>` is opaque and source-unconstructible. Runtime representation may be virtualized, stack-resident, or promoted on escape, but representation choices may not let source code mutate its type indices or substitute an arbitrary target.

Permitted observations should be specified explicitly. In particular, reflection may expose the generated proxy type while withholding target, interceptor, raw captured state, and any capability that would forge another Arm.

## 4. Proceed

`Proceed<S,Arm>` retains arguments/capability state needed to perform an ordinary target send. It does not promise that the target will choose the identical arm. Target reselection is allowed and required for normal open dispatch.

The implementation adapter must record both:

- retained proxy Arm;
- target-selected arm.

The correspondence check verifies that target-selected result refines the retained Arm result.

If Proceed escapes, all native state reachable across guest reentry must be GC-rooted. A raw pointer into a dead activation is a correctness bug, not merely an optimization defect.

## 5. Rekey and mapped surfaces

For each interceptable source arm, the compiler/surface engine must identify exactly one corresponding arm in the target mapped surface. `Rekey` preserves selector, fixed `G`, and argument pack for result mapping.

Final/sacred entries are outside ordinary interception. A mapped surface must either preserve them semantically or construction fails according to the language rule.

The first paper theorem should not claim `MapArguments` until the implementation exposes the necessary two-surface evidence: transformed caller Site versus source target Arm.

## 6. Generated proxy types and stubs

Synthesis requirements:

- one ordinary stub per routable exact entry;
- one rest stub per symbolic rest clause;
- no infinite exact-selector expansion for rest;
- creation-time exposed shape fixed for that proxy type/surface;
- cache key includes all structural inputs that affect generated shape;
- target allocation identity is not part of proxy type identity;
- final target routes are identified in the same world used for bypass/invocation.

A production correspondence record should list requested surface, authority/viewer, synthesis mode, structural world input, generated descriptor identity, stub set, and each stub's route/rest provenance.

## 7. Generic calls

Inference occurs before the invocation evidence is finalized. The exact same ground `G` must flow into Site, runtime arm selection, Arm, message view, and cache key. Runtime arm selection must not rerun generic inference based on candidate arms or result expectations.

## 8. Rest calls

A rest declaration resolves an incoming selector to a declaration shape, but Site/Arm retain the incoming exact selector. Inline caches must also discriminate the exact selector.

## 9. Finality/world consistency

Target finality decision, handler bypass, and target invocation must refer to one coherent world for a send. A transformed proxy cannot erase finality. Later publication that would invalidate an active finality obligation must be rejected or force whatever explicit invalidation protocol P1 defines.

## 10. Allocation correspondence

The language semantics treats arguments/message/invocation/proceed as typed views/capabilities; it does not require heap allocation. An optimized VM may virtualize them in the active-call window, with escape or identity observation forcing materialization.

The audited production implementation at `next@149746fc` does **not** yet realize that optimization for `Invocation`: `capture_intercepted_call` unconditionally allocates an `Object::Interception` before handler delivery. `capture_proceed` likewise allocates when a `Proceed` capability is explicitly captured. `Invocation.message`, by contrast, is structurally lazy and is materialized only when requested.

Therefore TI-E1 is currently an implementation/optimization gap, not merely an unmeasured performance claim. Any later zero-allocation promotion requires both a changed runtime representation and allocation counters at the materialization/escape boundaries. GC-root evidence remains required for promoted capabilities.

## 11. Construction theorem target

The implementation bridge should eventually justify:

> For every production typed interception entry event, the emitted trace decodes to a calculus invocation whose Site and Arm satisfy TI-P1, whose mapped target key satisfies TI-P2 when applicable, and whose Proceed target transition is simulated by the ordinary-send rule.

This is narrower and more defensible than claiming the entire Telos compiler is proved correct.


## 12. Fixed-surface machine correspondence

The first operational bridge is now specified by [operational-semantics.md](operational-semantics.md) and mirrored in `probes/model/interception_machine.py`.

The compiler/runtime adapter must distinguish four bounds/keys rather than emitting one overloaded "call type":

1. source caller `Site`;
2. selected source `Arm`;
3. handler result bound — `Arm.Result` for ordinary interception or `Rekey<Arm,T>.Result` for mapped interception;
4. caller result contract after transformation.

For mapped interception, the handler bound must be obtained from the selected Arm correspondence. Deriving it from `F(Site.Result)` is explicitly non-corresponding.

The fixed-surface operational model admits the following implementation transitions:

- generated stub entry -> typed handler entry;
- handler -> fresh ordinary target send through Proceed;
- target return -> handler continuation;
- handler result -> caller;
- target-final stub -> direct target path without handler entry.

Each production trace used for TI-P4/TI-P5 must expose enough information to discriminate these transitions.

## 13. Trace schema v2

The production-facing contract is [trace-contract.md](trace-contract.md). In addition to Site/Arm/exact-call evidence, mapped handlers record the independently expected rekeyed Arm and a caller-result contract distinct from the handler result bound.

Every invocation also records `entry_target_arm`: the ordinary target selection used to classify finality at stub entry. It may be more specific than the retained source Arm. This prevents finality evidence from being inferred from the proxy/source arm alone.

Proceed events carry a unique `proceed_id` and must be paired with a target-return event. This prevents a trace from demonstrating target selection without demonstrating that the selected target result is what flows back into the handler.

Final-route traces must show bypass without handler entry, handler return, or Proceed activity, followed by exactly one direct target return that fits both the entry target Arm and caller result contract.

The offline oracle remains observational evidence only. It cannot replace the compiler/runtime construction proof.


## 14. Finite dispatch proof bridge

The research formalization now includes a dedicated finite bridge rather than leaving Site/Arm/Proceed evidence as unconstrained abstract machine premises.

`TypedInterceptionFiniteBridge.v` derives invocation construction from the shared `semantic_call_okb_sound` theorem and opens the real `resolve_call` result to recover least/admitting declared-arm provenance. For Proceed, an admitting broad target-route representation of the retained Arm lets unique leastness derive target parameter refinement while checked route covariance derives target result refinement.

`TypedInterceptionFiniteMachineBridge.v` converts those concrete facts into the abstract operational machine. The machine's caller-result semantics is now a downward-closed acceptance predicate. Ordinary interception interprets that predicate as `<: Site.Result`; the finite mapped instantiation uses reachable armwise mapped result alternatives. This avoids inventing a synthetic `F(Site.Result)` or requiring the finite model to manufacture a Telos union identity.

The production bridge must still prove that the real transformed static Result type implements the same acceptance relation.

See [finite-kernel-correspondence.md](finite-kernel-correspondence.md) for the exact dependency map.

## 15. Stack composition

The Python model now contains both arbitrary-depth ordinary same-surface unwind and a separate result-only transformed-stack driver. Ordinary links require the inner Site to equal the outer selected Arm. Transformed links retain that source-key relation and additionally require every child caller-visible semantic result to refine the enclosing retained **source Arm** before resuming the parent's `Proceed`.

The transformed composition is staged:

```text
child caller result <: parent source Arm.Result
    -> resume parent Proceed
    -> parent handler executes
    -> parent handler result <: Rekey<parent Arm,T>.Result
```

No generic equation `outer_result = F(child_result)` or blanket `F(G(R))` law is assumed.

The v2 oracle now carries `parent_invocation_id` plus `parent_proceed_id`, requires the child lifecycle to occur within the named parent Proceed suspension interval, and requires the child caller-visible completion type to equal the dynamic type used to resume the parent. This remains authored oracle source until actual VM instrumentation emits those identities.


## 16. Concrete caller Result representation

The implementation must expose two different objects to correspondence tooling:

- semantic `caller_result_bounds`: the armwise reachable mapped result alternatives used by the finite theorem;
- concrete `caller_result_type`: the actual static Result type emitted/exposed by Telos for the transformed call.

For preservation, every semantic bound must subtype the concrete caller Result. This is the **safe representation** requirement. The handler bound remains `Rekey<Arm,T>.Result` regardless of how broad the caller Result is.

A stronger **exact representation** claim is optional. It requires a frozen finite type universe and equivalence between the concrete Result's downward closure and the semantic armwise caller acceptance relation. Broad-but-safe caller Results are therefore permitted, but they must not be used to type the handler.

The v2 manifest/oracle now has `caller_result_type` and `caller_representation_claim` (`safe` or `exact`).

## 17. Stack unwind correspondence

The reference stack machine models nested same-surface return/unwind. Each outer Proceed suspends the outer machine contract, remaining handler program, and prior last-result state. When an inner layer completes with `R`, the stack driver requires `R <: outer Arm.Result` before restoring the outer handler.

The ordinary finite formal relation proves that bound through arbitrary depth. The transformed formal source now also has an arbitrary-depth staged relation: it carries one caller-visible result per frame, proves every child result refines the immediate parent's retained source `Arm.Result`, and keeps each frame's own mapped caller acceptance separate. It deliberately does **not** equate adjacent results or propagate one innermost result unchanged through all frames. This source remains unchecked until the proof-assistant gate runs.

The runtime trace schema is no longer structural-parentage-only: it specifies the exact logical parent Proceed identity, nested lifecycle ordering, child-completion/parent-resume result equality, transformed child caller-result containment in the parent source Arm, and now an execution-specific continuation token that must agree across parent `proceed_select`, nested child entry, and parent resume. Production already has generation-stamped `FrameToken` and synchronous target-drive windows, but one handler activation may issue multiple Proceeds, so FrameToken alone is insufficient. The missing bridge is a per-Proceed ordinal/sequence plus active target-drive token propagation into nested capture. An oracle over synthetic fields is not VM correspondence by itself.

## 18. Concrete production bridge at `next@149746fc`

The source audit in [production-correspondence-149746fc.md](production-correspondence-149746fc.md) identifies concrete owners for the ordinary Site/Arm/Proceed evidence:

- `RuntimeOverlayTypeNode::CallKey` / `RuntimeCallKey` represent ground runtime call keys;
- `InterceptionCall` retains exact selector, fixed `G`, actual selected method identity, instantiated Arm lanes/result, surface, Site key, Arm key, caller message contract, target and authority;
- `capture_intercepted_call` performs ordinary target selection, closes the caller `Message<A,R>` contract, builds Site and Arm keys, and checks selected Arm result against caller Site result before capability construction;
- `resume_interception` performs fresh target selection under captured `G` and checks the target return against the retained source Arm result;
- `Object::Interception` tracing owns the escaped target/arguments/selected arm/authority state, with no raw activation pointer retained;
- `Invocation.message` is lazy and cached on first access.

The production-shaped finite checker is `probes/model/interception_production_bridge.py`. It deliberately distinguishes **source correspondence** from **mapped correspondence**.

### 18.1 Current Arm-key representation drift

`RuntimeCallKeyPack` documents `Lanes` as the selected-Arm representation, but `capture_intercepted_call` currently creates the Arm key with `RuntimeCallKeyPack::Caller(arm_pack)`. The current `call_key_projection` also reduces `Call<S>::Pack`/`Arguments` only for `Caller`, so simply changing construction to `Lanes` would break the runtime `Arm::Arguments` projection unless that reducer changes too.

This is recorded as implementation/documentation drift rather than normalized away by the research bridge. The semantic requirement is only that Site retain the caller pack and Arm retain the selected-arm pack; the internal enum spelling is not theorem-significant.

### 18.2 Mapped/Rekey gap

The audited runtime can reduce `Call<S>::Result`, `Pack`, and `Arguments` from a `RuntimeCallKey`. No concrete runtime reduction/construction path for `Rekey<Arm,T>::Result` was identified in the audited typing layer. Consequently a resolved `around` return type is not, by itself, sufficient production evidence that the handler is bounded by the correct arm-specific Rekey result.

Until a concrete Rekey witness exists, TI-P2/TI-P4 mapped correspondence must remain unpromoted. The bridge explicitly returns `PROD_REKEY_RUNTIME_REDUCTION_UNEVIDENCED` for mapped delivery without such a witness.

### 18.3 Caller Result boundary

For ordinary interception the concrete Site Result is the `R` extracted from the closed initiating `Message<A,R>` contract and copied into `RuntimeCallKey.result`; the VM checks `Arm.Result <: Site.Result` during construction. For transformed calls, the concrete static caller Result representation after mapping remains unresolved and must still satisfy the safe-containment contract from section 16.

### 18.4 Schema skew

The new buildwork proposal specifies selector-indexed `Message<TSel,A,R>` and `Invocation.message -> Message<Site::Sel,Site::Arguments,Site::Result>`. The current Universe declaration and ratified typed-interception spec at the audited revision still expose the older two-index `Message<Arguments,Result>` shape. Production evidence must name the schema/revision it actually exercised; proposal text is not runtime evidence.


## 19. Reflection and no-forgery production boundary

The production source audit now has a dedicated correspondence record in
[reflection-authority-correspondence.md](reflection-authority-correspondence.md)
and a reproducible static source checker in
`probes/analysis/interception_authority_audit.py`.

At `next@149746fc`, the relevant implementation facts are:

- `Invocation` is a native primitive class with no source constructor and no
  public target/interceptor/raw-call projection;
- `Proceed` likewise has no source initializer and is constructed by the VM
  from an existing VM-created Invocation;
- explicit conformance validation routes canonical typed-dispatch capabilities
  through `DispatchUniverseIds::is_canonical_dispatch_capability` and rejects
  them with `ConformanceCompilerDerivedTrait`; `Call` and `Intercepted`
  are both in that seal set;
- captured state is held in a host-public `InterceptionCall` Rust type whose
  sensitive fields are `pub(crate)`; external host code can name the type but
  cannot read/construct its raw capture fields;
- the root `Object.rawAttributes` escape hatch remains internal;
- generic reflection code audited in this slice has no
  `Object::Interception` raw-state branch;
- canonical `TypeDescriptor` materialization explicitly rejects
  `RuntimeOverlayTypeNode::CallKey`;
- internal Rust typing inspection can traverse a runtime CallKey, but that
  internal operation is not a source reflection API.

The research source audit now checks those conditions mechanically. Production
test source also exists for three concrete attacks:

1. explicit source `impl Call<Surface> for Fake` and
   `impl Intercepted<Surface> for Fake` must be rejected;
2. a real VM-created Invocation must reject guessed raw selectors such as
   `target`, `rawCall`, `siteKey`, and `armKey`;
3. exact runtime type reflection of Invocation must fail closed while nested
   runtime CallKey has no canonical public descriptor case.

The formal workspace additionally contains
`TypedInterceptionAuthority.v`. Its scoped theorem grammar lets reflection
produce descriptive facts and lets source use already-possessed capabilities,
but only VM steps may mint Invocation/Proceed identities. The authored
provenance theorem states that every final capability was either initially
possessed or VM-minted; reflection-only reachability preserves capability
possession exactly.

These artifacts still do not prove unforgeability across every
source/reflection path. The production attacks and formal theorem are unexecuted
in this research session, direct source construction attacks remain constrained
by incomplete source-ground CallKey formation, and viewer/cache plus GC/identity
attacks remain open. TI-P11 therefore remains unpromoted.

A future public `CallKeyDescriptor` is compatible with the theorem only if it
is descriptive metadata. The required invariant is:

```text
describe(CallKey) != possess(CallKey capability)
```

No API may accept a reflected descriptor and thereby synthesize Invocation,
Proceed, captured authority, or an equivalent privileged target-send token.


## 20. Concrete transformed caller Result construction

The source audit in
[production-caller-result-correspondence.md](production-caller-result-correspondence.md)
now identifies the actual ground static result construction for result-mapped
surfaces.

`ProtocolMapResults` rewrites each routable/non-final arm return
`R_i` to `F(R_i)` while preserving its argument domain. The ordinary typed
route checker then produces:

```text
static arm i:
    caller Result = F(R_i)

residual route result set L:
    caller Result = Union { F(R_i) | i in L }
```

The residual union is built by `TypeStore::union`; it is not computed as
`F(Union R_i)`. This is the concrete production representation required by
the paper's armwise caller-envelope argument.

This source result is materially implemented even though executable transformed
proxy semantics are not. The current Universe `Proxy.transforming` method
still has a placeholder body returning `target`, and no dedicated proxy
synthesis primitive/compiler hook was identified in the audit. Consequently:

```text
static transformed caller Result:
    located

runtime mapped Arm/Rekey + transformed proxy delivery:
    still open
```

The caller-result construction should now be certified against
`SafeResultRepresentation`/`ExactResultRepresentation`; it must not be used
as a substitute for the selected handler's `Rekey<Arm,T>::Result` authority.

## 21. Concrete runtime Rekey construction target

The missing mapped-production bridge is specified separately in
[runtime-rekey-correspondence.md](runtime-rekey-correspondence.md).

The critical implementation facts are now sharper:

- canonical `SurfaceRouteArm` has no declaration/Method identity, so mapped
  correspondence cannot be recovered from row position;
- semantic `MapResults` already applies and normalizes `F(R)`, including
  TypeLambda beta-reduction in the semantic `TypeStore`;
- runtime `instantiate_type_ref` is a grounding/substitution engine rather
  than a general type-lambda evaluator;
- existing runtime associated-projection reduction can ground
  `Arm::Result` once `Arm` is bound to a ground `RuntimeCallKey`;
- `instantiate_route_arm` already grounds pre-lowered result templates through
  `RuntimeTypeRecipe::Template`;
- portable runtime `TypeNode` metadata does not carry semantic
  `SurfaceRowData` as a row that the VM can reconstruct and scan.

Therefore the minimal result-only construction is:

```text
compiler semantic mapping
    MapResults<S,F>
        -> mapped arm result already normalized
        -> emit compiler-certified mapped-result recipe parameterized by Arm

runtime source Arm selection
    -> ground source RuntimeCallKey Arm
    -> bind recipe.arm_parameter = source Arm key
    -> instantiate mapped-result recipe
    -> construct target RuntimeCallKey:
         surface    = certified target T
         selector   = source Arm.selector
         generics   = source Arm.generics
         pack       = source Arm.pack
         result     = instantiated mapped result
         intercepted = false
```

The compiler-preserved derivation is the authority that this key corresponds to
`T`. The VM should not recover authority by scanning a same-shaped canonical
target row, and it should not use the resolved Transformer handler return type
as the witness for its own contract.

The resolved handler result becomes a later check:

```text
resolved around result
    == independently constructed Rekey<Arm,T>::Result
```

(or the explicitly specified covariance relation if the language chooses one).

The resulting target key preserves exact selector and fixed G, preserves the
argument pack, carries the mapped result and does **not** automatically acquire
`Intercepted<T>` authority.

This target remains modeled by
`probes/model/interception_runtime_rekey.py`. The runtime evaluation seam is
additionally guarded by
`probes/analysis/interception_rekey_evaluation_audit.py`.

Production remains blocked on compiler provenance/recipe transport, concrete
runtime Rekey construction, and executable transformed proxy delivery—not on a
missing general runtime TypeLambda evaluator.

The durable ownership/transport seam is specified in
[rekey-metadata-placement.md](rekey-metadata-placement.md) and guarded by
`probes/analysis/interception_rekey_metadata_audit.py`. The current executable
and portable semantic pools already provide reusable `RuntimeTypeRecipe` and
exact trait-invocation pipelines, but contain no proxy/Rekey construction
product. `MethodKind::ProxyStub` is payloadless, `MethodObject` has no
proxy descriptor link, and `InterceptionRequest` has no transform witness.

Accordingly the first implementation should add one immutable
proxy-construction semantic product, project it through the executable and
portable semantic pools, and make generated stubs refer to that product. The
product owns the stable source/target synthesis relationship, abstract source
Arm parameter, pre-lowered mapped-result recipe, exact Transformer invocation
witness, and viewer/creator authority inputs. It must not live on ordinary
`RouteArmLoweringSpec`, and artifact capture must not serialize world-local
`ObjRef`, `ClassId`, runtime CallKey, or overlay IDs. General `MapArguments` Rekey
remains outside the first theorem because target argument domains change and
can collide under non-injective mappings.


## 22. Production entry-target finality gap

The paper model already distinguishes the retained source Arm from the ordinary
target selection used to classify finality. The production audit in
[production-finality-correspondence.md](production-finality-correspondence.md)
shows that this distinction is not yet executable end-to-end.

The semantic layer retains `SurfaceRouteArm.is_final`, but current
`RouteArmLoweringSpec` does not project finality, runtime selected
`MethodObject`/route-arm metadata carries no finality bit, and
`capture_intercepted_call` / `deliver_interception` contain no executable
target-final bypass gate.

The required production chain is:

```text
SurfaceRouteArm.is_final
    -> RouteArmLoweringSpec.is_final
    -> selected runtime target arm finality
    -> interception entry decision
```

and the decision must be keyed by the **actual entry target Arm**, not by the
retained source/proxy Arm. A final target must branch to direct target execution
before handler entry; the direct result then follows the ordinary
target -> source Arm -> Site result chain.

Until that transport/gate exists, TI-P10's model/formal/oracle artifacts are
specification targets, not correspondence evidence for current VM behavior.


## 23. Concrete nested continuation identity target

The runtime stack correspondence now has a production instrumentation design in
[production-continuation-correspondence.md](production-continuation-correspondence.md).

The existing VM provides the activation half:

```text
FrameToken {
    frame_index,
    generation
}
```

with monotonically assigned frame generations and `current_frame_token()`.

The interception driver also has a synchronous target window delimited by the
saved frame depth used by `run_until`. Neither mechanism alone identifies one
specific Proceed edge. The required runtime identity is:

```text
(fiber identity, handler FrameToken, per-activation Proceed ordinal)
```

or an equivalent globally unique token tied to that activation.

Production instrumentation must push that token while the Proceed target is
being driven, copy it into any nested interception entry, and emit it again on
the parent resume return. The v2 oracle requires equality of all three tokens
in addition to logical `parent_proceed_id`, lifecycle ordering, and dynamic
result equality.

The active correlation token must be cleared on abnormal exits as well as
normal returns; otherwise a later unrelated interception could inherit stale
parentage. This is an instrumentation/correspondence requirement even though
effects/exceptions remain outside the first transformed-stack theorem.


## 24. Production proxy-stub synthesis boundary

The downstream VM can represent `MethodKind::ProxyStub` and can construct typed
Invocation/Proceed state after receiving `InterceptionRequest`. The production
audit in
[production-proxy-synthesis-correspondence.md](production-proxy-synthesis-correspondence.md)
shows that the upstream construction path is still absent:

```text
Proxy.of / Proxy.transforming
    -> generated proxy type
    -> generated route-family ProxyStub
    -> selected stub diversion
    -> InterceptionRequest
```

Universe currently implements both proxy constructors as target-return
placeholders. No audited compiler/module source constructs and installs
`MethodKind::ProxyStub`, and no selected-stub send path was located that forms
`InterceptionRequest` and calls `deliver_interception`.

The ordinary implementation should come first: generated type payload/cache,
one exact-route-family stub per routable entry, one rest stub per routable rest
declaration, exact incoming selector, fixed G, creator authority, and the
entry-target finality gate.

### 24.1 Transformer dual contracts

A transforming proxy cannot reuse one runtime "caller contract" for every role.

The handler remains source-indexed:

```text
Site |= Call<S>
Arm  |= Intercepted<S>
```

while the external caller uses mapped surface `T/U` and the checker-produced
mapped caller Result.

Therefore production must retain separately:

```text
source handler Site contract
external mapped caller contract/result
```

The current `InterceptionRequest { surface, site_contract }` shape does not
make this distinction explicit. Supplying the mapped caller Result as
`Site.Result` can invalidate `Site |= Call<S>`; supplying only the source
Site Result loses the external transformed caller contract.

The current
`Invocation.message -> Message<Site::Arguments, Site::Result>` declaration
exposes the same seam. For the first P3 implementation, the lower-risk rule is
to keep `Invocation.message` source-Site indexed and carry the transformed
external caller contract separately. Adding another caller-contract type index
is possible but expands the language/theorem surface.

This distinction is independent of the concrete mapped caller Result algorithm:
the checker can already construct that Result, but it remains an external return
representation, not source Site or handler authority.

## 25. Exact interception handler witness boundary

The production VM already contains an exact compiler-proof execution path for
ordinary trait invocations, but typed interception does not yet use it.

`ExecutableTraitInvocationSpec` retains:

- the compiler-selected executable trait target;
- requirement identity and slots;
- antecedent selections;
- type-binding recipes;
- the call-environment recipe.

`materialize_trait_environment_in_world` reconstructs the runtime type and
conformance environments, then realizes that already-selected stable callable
in the current dispatch world. This is the right semantic identity boundary
for `Interceptor<S>` and `Transformer<S,T>`.

Current `deliver_interception` instead performs ordinary lookup of
`around(_)` with `GenericSupply::Handler`. It therefore has ground Site/Arm
arguments but not exact compiler-selected conformance identity.

The missing adaptation is small but semantic:

```text
proxy construction
    -> exact ExecutableTraitInvocationSpec
    -> compiler-projected stable late-binding roles:
         Site parameter
         Arm parameter
         optional Surface parameter if ABI requires it

interception capture
    -> ground Site RuntimeCallKey
    -> ground Arm RuntimeCallKey

trait materialization
    -> instantiate ordinary compiler recipes
    -> merge direct ground RuntimeTypeRef bindings by stable parameter identity
    -> reject duplicate disagreement
    -> preserve requirement/antecedent conformance slots
    -> realize selected stable callable in current compatible world
    -> activate selected handler
```

Runtime must not infer these roles from names or handler binder arity. Callable
generic parameters already have stable `StableTypeParameterRef` identity, so
the compiler can transport the role map directly.

The current-world realization of the selected callable is intentional and is
not dynamic trait rediscovery. What is forbidden is using receiver selector
lookup to choose which `around` implementation constitutes the conformance.

For an ordinary `Interceptor<S>`, the expected result remains the retained
source `Arm.Result`.

For a `Transformer<S,T>`, exact witness identity answers *which handler
executes*, while independently constructed `Rekey<Arm,T>` answers *what
result that selected source Arm is allowed to produce*. The handler's declared
result may be checked against Rekey but cannot define Rekey.

The detailed design is
[transformer-witness-correspondence.md](transformer-witness-correspondence.md).
The production source boundary is guarded by
`probes/analysis/interception_handler_witness_audit.py`.

Current production status:

```text
exact trait invocation pipeline                 present
full conformance-environment materialization   present
selected callable realized in current world    present
stable late Site/Arm role record               missing
ground RuntimeTypeRef merge helper             missing
proxy construction carries exact witness       missing
interception consumes exact witness             missing
ordinary around(_) lookup                       still present
```

Therefore TI-P4/TI-P5 remain blocked even independently of the mapped Rekey
result, although the reusable proof-execution infrastructure is already in
place.

