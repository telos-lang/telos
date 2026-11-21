# Architecture

## Canonical role

The long-term standard-library owner is `std.net.http`. This tree is physically staged as the
ordinary package `http` under `packages/http`, using normal Telos package/module rules.

## Core execution model

Every runnable application reduces to:

```text
RequestContext -> Future<Response>
```

Application-facing endpoint construction remains typed:

```text
Extractor<I>
   +
(I) -> O / Future<O>
   +
Responder<O>
   =
Endpoint<I,O>
   -> erased Handler
```

`Endpoint.syncResult` and `asyncResult` add `Rejection` as the typed expected-failure channel without
changing the erased handler ABI.

## Dependency direction

```text
model + url
    ↑
 endpoint
    ↑
 routing
    ↑
application
    ↑
 server

model + application
    ↑
internal.wire

application + server
    ↑
 testing

model + ATTR001
    ↑
attributes
```

No model, URL, endpoint, routing, or application module depends on native TCP transport.

## URL boundary

`RequestTarget` preserves raw protocol spelling and validates percent-escape shape. It does not
decode. This establishes a single-decode rule:

```text
raw request target
    ↓ validate
RequestTarget
    ↓ route structural match on raw path
raw PathParams
    ↓ Extract.path
percent-decoded application value
```

Ordinary query decoding preserves `+`; HTML form decoding is explicitly separate. `QueryParams`
preserves duplicates and ordering.

## Routing semantics

Router construction compiles every `RoutePattern` into a frozen `RouteTrie`. The trie is internal.

Matching is path-first, method-second:

```text
request path
    ↓
literal branch
    ↓ if no complete match
parameter branch
    ↓ if no complete match
rest branch
    ↓
selected structural path node
    ↓
requested method / HEAD fallback / 405
```

Exact end beats an empty trailing rest capture. Route names do not affect matching; they provide
reverse path generation only. `Router.pathFor` encodes parameter values and therefore does not expose
manual escaping to callers.

Router composition is explicit:

- `include(router)` copies routes at their existing paths;
- `mount(prefix, router)` accepts a literal-only prefix and recompiles the mounted paths;
- structural conflicts and duplicate names are rejected during construction.

## Error channels

Expected request-processing failures use `Rejection` and become explicit responses at the endpoint
boundary. Unexpected synchronous throws and rejected futures terminate at `Application`'s error
policy.

## Middleware

Middleware is ordinary handler decoration. Application stores the base handler plus ordered
middleware and rebuilds the stack so chained `.with(...)` calls preserve source order. `around`
provides the general form; `before`, `after`, and `respond` are conveniences.

## Server lifecycle

`ServerHandle` is an explicit closeable runtime handle. Collection does not close it. `finished`
settles exactly once with `Result<Unit, ServerRuntimeError>`.

`ServerDriver` is the only backend seam:

- `MockServerDriver` is functional and deterministic.
- `NativeServerDriver` fails closed until `std.net` exists.

## ATTR001

The explicit router is the semantic authority. `http.attributes` publishes only
`RouteRegistration` metadata through `RegistrationDerive`; there is no parallel annotation catalog
or runtime scanner. Automatic consumption remains deferred until ATTR001 exposes its final
catalog/query surface.
