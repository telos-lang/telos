# ATTR001.C1.P4.2 — Registration catalog

Status `COMPLETE`, completion `IMPLEMENTED`, verification `FOCUSED_TESTED`.

The catalog is visible after its module initializes successfully. The VM
borrows the committed entries by module identity. Telos callers query a
`Module` value with `attributeRegistrations<K, M>()`, backed by that same
catalog. The query checks both runtime payload types and exposes each target
as a declaration reference, selector, dispatch side, and source arm number.
The native descriptor carries no invocation capability. Duplicate entries
stay in publication order so frameworks can apply their own equality and
duplicate policy.

The focused source integration test passed with
`TELOS_UNIVERSE_ARTIFACT_STRICT=1`. It verifies a generic owner's registrations
from an importing module, typed filtering, visibility during initialization,
the failed initializer path, duplicate preservation, and retention after GC.
The generated native surface check passed. Registration artifact round trips
and release certification belong to P7 and P8.
