# http

Typed HTTP application and server interfaces for Telos.

`http` is the ordinary-package prototype of the long-term `std.net.http` surface. The
transport-independent framework is usable without sockets: protocol values, URL/query decoding,
structural routing, reverse routing, typed extraction, typed response conversion, endpoint erasure,
middleware, application error handling, in-memory testing, route-registration attributes, and
server lifecycle abstractions are all ordinary Telos source.

Real TCP binding and HTTP/1.x wire parsing/serialization remain deliberately isolated behind
fail-closed backend seams. Application and routing code does not depend on the eventual networking
implementation.

## Design rules

- Domain functions do not need to accept `Request` or return `Response`.
- `Extractor<I>` + `(I) -> O` + `Responder<O>` constructs an `Endpoint<I,O>`.
- `Endpoint.syncResult`/`asyncResult` let expected domain failures remain `Rejection` values.
- Heterogeneous routes store only the erased `Handler` ABI after endpoint type checking.
- Routing selects the most-specific structural path before choosing an HTTP method.
- Route precedence is `literal > parameter > rest`, with exact end beating an empty rest capture.
- Named routes support reverse path generation with canonical percent encoding.
- Routers can be included or mounted under literal prefixes without rebuilding application logic.
- Path captures and ordinary query parameters are percent-decoded exactly once; ordinary query `+`
  remains `+`, while form decoding is explicitly separate.
- Middleware is ordinary `Handler -> Handler` composition and executes in source order.
- Expected request failures use `Rejection`; unexpected failures terminate at `Application`.
- Application tests use `TestClient`; server-lifecycle tests use `MockServerDriver`.
- `NativeServerDriver` and the wire codec fail explicitly until `std.net` integration exists.
- ATTR001 route metadata is optional and does not create a second runtime routing registry.

## Package map

```text
http
├── model          HTTP protocol values
├── url            percent encoding/decoding + duplicate-preserving query parsing
├── endpoint       typed extraction, responders, endpoints, handlers, middleware
├── routing        compiled route patterns, structural trie, composition, reverse routing
├── application    top-level request/error boundary
├── server         lifecycle + backend seam
├── internal.wire  deferred HTTP/1.x connection/codec boundary
├── attributes     optional ATTR001 @route/@get/@post/... metadata
└── testing        request builder, test client, mock driver, middleware doubles
```

## Example

```telos
from http import Application, HttpMethod, PathParams, Router, Endpoint, Responder, Status
from http.endpoint.extract import path(_), query(_)
from http.testing import TestClient

let show = Endpoint.sync(
  path("id").zip(query("expand")),
  |input| "user:" + input[0],
  respondingWith: Responder.text(Status.ok),
)

let router = Router.builder
  .namedEndpoint(
    "user.show",
    method: HttpMethod::Get,
    pattern: "/users/:id",
    endpoint: show,
  )
  .build

let app = Application.fromRouter(router)
let response = TestClient(app).get("/users/Ada%20Lovelace?expand=posts")

let path = router.pathFor(
  "user.show",
  PathParams().adding("id", "Grace Hopper"),
)
```

See `docs/architecture.md`, `docs/api.md`, `docs/audit.md`, `docs/transport.md`, and
`docs/verification.md`.
