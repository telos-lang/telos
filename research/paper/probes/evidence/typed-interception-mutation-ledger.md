# Typed-interception mutation ledger

**Status:** planned controls. No mutation was executed while authoring this file.

| Mutant ID | Deliberate defect | Primary kill probe | Failure expected |
|---|---|---|---|
| TI-M01 | compute transformed return from `Site` instead of `Arm` | TI-NEG-01/02, canonical negative fixture | `box-mixed` becomes incorrectly admissible |
| TI-M02 | drop `Arm::Result <: Site::Result` at invocation construction | TI-KEY-02/03 + generated route fuzz | constructed invocation exceeds caller result |
| TI-M03 | choose first admitting arm instead of unique least | SH-SEL + TI-GEN | selected arm disagrees with reference |
| TI-M04 | admit non-monotone mapped route | TI-REKEY monotonicity control | mapped specific result widens broad result |
| TI-M05 | identify Rekey by selector only | TI-REKEY unique-correspondence | wrong same-selector arm accepted |
| TI-M06 | reuse original outer Site for inner proxy | TI-STACK | stack trace violates `Site_inner = Arm_outer` |
| TI-M07 | freeze Proceed to proxy-selected binding instead of ordinary target reselection | TI-PROCEED | more-specific target arm is not observed |
| TI-M08 | allow Proceed replacement args outside `Arm::Arguments` | TI-PROCEED | target call escapes retained arm contract |
| TI-M09 | permit handler on exact target-final arm | TI-FINAL | trace contains interception entry instead of bypass |
| TI-M16 | classify finality from retained source/proxy Arm instead of actual entry target Arm | TI-OP-06 / TI-TRACE-07 | broad nonfinal source Arm hides a more-specific final target Arm |
| TI-M17 | reuse original broad Site for inner same-surface stack handoff | TI-STACK / fixed-surface stack handoff | inner Site no longer equals outer selected Arm |
| TI-M18 | reconstruct or re-infer generic descriptor between stack layers | TI-GENERIC / stack handoff | inner Site G differs from outer Arm G |
| TI-M19 | use concrete broad caller Result as the handler bound instead of `Rekey<Arm>.Result` | TI-NEG / TI-REKEY | site-only mixed witness becomes spuriously admissible |
| TI-M20 | concrete caller Result fails to contain one armwise mapped caller bound | TI-RESULT-REP / trace representation gate | selected rekeyed result is not admitted by caller static Result |
| TI-M21 | claim exact caller Result representation despite a spurious known subtype | TI-RESULT-PRECISION | exact representation equivalence fails |
| TI-M22 | resume outer stacked handler with result wider than retained outer Arm | TI-STACK-UNWIND | unwind escapes enclosing Arm result contract |
| TI-M23 | admit an inner transformed caller result because it matches the outer mapped HandlerBound even though it does not refine the outer retained source Arm | TI-STACK-TRANSFORMED | child mapped result is incorrectly accepted as a Proceed result |
| TI-M24 | let a mapped outer handler `ReturnLast` export an untransformed child Proceed result that does not refine its Rekeyed Arm bound | TI-STACK-TRANSFORMED | parent leaks source result through transformed caller contract |
| TI-M25 | trace a child completion type different from the result that resumes the named parent Proceed | TI-STACK-TRACE | child/parent value correspondence is fabricated |
| TI-M26 | emit the child lifecycle outside the named parent Proceed suspension window | TI-STACK-TRACE | structural parentage passes while operational nesting is false |
| TI-M27 | let two child invocations claim the same parent `proceed_id` | TI-STACK-TRACE | one Proceed spuriously resumes from multiple children |
| TI-M28 | construct Site call-key result from selected Arm result instead of closed caller Message R | TI-PRODUCTION-BRIDGE | caller Site loses its independent result contract |
| TI-M29 | allow `InterceptionCall.result_type` and Arm call-key result to drift apart | TI-PRODUCTION-BRIDGE | handler/Proceed use a result bound different from selected Arm evidence |
| TI-M30 | promote a mapped handler solely from its resolved `around` return type without a concrete runtime `Rekey<Arm,T>::Result` reduction witness | TI-PRODUCTION-REKEY | transformed handler authority is assumed rather than constructed |
| TI-M31 | treat `deliver_interception` fallback from unresolved mapped handler result to source `Arm.Result` as valid Rekey evidence | TI-PRODUCTION-REKEY | transformer result authority collapses to the source Arm contract instead of the mapped Arm contract |
| TI-M32 | add a public `Invocation.target`/raw-call projection | TI-AUTH | source obtains captured target or capability state directly |
| TI-M33 | expose sensitive `InterceptionCall` fields through a public host/reflection API | TI-AUTH | crate-private capture authority becomes externally reachable |
| TI-M34 | add generic `Object::Interception` raw-state reflection or make `Object.rawAttributes` public | TI-AUTH | ordinary reflection unwraps capability storage |
| TI-M35 | materialize runtime CallKey metadata into a public descriptor with an inverse capability constructor | TI-AUTH | descriptive reflection becomes authority amplification |
| TI-M36 | let an escaped Proceed remain live without registering its retained Arm contract as a publication dependency | TI-LIVE-PROCEED | a later accepted world can break the capability's typed result contract |
| TI-M37 | invoke escaped Proceed against its capture world instead of the latest accepted world | TI-LIVE-PROCEED | compatible later specialization is hidden and latest-world send semantics is violated |
| TI-M38 | drop the escaped Proceed dependency before the capability is unreachable/dead | TI-LIVE-PROCEED | publication can invalidate a still-callable continuation |
| TI-M39 | rebuild or infer a new generic descriptor when invoking escaped Proceed after publication | TI-LIVE-PROCEED | retained source Arm and later target send no longer share the initiating fixed `G` |
| TI-M40 | register an empty/incomplete exact-call domain for the escaped Proceed Arm contract | TI-LIVE-PROCEED | publication compatibility becomes vacuous for omitted callable tuples |
| TI-M41 | let the escaped Proceed certificate's encoded runtime-key domain differ from the structural exact-call domain | TI-LIVE-PROCEED | publication validates one set of calls while runtime lookup can execute another projection |
| TI-M42 | derive `Rekey<Arm,T>` by guessing a target surface arm from structural resemblance without compiler-preserved mapping correspondence | TI-PRODUCTION-REKEY | handler authority can attach to an unrelated same-shaped target arm |
| TI-M43 | treat canonical mapped surface row order as stable source-arm identity after signatures are rewritten/sorted | TI-PRODUCTION-REKEY | Rekey correspondence changes under canonical row reordering |
| TI-M44 | remove canonical dispatch capabilities from the explicit-`impl` seal or omit `Call`/`Intercepted` from the seal set | TI-AUTH-03 | source can inject forged conformance evidence into the ordinary impl index |
| TI-M45 | add a source initializer to `Invocation` or `Proceed` | TI-AUTH-01/02 | ordinary source construction can bypass VM-owned capability creation |
| TI-M46 | make a VM-created Invocation answer guessed raw-state selectors such as `target`, `rawCall`, `siteKey`, or `armKey` | TI-AUTH-06 | dynamic dispatch unwraps retained capability state |
| TI-M47 | allow exact Invocation type reflection to materialize runtime CallKey as public descriptor authority before a no-inverse design exists | TI-AUTH-05 | internal ground call-key identity crosses into a public capability-strengthening channel |
| TI-M48 | drop `SurfaceRouteArm.is_final` before executable route-arm metadata is installed | TI-FINAL-PRODUCTION | actual target selection cannot carry authoritative finality into interception entry |
| TI-M49 | classify target finality only after Invocation allocation/handler entry | TI-FINAL-PRODUCTION | nominally final call still enters interception lifecycle instead of bypassing before handler authority exists |
| TI-M50 | correlate nested child/resume using frame depth only | TI-STACK-CONTINUATION | reused stack depth can attach a child to the wrong parent Proceed |
| TI-M51 | use handler `FrameToken` alone as Proceed identity when one activation executes multiple Proceeds | TI-STACK-CONTINUATION | distinct suspension edges collapse to one trace identity |
| TI-M52 | emit different continuation tokens at parent `proceed_select`, child entry, and parent resume | TI-STACK-CONTINUATION | logical parentage passes while actual VM edge correspondence is false |
| TI-M53 | fail to clear active Proceed correlation state on abnormal target exit | TI-STACK-CONTINUATION | later unrelated interception inherits a stale parent continuation token |
| TI-M10 | allow result transform to change final arm semantics | TI-FINAL / TI-REKEY | mapped final result differs |
| TI-M11 | use symbolic rest pseudo-selector as call key | TI-REST | Site/Arm selector differs from incoming selector |
| TI-M12 | reuse generic cache/key across distinct ground `G` | TI-GENERIC | Site/Arm/target generic mismatch |
| TI-M13 | let escaped Proceed retain unrooted activation pointer | TI-ALLOC / GC stress | stale capability survives activation lifetime |
| TI-M14 | route typed interception through universal untyped message result | TI-REFL / runtime trace oracle | forbidden typed-path event appears |
| TI-M15 | expose target/interceptor through generated proxy reflection | TI-AUTH | opacity attack obtains hidden capability |

| TI-M54 | make `MapResults` mutate argument domains while claiming result-only correspondence | TI-CALLER-RESULT | mapped route selection may no longer match source route selection |
| TI-M55 | form residual transformed caller Result from all candidate arms instead of the route application's least-covering `results` set | TI-CALLER-RESULT | caller Result widens beyond the checker-selected semantic result family |
| TI-M56 | replace the residual canonical union of mapped result arms with an arbitrary broad result type | TI-CALLER-RESULT | exact production representation claim becomes false and broad caller authority may be confused with handler authority |
| TI-M57 | apply `MapResults` to final/non-routable arms instead of preserving their signatures | TI-CALLER-RESULT / TI-FINAL | transformation changes operations that are excluded from interception/mapping |

| TI-M58 | transport a raw result transform `F` to the VM and require ground Rekey to beta-reduce it even though runtime ground instantiation has no general TypeLambda evaluator | TI-PRODUCTION-REKEY | result-only Rekey depends on an unsupported runtime evaluator instead of compiler-prelowered evidence |
| TI-M59 | use the resolved Transformer `around` return type itself as the only mapped-result witness | TI-PRODUCTION-REKEY | handler declaration becomes circular authority for its own Rekey contract |
| TI-M60 | instantiate the mapped-result recipe with caller `Site` bound where the recipe expects the selected source `Arm` | TI-PRODUCTION-REKEY | mapped result is indexed by the caller envelope rather than the actual selected arm |
| TI-M61 | require runtime reconstruction/scanning of canonical semantic `SurfaceRowData` to authorize result-only Rekey without transporting compiler provenance | TI-PRODUCTION-REKEY | Rekey depends on semantic row metadata not present in the audited portable runtime type graph and can drift from compiler correspondence |
| TI-M62 | leave `Proxy.of` as a target-return placeholder while treating `MethodKind::ProxyStub` as evidence that proxies execute | TI-PROXY-SYNTHESIS | production never constructs a generated proxy/stub path |
| TI-M63 | synthesize one proxy stub per overload Arm instead of one route-family stub | TI-PROXY-SYNTHESIS | proxy synthesis preselects Arm and diverges from ordinary least-arm dispatch |
| TI-M64 | feed a symbolic rest selector into `InterceptionRequest` instead of the exact incoming selector | TI-PROXY-SYNTHESIS / TI-REST | Site/Arm/target keys lose exact selector identity for rest calls |
| TI-M65 | let a transforming proxy use the mapped external caller contract as the source `Site |= Call<S>` contract | TI-PROXY-TRANSFORM | mapped caller Result contaminates source Site construction and handler indexing |
| TI-M66 | let a transforming proxy use the source Site contract as its only caller contract and omit the mapped external caller Result | TI-PROXY-TRANSFORM | generated proxy promises the wrong static result to its external caller |
| TI-M67 | implement transforming synthesis by changing only the generated stub return type while retaining ordinary handler result authority | TI-PROXY-TRANSFORM | handler return is not bounded by `Rekey<Arm,T>::Result` |
| TI-M68 | include wrapped target identity in generated proxy-type cache key or omit viewer/world structural inputs | TI-PROXY-SYNTHESIS | generated type identity becomes value-specific or stale across authority/world changes |
| TI-M69 | substitute interceptor/target/current-caller authority for proxy-creator authority when generated stubs form target sends | TI-PROXY-SYNTHESIS / TI-AUTH | proxy execution gains or loses authority relative to creation semantics |
| TI-M70 | let generated proxy code supply a selected Arm instead of requiring VM selection from the exact call | TI-PROXY-SYNTHESIS / TI-P1 | machine-created Arm evidence becomes forgeable by synthesis metadata |

| TI-M71 | store result-map/Rekey authority on ordinary `RouteArmLoweringSpec` instead of the proxy/transform construction relationship | TI-REKEY-METADATA | one declaration Arm becomes incorrectly coupled to one arbitrary transform/target surface and reusable source-route identity is contaminated |
| TI-M72 | add runtime proxy/Rekey metadata without a portable semantic-pool field and executable schema migration | TI-REKEY-METADATA / ARTIFACT | source execution may work while `.telosc` round-trip silently drops transform authority |
| TI-M73 | serialize world-local `ObjRef`, `ClassId`, runtime CallKey, or overlay type ID as durable proxy/Rekey identity | TI-REKEY-METADATA / ARTIFACT | loaded artifacts retain invalid process/world coordinates or acquire accidental authority from stale handles |
| TI-M74 | add a portable mapped-result recipe but omit it from type-recipe ID remapping/canonicalization | TI-REKEY-METADATA / ARTIFACT | artifact canonicalization rewrites the pool while Rekey points at the wrong type recipe |
| TI-M75 | leave `ProxyStub` with no immutable synthesis-descriptor link and rediscover mapping/handler authority per invocation | TI-REKEY-METADATA / TI-PROXY-SYNTHESIS | runtime behavior can drift from the compiler-certified proxy construction relationship |
| TI-M76 | dynamically rediscover `Transformer.around` by selector at interception time instead of consuming the exact compiler-proven trait invocation witness | TI-REKEY-METADATA / TI-P4 | handler implementation identity can diverge from the conformance checked at proxy construction |

| TI-M77 | execute the exact handler witness without a late ground `Site` binding | TI-HANDLER-WITNESS / TI-P4 | handler projections observe an unbound/erased caller key instead of the actual invocation Site |
| TI-M78 | execute the exact handler witness without a late ground `Arm` binding | TI-HANDLER-WITNESS / TI-P4 | `Arm::Arguments`, `Arm::Result`, and Rekey lose the actual selected source Arm identity |
| TI-M79 | infer or positionally guess `Site`/`Arm` handler generic roles from Invocation shape or binder arity instead of compiler-projected stable parameter identities | TI-HANDLER-WITNESS | ABI changes or extra generics can bind the wrong parameter while appearing well typed |
| TI-M80 | let late ground handler bindings silently overwrite a disagreeing compiler-projected type binding | TI-HANDLER-WITNESS | runtime interception evidence can contradict the selected conformance proof environment |
| TI-M81 | activate the compiler-selected handler callable with an empty conformance environment, dropping antecedent/default/nested trait evidence | TI-HANDLER-WITNESS | handler body may execute without the proof slots under which it was type-checked |
| TI-M82 | freeze the selected handler to a capture-time `ObjRef`/world binding instead of realizing the compiler-selected stable callable identity in the current compatible dispatch world | TI-HANDLER-WITNESS / TI-P8 | escaped/live proxy execution stops following compatible publication despite retaining semantic handler identity |
| TI-M83 | let rooted Invocation/Proceed survive GC while exposing captured target/Arm/authority through new post-GC selectors or reflection state | TI-AUTH-08 | GC/identity observation becomes a capability-unwrapping channel |
| TI-M84 | remove canonical `Rekey` identity from `DispatchUniverseIds` or conflate it with the sealed trait-capability predicate | TI-PRODUCTION-REKEY | runtime/compiler code cannot recognize Rekey precisely, or an intrinsic type is misclassified as an implementable trait capability |
| TI-M85 | let result-only ground Rekey change selector/fixed G/argument pack, accept a non-intercepted source key or wrong source surface, or mark the target key intercepted | TI-PRODUCTION-REKEY | target key no longer represents the arm-corresponding mapped call and may gain forged interception authority |
| TI-M86 | ground the mapped-result recipe with an inferred/positional/wrong Arm parameter, use erased instantiation, or accept a non-intercepted/wrong-surface source key | TI-PRODUCTION-REKEY | mapped result is no longer indexed by the actual selected source Arm and unresolved evidence may be erased instead of failing closed |
| TI-M87 | infer interception handler Site/Arm roles from runtime arity/name/current source spelling instead of projecting selected-callable stable binders through the validated canonical requirement/candidate generic correspondence | TI-HANDLER-WITNESS | late ground call keys bind the wrong generic parameters or become unstable under alpha-renaming |
| TI-M88 | generated proxy/stub omits the exact handler descriptor and silently falls back to ordinary same-selector `around(_)` lookup despite an available compiler-selected witness | TI-HANDLER-WITNESS / TI-P5 | runtime rediscovery can execute a different same-selector method/conformance than the construction-time proof |

A surviving mutant blocks the affected claim until either the probe is strengthened or the invariant is removed from the paper.
