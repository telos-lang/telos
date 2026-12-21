# Composition realization and semantic blockers

## Source/spec mismatch (observed 2026-12-01)

packages/universe/src/proxy.telos currently defines ordinary Proxy.Self<T,I>(of:via:) -> T::Surface, with I |= Intercept<T::Surface>. The authoritative docs/spec/lang/dispatch/proxies.md instead specifies Proxy.Self<S,T,I> -> S, S |= Protocol, T <: S, I |= Intercept<S>. Inference order explicit S > expected protocol > target viewer-relative surface at creating call site. Interceptor must never infer S. Current transforming constructor already names S,T,FA,FR,X and checks T <: S.

This is not cosmetic: a wrapper's lexical viewer cannot stand in for external caller authority. Do not release direct wrappers that promise caller-relative inference until ordinary proxy surface migration is available or the wrapper explicitly restricts/proves S. Existing source form may serve a clearly marked compatibility/probe path only. Cross-link callable-dispatch-reflection; file atomic blocker if reproduced.

## Chosen realization ladder

A. Direct functions with explicit protocol S and target evidence T <: S. Use only ordinary module fn, exact Proxy constructor and tested TransformSend map. If ordinary explicit-S source is missing, implement independent transforms first and gate ordinary release. Function result is S, not T::Surface recomputed lexically. Never widen S by using target.class or Dynamic.

B. Reusable policy via a generic trait parameter S rather than parameterized associated member:

```telos
// candidate contract; compile probe required
trait Decorator<S> {
  type Output
  apply<T>(_ target: T) -> Self::Output
    where T <: S
}
```

S is a trait parameter, Output an ordinary associated type, not Output<S>. Alternative normalize input to S: apply(_ target: S) -> Self::Output. The latter deliberately upcasts to caller-approved S and is simpler if generic witness inference fails. A policy may supply conformances for multiple S only where evidence is legal; verify coherence, exact specialization and projection normalization. This avoids the earlier unsupported parameterized associated type declaration: docs/spec/lang/typing/associated-types.md §20.2 explicitly does not define it. Higher-kinded result domains (§20.3) do not imply generic associated member syntax. Do not invent associated-family binding syntax.

C. Typed binary composition is a product of two policy configurations, with B applicable to S and A applicable to B::Output; composed output is A::Output under exact corresponding evidence. Retain both policies; apply B then A. Trait conformance evidence must disambiguate Output when one policy conforms to several Decorator<S>. Prove generic call-site/return normalization before implementing. A higher-kinded map associated value or type function could replace this only if supported by normative grammar and compiler. Do not store List<Decorator<Any>> or a dynamic list of closures.

D. Callable syntax for reusable configuration requires supported direct callable-value invocation or appropriate callable/family capability. If unavailable, explicit typed decorator.apply(target) is transitional advanced form; direct functions remain canonical. Do not add a new call operator or invoke families with invented syntax.

E. Heterogeneous variadic weave/compose is gated on a typed right-fold over pack of policies where each step proves admissibility on prior output. Preserve selector labels/rest shape, reified map identity and source/result domains. Zero-decorator case returns approved S without allocating proxy (nominal identity may still be original target; document no decoration). One decorator is direct application. Binary compose is sufficient fallback; do not implement arbitrary fixed-arity public series. If generic fold not expressible, keep nested functions and binary compose.

## Type equations and order

Let B:S -> U and A:U -> V. compose(A,B):S -> V, weave(x,A,B) = A(B(x)). Evaluate x and decorator expressions once left-to-right; attach inner first, enter outer first, unwind inner first. Factories can have side effects; do not promise allocation equivalence or associative evaluation of side-effectful factory construction. Repeated applying same configuration creates fresh private attachment state.

Mapped surface aliases must use canonical recipes; do not equate nominal types or blindly distribute maps across reserved/optional/open entries. Tests include final routes, generic arguments, exact/rest precedence, root locality, optional absent entries, no extra open-tail authority, const ineligibility and world compatibility. Dynamic target creation rejected; narrowing must establish proof before proxy creation. Capability.attenuate requires closed S at acquisition, not generic runtime approximation.

## Source draft strategy

source/ contains explicitly non-production Telos drafts using currently visible Universe symbols where possible, with intended vs compatibility distinction. C0 must compile probes in isolated package using existing Archon conventions; don't place drafts under src or add them to root manifests. Source examples are proof obligations, not new specification.
