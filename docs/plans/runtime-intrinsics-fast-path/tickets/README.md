# Runtime intrinsic fast-path ticket index

Tickets are implementation slices, not independent semantic authorities. Every ticket inherits [../DECISIONS.md](../DECISIONS.md), [../SEMANTIC-AUTHORITY.md](../SEMANTIC-AUTHORITY.md), and [../VERIFICATION.md](../VERIFICATION.md).

| ID | Work | Priority | Main exit |
|---|---|---:|---|
| RIF-001 | Runtime intrinsic identity, native metadata and semantic proof | P0 | one exact canonical numeric site publishes validated proof |
| RIF-002 | Executable site, bytecode and VM execution | P0 | one hit executes kernel without dispatch; miss preserves stack |
| RIF-003 | Numeric Int/Float fast paths | P0 | measured first Int win, then Float expansion |
| RIF-004 | Immediate Bool/Char/Option operations | P1 | tag/payload operations use shared intrinsic substrate |
| RIF-005 | Structural String/collection operations | P1 | native structural reads skip method/native activation |
| RIF-006 | Certified source-wrapper intrinsics | P1–P2 | one wrapper eliminated by durable semantic certificate |
| RIF-007 | Iterator/Hash/equality protocol kernels | P2 | repeated protocol dispatch removed under exact witness proof |
| RIF-008 | Artifact V33/V19 persistence/admission | P0 cross-cutting | source-free parity and hostile-row rejection |

Recommended implementation grouping:

```text
PR-A: RIF-001 metadata + proof
PR-B: RIF-002 site/VM + RIF-003 first Int kernel/compiler
PR-C: RIF-008 V33/V19 persistence
PR-D: measurements + Float expansion
```

Do not merge a long-lived source-only fast path without RIF-008.
