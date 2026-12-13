# Two module failures prevent the first hint in Measure and Ecom

13 December 2026 · Compiler optimization · IDE package publication
· Architecture review requested before changing module ownership or linking

## Where the editor stops

The release server received didOpen but published no matching snapshot
within the pilot window. Both errors predate this patch. Neither supplies
a body-edit timing. The server used Local mode. The same errors occurred
with the workspace rooted at the package and at its source directory.

| Workspace | Initial probe | Narrower workspace |
|---|---|---|
| Measure | [package](evidence/measure-pilot.json) | [src](evidence/measure-src-pilot.json) |
| Ecom | [package](evidence/ecom-pilot.json) | [src](evidence/ecom-src-pilot.json) |

The first scan reported the following error.

```text
workspace scan semantic publication failed: Semantic(Failed("linked module prerequisite is missing for semantic source ModuleId { project: Universe, path: any }"))
```

A later Measure batch reported a second error.

```text
module mutation application failed: Semantic(Failed("failed to build unlinked interface: ExposeOutsidePackage(CopyRange { start: 598, end: 611 })"))
```

The Ecom logs also include the range 442 to 454. An isolated copy of
[Rational](evidence/rational-pilot.json), a single
[diagnostic import](evidence/import-pilot.json) and a
[Semver package](evidence/semver-pilot.json) all reached the requested
binding. The order and contents of the discovery batches matter.

## Independent reproductions

The [driver](module_probe.rs) uses the public WorkspaceModuleSession API.
Each argument represents one disk batch. It reports source identity, kind,
blocked status and linked membership before any semantic or LSP work.
It asks the module session to parse the file. The server normally supplies
a recovered program. The driver prints only the first 380 characters of
each selected diagnostic. Run [the script](reproduce-modules.sh) from the
checkout with the rlib recorded in [the input inventory](evidence/module-inputs.txt).
Replaying it reproduced all three saved traces byte for byte.

1. Start with a package marker and a single file containing
   `import universe.math as math`. The [minimal trace](evidence/module-minimal.txt)
   has 74 sources and 51 blocked modules. A RuntimeCycle diagnostic names
   Universe.any. The source exists but has no linked row. The
   [full Measure source batch](evidence/module-measure.txt) has 112 sources,
   52 blocked modules and the same cycle.
2. Start a fresh session. First submit a file containing
   `from universe.diagnostic import ArgumentError`. Submit the empty
   package marker in a second batch. Four sources become eight. One URI
   now identifies both the linked Universe package and a blocked
   synthetic module. The synthetic copy rejects the package exposure.
   [Rational followed by its marker](evidence/module-rational.txt)
   reproduces the same error without a math import.

## Ownership and link decisions

The tolerant component linker orders modules for runtime initialization, blocks the cycle and its dependents, and omits blocked rows.
The semantic session expects a linked prerequisite when it visits the
corresponding source shard. Which authority should provide semantic
interfaces for cycle participants in a source-backed editor session?
The existing semantic linker and the canonical baseline have different
responsibilities. Review their treatment of live overlays before choosing
one. Keep the runtime cycle diagnostic and executable checks intact.

### Virtual source identity

A filesystem marker triggers
`WorkspaceModuleSession::derive_reclassification`. It applies path
ownership to every collected source. A builtin's display path comes from
its virtual URI. Reclassifying that URI as a file loses the package kind.
Should a matching provider-owned URI retain its existing ID and kind
through filesystem marker changes? Confirm the behavior for real
filesystem overlays of Universe modules and provider overrides as well.

The two reproductions rule out notification timing and an erroneous
expression in the edited method as necessary causes. They establish
failure mechanisms in Measure. They do not identify every Ecom dependency
or prove that removing either error alone restores a full publication.

## Scope and next checks

No changes to the linker, source identity, semantic authority or handling
of blocked modules were made here. These choices cross the module and
semantic contracts. Suppressing a missing prerequisite could publish
incorrect facts. Replacing the linker wholesale could lose diagnostics.

After the ownership decision, convert the two cases into permanent module
tests. Check both batch orders, marker removal and re-addition, and a
real file changing ownership. Compare module IDs, interfaces, blocked
rows, diagnostics and aliases with fresh sessions. Exercise a real user
runtime cycle as a negative control. Then require the release LSP to
publish the exact open source and alternating binding types in both
packages. Only then include those rows in a latency table.
