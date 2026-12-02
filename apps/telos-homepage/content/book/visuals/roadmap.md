# Visual infrastructure roadmap

| Phase | Status and deliverable |
|---|---|
| VIS-01 | Initial implementation: taxonomy, visual semantics, authoring policy |
| VIS-02 | Initial implementation: hierarchy, organization map, anatomy, composition and matrix |
| VIS-03 | Initial implementation: typed pipeline, ranked relationship graph, parallel hierarchy; type lattice and structural lanes implemented |
| VIS-04 | Route matrix, sequence views and interactive state exploration implemented; authority and dispatch exploration implemented |
| VIS-05 | Initial deterministic static SVG renderer and validator; broader layout tests and CI integration outstanding |
| VIS-06 | Implemented: nineteen native site views, expandable diagram frame, model/source links, collapsible hierarchy branches, direct-neighbor graph focus, provenance tracing and responsive theme-aware rendering; shared viewport, source selection, relation filtering and obstacle-aware orthogonal routing implemented for relation graphs, lattices, state topology and storage graphs |
| VIS-07 | Partial: exact API bundle projection and source-line freshness implemented; lexical source declaration projection and source-context inspection implemented; compiler-produced relationship/evidence models and live Archon extraction outstanding |

Do not introduce a frontend dependency to author Markdown. Maintain portable SVG and a textual fallback even after an interactive site exists. The first renderer intentionally has bounded layout primitives rather than general graph routing. Extend only when a real chapter requires the capability.

Future work: global edge-crossing minimization, precise zoom-dependent label placement; precise font measurement and visual regression snapshots; advanced responsive graph routing; diagram source hash/semantic evidence; chapter catalogue navigation generated from verified IDs; CI checks after the documentation workflow is agreed.

The website and portable relation/storage renderers now route through free space with card clearance. Routing is deterministic and uses a bend/congestion cost; it does not guarantee a crossing-free drawing. In crowded layouts, a label may be omitted from the canvas and retained in the relationship inventory. Native state topology uses the same router for loops and backward transitions; the portable state-machine renderer now also preserves the directed topology, with a complete transition inventory of guards and effects.

Catalogue discovery, exact-provenance related navigation, compact/filterable declaration sections and client-side source SVG export are implemented. Compiler-owned declaration identities, automatic resolved relationships and screenshot-baseline comparison remain outstanding.

Shared graph geometry, spline smoothing, relationship presentation, directed traversal and type-expression primitives now support Atlas and documentation views. Explicit Atlas associations support reverse navigation into the diagram catalogue. ELK placement and manual Atlas drag routing remain distinct from fixed-rank chapter routing; compiler-owned graph generation remains outstanding.
