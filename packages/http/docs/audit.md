# API and consistency audit

This document records the post-skeleton audit that tightened the package before final delivery.
The audit was static: no Telos compiler or runtime execution was used.

## Resolved inconsistencies

| Finding | Resolution |
|---|---|
| Query extraction rejected every percent escape and `+`. | Added canonical byte-oriented percent decoding and duplicate-preserving `QueryParams`. |
| Ordinary query decoding risked applying form semantics to `+`. | Ordinary query keeps `+`; `decodeFormComponent` is the separate form-specific operation. |
| Path captures exposed encoded values only. | `path` now decodes once; `rawPath` explicitly exposes encoded spelling. |
| Request targets accepted malformed `%` escapes until later extraction. | Request-target parsing now validates percent-escape shape without decoding it. |
| Header values only blocked CR/LF. | Header values now reject all forbidden control bytes and DEL while permitting HTAB. |
| Route names existed in `Route` but had no public use. | Added unique named routes and `Router.pathFor` reverse routing. |
| Reverse routing could generate an unmatched `/prefix/` for an empty rest parameter. | Empty rest generation now produces `/prefix`, matching trie semantics. |
| Routers could not be composed. | Added `include` and literal-prefix `mount`. |
| Endpoint registration required manual `.handler` extraction everywhere. | Added endpoint-oriented router builder methods. |
| Expected domain failures required manual response mapping. | Added `Endpoint.syncResult` and `asyncResult` over `Result<O,Rejection>`. |
| Header/query extractors exposed only first values. | Added duplicate-preserving `headers` and `queries`. |
| Typed required query/header parsing was incomplete. | Added `requiredQueryAs` and `requiredHeaderAs`. |
| Endpoint-local body budgets were missing. | Added `bodyLimited` and `textBodyLimited`; `nonEmptyBody` covers required bodies. |
| Response/responder constructors were sparse. | Added redirects, no-content/OK helpers, JSON-with-status, rejection and option-not-found responders. |
| Middleware had only before/after convenience forms. | Added `around` and explicit short-circuit `respond`. |
| Test request construction lacked version/header replacement/removal and async send. | Expanded `RequestBuilder` and `TestClient`. |
| ATTR001 route metadata required verbose generic `@route`. | Added verb-specific `@get/@post/@put/@patch/@delete/@head/@options` metadata attributes. |
| Internal `RouteTrie` was exposed as a routing child module. | Removed it from the public routing module surface. |
| Internal route structural keys were callable as public methods. | Marked `structuralKey` internal and removed the unused specificity helper. |

## Design boundaries retained

The audit deliberately did **not** implement TCP, HTTP wire parsing/serialization, streaming bodies,
TLS, cookies, multipart, or content negotiation. Those features require either the canonical network
surface or their own protocol design. Adding partial implementations here would reduce correctness.

ATTR001 integration also remains metadata-only. Until the canonical registration query/catalog API
is finalized, `http` will not invent a parallel registry or runtime annotation scanner.
