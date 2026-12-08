# ACQ-037 A — Portable data declaration fingerprints

[Analysis](../../plans/archon-check-performance-qualification/analysis/portable-data-declaration-fingerprints.md) · [Evidence](../../plans/archon-check-performance-qualification/evidence/acq-037a-20261208/).

Existing raw-slot fingerprint algorithm produces false-red across independent stores and false-green for distinct type meanings in identical slots. PortableIdentity shared by all native/import consumers; focused and adjacent 30/30 pass. Real Ecom 6 changed observed DataDeclaration fingerprints -> 0, 219/219 stable/current edges, V2/receipt/body parity 6/6. No actual provider avoidance or speed qualification. No release run.
