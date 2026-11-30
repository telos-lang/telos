# BUILDWORK-P0.C1 — Conditional dispatch amendment

Status: architectural direction; specification and implementation pending.

## Why the plan needs an amendment

P0-01 requires exact-receiver runtime selection and agreement between typed and Dynamic sends. A condition proven for static `T` need not hold for every exact `S <: T`. The open covariance case in `docs/work/history/buildwork/ratified/route-sets.md` demonstrates this gap. The current `docs/spec/lang/objects/impl.md` selects conditional inherent behavior from static evidence. Carrying that evidence into lowering does not establish that an exact runtime guard holds.

## Advisory decision

A statically available conditional route contract `C` for receiver type `T` requires canonical evidence that, for every admissible exact receiver specialization `S <: T`, the effective selector in the relevant world is present and satisfies `C`. This covers accepted arguments, results, access, generic bounds and route coherence. A sufficient initial proof establishes uniform applicability of a contribution and contract-preserving co-applicable contributions and overrides. An unconditional or inherited fallback may establish coverage if the full contract holds throughout the domain; it does not change runtime selection.

The proof must cover admissible future specializations, not merely enumerate those currently loaded. Unknown is not proof: omit the uncertified conditional surface entry or reject a call that needs it with an actionable diagnostic. Exact or invariant domains and provably downward-closed conditions can be certified when the canonical semantic solver supports them. Conformance, associated-type equality, subtype predicates, trait/existential witnesses, negative positions and recursive or open hierarchies need sound treatment; unsupported cases remain unknown.

This is a deliberate source-compatibility narrowing from today's static-evidence rule, not a behavior-preserving refactor. It requires adoption in the owning current specifications and migration guidance before runtime rollout.

## Runtime and lifecycle obligations

- The semantic capability carries the uniform contract proof, canonical dependencies and a stable contract anchor. It does not force invocation of the static impl body.
- Runtime selection filters canonical guard recipes using the exact receiver and captured world, then applies ordinary route and override selection. Guard elision is valid only when it produces the same result. Typed and Dynamic calls on the same exact receiver, arguments and world select the same entry.
- `Option<Never>::None` can be inhabited, so `Option<Never>` participates in the universal obligation. A class-side receiver that is itself `Never` remains the separate COND-NEVER-CLASS case.
- A failed exact guard is an absent contribution; terminal miss occurs only if no effective fallback remains. A present entry without an admitting arm produces the specified route `TypeError`.
- Static and reflected viewer-relative surfaces expose the same certified contract for the same semantic/world snapshot. Exact effective-behavior queries report the actual guard result. Ground syntax alone does not make a covariant type exact.
- World publication preserves certificates relied upon by loaded code, including applicability dependencies, fallback coverage, access, overrides and result compatibility. Reject unknown or invalid compatibility unless affected code is recompiled. Portable artifacts and incremental invalidation preserve stable identities and proof dependencies; world-local IDs are not portable.

## Required amendment and gates

Before implementation, update the owning language and proposal specifications, reconcile `COND-PROVEN`, the covariance open question, conditional impl selection and surface reflection, and define the canonical certificate product and artifact/invalidation contracts. Specify a sound, terminating supported proof subset; the VM must not reproduce the source solver.

Focused tests must cover a `Shape`/`Circle` covariance counterexample, inhabited `Option<Never>`, true/false/unknown proofs, an exact or invariant successful case, uniform fallback and more-specific override selection, unknown conformance and associated constraints, typed/Dynamic agreement, surface reflection, artifact roundtrip and rejection of incompatible publication. These tests are pending.
