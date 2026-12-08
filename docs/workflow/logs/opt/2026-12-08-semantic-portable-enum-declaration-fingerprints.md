# 2026-12-08 — semantic portable EnumDeclaration fingerprints

ACQ-037 C replaced allocation-sensitive EnumDeclaration input/product hashing with a store-aware portable structural digest and closed audited semantic omissions including variant payload/constructor/case-environment/visibility authority.

The causal regression demonstrates legacy allocation-order instability, portable equality for equivalent independently allocated stores, and portable sensitivity to payload-type and visibility edits. Structural artifact compatibility passes, neighboring fingerprint tests 10/10 pass, debug build passes, and the selected Ecom cold/edit frontier remains 219/219 with 0 changed observations.

No release timing or provider-avoidance claim is made.

[Analysis](../../plans/archon-check-performance-qualification/analysis/portable-enum-declaration-fingerprints.md) · [Evidence](../../plans/archon-check-performance-qualification/evidence/acq-037c-20261208/)
