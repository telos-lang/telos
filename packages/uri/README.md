# uri

Strict, deterministic URI syntax, relative references, validated locator profiles
and RFC 8141 URN syntax. The package performs no I/O or DNS resolution.

Most public types and module functions are available from the package root:

```telos
import uri
from uri import URI, URL, URN, URIReference, Query, Parameter, parameters(_)

let endpoint = uri.url("https://api.example.com/v1")
let name = uri.urn("urn:isbn:9780131103627")
let target = endpoint.resolveURL(uri.reference("../assets/logo.svg"))
let query = parameters([Parameter("tag", Some("compiler")), Parameter("tag", Some("runtime"))])
let filtered = endpoint.withQuery(query.toQuery)
```

Use `URI.parse`, `URL.parse`, `URN.parse` or `URIReference.parse` for
recoverable errors; the root `uri(_)`, `url(_)`, `urn(_)` and `reference(_)`
factories raise on invalid input and declare a const-call contract. The root also
reexports the exact parsing and conversion selectors, structural syntax types,
encoding functions, query operations and HTTP-specific functions. The
`ResourceIdentifier` trait is the shared interface for absolute identifiers.

## Contracts

- `URI` validates generic syntax and supports unknown schemes. It does not
  establish a scheme-specific identifier's semantic validity.
- `URL` independently owns its validated scheme, optional authority, path, query
  and fragment. It does not contain a URI; conversion to URI is structural.
  Parsing and resolution share the URI grammar, and component types are shared.
  URL supports conservative HTTP, HTTPS, WS, WSS and file profiles. Network
  profiles require an authority, nonempty host and numeric transport port if
  present; they reject userinfo, percent-encoded hosts and ambiguous legacy
  numeric host spellings. WebSocket fragments and file queries are rejected.
  File URLs require a slash-prefixed path and no credentials or port.
  Additional schemes need explicit profiles.
- `URN` validates the assigned-name and optional-component syntax, not
  registration/assignment of a name or namespace-specific NSS requirements.
  Full value equality includes optional components; `isEquivalentTo` compares
  canonical assigned names only.
- All generic components preserve absent versus present-empty values. A generic
  port preserves decimal spelling; transport interpretation is explicitly
  checked. Host names and schemes are ASCII-lowercased; percent hex digits are
  uppercased. IPv6 spellings are preserved except hexadecimal case. IPvFuture
  payload case is preserved. Parsing does not remove dot segments.
- Reference resolution uses RFC-style path merging, query inheritance and dot
  removal; known opaque-policy schemes (urn, mailto, data, tel, sms, tag) reject
  relative resolution. Absolute references using those schemes retain their
  spelling without path rewriting; other schemes use RFC 3986 path merging
  even if the path is rootless. Use resolveGenericReference or URI.resolveGeneric
  for explicitly scheme-independent resolution. A normalized path that would introduce an authority fails.
- `Path.segments` returns a fresh list of encoded segments; the leading slash,
  interior repeated separators and trailing slash produce empty entries. An
  empty path produces no entries. Appending resource text rejects literal dot
  segments at the URL boundary.
- Generic query syntax is opaque. Parameter interpretation is explicitly
  ordered, preserving duplicates and missing versus empty values. Empty query
  means zero entries; a singleton empty valueless parameter has the same
  serialization. Form encoding is explicit and differs in its treatment of +.
- HTTP origin comparison uses the canonical scheme, numeric effective port and
  host key; IPv6 keys compare numeric groups. It is not a browser/WHATWG
  origin implementation or a network authorization policy. DNS, IDNA,
  filesystem conversion, IRI processing and retrieval security are separate.

## Executable documentation and measurement

Examples and benchmarks are nullary module functions annotated with testkit's
`@example` and `@bench`. No additional manifest targets or guest timing loops
are required. The production dependency on testkit is intentional because
attributes are elaborated in production source modules.

```sh
cd packages/uri
archon test --kind test
archon test --lib --kind example
archon test --catalog --kind bench
archon bench --lib
archon bench --filter parseURI
```

The regression tests include root selector imports, const factories, generic
versus specialized validation, URI/URN round trips, reference resolution,
IPv6, percent codecs, ordered parameters and origin comparison. Benchmarks
include parsing at 64, 256, 1024 and 4096 bytes, UTF-8 encoding, decoding,
authority parsing, URN/URL parsing and resolution with preconstructed operands.

The former standalone url package has been removed. Import URL and URL-related
functions from uri. Use URI for generic schemes and URL for supported locator
profiles. There is no compatibility package or duplicate parser.

## Checked component constructors

The package root also provides checked literal constructors:
`scheme`, `host`, `port`, `authority`, `path`, `segment`, `query`,
`fragment`, `userInfo`, `namespace` and `name`. These accept encoded syntax,
not unescaped application text. Use the corresponding `Type.parse` for
recoverable errors and `PathSegment.fromText` or `percentEncode` for raw text.
`relativeReference` explicitly rejects absolute input. Component mutation
preserves structural invariants, including authority/path compatibility.

The root also exports the exact `call(_)` selector as an alias of `uri(_)`.
The ordinary `uri.uri(...)` and selective `uri(...)` forms remain available.
Direct imported-module invocation and tagged string syntax depend on the
compiler's callable/literal dispatch support and need separate verification.

## Constructing and modifying locators

```telos
from uri import URL, Scheme, host(_), path(_), url(_:host:path:)

const endpoint = url(Scheme.https, host: host("api.example.com"), path: path("/v1"))
let alternate = endpoint.withPort(number: 8443)
let resource = endpoint.appendingPathSegment("a/b")
let filtered = endpoint.withEncodedQuery("page=2&tag=compiler")
```

For fully specified construction use
`URL.of(scheme, authority: Option<Authority>, path: Path, query: Option<Query>, fragment: Option<Fragment>)`.
It validates both structural compatibility and scheme policy. The typed and
encoded replacement methods use the same validation boundary. Direct getters
include encodedScheme, encodedAuthority, encodedHost, encodedPort,
encodedPath, encodedQuery, encodedFragment and transportPort. encodedHost
includes brackets for literal addresses so it round-trips with withEncodedHost;
hostText omits those brackets. The last one
returns only an explicitly specified numeric port, not the scheme default.
Use the HTTP module's effectivePort for HTTP defaults. Query interpretation is
opt-in via the parameters getter and withParameters; URI syntax is not a map.
