# Attribute composition and materialization

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

Semantic ownership: evaluation independence, executable stacking, static
materialization, artifact identity, and runtime fast-path requirements.
Reflection ownership is in [reflection.md](reflection.md).

## 1. Independent configuration evaluation

Each privileged application first reduces as an ordinary static value. One
application's configuration cannot observe mutable compile-time state left by
another. Source order therefore does not alter the meaning of `13s`,
imported constants, or other static configuration expressions.

## 2. Cross-tier precedence

Executable composition has fixed precedence:

```text
declaration runtime mediation
        ↓
implementation transforms
        ↓
provided / source / compiler-derived base implementation
```

Layout is established before later phases consume attribute-owned slots.
Registration is orthogonal to call-wrapper order. Source order cannot move an
implementation transform outside runtime mediation.

## 3. Same-tier order

Within one executable tier, source order is outer-to-inner:

```telos
@timed
@retry(every: 13s, maximum: 5)
fetch(...) -> Item { ... }
```

executes dynamically as:

```text
timed(
  retry(
    effective implementation
  )
)
```

Reversing the two attributes reverses that same-tier wrapper order.

## 4. Static policy, dynamic execution

`@retry(every: 13s, maximum: 5)` freezes the equivalent of:

```text
every   = Duration(13 seconds)
maximum = 5
mediator exists = true
```

The runtime mediator may wait/schedule, observe failures, call `proceed()`
repeatedly, consult clocks/services, and mutate its own hidden state. Repeated
`proceed()` calls resume from that mediator's same frozen next-cursor; they do
not rediscover outer mediators or rerun route selection. The mediator may not
add, remove, or reorder mediators or alter the declaration surface.

## 5. Materialization

Privileged configuration is reduced once:

```text
source expression
    → StaticValue
    → canonical materialization descriptor
    → runtime immutable payload
```

The source initializer is not rerun at module load merely to configure the
published declaration.

## 6. Artifact and incremental identity

A publication fingerprint includes at least:

```text
attribute nominal declaration identity
canonical reduced configuration value
canonical target identity/schema
selected privileged conformance
normalized attribute effects
static dependencies consumed during reduction
relevant derivation dependencies
```

Equivalent expressions may share a normalized value. For example `13s` and
`s(13)` may materialize the same Duration. Source provenance and consumed
binding/call dependencies remain recorded so incremental invalidation stays
correct.

Cold, incremental, and artifact-loaded analysis must agree.

## 7. Runtime fast path

Undecorated sends do not discover behavior by scanning attached attributes.
Publication lowers mediation to frozen implementation metadata/pointers.
Invocation/context façade values may be stack/frame views; the specification
does not require heap allocation.

## 8. Invariants

| ID | Rule |
|---|---|
| ATTR-COMPOSE-PURE-CONFIG | application configuration evaluation has no order-visible mutable compile-time state |
| ATTR-TIER-PRECEDENCE | dynamic mediation surrounds implementation transforms and the base implementation |
| ATTR-ORDER-WITHIN-TIER | same-tier effects compose source-order outer-to-inner |
| ATTR-FROZEN-POLICY | publication freezes configuration/topology, not runtime state-machine decisions |
| ATTR-MATERIALIZE-STATIC | privileged runtime payloads derive from canonical static values |
| ATTR-FINGERPRINT-DEPS | normalized values and consumed dependency edges both participate in incremental correctness |
| ATTR-HOTPATH-NO-SCAN | normal sends do not scan attached attributes to determine behavior |
