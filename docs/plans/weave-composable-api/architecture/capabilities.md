# Testing, contracts, dispatch and reflection

All code examples are target sketches, not executable certification.

## Testing instruments

Construct meaningful stateful objects directly: Spy(target) / Spy(on: target), Stub(on: target), Mock(on: target), Recorder(on: target). Keep their instrumented surface accessible as target (document that this is not the raw object). Generic S is caller-authorized; preserve surface identity/evidence without returning the raw target. Underlying Spy/Stubbing/Recording adapters remain composable with direct tracing/recording functions; no mandatory Weave builder.

```telos
let spy = Spy(on: Catalog())
spy.target.find(id)
expectEqual(spy.count(#find(_)), 1)
let stub = Stub(on: Catalog())
stub.when(#find(_)).returns(product)
let recording = Recorder(on: catalog)
let report = recording.tape.replay(on: candidate)
```

Spy exposes immutable calls snapshot, count(selector), called(selector), calls(of: selector), lastCall, clear(). Assertions separate from observation (testkit adapter). Stub supports returns/answers/raises, partial forwarding vs strict unexpected-call rejection; strict target-free mocks are gated on admissible proxy construction. Mock verifies expectations separately from canned responses. Never fabricate a target with untyped or invalid surface. Recorder owns tape, reports structured divergence, comparison policies and errors; verify receiver/argument semantics, generic arguments and recorded error equivalence, immutable snapshots vs mutable identity, replay side effects, redaction and bounded capture.

## Typed registration

Selector and SelectorPattern are matching tools, not proofs of a unique method or result. Prefer exact Method for one arm and Family for route-aware registration. Read callables/references.md (bound &object.render(_), patterns &object.render(...), associated/unbound distinctions), dispatch/typed-callables.md, associated-family.md, callable-reflection.md. No fictitious exact method syntax. Acquire exact methods through specified API and evidence. Never invoke a captured family merely to obtain a signature or evaluate receiver twice. Preserve route identity, generic binders and declared parameter/return types. Erase once at heterogeneous storage boundary, re-establish proof at use; validate invalid registration early. Selector-only legacy stubs checked at delivery are explicit dynamic mode.

## Contracts

Contracts().requires(...).ensures(...) is appropriate incremental composition. Expose guarding or contracting direct operation with explicit contract set. Distinguish Passed/Failed/NotApplicable; strict exact method mismatch is diagnostic rather than silent pass, family matching can explicitly allow non-applicable arms. Track actual checks and unmatched clauses. Validate pack shape, selected-arm vs caller evidence, pre/post timing and no-result-on-error. Attribute @requires/@ensures needs static predicate/target evidence and explicit receiver access rules; no compiler-specific variable injection.

## Multimethods

```telos
let collide = Multimethod<Collision>("collide")
  .on(|a: Circle, b: Circle| { circleCollision(a,b) })
  .on(|a: Circle, b: Rectangle| { mixedCollision(a,b) })
let collision = collide.call(first, second)
```

Target generic on<Args>(body: (***Args) -> R), call with pack expansion, labels and rest only as supported. Derive signature from callable/pack evidence; adapt typed closure into checked heterogeneous storage without arbitrary Dynamic list indexing. Current multimethod selects exact runtime types, not caller-static types; preserve and explicitly document. Resolve unique most specific across all arguments; tie/missing structured reports with candidate signatures; reject duplicate equivalent cases when possible. Bound choice cache on success and failure; no allocating trie nodes before selection. Validate capacity and invalidate on registration. Keep on0..3/call0..3 adapters only until variadic implementation proven; no fixed arity long-term. Direct callable syntax optional and gated.

## Command/event bus

Registry remains shared reflective core; CommandBus and EventBus expose separate dispatch/publish semantics. @handles validates exactly one positional parameter and supported callable/generic shape. Typed Command with associated Result is candidate extension, dispatch<C>(command: C) -> C::Result; validate exact handler result against declared relation during registration, not merely after side effects. Dynamic registry dispatch<C,R> remains checked mode. Distinguish missing, invalid shape, duplicate, incompatible result, ambiguous handlers; report actual candidates. Discovery should be atomic or report partial state explicitly; define registration idempotence, unregistration/invalidation, stable topological event ordering, fail-fast vs aggregate error and exact Method invocation semantics (no re-dispatch). Expose immutable binding/choice stats. Preserve caller-relative viewer; do not acquire private handler authority implicitly.

## Reflection and dynamic delegation

Mirror(value), Mirror.reflect<T>(viewer: module), mirror.viewedFrom(module) candidate conveniences. Preserve exact responds vs rest-compatible resolves, type descriptor vs value reflection, source-less proxies and world-lifetime rules. Default library viewer documented as least-authority, not equivalent to caller module. Compatibility.check<Required,Candidate>() with structured missing/incompatible routes and result/parameter differences; keep subtype/conformance/surface comparison distinct. Preserve independent oracle tests; do not just call VM to verify itself.

Inspector.metadata() passive, Inspector.activeGetters(...) explicitly performs behavior; Inspector.fields(...) only if authorized field API supports it. All active inspection has allowlist/skips, redaction, depth + node budgets, cycle detection, explicit failure nodes and no broad privilege escalation. A non-Unit getter may mutate. Clarify snapshot comparison and scalar rendering vs equality. Preserve existing API as documented active compatibility mode.

Send.typed/erased/exact/resolve expose distinct proof, dynamic checking and exact invocation semantics. Consider module-level functions only where less ambiguous; no flattening into one unsafe send. Preserve missing vs malformed vs invocation failure. Delegating/broadcasting/failingOver convenience functions may return Dynamic if no statically certified surface; explicitly name boundary. Preserve broadcast last answer and failure behavior; failover repeat effects require opt-in, error predicates and tests. Capability attenuation needs closed P at acquisition; revocable(target) returns grant(target, revoker), gating(target, with: revoker) preserves approved S. Do not implement generic attenuation that violates CAP-CLOSED.
