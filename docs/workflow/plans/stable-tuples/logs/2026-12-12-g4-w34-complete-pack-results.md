# G4 W3.4 — complete-pack dependent topology and paired inference

Base 2419e4ca6, feat/const-data. Existing uncommitted W3.3 and unrelated planning changes preserved. No stage/commit/push/reset.

## Implementation

- \`core_surface/tuple_calls.rs\`: extend the exact-key literal receiver profile to a TupleFromPacks formed from both canonical lanes of one complete-pack parameter. Reuse the existing V64 mandatory symbolic result obligation and executable canonical-root descriptor. Independent admission census uses the same receiver profile; no wire/schema change. Arbitrary lane expressions/concats remain excluded.
- \`types/store.rs\`: share the existing intrinsic complete-pack lane recognizer with inference; reject viewer-qualified lanes. Canonical source member identity (or the internal source-less projection form) is required.
- \`checker/inference.rs\`: ordinary Tuple argument inference previously generated independent non-injective lane equalities and left Es underconstrained. Add paired reconstruction: both Positionals(Es) and Labeled(Es), for the same subject, jointly determine Complete(actual_positionals, actual_labeled). Preserve Unit/empty, ordered labels and typed/unconstrained tails. Canonical Tuple/Unit operands enter the same structural inference path. Distinct subjects and individual projections retain existing residual behavior; foreign source member spellings are not treated as intrinsic pack lanes.
- No runtime changes were necessary for this profile: existing TupleFromPacks lane instantiation and W3.3 checked result reification handle the admitted ground complete-pack bindings.

## Qualification

- New semantic source regression authenticates firstOf/lastOf literal symbolic publication.
- Solver regression covers empty, mixed and both-open complete pack reconstruction; distinct subjects remain underconstrained. Foreign lane source remains an ordinary type-member projection in both inference conversion entry points.
- Complete inference foundation suite 67/67 passes, including preexisting non-injective projection and concat non-partition tests.
- Focused semantic G3–G5 integration 22/22 passes.
- Source-denied package regression passes 17 exact carrier assertions: six explicit pack arguments, five inferred closed arguments, two open-bound first/last calls and four variable-coordinate calls over both-open receiver bounds. Three RequiredSymbolic rows retained. At<1> has Bool|String payload and At<-1> Bool|Symbol for the widened receiver even when actual payload is one member. Unit yields exact Option<Never>.
- Affected-crate all-target check passes. git diff --check passes.
- Final source execution regression passes; Universe artifact automatically refreshed. Artifact-backed focused G3–G5 core suite 12/12 passes (31.82s) against the refreshed artifact, including W3.3 hostile mutations and W3.4 variadic package.

## Remaining

Direct complete-pack receiver profile only. Generic-to-generic forwarding with unresolved lane subjects, prefix/suffix concatenated receivers, arbitrary open/concatenated standalone pack templates, value-classified dependent key producer authority, typed Symbol get, raising subscript, Range and public dependent first/last getters remain unqualified. No new hostile variadic mutation matrix or release-mode qualification in this slice. Prior W3.3 full workspace E0463 failure remains unverified. Do not certify whole G4.

Logs: /tmp/telos-g4w34/{semantic,package,explicit,inferred,open,variable-coordinate,solver-final,sem-final,check,source,core-suite}.
