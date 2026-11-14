# P19 — Native, dynamic, reflective, and artifact trust boundaries

**Status:** NOT RUN. A bounded Python checked/trusted dynamic-result boundary model is authored in `model/dynamic_boundary.py`; the production boundary audit and targeted integration tests remain required.

## Claim boundary

The core theorem assumes checked bodies and faithful runtime types. Native functions, dynamic messages, FFI, unchecked artifacts, and reflective mutation can violate those premises. The research claim must name which components are trusted and where a dynamic result is checked before entering typed code.

## Current model artifact

The Python model now defines explicit dynamic-result boundary kinds for native
code, reflective invocation, proxy forwarding, dynamic messages, foreign
callbacks, and serialized executables. A `CHECKED` boundary accepts only when
the runtime result tag is a known subtype of the promised type and otherwise
prevents typed code from resuming. A `TRUSTED` boundary is represented by the
separate `TRUSTED_UNCHECKED` verdict with `theorem_covered=False`; it is not
reported as a successful dynamic check.

`trust_boundary_record` produces a machine-readable distinction between
checked facts, unchecked assumptions, and failure mode. The authored controls
in `model/test_dynamic_boundary.py` cover a valid DogText-as-Text result,
Socket-as-Text rejection, an unknown/forged runtime tag, and a trusted native
boundary. None has been executed in this continuation.

The model still assumes runtime type tags truthfully describe values. It does
not authenticate artifacts, prove native implementation semantics, validate an
FFI ABI, or enumerate the actual production entry paths; those remain the P19
repository/runtime audit.

## Audit and discriminating cases

Enumerate every route to installing behavior or returning a value to a typed caller. Start from canonical loader and mutation APIs, not only source syntax. Check whether native registration, debug hooks, reflective APIs, module initialization, and internal bootstrap paths can bypass staging. A bootstrap exception requires a closed pre-execution boundary, not an undocumented live bypass.

For each untyped result boundary, inject a defined test value `Socket` where `Description` is promised. This is a controlled language-level mismatch, not arbitrary memory corruption. Cover native primitives, dNU handlers, proxy forwarding, `Message<A,R>.sendTo`, exact reflective invocation, foreign callbacks, and serialized bytecode. Require the specified dynamic type error before the incompatible value is stored or consumed as `Description`, unless the boundary is explicitly trusted and excluded from the guarantee.

Inspect how exact descriptor and certificate identities are authenticated/validated. Hash equality is not semantic proof, and checksum integrity is not provenance. If compiler-produced artifacts are trusted, state that trust explicitly; if untrusted artifacts are admitted, require an executable verifier that connects instructions to their declared contract.

## Controls

A correctly typed native return must succeed. An intentional wrong-result fixture must fail at the boundary under test, not later through an unrelated method miss. A direct call bypassing the boundary must be unavailable to ordinary code or identified as an unsafe feature outside the theorem. Source typing alone is not a negative control for a dynamic path.

## Acceptance and evidence

Produce a trust-boundary table: entry, authority, checked facts, unchecked assumptions, failure mode, and responsible test. Save return-site trace, exact value tags, rejection diagnostics, and whether typed code resumed. PASS is scoped to checked boundaries; trusted native semantics remain assumptions. P11 owns compiler completeness, P12 artifact transport, and P18 staged installation. Do not extend “type-safe live evolution” to paths whose trust assumptions were never examined.
