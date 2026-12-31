# Conditional experiment for generated getters

The [current site counts](priority-0/sites.csv) confirm ten generated getter calls per pricing order. Their independent CPU cost is still unknown. Remeasure after [the activation experiments](calls.md) and classify every candidate at the site before eliding a call.

## Where the proof lives

The [component contract](../../../../../spec/lang/product/components.md#L39) explicitly permits direct projection for a final synthesized getter. It preserves two distinct identities. The `CallableId` names behavior that can be referenced and reflected. The `DataComponentId` names the structural component. User getters, slot-only components and arbitrary methods returning a field do not meet this rule.

| Question | Owner and current evidence |
|---|---|
| Which callable is a faithful projection? | [Semantic definition construction](../../../../../../telos-semantic/src/impls.rs#L6372) publishes final getter signatures and `GeneratedDataComponentProjection { component }` for projectable components in this path. Check the actual definition and instantiated owner on every proposed site. |
| Can the proof survive loading? | [Semantic world validation](../../../../../../telos-compiler-artifact/src/semantic/world.rs#L4527) checks the component row or upstream authority. [Callable import](../../../../../../telos-semantic/src/artifact/callable_import.rs#L163) reconstructs provenance. Require the admitted upstream owner when applicable. A declaration alone does not bind a particular send to a method. |
| What is already direct? | [Associated resolution](../../../../../../telos-core/src/modules/semantic_lowering.rs#L10793) can designate a structural component. [Property lowering](../../../../../../telos-core/src/compiler/lib/expr.rs#L2805) handles virtual paths and exact components, then falls through to super, requirement, selected, conditional or ordinary sends. [Backing slots](../../../../../../telos-core/src/compiler/lib/expr.rs#L3866) can already read directly. |
| Where does an ordinary getter survive? | [Data registration](../../../../../../telos-core/src/vm/data.rs#L118) synthesizes a closure with `GetLocal(0) → GetDataComponent(i) → Return`, installs a method, then publishes the class. [Send lowering](../../../../../../telos-core/src/compiler/lib/scope.rs#L346) emits ordinary or specialized invokes with boundary metadata. |
| What must a read do? | [read_data_component_or_represented](../../../../../../telos-core/src/vm/data.rs#L570) maps logical to physical slots through the actual descriptor and returns a value or a represented read. [The interpreter](../../../../../../telos-core/src/vm/dispatch.rs#L6308) starts the representation protocol when required. |
| What else can a return do? | [Return](../../../../../../telos-core/src/vm/dispatch.rs#L7066) surfaces absence, closes upvalues and handles control transfer. [finalize_frame_return](../../../../../../telos-core/src/vm/send.rs#L1270) can erase Self and enforce callee and caller result checks. |

[Static getter certification](../../../../../../telos-semantic/src/static_constant/getter.rs#L143) is a useful example of checking component provenance. Its const receiver and acquisition rules belong to that feature. Ordinary dynamic calls need their own applicable evidence. Likewise, the [stack transition for GetDataComponent](../../../../../../telos-core/src/artifact/validate.rs#L5764) establishes operand shape only. It cannot authorize turning an arbitrary getter send into a read.

## Decide from a site census

For both Ecom workloads, join the canonical expression and selected callable to the emitted prototype/IP, prepared site, actual selected method and observed receiver descriptor. Include implicit `self` reads inside methods, explicit reads on another value, chained projections and fused invokes. Keep counts for these distinct outcomes.

1. Already virtual, already a direct structural bytecode, or served by an associated/trait projection. These cannot save a getter call.
2. Ordinary direct selection of a VM-generated getter with canonical provenance. Record whether its frame executes and whether each guard below admits it.
3. Custom, mediated, checked, represented, conditional, ambiguous or unsupported. Keep the first reason for declining.

Measure the first two separately in source and source-denied execution. If direct and virtual paths already dominate, or generated calls lack exposure, skip this experiment. Investigate [ordinary activation](calls.md) or [residual storage](products.md) according to CPU and allocation profiles. Do not create a new accessor cache merely because the read counter is large.

## Smallest safe experiment

Start with a **runtime-only specialization of an already selected method**. It preserves the original invoke and portable fallback. It requires no new selector lookup or portable opcode.

1. At the trusted registration path, associate an optional projection with the exact installed getter method. Derive it from the admitted declaration and component used to generate that method. Cross-check the final callable and component provenance, including owner, slot, selector, visibility and result contract. If there is no authoritative join, decline. Store no receiver or raw address. Keep this derived fact with the lifetime of the installed method. A copied, aliased, replaced or attributed method must never inherit eligibility by accident.
2. Limit the experiment to a zero-argument ordinary instance send, exact direct binding, `Proven` boundary, public final generated body, fixed nongeneric owner and unrepresented storage. Require the actual direct method in the send's captured world and the matching receiver class **and descriptor**. Handle fused site IPs through the existing site owner. Start after normal caller access checks and selection. Use the [common activation path](../../../../../../telos-core/src/vm/send.rs#L1801) immediately before closure entry, with an explicit indication that the origin was an eligible ordinary invoke. Do not accidentally include other callers of that shared function.
3. Deny if the site or method needs a recipe, dynamic evidence, checked entry or return, callee integrity, result erasure, attribute/interception chain, proxy, route, alias, trait default, foreign receiver guard, super authority, pending candidate, restricted capability, special continuation or any behavior that depends on a real frame. `Unrecorded` is ineligible. A proven send alone does not prove an exact body.
4. Reuse the VM service policy. Require legal batching, no active execution control, no trace or histogram, no pending/stress GC, no reactor obligation, no possible reentry, and a legal frame-depth check. Show that the eliminated frame cannot be observed by errors, callbacks, open captures, stack inspection, candidate bookkeeping or return handling. If a depth-limit error would occur, take the ordinary path. Keep normal frame tokens and depth semantics. Deny when any requirement is uncertain.
5. Leave receiver, stack, dispatch lease and instruction position untouched until success. Use the existing logical projection helper. Only a plain successful value can commit. Apply the same absence conversion as a normal return and replace the one receiver slot with that result. On an unsupported shape, represented result or a read that would report an error, enter the original closure with the already evaluated receiver and original source location. Never repeat guest effects or manufacture a different error location.

The initial experiment saves the closure frame, callable switch, getter body dispatch and return processing. It still pays ordinary selection and access checks. It deliberately leaves the supervised path intact. If the result is compelling, measure the residual selection cost before moving a validated eligibility check earlier. A deeper compiler optimization would need a proven expression-to-component binding for **all** ordinary cases it converts, consistent execution-control accounting and matching artifact validation. Keep that separate from this runtime experiment.

## Acceptance and rejection

| Case | Required evidence |
|---|---|
| Plain positive | With identical admitted bytecode and a diagnostic off switch, same receiver evaluation count and result, exactly one projection per successful call, one fewer source push and return per hit. Account for the three missing body dispatches and any existing fusion separately. |
| Same spelling, different behavior | A hand-written getter with a side effect or raise, a proxy, an attribute and a checked dynamic call all preserve selection, effects, access checks, error site and result checks. |
| Data model | Nested and generic values, static-capable data, hidden slots, represented slots, nonidentity component maps, nullary data, existential and Option carriers. Every excluded case stays generic. Preserve reflection and exact/bound getter references. |
| Invalidation | Warm a site, change a legal binding or use a different receiver, then call it again. Reject illegal publication as before. Preserve acquired methods, current-world sends, GC reachability and teardown. |
| Admission | Compare source with a fresh process denied source. Mutate owner/index, callable origin, finality, selector, boundary, upstream evidence and body independently. Reject contradictory required evidence at admission. Missing optional optimization facts give ordinary execution. |
| Observability | Match disabled behavior for depth exhaustion, step/deadline/cancellation, GC stress, active reactor, trace and histogram. Exercise the exact fallback with a throwing represented read. |
| Yield | Require a repeatable change in unrestricted getter-heavy workloads, the predicted frame reduction, neutral supervised and user-getter controls, and a measured metadata budget. Record declines even if the candidate never qualifies. |

Start from [component execution tests](../../../../../../telos-core/tests/core/language/data_e2e.rs#L52), [getter reification](../../../../../../telos-core/tests/core/language/algebraic_data/associated_reification.rs#L74) and [Family execution](../../../../../../telos-core/tests/core/execution/family_runtime.rs#L1001). Add differential coverage at the owning layer during implementation. Existing examples establish where to test. No tests here certify this proposed optimization.
