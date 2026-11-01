---
name: graphify
description: "Navigate the existing Telos code graph quickly to find relevant files and relationships."
---

# Fast repository navigation

Use the existing graph at graphify-out/graph.json to locate code and relationships.

- Ask one focused question using an exact symbol, file, or relation: `graphify query "What calls SemanticDb?" --budget 800`.
- Use `graphify path "A" "B"` to connect two concepts or `graphify explain "Symbol"` to inspect its neighbors.
- Treat graph results as pointers. Open the current source and confirm every relevant claim; inferred edges are leads, not evidence.
- For language rules and repository workflow, follow AGENTS.md and the effective specifications under docs/specs/.
- Do not rebuild during navigation. For graph builds, updates, exports, or troubleshooting, use `.agents/skills/graphify-maintain/SKILL.md`.
