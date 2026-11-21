# Static verification

The package was audited and completed in an isolated local Git worktree. Per the requested
verification policy, no Telos compiler/runtime tests were executed; evidence is static reasoning and
structural analysis only.

## Structural checks

The final pass verifies:

- every `expose .child` resolves to a source module;
- every relative and `from http...` import resolves to a package module;
- imported package symbols are exported by their target module;
- Telos delimiters are structurally balanced by a string/comment-aware scanner;
- the root facade has no duplicate exports;
- model/url/endpoint/routing dependencies do not point upward through the layer DAG;
- deferred native/wire seams visibly fail closed;
- every Archon test/example entry resolves to source;
- documentation inventory matches the packaged file tree;
- no stale documentation still claims percent/query decoding is unavailable.

## Static semantic reasoning

### Protocol and URL values

- HTTP extension methods retain exact case;
- method tokens reject non-token bytes;
- request targets reject SP/CTL/DEL, fragments, and malformed percent escapes;
- request-target validation does not decode, preserving the single-decode boundary;
- ordinary query decoding preserves literal `+`;
- form decoding maps `+` only through `decodeFormComponent`;
- query parsing preserves duplicate parameters;
- header values reject forbidden control bytes;
- bodies copy `Bytes` on construction and observation.

### Routing

- route conflicts are structural for the same method;
- route names are unique within composed routers;
- literal > parameter > rest precedence is encoded by trie traversal;
- exact end wins before an empty trailing rest;
- path selection precedes method selection;
- `405 Allow` is derived from the selected structural path node only;
- `HEAD` uses an explicit route or falls back to `GET` with body suppression;
- reverse routing percent-encodes path parameters;
- empty rest reverse routing agrees with exact trie semantics;
- `mount` admits literal prefixes only.

### Endpoint/application

- typed endpoints erase only after extractor/action/responder agreement;
- extractor and expected domain failure use `Rejection`, not raised errors;
- duplicate header/query values have explicit extractor surfaces;
- endpoint-local body limits map to `PayloadTooLarge`;
- middleware source order is preserved;
- both synchronous throws and rejected futures terminate at the application error boundary.

### Server/testing

- server configuration validates address, port, and request-body budget;
- one `MockServerDriver` cannot start a second active server;
- explicit close is idempotent;
- mock delivery is rejected before start and after close;
- the mock backend enforces `maxRequestBytes`;
- a closed mock driver may start a fresh server handle.

## Deliberately deferred implementation

Only genuinely separate protocol/runtime work remains unavailable:

```text
real std.net listener/stream integration
HTTP/1.x request decoding
HTTP/1.x response encoding
per-connection wire lifecycle
HTML form body parsing
multipart/cookies/streaming bodies
ATTR001 catalog consumption
```

Each unavailable transport/wire entry point fails explicitly. The package does not claim TCP or
HTTP/1.1 wire conformance yet.

## Verification not claimed

No Archon/telos-core compile or runtime result is claimed. Future compiler feedback should be treated
as a mechanical syntax/API integration pass unless it exposes an architectural mismatch.

## Final measured static pass

The final source-tree analyzer reported:

```text
package_modules = 54
package_telos   = 54
all_telos       = 65   # package + tests + examples
root_exports    = 42
http_imports    = 130
packaged_files  = 74
result          = STATIC_ACCEPTANCE_OK
```

The analyzer resolved module/symbol imports, checked `expose` targets, enforced the intended layer
DAG, scanned delimiters outside strings/comments, checked manifest entrypoints, compared the exact
inventory, verified fail-closed transport markers, and rejected stale URL-decoding deferral text.
