# ACQ-033 — Prior body acquisition boundary and exact prefix reuse

[Analysis](../../plans/archon-check-performance-qualification/analysis/prior-body-value-acquisition-and-exact-prefix-reuse.md) · [Evidence](../../plans/archon-check-performance-qualification/evidence/acq-033-20261208/).

Source audit establishes incomplete imported checker values and missing original body evidence. Retain authenticated dependency-only registry for exact prior reuse; remove duplicate admission without changing currentness or persistence policy. 8/8 plan parity and debug build. Ecom edited detailed debug build: 19.845 -> 18.460 s, 6 -> 5 admission sets, 15 -> 12 decodes, 329 body recomputes unchanged. Cold +2.98%; framework object digests differ already on cold arms; no release-qualified speedup or whole closure parity. T0095 remains open.
