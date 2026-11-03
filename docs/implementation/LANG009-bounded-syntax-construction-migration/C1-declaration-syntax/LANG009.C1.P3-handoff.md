# LANG009.C1.P3 handoff

## Current state

Maintained source declarations have been migrated. The implementation is
unverified because no tests or builds were run. Source call sites were
deliberately preserved for Gate B.

## Migration boundary

- Keep ordinary class-side methods named `new` unchanged.
- Migrate only construction call sites whose selected semantic callable is a
  canonical construction product.
- Leave archived `packages/hypothesis/archive/**` and historical type-design
  documents outside the maintained `.telos` census.
- Preserve comments that mention old syntax when they are historical notes.

## Next work

Retire `BuiltinAttr::{Class, Constructor, Construct}` and their compiler
expanders. Keep exact legacy spellings only long enough to issue targeted
migration diagnostics. Then close remaining tooling presentation and Gate A
census work before starting the Gate B selector migration.
