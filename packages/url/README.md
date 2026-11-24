# url (compatibility)
The historic generic URL and URLReference interface is retained for source
compatibility. New code should depend on the uri package and choose URI for
generic syntax or URL for supported locator profiles.

Parsing and path component validation delegate to uri. The compatibility
projection retains numeric Int ports, the historical dotted-numeric host
rejection, rootless resolution policy and lowercase IPvFuture rendering.
Malformed-input diagnostic precedence can differ because the canonical parser
validates before the compatibility projection. No dependency on the legacy
package exists in uri.

Run the existing regression tests with archon test in packages/url.
