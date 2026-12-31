# W4. Formal closure

**Goal:** the calculus covers the handlers the paper talks about, and nothing in the proofs surprises a reviewer.
**Due:** M3. **Depends on:** nothing.

The current development is complete for what it states. The work here is one real extension and some tidying. Do not add further libraries.

## Tasks

### W4.1 Let handlers branch
Replace straight-line programs with well-founded handler trees:

```text
h ::= return τ
    | proceed (λρ. h_ρ)      continue with a handler chosen by the result's exact type
```

The typing rule is: `e ⊢ proceed k` when `e ⊢ k(ρ)` for every `ρ <: A.res`. The old programs embed as trees that ignore or return the last result.

Re-prove preservation, progress, strong normalization, arm integrity and identity transparency. Termination now follows by induction on the tree, not from program length.

*Covers:* conditional results, bounded retry, fallback. *Does not cover:* state, so memoization across calls remains outside.

*Done when:* the theorems pass the gate and the old results are corollaries.

### W4.2 Type a handler for every event
Define a handler as a function from events to trees, and call it well typed when its tree is well typed at every event. Prove one theorem: a well-typed handler is safe at every event the machine can create. This matches `intercept<Site, Arm>`, which must work for all `Site` and `Arm`.

Add the negative counterpart: a handler typed against `FR(Site.Result)` for every event is unsafe at the TI-N1 event.

*Done when:* the paper can state "well-typed interceptor" as a definition and use it in both theorems.

### W4.3 Explain the remaining distance
Write one paragraph for each of these: values stand for their exact types, the target's result is assumed to respect its arm, and one world is fixed. Name the theorem or the Telos check that covers the assumption outside the calculus.

### W4.4 Re-run and record the gates
```bash
research/paper/probes/formal/gate-p3.sh all
```
```bash
research/paper/probes/formal/gate.sh
```
Repeat the mutation controls for the new machine: deliver checked sites without a test, bound returns by the site, and type `proceed` at the exposed result. Each must fail to compile.

*Done when:* a run record exists at the frozen revision, and [paper.md](../../paper.md) quotes its numbers.

### W4.5 Clean up names for readers
Rename `TypedInterceptionRekey.v` and the theorems whose names mention Rekey, since the concept is gone. Give each theorem number in the paper exactly one Coq name.

## Not planned

Full parametricity, effects, a verified VM, generic families inside the finite kernel, and a link from Coq to Rust.
