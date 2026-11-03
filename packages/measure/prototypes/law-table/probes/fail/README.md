# Resolver failure probes

Each directory is an isolated Archon package importing the law-table prototype.

| Fixture | Expected status | Basis |
| --- | --- | --- |
| `missing-law` | Compile-fail | No standard row or fallback; the resolver raises for the missing product. |
| `dual-orientation` | Compile-fail | Both `ProductLaw` orientations are present; the resolver raises for ambiguity. |
| `invalid-fallback-dimension` | Expected compile-pass | Known gap: fallback outputs are not dimension-validated by the current resolver. |

These statuses are source-based expectations only. The fixtures have not been
run with the compiler, and the exact diagnostics are unknown.
