# P15 — Cache transparency under evolution

**Status:** NOT RUN. A bounded Python world-aware cache oracle and unversioned-key mutant are authored under `model/cache.py`; production world-scoped caches remain pending.

## Claim

Dropping, populating, evicting, or missing a cache must not change the selected arm, exact body, miss classification, or generic solution for the same captured world and semantic inputs. A result-compatible old target is still stale if the current selection changed.

## Current model artifact

The structural Python reference model now includes a deliberately small cache
layer keyed by `(world_id, ExactCall)`. `ResolutionCache` compares cached
resolution against the same finite semantic selector used by the structural
model and rejects reuse of one world ID for structurally different worlds.
`UnversionedResolutionCache` deliberately drops world identity so the
canonical `W0 -> W1` specialization scenario can expose a stale old-arm hit.

The authored controls in `model/test_cache_model.py` cover warm hits, the
compatible cross-world specialization case, exact generic-descriptor key
separation, semantic world-ID reuse, and cold/cached agreement over one retained
Call domain. None of those controls has been executed in this continuation.
They are model-level correspondence controls only; they do not establish the
production cache's physical key, eviction policy, rooting, memory ordering, or
lookup-path integration.

## Inputs and procedure

For each case, run canonical uncached resolution, a cold cache, a warmed hit, a forced eviction, and a cache restored from a prior world. Compare exact outputs and structured errors, not elapsed time. Cover:

- Same receiver with different discriminating argument types; multiple argument positions and call shapes.
- Same nominal receiver class with distinct exact generic receiver types and applicability.
- Same tags with different generic environments or witness evidence where those affect selection.
- Same selector spelling in different modules and `super` lookup starts.
- Positive entry, missing selector, empty admitting set, and failed generic inference.
- Publication adding a specialized arm, removing a formerly absent selector, and replacing a body behind the same arm ID.
- World destruction/address reuse. An old address or wrapping epoch must not revive a stale verdict.
- Megamorphic and alternating-world patterns, including old in-flight sends after the new world publishes.

Use a cache-independent reference selector. P01 provides an independently specified finite oracle; the production shared kernel may be another comparator but cannot be the sole independent oracle if the cache and kernel share the same defect.

## Controls

Deliberately omit one cache-key component in a test-only mutant. Each semantic discriminator must have a case that distinguishes its omission. Deliberately over-key a nondiscriminating value: correctness should remain intact, while P23 measures lost cache density. The correctness gate must not reject a harmless conservative miss.

## Acceptance and evidence

PASS requires identical selected arm/body/result-domain or structured miss across cache modes. Save full semantic key, captured world, populated key/guard, cache decision, oracle decision, generic environment, and minimized failure. Report which keys are implicit through world ownership or a plan identity rather than physically stored.

Do not claim cross-world cache reuse from `W0 ⊨ Δ` and `W1 ⊨ Δ`; both worlds can satisfy Δ while selecting different arms. Cross-world reuse needs a proof of unchanged resolution on the cached region. Cache rooting and weak-reference behavior are P17 obligations. Cache hit rate and allocation claims are P23, not correctness evidence here.
