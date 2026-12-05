# Runtime intrinsic fast-path ticket index

| ID | Title | Priority | Depends on |
|---|---|---:|---|
| RIF-001 | Runtime intrinsic identity and semantic proof | P0 | current semantic/native metadata |
| RIF-002 | Bytecode and VM execution seam | P0 | RIF-001 |
| RIF-003 | Numeric Int/Float fast paths | P0 | RTO-001, RIF-001, RIF-002 |
| RIF-004 | Immediate-value fast paths | P1 | RIF-002 |
| RIF-005 | Structural stdlib fast paths | P1 | RIF-002 |
| RIF-006 | Source-wrapper intrinsic certification | P1–P2 | RIF-001, RIF-005 |
| RIF-007 | Protocol kernel specialization | P2 | RTO-004, RIF-001 |
| RIF-008 | Artifact validation and source-free parity | P0 cross-cutting | RIF-001, RIF-002 |

Every ticket preserves generic semantics as fallback and must satisfy [../VERIFICATION.md](../VERIFICATION.md).
