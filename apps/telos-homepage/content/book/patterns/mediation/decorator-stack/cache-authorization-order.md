# Cache–Authorization Order

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Prevent a cache hit from bypassing the authorization check.

## Design

Place admission before cache access, or key the cache by all authority-relevant inputs and revalidate permission on every read. Keep policy and cache ownership separate.

### Authorization before cache access

![Authorization before cache access](diagrams/cache-admission-order.diagram.svg)

Illustrative alternative admission paths: an authorized request may read the cache; a revoked request is rejected before cache access. Choose either branch to step through its messages. This is not proof of an actual interceptor stack.

## Implementation reading

Read the [source module](../../../../../../../packages/weave/src/intercept/memoize.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

The following bounded excerpt is from packages/weave/src/intercept/memoize.telos (line 108). It is **not** a complete standalone program. The linked file supplies the surrounding declarations and imports.

```telos
class Memoize {
  _rules: List<MemoRule>
  _store: Lru<MemoKey, MemoEntry>
  _clock: Clock
  _epochs: MutMap<Selector, Int>
  mut _expired: Int

  /// Creates a cache with `rules`, at most `capacity` entries, expiring by `clock`.
  init Self(rules: List<MemoRule>, capacity: Int, clock: Clock) {
    _rules = rules
    _store = Lru<MemoKey, MemoEntry>(capacity)
    _clock = clock
    _epochs = MutMap<Selector, Int>()
    _expired = 0
  }

```

## Demonstration and verification obligations

Expected behavior to establish: A previously authorized cached read followed by revocation must fail without returning the cached value.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A TTL is not revocation. Do not cache raw capabilities or results that broaden delegated authority.

## Alternatives and trade-offs

Use a per-principal cache only with a defined scope and invalidation policy.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/proxies.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/memoize.telos) — locate `class Memoize`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
