# First-wave shadow migration manifest

These artifacts mirror the proposed Telosdoc migration while keeping all work inside `docs/workflow/plans/documentation/telosdoc/`.

## Summary

| Wave | Shadow source files | Patch lines | Non-comment diff lines | Character |
| --- | ---: | ---: | ---: | --- |
| A | 10 | 838 | 11 | Telosdoc + confirmed foundation source corrections |
| B | 9 | 870 | 6 | Telosdoc + typed Bool branch signatures |
| C | 13 | 768 | 14 | Telosdoc + confirmed dispatch precision corrections |
| D | 11 | 501 | 0 | Documentation-only |
| E | 4 | 253 | 0 | Documentation-only |

**Combined wave patch lines:** 3230 before wave separators.

## Promotion order

1. **Wave A:** implement canonical `Any`, `identityHash`, and `Behavior.superclass` prerequisites, then transfer the foundation docs.
2. **Wave B:** implement/verify typed Bool branch helpers, then transfer everyday semantic docs.
3. **Wave C:** implement intrinsic-trait, Family, interception, and SelectorPattern prerequisites, then transfer dispatch/reflection docs.
4. **Wave D:** documentation-only products/collections transfer.
5. **Wave E:** documentation-only concurrency transfer.

## Audited non-comment changes

### Wave A

- `Object.hash -> Object.identityHash`.
- `Behavior.superclass: Option<Class> -> Option<Behavior>`.
- remove duplicate `intrinsic type Any` and its export.
- `Boundary` expands from one-line to block form solely for documentation.

### Wave B

- typed zero-argument Bool branch callable signatures with one-arm `Option<R>` lifting.

### Wave C

- `MappedArmOf.Source` uses declared-arm provenance `ArmOf<S>`.
- Invocation/Transformation preserve `Site::Sel` in selector/message projections.
- Family `selector` / `pattern` return optional values matching runtime exact-vs-pattern behavior.

### Waves D and E

- No non-comment source changes.

## Deliberately separate / unstaged

- broad conditional/inherent `Hash` cleanup;
- production implementation of missing SelectorPattern helpers until Wave C prerequisite work;
- intrinsic-trait parser/semantic implementation until Wave C prerequisite work;
- List mutation-visibility policy;
- Future direct-settlement / FutureSubscription ownership policy;
- lifecycle metadata implementation and any actual release provenance population.

## Production entry point

Start with `../../implementation/README.md` and `../../implementation/promotion-validation.md`, not by applying `all-waves.patch` blindly.

## Safety boundary

These are plan-local review artifacts. Their creation does not modify production Universe, compiler/runtime, specification, or generated source files.
