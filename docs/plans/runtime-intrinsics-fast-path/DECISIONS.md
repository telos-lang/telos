# Runtime intrinsic fast-path decisions

## RIF-D001 — Exact callable identity is mandatory

No selector/name-based intrinsic recognition.

## RIF-D002 — RuntimeIntrinsicOperation is distinct from NativeIntrinsicId

`NativeIntrinsicId` remains the existing semantic/native channel. Runtime intrinsic metadata is a separate execution optimization channel.

## RIF-D003 — Operation and fast representation shape are separate

`NumberMul` names semantics. `ImmediateIntImmediateInt` names one executable representation lane.

## RIF-D004 — Static Int does not imply immediate Int

LargeInt is Int. First numeric Int intrinsics guard immediate representation and miss to generic semantics for LargeInt inputs.

## RIF-D005 — Overflow result is not deoptimization

Immediate Int overflow uses the canonical BigInt promotion helper inside the intrinsic hit.

## RIF-D006 — TryRuntimeIntrinsic fuses guard and kernel

The first design uses one conditional opcode rather than separate guard + execution opcodes.

Miss preserves operands; hit consumes operands and pushes one result.

## RIF-D007 — RuntimeIntrinsic is reserved for no-miss proof

Use unconditional `RuntimeIntrinsic` only when both semantic authority and representation are guaranteed.

## RIF-D008 — First authority is CandidateBinding::Exact

Do not implement virtual/current-world intrinsic caching in the first patch.

## RIF-D009 — Decline evidence is preserved

A `MayDecline` candidate cannot be treated as non-declining unless an explicit intrinsic totality-on-fast-shape proof exists.

## RIF-D010 — Canonical helpers are shared

Ordinary primitive and intrinsic handler call the same exact kernel helper.

## RIF-D011 — Runtime intrinsic metadata affects native ABI compatibility

Add the mapping to native catalog fingerprinting.

## RIF-D012 — Portable site is the instruction's source of truth

Bytecode references a runtime intrinsic semantic-pool site; it does not duplicate operation identity in the instruction.

## RIF-D013 — V33/V19 are the current reserved compatibility increments

At HEAD 594637681f..., schema V32, bytecode ABI V18 and max opcode tag 156 are current. Use V33/V19/tags 157-158 if still free at implementation time.

## RIF-D014 — Artifact admission revalidates semantic/native identity

A decoded site is not trusted. Validator checks callable, operation, shape, authority and native anchor.

## RIF-D015 — LANG003 remains the fallback authority

Bilateral fast-path miss enters the unchanged existing candidate machinery.

## RIF-D016 — RTO-004 and RIF have different activation boundaries

RTO-004 skips target discovery but still activates a callable. RIF skips activation only for operations whose canonical kernel can be executed directly.

## RIF-D017 — Source wrappers require explicit certification

No AST-text peepholes in `telos-core`.

## RIF-D018 — Expansion is evidence-driven

One Int operation first, then measured Float/immediate/structural families.
