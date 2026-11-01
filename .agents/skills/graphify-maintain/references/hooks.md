# graphify reference: commit hook and agent instruction integration

Load this when the user asks to install the post-commit hook or wire Graphify into an agent instruction file such as AGENTS.md, GEMINI.md, or CLAUDE.md.

## For git commit hook

Install a post-commit hook that auto-rebuilds the graph after every commit. No background process needed - triggers once per commit, works with any editor.

```bash
graphify hook install    # install
graphify hook uninstall  # remove
graphify hook status     # check
```

After every `git commit`, the hook detects which code files changed (via `git diff HEAD~1`), re-runs AST extraction on those files, and rebuilds `graph.json` and `GRAPH_REPORT.md`. Doc/image changes are ignored by the hook - run `/graphify-maintain --update` manually for those.

If a post-commit hook already exists, graphify appends to it rather than replacing it.

---

## For native instruction-file integration

The built-in installer adds a generic graph query and post-edit rebuild rule:

```bash
graphify claude install
```

This writes a `## graphify` section to the local `CLAUDE.md`. For a project that separates fast navigation from graph maintenance, do not install that section unchanged. Point navigation questions to the lightweight `graphify` skill and builds, updates, and exports to `graphify-maintain`; avoid requiring a graph update after every code edit.

Telos keeps the routing in `AGENTS.md`, `CLAUDE.md`, and `GEMINI.md`: navigation points to `graphify`, while builds and other maintenance point to `graphify-maintain`. Do not run `graphify claude install` here; its automatic post-edit rebuild rule conflicts with this setup.

```bash
graphify claude uninstall  # remove the section
```
