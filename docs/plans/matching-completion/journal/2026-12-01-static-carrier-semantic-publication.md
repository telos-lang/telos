# Static carrier semantic publication

Status: implemented, focused-tested; original semantic-session blocker closed.

The canonical Universe overlay fixture failed on `DeclarationShell(Marker)`
during publication of `uncertifiedSub`. The fixture's bare trait was not a
proper type value under the current type-values specification, and the
tracking resolver captured a nonexistent nominal shell instead of a trait
header. The corrected resolver uses the real TraitHeader owner when a
published header exists, and the value-expression checker emits a causal
AnnotationUnsupported diagnostic. No declaration-shell authority is
synthesized for traits.

The carrier fixture now exercises refusal of the valid but uncertified
proper type Box<Int>, not the invalid bare trait. Its ten static reductions
pass in a session over the canonical Universe image.

The independent regression
bare_trait_constant_rejection_observes_trait_header_not_nominal_shell also
passes: it checks the diagnostic, the exact retained TraitHeader edge,
absence of the fictitious shell edge, publication of an unrelated constant,
and successful incremental recovery after a source edit.

Evidence:
- /tmp/telos-c1-overlay-owner.log (root-cause trace)
- /tmp/telos-c1-overlay-corrected.log (1/1 pass)
- /tmp/telos-c1-trait-owner-regression.log (1/1 pass)

Other type-form contexts, including generic trait type syntax and invalid
trait headers, need their own diagnostic/dependency coverage. This closes
the specific reproducible carrier-overlay failure rather than all possible
SuppressedDependency outcomes.
