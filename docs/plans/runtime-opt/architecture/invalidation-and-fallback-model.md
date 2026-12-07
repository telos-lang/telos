# Invalidation, fallback and deoptimization model

## Purpose

Runtime optimization is safe only when the VM can state why a fast path remains equivalent to generic Telos semantics.

This document defines the common vocabulary opt.call.predecoded-call-sites through opt.runtime.interpreter-tiering-and-jit-readiness should use.

## Three different identities

### Behavior identity

Answers:

> What runtime behavior/class does this receiver have?

Candidate representation: `DispatchKey`.

Behavior identity does not say which method version is current.

### World/version identity

Answers:

> Which dispatch publication world is authoritative for this call?

Current ordinary inline caches already carry a version/generation.

A frozen capability such as BoundMethod may intentionally retain an older binding/snapshot; a live Family does not.

### Executable target identity

Answers:

> Which exact callable/method/primitive/data component was selected?

This may come from semantic proof, installation, Family acquisition or cache lookup.

These identities can coexist in one guard but must remain conceptually distinct.

## Fast-path classes

### Class A — shape-only optimization

Example: opt.call.predecoded-call-sites predecoded invocation layout.

Authority:

- executable artifact validation.

Invalidation:

- none during execution; call-site shape is immutable.

Fallback:

- not usually needed for the shape itself. Dynamic selector operations use a different generic path.

This is the safest optimization category.

### Class B — observed cache specialization

Example: ordinary monomorphic inline cache, opt.runtime.dispatch-key-inline-cache-guard DispatchKey guard.

Authority:

- receiver behavior identity;
- world/version generation.

Invalidation:

- receiver class differs;
- world generation differs.

Fallback:

- generic method lookup;
- refill cache if current world permits.

### Class C — compiler-authorized numeric specialization

First opt.runtime.numeric-operator-specialization slice.

Authority:

- semantic bilateral plan proves one exact candidate;
- operand representation;
- selected-target/world guard.

Invalidation:

- non-Int operand;
- changed target/world authority.

Fallback:

- unchanged existing bilateral sequence.

Overflow is not inherently an invalidation: the fast instruction reuses the canonical exact integer helper and therefore may promote to BigInt exactly as the selected primitive does.

A later adaptive two-candidate quickening state, if added, remains disposable.

### Class D — compiler-selected current-world target

Example: opt.call.statically-selected-direct-invoke selected direct call.

Authority:

- executable semantic target identity;
- world/behavior guard;
- admitted artifact provenance.

Invalidation:

- publication changes relevant target;
- receiver no longer satisfies expected behavior;
- required environment authority unavailable.

Fallback:

- generic resolution or selected-target refresh through the canonical resolver.

### Class E — frozen captured target

Examples:

- `BoundMethodObject`;
- captured `MethodFamilyObject` / `BoundMethodFamilyObject` snapshots where specified.

Authority:

- retained frozen Method/route binding or immutable method-family snapshot.

Invalidation:

- normally not by current-world publication; the frozen binding/snapshot is the semantic authority.

Fallback:

- only for malformed/stale internal handles, which should normally be impossible while rooted.

This category must not be accidentally converted to current-world lookup.

### Class F — live acquired capability

Example: current exact `FamilyObject`.

Authority:

- acquired selector/domain;
- access/origin authority;
- current dispatch-world/publication semantics;
- optional trait/conditional evidence.

Optimization:

- cache the live resolution under receiver/world guards.

Invalidation:

- relevant world/publication change;
- receiver behavior mismatch where applicable.

Fallback:

- existing live Family resolver, then refill.

A live Family must not be optimized by freezing the first Method it happens to resolve.

## Guard ordering

Cheap, non-allocating guards should execute before expensive guards.

Typical order:

```text
Value tag / representation
 -> DispatchKey
 -> world generation
 -> exact target/descriptor identity
 -> value-dependent checked boundary
```

Do not materialize runtime environments before discovering that the receiver/world guard already missed, unless those environments are required to perform correct resolution.

This ordering is one concrete opportunity in current `invoke_at`, where environment materialization can occur before the ordinary cache probe.

## Fallback discipline

The slow path is the semantic source of truth.

A fast path miss should call existing generic machinery rather than copy its lookup algorithm.

Bad:

```text
fast path
  if miss:
    reimplement hierarchy search here
```

Preferred:

```text
fast path
  if miss:
    generic_resolve(site, receiver, world)
    refill specialization
```

This rule reduces semantic drift and makes differential tests meaningful.

## Cache refill rules

Refill only when the resolution result is valid for the cache's authority scope.

Examples:

- a current-world ordinary send can refill a current-generation IC;
- a frozen BoundMethod/MethodFamily snapshot should not poison a live current-world Family/ordinary-send cache;
- a historical/frozen-world call should not poison the current-world cache;
- a route head whose arm table is mutable cannot be treated like a fully self-contained direct method;
- a Family pattern result may depend on argument shape and cannot populate a selector-only exact cache.

## Deoptimization terminology

For interpreter quickening, "deoptimization" usually means returning to generic bytecode execution. It does not yet require reconstructing a native machine frame.

For a future JIT, deoptimization additionally requires:

- logical bytecode IP;
- operand stack reconstruction;
- locals;
- runtime type/conformance environments;
- exception/control state;
- fiber/frame identity.

opt.runtime.interpreter-tiering-and-jit-readiness should build on the same guard vocabulary rather than invent new invalidation semantics.

## Testing invalidation

Every specialization ticket should include forced invalidation tests.

Examples:

- populate IC, publish a new method world, call again;
- quicken numeric site, execute with non-Int/reflected operand;
- select exact current-world target, mutate relevant class/world;
- capture a frozen BoundMethod/MethodFamily snapshot, mutate current world, verify the frozen capability remains frozen;
- acquire a live Family, mutate current world, verify its cache refreshes and live semantics observe the valid publication;
- compact data descriptor, load artifact with incompatible descriptor and ensure admission rejects it.

Performance tests without invalidation tests are insufficient.
