# Testing framework artifact authority

Testing registration keys are not authorized by a package name, module path,
claimed source hash, or public test catalog. The compiler admits a framework
project only when a trusted resolver binds its exact artifact digest to the
framework role, and the package and namespace match that role.

## Development toolchain

When compiling the canonical local `packages/hypothesis/src` root, the compiler
issues a receipt only after executable validation and complete container
assembly. No receipt is issued while importing a package or validating a cached
artifact. Core testing declarations live in the builtin Universe module
`universe.testing` and are authorized directly via `ProjectIdentity::Universe`.

Archon stores compiler-issued receipts under the selected toolchain directory:

```
.telos/testing-framework-receipts-v1/<universe digest>/<framework>/<artifact digest>
```

This is **trusted local toolchain state**, not a workspace cache or portable
section. It must have the same host access controls as the selected
`toolchain.toml` and executable binaries. It contains no private signing key.
The existence of a regular digest-named file means the toolchain's compiler
issued that receipt. A missing receipt for a canonical source framework
invalidates a legacy cache hit and causes a real compiler build.

## Source-free installations

A toolchain distributor can pin exact authenticated framework container digests
in its trusted `toolchain.toml`:

```toml
[testing-framework-artifacts]
hypothesis = ["<64 hexadecimal digits>"]
```

These are full artifact digests, not source hashes or package identity
fingerprints. Multiple generations may be pinned explicitly. The installer
must obtain digests from authenticated build outputs, not from arbitrary
dependency inputs. The loader need not read either framework's source tree.
The configuration is optional and creates no receipt files at load time.

Library embedders can use `LoadedUniverseArtifact::pin_testing_framework_artifact`
at their own trusted resolver boundary. In-process compiler builds also
retain exact receipts on their loaded Universe instance. Separate processes
need the same trusted receipt store or explicit pins.

The trust boundary is the caller's toolchain configuration and local host
permissions. This is not a general package signing or distribution protocol.
