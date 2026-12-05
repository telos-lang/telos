# RTO-003 — Specialize proven hot Int operators without replacing bilateral semantics

Priority: **P0–P1**  
State: **OPEN — LANG003 substrate already implemented**  
Primary workload: `signedFiscalRoundingBatch`.  
Depends on: RTO-001; consumes RTO-002 prepared-site concepts where useful.  
Canonical owner: LANG003 bilateral operator semantics; numeric kernels under OPT-019/PERF004.

## Runtime intrinsic fast-path ownership

This ticket remains the **first measured numeric implementation slice**. The reusable architecture for runtime-intrinsic identity, bytecode shape, semantic proof, Float/mixed Number expansion, standard-library intrinsic catalog, artifacts and validation is now owned by [`docs/plans/runtime-intrinsics-fast-path/`](../../runtime-intrinsics-fast-path/README.md).

Implement RTO-003 through RIF-001/RIF-002/RIF-003 rather than inventing an Int-only opcode subsystem. RTO-003 still owns its Ecom forcing workload and LANG003 differential requirements.

## Problem

Telos already implements bilateral cooperative operators correctly.

The compiler can emit:

- `BilateralPreferReflected`;
- `ArmBilateralCandidate`;
- `TryInvokeExact`;
- `DisarmBilateralCandidate`;
- `JumpIfUnsupported`;
- `RaiseUnsupported`;
- `ValidateOrdering`.

Semantic lowering can also prove one orientation non-executable and omit it.

The remaining cost is that a simple immediate integer operation can still execute several interpreter instructions, exact method probes and method/native activation before reaching the already-fast integer kernel.

The optimization must preserve:

- direct/reflected precedence;
- strict-RHS-subtype preference;
- `unsupported` decline;
- real-error propagation;
- numeric overflow/promotion laws;
- method/world publication;
- interception/authority where applicable.

## Recommended solution — normative

Implement **one compiler-authorized guarded Int operator superinstruction at a time**, starting only at sites where semantic lowering proves a single exact candidate.

Do not begin with speculative quickening of arbitrary two-candidate operator sites.

### First candidate

Use RTO-001 to choose between `*`, `+`, `~/` and `%`.

Prefer the highest-frequency site satisfying all of:

1. semantic bilateral plan has exactly one executable orientation;
2. selected callable identity is known;
3. normal successful operands are exact Int;
4. the selected implementation can be guarded against dispatch-world replacement;
5. the operation has a reusable exact numeric kernel.

Fiscal multiplication is the likely first candidate, but the counter report decides.

## Fast instruction shape

Conceptually:

```text
GetLocal lhs
GetLocal rhs
TryIntBinary {
    operation,
    selected_target,
    success_offset
}
<existing bilateral slow sequence>
success:
...
```

The fast instruction:

1. consumes the two temporary operand values;
2. verifies both are the exact supported Int representation/class required by the specialization;
3. verifies the selected-target/world guard;
4. executes the same numeric helper used by the canonical primitive;
5. pushes the result;
6. jumps over the slow bilateral sequence.

On any guard failure it discards only its temporary operand copies and falls through to the **unchanged existing bilateral sequence**, which reloads the source values from the compiler's scratch locals.

This avoids duplicating the resolver.

Exact opcode spelling is secondary; the semantic shape above is required.

## Target/world guard

Do not assume core numeric methods are permanently immutable unless the language/runtime authority explicitly proves that.

The executable specialization should retain/reference the exact selected callable identity and a VM-local resolved-target cache.

A valid fast hit requires the current/captured dispatch generation to still authorize the same canonical numeric implementation.

On generation mismatch:

```text
fast guard fails
 -> existing bilateral sequence
 -> normal current-world selection
```

A later patch may refresh specialization state after the generic path proves the same canonical target again. The first patch does not require adaptive re-quickening.

## Numeric kernel

The fast path must call the same exact helpers as the primitive implementation.

For integer add/multiply/subtract:

- immediate result when representable;
- exact BigInt promotion on overflow;
- same configured bit/resource limits;
- same error categories.

Do not implement a second arithmetic algorithm in the opcode handler.

For division/remainder, preserve Telos floor/sign laws exactly; therefore do not choose them as the first operator unless their existing helper can be reused without semantic duplication.

## Why not optimize two-candidate sites first

A site with both direct and reflected candidates may need:

- RHS subtype preference;
- a reflected override;
- `unsupported` fallback.

A tag-only Int fast path can accidentally suppress those semantics after method publication.

Once the single-candidate implementation proves useful, a later RTO-003B may add an adaptive bilateral-site cache guarded by both operand behavior identities and world generation. That is explicitly not the first patch.

## Compiler integration

Use the existing semantic `bilateral_plans` as the authority.

Do not infer specialization from source syntax or nominal type text in `telos-core`.

The compiler records:

- operator kind;
- chosen orientation;
- exact selected callable identity;
- fast-path eligibility.

The VM only executes that projection.

## Source-free artifacts

The optimized instruction/site must be reconstructible from durable semantic identity.

Portable form stores stable selected callable identity or the existing portable projection that already represents it.

VM-local Method handles and world generations are not serialized.

Artifact validation rejects:

- target kind mismatch;
- operator/selector mismatch;
- target not authorized for the operator site.

## Counters

Per operator report:

| Metric | Before | Fast-path target |
|---|---:|---:|
| source semantic operator executions | same | same |
| bilateral preference ops | current | 0 for specialized single-candidate hit |
| exact method probes | current | 0 on fast hit |
| source/native method activation | current | 0 on fast hit |
| generic bilateral fallbacks | n/a | guard misses only |
| numeric kernel executions | same | same |
| bytecodes/operator | current | materially lower |

## Correctness tests

Mandatory:

- positive/negative Int operands;
- zero;
- immediate overflow to LargeInt;
- configured integer bit/resource limit;
- method/world replacement forcing slow path;
- non-Int operand forcing slow path;
- reflected custom numeric type remains generic;
- subclass/reflected preference remains generic;
- direct candidate returning `unsupported` remains generic;
- source-free artifact;
- error/source span equivalence.

## Performance gates

1. operator-only microbenchmark;
2. fiscal benchmark;
3. pricing as regression control.

Report both wall-clock and bytecodes/operator.

## Acceptance

Keep the specialization only if:

- structural counters prove lookup/activation/interpreter work disappeared;
- semantic differential tests pass;
- default release timing improves outside noise.

A structurally correct but timing-neutral specialization may be retained only if it is required as shared Tier-1 infrastructure and has negligible code/memory cost; otherwise revert it.

## Stop conditions

- If RTO-001 shows semantic lowering already reduces fiscal operators to near-kernel cost, demote this ticket.
- Do not add fast paths for all operators in one patch.
- Do not make numeric coercion part of the bilateral resolver; LANG003 keeps numeric promotion in the Number protocol/kernel.
