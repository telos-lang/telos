# LANG009.C1.P3 walkthrough

## Result

Maintained declaration source has been migrated to the accepted Gate A syntax.
Class-side declarations use `Self.` heads. Explicit construction declarations
use `init Self(...)` or `init Self.name(...)`. Existing invocation sites and
ordinary `new` methods were preserved for Gate B.

The migration covered canonical Universe sources, UUID/NanoID, SheetCalc,
assigned package trees, examples, parser/manual fixtures, and the current
conventions summary in the SlotMap README. Agents reported no ambiguous source
declarations. No exact `@construct` declarations were found in Universe.

## Verification

- No tests or builds were run.
- The migration was reviewed through scoped source searches and diffs.
- Classification: `IMPLEMENTED` + `UNVERIFIED`.

## Deferred

Historical type-design documents and `packages/hypothesis/archive/**` retain
their old examples. The source census must state these exclusions. Construction
call sites, including `Type.new(...)` and `super.new(...)`, remain unchanged for
Gate B.
