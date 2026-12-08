# Source audit protocol

Use pinned upstream source and live Telos source. Start from pass registration or public entry points; follow analysis producers, transfer functions, rewrites, consumers and runtime paths. Inspect declarations, call sites, tests, error paths, feature flags, build configuration and relevant history. Capture exact paths, symbols and revision-bound line ranges.

Record complete relevant type/interface definitions and cohesive code excerpts when permitted; include language, provenance, license/notice and whether verbatim or adapted. For each excerpt explain inputs, invariants, control flow, outputs and why it matters. Document object layout, allocation and ownership, complexity, pass order, invalidation and fallbacks. Build source→IR→lowering→runtime walkthroughs. Do not equate documentation or names with implemented behavior.

For Telos, identify source-confirmed owners, existing mechanisms and gaps; never invent APIs or assume an existing ticket is implemented. Use templates/source-audit.md.
