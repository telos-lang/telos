# Public API

The root `http` module curates common application-facing values. Extractor functions live under
`http.endpoint.extract`; testing and optional ATTR001 metadata remain under `http.testing` and
`http.attributes`.

## Protocol model

### `HttpMethod`

`HttpMethod.parse(String) -> Result<HttpMethod, MethodSyntaxError>` validates HTTP token shape.
Known methods are recognized only with canonical spelling; extension methods preserve exact case.

### `HttpVersion`

The v0 model supports `HTTP/1.0` and `HTTP/1.1`.

### `Status`

`Status.of(Int)` accepts `100..599`. Named values cover common informational, success, redirect,
client-error, and server-error statuses. Category predicates include `isSuccessful`,
`isRedirection`, `isClientError`, `isServerError`, and `isError`.

### `Headers`

`Headers` preserves order and duplicates. Names are canonical lowercase `HeaderName` values. Header
values reject forbidden control bytes while allowing HTAB, visible bytes, and UTF-8/obs-text bytes.

```text
size / isEmpty
adding
replacing
removing
first
all
contains
entries
```

### `Body`

The v0 body is buffered. Construction and observation copy `Bytes`.

### `RequestTarget`

Origin-form and asterisk-form are supported. SP/CTL, DEL, URI fragments, and malformed percent
escapes are rejected. Percent escapes are validated here but decoded only at the component layer.

### `Request` / `Response`

`Request` contains protocol state only; route captures live in `RequestContext.params`.

Response helpers include:

```text
empty / ok / noContent
text / okText / bytes
redirect / temporaryRedirect / permanentRedirect
withStatus
withHeader / addingHeader / removingHeader
withBody / withoutBody
```

## URL/query utilities

The root facade exports:

```text
UrlDecodeError
encodePathComponent
decodePathComponent
decodeQueryComponent
decodeFormComponent
QueryParam
QueryParams
```

Ordinary query decoding preserves literal `+`. `decodeFormComponent` is the explicit
`application/x-www-form-urlencoded` operation that maps `+` to SP.

`QueryParams` preserves order and duplicates and provides `contains`, `first`, `all`, and `entries`.

## Endpoint layer

### `Extractor<T>`

```text
extract(RequestContext) -> Result<T, Rejection>
pure
map
flatMap
validate
zip
```

Standard extractors:

```text
request
rawPath / path / pathAs
query / queries / requiredQuery / queryAs / requiredQueryAs
header / headers / requiredHeader / headerAs / requiredHeaderAs
body / bodyLimited / nonEmptyBody / textBody / textBodyLimited
```

`path` decodes one captured path value. `rawPath` is deliberately available for protocol code that
requires the encoded spelling.

### `Responder<T>`

```text
response
rejection
empty(status)
text(status) / okText
bytes(status)
json / jsonWithStatus
option / optionNotFound
result
contramap
```

Responders remain explicit adapters; domain types need no HTTP-specific conformance.

### `Endpoint<I,O>`

```text
sync
async
syncResult
asyncResult
handler
```

The `*Result` forms accept expected `Rejection` outcomes without converting them into raised errors.
Only `handler` is erased for heterogeneous routing.

### `Handler`

Canonical runnable ABI:

```text
RequestContext -> Future<Response>
```

`mapResponse` adapts the resulting response without rebuilding an endpoint.

### `Middleware`

A middleware is `Handler -> Handler`.

```text
before
after
around
respond       # short-circuit
stack
```

`Application.with(a).with(b)` executes `a.before → b.before → handler → b.after → a.after`.

## Routing

Route grammar:

```text
/
/literal
/:parameter
/*rest
```

Duplicate slash and trailing slash forms are not normalized silently.

### `RouterBuilder`

```text
route / routeEndpoint
named / namedEndpoint
get / head / post / put / patch / delete / options
getEndpoint / postEndpoint / putEndpoint / patchEndpoint / deleteEndpoint
include
mount
build
```

`mount` accepts literal-only prefixes. Same-method structurally equivalent routes conflict. Route
names are unique within the composed router.

### `Router`

Routing is path-first, method-second. `HEAD` uses an explicit route or falls back to `GET`; `405`
contains only methods admitted by the selected structural path.

```text
routes
pathFor(name, params) -> Result<String, RouteGenerationError>
handle
handler
```

Reverse routing percent-encodes parameter values and preserves `/` separators in rest parameters.
An empty rest value generates the exact prefix path rather than an unmatched trailing slash.

## Application

```text
Application(handler)
Application.fromRouter(router)
with
withAll
withErrorHandler
handle(request) -> Future<Response>
```

Expected request failures should remain `Rejection`; raised/rejected unexpected failures terminate at
the configured application error boundary.

## Server

```text
ServerConfig
ServerStartError
ServerRuntimeError
ServerHandle
ServerDriver
NativeServerDriver
serve
```

`NativeServerDriver` fails with `TransportUnavailable` until the canonical networking backend exists.

## Testing

Under `http.testing`:

```text
RequestBuilder
  method/get/head/post/put/patch/delete/options
  withVersion
  withHeader / replacingHeader / removingHeader
  withBody / withTextBody
  build

TestClient
  request
  sendAsync / send
  get/head/delete/options
  post/put/patch
  postText/putText/patchText

MockServerHandle
MockServerDriver
RecordingMiddleware
```

## ATTR001 route metadata

`http.attributes` exports:

```text
@route(method, path)
@get(path)
@post(path)
@put(path)
@patch(path)
@delete(path)
@head(path)
@options(path)
```

These publish `RouteRegistration` metadata only. Automatic catalog consumption remains deferred to
ATTR001's finalized registration query surface; the explicit router stays authoritative.

## Deliberately deferred adapters

The foundation intentionally does not yet own JSON decoding, HTML form body parsing, multipart,
cookies, streaming bodies, TLS, WebSockets, HTTP/2, HTTP/3, compression, OpenAPI, or controller DI.
