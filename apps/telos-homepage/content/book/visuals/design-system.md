# Visual semantics and accessibility

Status: initial conventions for developer documentation.

## Relation grammar

| Relation | Label | Direction | Treatment |
|---|---|---|---|
| Nominal superclass | is | Child to parent | Solid blue arrow |
| Class-of | class-of | Value/class object to exact class | Dashed purple arrow |
| Trait conformance | \|= | Subject to trait | Dashed purple arrow, explicit label |
| Subtyping | <: | Subtype to supertype | Dotted green arrow |
| Type equality | == | Symmetric fact | Labeled unarrowed connection |
| Forwarding | forward | Delegator to recipient | Dashed ochre arrow |
| Dependency | requires | Consumer to dependency | Dashed gray arrow |
| Invocation | call | Caller to callee | Solid gray arrow |

A hierarchy tree is an exception to the child-to-parent arrow convention: it is a top-down outline with unarrowed branches explicitly labeled parent-to-child. A parallel hierarchy uses vertical child-to-parent arrows and horizontal class-of arrows. Neither structural containment nor conceptual grouping implies a subtype relationship.

## Node and region semantics

Semantic nodes carry explicit kind labels. Blue class nodes identify class declarations; green data or value nodes distinguish transparent data from the broader value category through text; purple identifies traits and metaclass nodes by distinct kind labels; cyan identifies protocols or structural shapes by kind label; ochre identifies callable behavior; gray is neutral or static. Color is redundant, never the sole carrier of meaning.

A node's kind describes its semantic role in this diagram, not every classification it satisfies. Editorial category boxes use neutral styling rather than pretending to be language types. A composition result lists each member's origin explicitly; its provenance groups do not imply nesting. Anatomy compartments distinguish structural state, derived behavior, construction, and external obligations.

Matrix cell states are textual and visual: selected, conditional, rejected, neutral. Their exact domain meaning must be explained in the figure description. Do not equate a selected route with a successful test.

## Readability

- Prefer a bird's-eye overview before detailed exposition. Use stable names matching actual source.
- Use one primary relationship per edge. Label edge direction, group boundaries and omitted nodes.
- Explain whether a view is exhaustive, selected, illustrative or conditional. Avoid semantic claims based on colors or placement.
- Supply meaningful image alt text and a prose summary. The generated SVG has a title, description and visible explanatory caption.
- Portable SVG exports use an opaque light background for predictable contrast in external Markdown. Native website components use the site theme tokens and explicit semantic labels, with independently scrollable wide layouts and an expanded view.
- Avoid overlarge graphs and long node labels; split views instead of shrinking text until unreadable.
- Draw nominal hierarchy and metaclass correspondence separately from structural subtyping, unless mixed relations are the very subject of the explanation.
- Treat generated public API diagrams as visibility-filtered products; never assume reflective metadata grants authority to disclose or activate members.

## Evidence

Model scope labels distinguish specification, source-backed, illustrative and editorial diagrams. Specification/source-backed labels describe provenance, not compiler verification. The renderer validates structural consistency only. A human semantic review remains necessary. Keep source paths in the model; update models and outputs together when source changes.
