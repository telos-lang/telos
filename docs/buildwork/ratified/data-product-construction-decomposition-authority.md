# Former data construction, decomposition and authority proposal

Status: **retired; historical redirect**, 2026-11-30.

Current owners: [construction](../../spec/lang/product/construction.md),
[components](../../spec/lang/product/components.md), [initialization](../../spec/lang/product/initialization.md),
[decomposition and reflection](../../spec/lang/product/decomposition-and-reflection.md),
[reflection authority](../../spec/lang/reflection/authority.md) and
[structural reflection](../../spec/lang/reflection/structural.md).

Superseded rules include visibility-dependent constructor input admission,
a single defaulted suffix across all ordered components, prohibiting every
partial-self getter, and rest-free exactness over inaccessible state. The
current rules separate constructor authority from projection, use parameter
lanes, allow definitely initialized synthesized final getter projections,
and define pattern completeness relative to the viewer's projectable surface.

Git history preserves the original proposal. Do not implement from it.
