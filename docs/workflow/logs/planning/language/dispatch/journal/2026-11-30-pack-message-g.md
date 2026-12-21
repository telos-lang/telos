# Pack descriptors and fixed Message G — 2026-11-30

Worktree `const-data`, branch `feat/const-data`, starting HEAD `2a52ffec1`. Partial C2/C4/C5 implementation. Shared dirty worktree retained.

## Pack descriptor algebra

- Source Universe adds `TypeDescriptor::Pack(PackShapeDescriptor)`, retaining fixed positional and labeled entries, independent closed/unconstrained/typed tails, and Pack identity distinct from Tuple. The public case is an explicit implementation refinement pending review; see DECISIONS.md. The prior enumerated authoritative algebra did not describe Pack, so this is not claimed to be a previously ratified API.
- Portable metadata planner recognizes `TypeNode::Pack`; runtime materialization handles closed/open Pack overlays and metadata nested in runtime surfaces. A single materialization helper emits the source algebra for both paths. Projection validates labels, preserves lanes and creates exact closed/open overlay types. Surface lookup uses Pack's own behavior; Weave's exhaustive type renderer migrated.
- Optional Pack entries, unresolved captured type-pack expressions and other unsupported type-level forms remain fail-closed. No fabricated Top or Tuple approximation.
- The initial Pack tests (portable shape and overlay closed/open/empty round-trip) both passed; isolated Universe build passed after correcting a reserved parameter name in the new variant declarations. The nine-test reflection suite then produced 8 passes and 1 failure: the previous Pack blocker was cleared, but `effectiveMethods` next encountered `Dynamic(ExplicitEscape)`. Changed `Any.matches` from Dynamic to Any to align with its existing native `(Any) -> Bool` contract; strengthened signature-reification error context to identify the offending selector.

## Message fixed G

- Ratified MSG-G-STATE: added immutable `typeArguments: PositionalPack<TypeDescriptor>` to source `Message`; public checked factory initializes empty G. Updated compiler checked-site construction component count and both typed/unparameterized VM constructors. No change to TSel/A/R type indices.
- VM-built Messages retain the supplied type argument pack. Project fixed G from exact descriptors, not runtime values, and reject malformed packs.
- Explicit Message delivery now normalizes the physical invocation layout, uses the shared generic-before-arm resolver (fixed G or one inference), then activates the selected arm with its selected environment. Terminal selector miss forwards the original Message into dNU, preserving A/R/G. Native caller authority is used for the forwarding gateway. No fallback on existing-route admission failure.
- `DynamicMethod.invoke` consumes fixed G rather than always inferring. Added regression comparing a VM-built fixed Any instantiation against the actual Int argument, checking both resend and acquired exact invocation, plus empty G from the source constructor.
- Family subscript gateways preserve the prior empty-G path; nonempty G fails explicitly until the adapter carries evidence. Structured TypeError parity, full rest-value admission, conformance-bound generic evidence, typed/frozen capability completion and source-free portability remain open. No claim of complete C2/C4/C5.

## Verification

Logs in `evidence/run-2026-11-30-pack/` and `evidence/run-2026-11-30-message-g/`. The first Pack run has `planner-test.log`, `roundtrip-test.log`, `reflection-test.log` and isolated build logs; the later run covers the combined root and Message changes. All-target core check passed. No commit/push; no shared artifact deliberately promoted.

Final combined run: fresh isolated Universe build `/tmp/telos-message-fixed-g.telosc` completed and the resulting artifact loaded. Message unit suite **2/2 passed** (`message-tests.log`); reflection conformance **9/9 passed** (`reflection-tests.log`), including the formerly failing inherited multi-arm `effectiveMethods` regression. The prior Pack planner and round-trip tests passed individually. `git diff --check` passed. Full workspace, Weave, source-free equivalence and the four previously failing GC tests were not re-certified.
