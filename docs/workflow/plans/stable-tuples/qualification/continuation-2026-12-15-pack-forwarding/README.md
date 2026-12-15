# P5 continuation: checked module pack forwarding

Worktree: const-data, branch feat/stable-tuples-closure. Concurrent work was preserved; HEAD observed 0897170f9 at completion. Debug-only builds; configured cache/flags retained.

## Implemented

- Semantic checker: expanded_kinded_lane_term in checker/call.rs reconstructs independent closed lanes from mixed contributions and projects a single symbolic whole-lane expansion, rather than counting the expansion operand as one scalar. Unsupported shapes are not inferred as scalar elements.
- Source witnesses: stable_tuple_module_rest_pack_forwarding_specialization covers mixed positional/labeled expansion and symbolic complete Tuple forwarding.
- Lowering: local, unqualified, zero-fixed-formal, complete-rest invocation with one generic binding and no conformance slots uses InvokePack with a resolved-call-environment attachment.
- VM: checked_module_rest_pack admission requires the current module receiver, exact retained callable identity, ordinary complete-rest closure, ground instantiated type pack, physical lane shape/label agreement, and argument membership. The ordinary pack dispatch path is unchanged. Complete-source retention is preserved.
- Executable artifact: V47 (bytecode ABI 21 unchanged) admits the new attachment, gates older schemas, validates its structural shape, and correlates present attachments with the lexical checked specialization, stable binder, substitution mode and canonical type fingerprint or forwarded parameter coordinate.
- Runtime root collection already supports kinded PackRepr bindings; no additional root collection change was required.

## Qualification

- semantic-initial.log: reproduced the two generic inference conflicts before the fix.
- semantic.log: focused source witness passed.
- expression-regression.log: 46/46 passed.
- v47-codec.log: roundtrip and seven malformed attachment controls passed; V46 cannot carry this attachment and unaffected V46 remains readable.
- codec-regression.log: 58/58 passed.
- core-check.log: debug library check passed; subsequent kernel compilation includes the ground-instantiation tightening.
- kernel.log and kernel-repeat.log: new kernel witness passed twice (mixed complete expansion and empty Unit); manually supplied checked recipe with synthetic callable metadata, not a complete source-to-executable artifact replay.
- kernel-regression.log: 9 passed, 3 failed; Universe bootstrap-dependent cases failed with the recorded inference blocker. Not a green full regression.
- diff-check.log: whitespace check.

## Boundaries and next work

1. Qualify source-to-executable projection and source-denied artifact replay, including the actual generic declaration and a forwarded template in an active caller frame. Universe bootstrap remains blocked in the adjacent regression. The kernel witness supplies its recipe manually and does not establish that end-to-end result.
2. Add mandatory attachment census (reject stripping/downgrading) and independent operand-producer provenance; current P7 validator checks present attachments. Add package-level negative controls for lexical/type/binder substitutions. The runtime gate checks the physical pack and member identity, not full producer provenance.
3. Verify exact captured Tuple type descriptors and performance for mixed expansions and forwarded source slices, including GC behavior. Runtime membership alone does not qualify descriptor precision.
4. Extend beyond the initial local unqualified single complete lane: positional/labeled-only lanes, fixed formals, multiple binders, conformance obligations, imported/qualified calls and dynamic exact-overload precedence.
5. Rerun the complete Stable Tuples corpus against a compatible canonical Universe. No updated corpus score is claimed.

No commit, push, release build or shared Universe artifact replacement performed by this continuation.
