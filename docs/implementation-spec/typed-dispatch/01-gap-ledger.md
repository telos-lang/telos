# Gap ledger

Static reading of `next` at `9ab7ef2c4`. Nothing was executed for this ledger.
Severity: **S0** soundness or authority leak, **S1** semantic divergence from a
ratified rule, **S2** missing feature, **S3** hygiene/identity defect.

Rows marked *verify* are suspected from code shape and must be confirmed in
milestone M0 before work is scheduled on them.

## Universe declarations (`packages/universe/src`)

| ID | Sev | Evidence | Violated owner | Gap |
|---|---|---|---|---|
| G-U1 | S0 | `proxy.telos`: `Capability.attenuate<P,T>(_ value: T) -> P::Surface::Closed { value }` | capabilities.md, ARCH-GEN-ATTENUATION-CLOSED | attenuation returns the unwrapped target; `is`/downcast or a wider static view recovers full authority. The VM `ProxySynthesisMode::Attenuating` path is unreachable from source. |
| G-U2 | S0 | `proxy.telos`: `Proxy.transforming<T,U,X>(...) -> U { target }` | transformers.md | returns the raw target typed as an unrelated `U`; arbitrary `U` is a forged type. |
| G-U3 | S1 | `proxy.telos`: `Self<T, I>(of:via:) -> T::Surface where I \|= Intercept<T::Surface>` | proxies.md (`Self<S,T,I>` with `S \|= Protocol, T <: S`) | surface is forced to the target's whole surface; no narrowing to a chosen `S`. |
| G-U4 | S1 | `any.telos:52,54` untyped `send(_: Dynamic, ***args: Dynamic)` and `send(message:)` | ROOT-RESERVED-SET, typed-dispatch.md `send<C>(_:with:)`, withdrawn "untyped Any#send gateway" | two untyped gateways on `Any`; typed `send(_, with)` absent. |
| G-U5 | S1 | `any.telos:45,61` `understands(_)`, `respondsTo(_)` as routed methods | SURF-UNDERSTANDS-INTRINSIC, withdrawn list | forgeable presence queries on the root; must become the compiler predicate `x understands rhs` plus `SurfaceDescriptor` queries. |
| G-U6 | S1 | `any.telos:75` `methodFor(_: Symbol) -> Option<Object>` | ROOT-SEALED, DSP-METHODFOR-STAGED | wrong parameter type, wrong result type, not sealed. |
| G-U7 | S1 | `any.telos:39` `matches(_ other: Dynamic)` | root contract table (`(Any) -> Bool`) | `Dynamic` in a reserved root signature. |
| G-U8 | S1 | `object.telos:12` `native name -> String`; `object.telos:15` `hash` | surfaces.md ("`Object#name` is not part of the base"; `hash` not universal) | non-root members on the universal object base. |
| G-U9 | S1 | `message.telos:14` fields `selector, arguments` only | typed-dispatch.md `Message` (`typeArguments` field), SUITE-G-PRESERVED | fixed generic state is lost when a call is reified as `Message`. |
| G-U10 | S1 | `callable/dispatch.telos`: `CallKey`, `Call`, `Intercepted` only; `Rekey`; `TransformSend<S,T>` | typed-dispatch.md (`CallSite`, `Call`, `ArmOf`, `Intercepted`, `MappedArmOf`), transformers.md | evidence layering missing; withdrawn `Rekey` present; transformer shape wrong. |
| G-U11 | S1 | `callable/dispatch.telos` `Invocation`: `selector -> Selector { self.message.selector }`, `message -> Message<Selector, ...>`; no `continuation`, no `forward(to:with:)` | interception.md | selector precision erased; continuation and explicit redirect with arguments missing. |
| G-U12 | S2 | no `MapPack`, `Transformation`, `LowerArguments`, `TransformedSurface`, `Proceed` as specified | transformers.md, interception.md | transformer API absent. |
| G-U13 | S2 | callable classes (`callable/method.telos`, `family.telos`) not checked against typed-callables.md | typed-callables.md, callable-reflection.md | *verify*: `Method<H,Sel,F>`, `Family<+P>`, `UnboundFamily<-S,+P>`, `MethodFamily<-S,+P>`, `BoundMethodFamily<+P>`, `DynamicFamily`, `DynamicMethod`, `MethodDescriptor`, `MethodTable` shapes. |
| G-U14 | S1 | `proxy.telos:16,30,40`: `Self<T,I>(of:via:)`, `Self.transforming<T,U,X>`, `Self.attenuate<P,T>` leave `T` unconstrained, so `T = Dynamic` checks | PROXY-TARGET-NOT-DYNAMIC | creation over a `Dynamic` target is accepted; fixed with G-U1–G-U3 signatures plus IMPL-TD-SEM-PROXY-NO-DYNAMIC. |

## Runtime (`telos-core`)

| ID | Sev | Evidence | Violated owner | Gap |
|---|---|---|---|---|
| G-VM1 | S0 | `vm/proxy.rs:115` `proxy_target_entry_is_final`; `activate_proxy_stub` routes final target entries around the handler | ARCH-GEN-NO-FINAL-BYPASS, ARCH-GEN-FINAL-MEDIATED, withdrawn `FIN-NOT-INTERCEPTED` | complete mediation broken; a target-final entry escapes the interceptor and any transformer map. |
| G-VM2 | S1 | `vm/proxy.rs:135` `proxy_stub_shape` walks the **target class** methods below `Any/Object/Value` | ARCH-GEN-TARGET-DICT-NOT-SHAPE, proxies.md stub shape | shape must be `S`'s required non-reserved entries; current shape leaks target-only selectors and depends on target class. |
| G-VM3 | S1 | `vm/proxy.rs:135` reserved exclusion by root **class** list | ROOT-RESERVED-SET (exact selector identity), ARCH-ROOT-NO-SACRED-LAYER | reservedness decided by declaring class instead of selector identity. |
| G-VM4 | S1 | `vm/proxy.rs:50` `ProxyTypeKey` contains `access_class`, `access_origin`, target method `ObjRef`s; `vm/proxy.rs:170` name uses target class name | ARCH-GEN-TYPE-RECIPE, ARCH-GEN-TYPE-NO-AUTHORITY, ARCH-GEN-TYPE-NO-INSTANCE, DSP-GENERATED-TYPE-SEMANTIC | generated type identity depends on authority and target class; must be a semantic recipe `(mode, S, FA, FR, handler requirement)`. Authority belongs to the instance. |
| G-VM5 | S1 | `vm/proxy.rs:100` `proxy_creator_handler_witness` matches slots by selector **text**; `vm/interception.rs:22` `INTERCEPT_SELECTOR = "intercept(around)"` | ARCH-GEN-HANDLER-REQUIREMENT, interception.md live handler delivery | handler requirement must be identified by requirement identity and delivered by a live proven send. |
| G-VM6 | S1 | `vm/interception.rs:450` `drive_witness_interception_handler` | ARCH-GEN-HANDLER-LIVE | frozen witness path; must be removed with G-VM5. |
| G-VM7 | S2 | no transformer stub delivery; `ProxyStubDelivery` has `Intercept`/`Forward` only | transformers.md, ARCH-GEN-XFORM-* | transforming delivery absent. |
| G-VM8 | S1 | `primitive/object.rs` implements `respondsTo`, `understands`, untyped `send` | G-U4, G-U5 | runtime root primitives for withdrawn selectors. |
| G-VM9 | S2 | `vm/dispatch_world.rs` publishes per class (`publish_dispatch_class`, `with_recaptured_class`) | ARCH-WORLD-CANDIDATE-PRIVATE, ARCH-WORLD-PUBLISH-ATOMIC | *verify*: a multi-class load (module, generated type, conditional contribution) must publish as one validated candidate world, not class by class. |
| G-VM10 | S1 | `telos-core/src/typing/{relation,membership,generic_inference,environment,overlay}.rs` | ARCH-RELATION-NO-VM-FORK, ARCH-ONE-RELATION | *verify*: runtime typing must call the `telos-semantic` relation kernel or a mechanically shared kernel; a second subtype/inference implementation is a defect. `environment.rs`/`overlay.rs` also model `Rekey` (G-U10). |
| G-VM11 | S3 | earlier baseline: core integration target failed to compile on non-exhaustive `MethodKind::ProxyStub` matches | — | *verify* in M0. |
| G-VM12 | S1 | no proof-dependency registry in `telos-core/src` (`rg -i 'proof_dep\|ProofDependenc'` is empty) | WORLD-PROOF-REGISTERED, ARCH-PROOF-DEPENDENCY-EXPLICIT | publication cannot validate removal or replacement against persistent proofs; IMPL-TD-VM-PROOF-REGISTRY. |
| G-VM13 | S2 | `vm/proxy.rs:135` `proxy_stub_shape` enumerates exact target methods only; no rest stub exists | PROXY-REST-SYMBOLIC, SEL-EXACT-FIRST | rest-capable entries of `S` get no stub, so exact-before-rest is untested; covered by G-VM2's rewrite plus IMPL-TD-GEN-EXACT-BEFORE-REST. *verify*. |

## Semantic checker (`telos-semantic`)

| ID | Sev | Evidence | Violated owner | Gap |
|---|---|---|---|---|
| G-SEM1 | S1 | `core_surface/identity.rs` registers `call_key`, `call`, `intercepted`, `rekey`, `interceptor`, `transformer`; no `call_site`, `arm_of`, `mapped_arm_of`, `map_pack`, `lower_arguments` | typed-dispatch.md, transformers.md | intrinsic identities follow the superseded draft. |
| G-SEM2 | S2 | no `Proxy` handling anywhere in `telos-semantic/src` | proxies.md surface inference, DSP-INFERENCE-DETERMINISTIC | proxy/transformer surface and map inference not implemented; relies on generic signature only. |
| G-SEM3 | S2 | `x understands rhs` parses (`telos-ast/src/parser.rs:13095` `RelationOp::Understands`) | SURF-UNDERSTANDS-INTRINSIC | *verify*: checker narrowing over viewer surface, `Resolve` for exact selector, pattern fragment for selector patterns, runtime world-guarded evaluation (ARCH-VERIFY-UNDERSTANDS-WORLD). |
| G-SEM4 | S2 | no `forward T to m` declaration in `telos-ast` | forwarding.md | source-level forwarding absent. |
| G-SEM5 | S2 | no root-set validation found | ROOT-SEALED, ROOT-CONTRACT-STABLE | user declarations of `class`, `send(_,with)`, `methodFor(_)` and contract-changing arms of `toString`, `==`, `!=`, `matches`, `doesNotUnderstand` must be rejected. |
| G-SEM6 | S2 | type-map recipes: `Type -> Type` arguments (`FA`, `FR`) have no canonical intensional identity | type-map-recipes.md, DSP-TYPE-MAP-INTENSIONAL | maps cannot be compared, reified or exported. |
| G-SEM7 | S3 | `module_world_v6.rs:5` doc: "an exact selector into an overload family" | withdrawn `overload` | stale vocabulary; *verify* no `overload` keyword path survives in parser/checker. |

## Artifacts and reflection

| ID | Sev | Evidence | Violated owner | Gap |
|---|---|---|---|---|
| G-ART1 | S2 | `telos-semantic/src/artifact/type_import.rs` imports `Surface`/`SurfaceRow`; export side *verify* (earlier handoff: metadata export rejects `TypeData::Surface`) | ARCH-ART-TYPE-RELOCATE-CANONICAL | surface rows, call/arm evidence and map recipes must round-trip. |
| G-ART2 | S1 | earlier handoff "line-275 failure class": type-parameter references not identified by owner plus index across export and relocation | ARCH-ART-PORTABLE-IDENTITY, ARCH-REIFY-EXACT-GENERICS | source and source-free loading must produce identical runtime witnesses. |
| G-ART3 | S2 | generated proxy types have no portable recipe | ARCH-ART-GENERATED-RECIPE | generated types must be rebuilt from recipe after load, never persisted as process classes. |
| G-REFL1 | S1 | `primitive/route_reflection.rs` reports `ProxyStub` physical methods | DSP-GENERATED-ARMS, ARCH-TRAMPOLINE-NONIDENTITY | *verify*: reflection must show logical generated arms, never physical trampolines. |

## Specification defects found

| ID | Location | Defect | Resolution |
|---|---|---|---|
| G-SPEC1 | `arch/typed-dispatch/README.md` layering diagram | typo `genurated` | fixed in this change |
| G-SPEC2 | `lang/dispatch/typed-callables.md` and `callable-reflection.md` | both showed a `Behavior` declaration (`native primitive class` versus `native primitive abstract base class`) | fixed: `typed-callables.md` §11 now shows only the `>>` member as an excerpt with an ownership note; `callable-reflection.md` owns `Behavior`. `methodFor` is likewise owned by `typed-callables.md` (FAM-METHODFOR-ARM); `callable-reflection.md` only explains it. |
| G-SPEC3 | `lang/dispatch/README.md` vs handoff decision 7 | the earlier handoff listed `respondsTo`/`understands` as `final` root methods; the ratified suite withdrew them | ratified suite wins; implement the compiler predicate. Recorded so no one reintroduces them from the handoff. |
| G-SPEC4 | `lang/dispatch/transformers.md` construction step 5 | transformed-surface admission was only defined as a ground computation; generic construction (`impl<S> TransformSend<S, ...>` used from generic code) had no rule, leaving `ExposedArm::Result <: Site::Result` unproved for symbolic `S` | fixed: XFORM-ADMISSION-GROUND, -PREMISE, -TRIVIAL, XFORM-FORMATION; SOUND-XFORM-ADMITTED-PREMISE |
| G-SPEC5 | `lang/dispatch/type-map-recipes.md`, `transformers.md` `Catching` example | the identity-map example `proceed(with: arguments)` needs `MapPack<P, Same> == P` for symbolic `P`; no rule gave it, and TMAP-INTENSIONAL alone does not | fixed: TMAP-IDENTITY, TMAP-MAPPACK-SYMBOLIC; SOUND-XFORM-IDENTITY-ARGUMENTS |
| G-SPEC6 | `transformers.md` `LazyAsync` example | a covariant argument map makes disjoint same-selector arms overlap at `() -> Never`, which ROUTE-APPLIED-MEET rejects; the example read as universally usable | clarified in transformers.md: the conformance is valid for every `S`, construction is admitted only for coherent surfaces |
| G-SPEC7 | `transformers.md` §6 native `Proxy.transforming` signature | the admission obligation was implicit; the `where` clause omitted it, so a reader of the signature could construct an unadmitted symbolic surface | fixed: `TransformedSurface<S, FA, FR> \|= Protocol` added to the `where` clause, with the three discharge routes (ground, premise, trivial) |
| G-SPEC8 | `transformers.md` XFORM-ADMISSION-TRIVIAL | "`FR` is covariant" had no definition of recipe variance; a symbolic `FR` could be assumed covariant | fixed: TMAP-VARIANCE (computed from the normalized expression; symbolic recipes have none); TRIVIAL now needs a ground covariant `FR` and states meet-result and capture-reification reasoning. Checked against route-sets: domains, overlaps, rest lanes and conditional contributions are unchanged under identity `FA` |
| G-SPEC9 | `proxies.md` | no rule said generated stubs are never const-eligible | fixed: PROXY-NOT-CONST. SURF-CONST-NOT-STRUCTURAL and SURF-MAP-CONST already cover rows and mapping |
| G-SPEC10 | `worlds.md` WORLD-PUBLISH-VALIDATES-PROOFS | validation covered only dependencies "known" to the loader, weaker than WORLD-PROOF-STABLE; behavior removal was not named | fixed: WORLD-PROOF-REGISTERED (registration mandatory, over-approximation allowed; removal validated like any change) |
| G-SPEC11 | `proxies.md` PROXY-REST-SYMBOLIC; `type-map-recipes.md` TMAP-MAPPACK-SYMBOLIC | exact-vs-rest stub precedence and the lane kind of a mapped symbolic rest pack were implicit | fixed: exact stubs precede rest stubs (SEL-EXACT-FIRST, SURF-REST-ORDER); symbolic rest packs keep lane and lane kind (XFORM-PACK-REST) |
| G-SPEC12 | `interception.md`, `transformers.md`, `typed-callables.md` `selector` accessor | returned `Selector`, losing the singleton type; using a static parameter as a value was not specified | fixed: SEL-STATIC-POSITION; accessors return `Site::Sel` / `Sel` |
| G-SPEC13 | `typed-dispatch.md` MSG-CALLER-TYPED / DNU-RESULT-TYPED | `R` was unspecified for a send with no static expectation, leaving room for the VM to derive it at runtime | fixed: MSG-CALLER-R-DEFAULT (`Dynamic` when there is no expectation; an erased `Function` activation's inner sends are their own sites) |
| G-SPEC14 | `route-sets.md` | ROUTE-NO-OVERLOAD-MARKER was defined twice (§ arm formation and § inheritance) | fixed: the second occurrence is now a citation |
| G-SPEC15 | review results with no change needed | bilateral `==`/`!=` are outside the bilateral strategy (bilateral-operators.md §2), so they stay root-local on proxies; proxy authority (AUTH-PROXY-*, AUTH-PROCEED-HIDDEN-TARGET, AUTH-FORWARD-EXPLICIT-TARGET) agrees with interception.md and soundness.md §5; `Method` is invariant on purpose (CALLABLE-VARIANCE-EXACT-INVARIANT); `MethodFamily.methodFor` uses `A` for arm choice (FAM-METHODFOR-ARM); ROOT-SEALED is by selector identity, matching IMPL-TD-U-ROOT-SEALED; `typed-interception.md` defines no rules | confirmed |
| G-SPEC16 | `proxies.md` PROXY-TARGET-PROOF | proxy creation over a `Dynamic` target was unspecified: rejected, or a runtime-checked conversion? | decided: rejected (PROXY-TARGET-NOT-DYNAMIC). Creation stays outside the closed checked-boundary catalogue because it captures creator authority and promises proven sends to the target |
| G-SPEC17 | `typed-dispatch.md` MSG-CALLER-R-DEFAULT | the rule gave `R` only for checked sites; a proven site's `R` was unstated | fixed: a proven site's `R` is its computed `ResultFor` (§7 step 6); checked sites keep the expected type or `Dynamic`. Checked against SITE-CHECKED, DSP-RESULT-EXPECTS: no older rule gives statement position `Unit`. |
| G-SPEC18 | `capabilities.md` | no rule forbade recovering the hidden target through `is`, a checked downcast, a type pattern or a structural test; only reflection and dispatch were covered | fixed: CAP-NO-RECOVER (cites PROXY-NOT-TARGET-NOMINAL, PROXY-REFLECT-NO-UNWRAP); creation cites PROXY-TARGET-NOT-DYNAMIC. Universe leak stays G-U1. |
| G-SPEC19 | `forwarding.md` | a `Dynamic` member and a forwarded selector that collides with an inherited one were unspecified | decided: both compile errors (FORWARD-MEMBER-STATIC, FORWARD-INHERITED-CONFLICT). A silent override of inherited behavior would change subclass semantics without a declaration. Runtime `forward(to:with:)` for transformed sites confirmed: source domain in and out, `FR` applied by the handler's return (XFORM-SOURCE-TARGET, soundness §5). |
| G-SPEC20 | `callable-reflection.md` `DynamicMethod.typed` | narrowing accepted any `F` the arm is a callable subtype of and a holder merely "compatible" with `H`, contradicting MTH-ROUTE and CALLABLE-VARIANCE-EXACT-INVARIANT, and leaving `invokeOn(_: H)` open to foreign receivers | fixed: MTH-DYNAMIC-TYPED-EXACT (F equivalent), MTH-DYNAMIC-TYPED-RECEIVER (checked MTH-HOLDER-BOUND), MTH-DYNAMIC-TYPED-SAME-AUTHORITY, with registry rows. |
| G-SPEC21 | `typed-callables.md` | registry row MTH-INSTANTIATED had no definition | fixed: definition added after the `Instantiated` alias. |
| G-SPEC22 | `proxies.md` stacking | an ordinary layer over a transforming proxy was unspecified | fixed: PROXY-STACK-MAPPED; the outer layer sees only the exposed surface, never source arms (TMAP-NO-REKEY). |
| G-SPEC23 | `transformers.md` | conditional source arms under `FA`/`FR` were unspecified | fixed: XFORM-COND-PRESERVED keeps guard and target. |
| G-SPEC24 | `soundness.md` | theorem premises did not cite this round's rules | fixed: citations of MSG-CALLER-R-DEFAULT (§2), PROXY-TARGET-NOT-DYNAMIC (§4, §8), CAP-NO-RECOVER (§8), TMAP-VARIANCE (§6), WORLD-PROOF-REGISTERED (§11), MTH-DYNAMIC-TYPED-* (§10). |
| G-SPEC25 | confirmed without change | `representation.md` restates no typing rule; no `-> Selector {` accessor remains; suite README indexes no stale file; WORLD-PROOF-REGISTERED agrees with ARCH-PROOF-DEPENDENCY-EXPLICIT and ARCH-WORLD-COMPAT-BEFORE-EXPOSE; 06 lacked §6–8, §2 and §36 gates (fixed in M1 and M9). |
