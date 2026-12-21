# G4 W3.1–W3.2 · Authenticated lookup sequences

## Decision

Keep V62 responsible for publication and V40 responsible for executable sites.
One expression ordinal identifies one obligation within its callable. A set
of matching ordinals alone cannot distinguish a reordered pair of sites or
a write to the parameter between calls.

The first extension covers a sequence of immutable named lookup initializers
followed by a direct lookup return on the same parameter. The other V62
restrictions still apply. The checker records eligible ranges before body
checking. Each application must still establish its own binding, selected
native, literal, closed receiver, causal status and lookup result.

Both post-fusion source compilation and portable admission use
`telos-core/src/chunk/tuple_sequence.rs`. The verifier consumes the entire
instruction stream. Each lookup reads the immutable parameter and pushes
a constant before invoking. Each nonterminal result initializes the next
fresh local, then drops the stack copy. The last invoke returns directly.
No branch, extra write or trailing instruction is admitted. Source checks
the projected contract at each required position. Admission orders checked
calls by disjoint ranges and independently verifies ordinals, actual operands,
spans, recipes and installation. Broad-equivalent calls retain ordinary
execution where no precise carrier is required.

## Remaining implementation order

1. Extend the verifier to a terminal local read. Derive its slot from the
   checked binding of the tail expression and the initializer that owns it.
   Test returning the first of two same-typed locals and reject a swapped
   load. A matching payload type alone cannot establish the selected value.
2. Add signed and module-constant producers. Replay exact key origin and
   dependency ownership, including after source removal. Distinguish static
   evaluation from an optimizer folding a dynamic expression.
3. Generalize to control flow with a worklist over reachable instruction
   boundaries. Track operand stack and local definitions, invalidate writes,
   and retain provenance only when all incoming paths agree. Check alternate
   entries and joins before admitting nested calls or branching bodies.
   Reuse the same proof for source and portable instructions. Derive receiver
   slots from the activation layout for instance and module functions.
4. Add generic and open result recipes under the captured substitutions.
   Require common canonical authority across union routes. Exercise dispatch
   mutation, source-denied cross-package execution, allocation, GC and
   performance before claiming broader qualification.

Specs 25, 27 and 30 remain authoritative. The restricted publication gate
still leaves valid calls outside this profile without mandatory refinement.
Do not use the gate as a language rule.

## Integration boundaries for the next implementer

- Keep the application decision in `mandatory_tuple_at_result`. The body
  gate in `checker/body.rs` only identifies eligible syntax. A declaration
  with the same selector cannot supply native authority.
- Keep `validate_tuple_at_publication_obligations` independent of observation
  presence. It indexes immutable parameter reads by source position. A
  future local alias needs checked binding provenance here as well as in
  lowering. Searching only surviving V62 rows would miss erasure.
- `project_send_site` shares canonical ordinals across a callable.
  `validate_tuple_at_literal_sites` builds the inverse index once per
  prototype. Keep the independent missing-site census even when no V40
  descriptors survive. Never key an obligation by its source span alone.
- For control flow, consult `instruction_stack_transfer` in
  `telos-core/src/artifact/validate.rs` and the worklist and merge rules in
  `validate/case_provenance.rs`. Reuse the existing stack effects.
  `PrototypeActivationProvenance` establishes installation and capture
  authority separately. It cannot prove the operand at a particular send.
  Extend the shared instruction model first, then widen eligibility.
- Keep initializer, terminal call and local-read obligations distinguishable
  in adversarial tests. For the current sequence, changing a local store to
  slot 1 or swapping two descriptors must fail even with the original count.

## Verification at c444b3e76 with local changes

Implemented and focused-tested for the sequence above. G4 remains partial.
With RUSTFLAGS and RUSTC_WRAPPER cleared, the final runs passed.

- `cargo test -p telos-core --test core stable_tuple_g4` selected 8 and passed 8.
  The source test inspects the returned String specialization. The package
  test counts four mandatory rows and four descriptors across two methods,
  deletes the package source, rejects both new mutations and the earlier
  erasure and installation mutations, then checks returned carriers.
- `cargo test -p telos-semantic --test semantic stable_tuple_g4` selected 6
  and passed 6. These cover the existing observation and replay contracts.
- No workspace, GC, resource or release certification. The tests do not
  independently inspect the discarded initializer carriers at runtime.
