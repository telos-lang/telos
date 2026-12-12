# Tuple executable instructions and validation

**Status:** Draft normative executable specification.
**Depends on:** 09-structural-accessor-lowering.md, 12-runtime-intrinsic-tuple-members.md, 14-runtime-tuple-physical-representations.md, 15-o1-tuple-views-and-slicing.md, 16-tuple-realization-materialization-and-escape.md, 17-invocation-windows-and-tuple-rest-capture.md, 18-private-argument-assembly-and-forwarding.md, 25-tuple-lookup-and-slice-shape-calculus.md, 27-portable-checked-tuple-evidence.md, 29-portable-tuple-runtime-recipes-and-constants.md.
**Owns:** Executable operation encoding and use-site validation, including builder lifecycle and operand/frame authority. 09 and 12 own the semantic lowering and intrinsic applicability contracts.

## Purpose

Executable instructions can rely on validated checked semantics, but a semantic type proof does not establish a physical representation, a safe frame lifetime, or a correct stack/dataflow state. A raw coordinate, recipe index or recognized opcode is not sufficient executable authority.

Extend the existing instruction, prototype, stack/frame, image and package validation machinery. Do not introduce a second independent VM or bytecode interpreter for Tuple.

## Existing instruction inventory

The wire catalog in telos-compiler-artifact/src/executable/instruction.rs includes:

| Tags | Existing operations | Role |
| --- | --- | --- |
| 50–57 | NewArgumentPack, PackPushPositional, PackReserveStaticLabel, PackReserveComputedLabel, PackFillReservedLabel, PackExpandLabels, PackExpandComplete, PackTryExpandTuplePositionals | Private argument assembly |
| 58–59 | InvokePack, SuperSendPack | Invocation transport |
| 60 | FinishTuplePack | Finalize proper Tuple |
| 107 | GetDataProductSlot (u16 component operand) | Existing data/product projection, not a general Tuple proof |
| 113–115 | FinishPack, BuildStaticPack, BuildPack | Legacy proper Pack value construction |

Names alone do not classify semantics. Existential packing, kinded lanes and private argument transport are not removed by proper Pack retirement. Do not renumber existing wire tags in place or reuse their numeric meanings under an old ABI. Version policy is in 31.

## Operation taxonomy

New executable forms may use the existing families where their contracts suffice.

| Category | Illustrative operation | Semantic boundary |
| --- | --- | --- |
| Fixed construction | BuildStaticTuple | Finite ordered immutable value |
| Dynamic construction | FinishTuple | Completed private assembly becomes a Tuple |
| Structural read | GetTupleSlot(lane,index) | Checked non-callable fixed projection |
| Explicit lookup | Canonical native or certified intrinsic | Safe/raising callable contract retained |
| Slicing and lane projection | Checked view/native operation | Visible shape and effect contract |
| Private assembly | ArgumentReserveLabel, ArgumentFillLabel | Unobservable mutable state |
| Invocation | InvokeArguments, SuperSendArguments | Admitted call layout, no required Tuple allocation |

Final naming is an implementation choice. Use existing build/slot opcodes only if their operand semantics and validation cover the new authority without ambiguity. Structural projections must not be represented as synthesized sends. Explicit calls remain callable semantic operations even if emitted as the same physical read.

## Structural slot and lookup executable authority

A structural read carries or references an authenticated lane-relative slot. Its producer establishes receiver type, coordinate and payload under 08/25; its executable validator establishes the correspondence between the checked operation and the actual consuming instruction/dataflow.

~~~rust
struct VerifiedTupleRead {
    site: CheckedSiteRef,
    receiver: ValidatedOperandOrigin,
    slot: TupleSlot,
    result: ValidatedResultContract,
}
~~~

A prototype table certificate, validated source-lowering mapping, or equivalent proof product is acceptable. The certificate is not an arbitrary producer annotation. Validate receiver operand provenance, site identity, consuming operation and relevant generic substitution. A certificate for a different receiver or stack value cannot be attached merely because the slot is numerically valid.

A checked Tuple slot is view-relative. Positional(i) and Labeled(i) identify visible lane positions, not a flat root index or a hidden physical field offset. Carrier-specific fast reads require separate layout/representation evidence. Keep defensive checks or a verified safe fallback wherever dataflow/representation authority is insufficient; do not expose a structural projection as an ordinary user-visible bounds failure in valid programs.

For explicit lookups, preserve safe/raising mode, key evaluation, callable authority and result construction (27/29). Guaranteed-without-slot may justify a total-index successful read using the actual runtime coordinate, not an invented fixed slot. Conditional retains the required failure branch. Impossible safe operations still evaluate the required inputs. Uninhabited receiver evidence does not authorize a reachable unchecked read.

Slice transforms are only executable when proven for the actual visible receiver and range. A statically sound slice envelope is not a constant offset certificate. Runtime normalization follows 13/15. Unit is not a special bypass around required key/error evaluation.

## Coordinate and capacity domains

| Domain | Requirement |
| --- | --- |
| Semantic Int/key | Arbitrary precision as defined by 25 |
| Abstract Tuple arity | Unbounded finite-shape domain |
| Portable slot | Explicit bounded encoding or equivalent table reference |
| Instruction operand | Checked representable width |
| Concrete carrier | Checked storage/range capacity |

Do not cast a semantic coordinate directly to u16 or u32. Check before narrowing, addition or table addressing. If a compact operand cannot encode the coordinate, select a supported wider or verified indirect form, or fail with the applicable capacity/compilation diagnostic. No wraparound or silent type widening. Extremely large keys remain semantic keys and are handled by the appropriate checked runtime/native route, not by allocating an index-sized table.

## Private assembly lifecycle

The mutable argument builder is private and never a guest Tuple. A verifier must establish the operation protocol under 18, including label reservation before payload effects, single completion and no observable leakage.

Logical abstract states:

~~~rust
enum BuilderState {
    Ready,
    Reserved { token: ReservationIdentity },
    Consumed,
}
~~~

A builder instance has an abstract identity distinct from other builders. Creation yields Ready. Reserve validates the key and uniqueness before producing Reserved. Fill consumes the matching outstanding reservation and returns Ready. Positional push/expansion and new reservation follow the actual builder contract; no operation may overwrite an outstanding reservation. Finalize/invoke consumes Ready and transfers only the completed result or invocation operands. An abandoned builder may be discarded through legitimate exceptional/control-flow cleanup; it does not become a guest value.

Validate the state transitions along every reachable normal control-flow path, including branch merges, loops, nested builders and exceptions/nonlocal cleanup. Track abstract operand role/identity and pending reservation or prove an equivalent protocol by the existing verifier. A local opcode adjacency scan is not enough: a payload may execute arbitrary code and then fill the correct outer reservation.

Reject or safely exclude, before guest use, these invalid states:

~~~text
Fill with no reservation
Fill a different builder/reservation
Reserve or complete against an illegal pending state
Finish or invoke with an unfilled reservation
Consume the same builder twice
Expose a builder as a generic guest value
Use stale scratch/operand storage as a live builder
~~~

Dynamic duplicate labels remain a legitimate program runtime failure under 18, not malformed bytecode solely because a static verifier cannot prove label uniqueness. The verifier checks the protocol; the runtime validates actual computed labels/expansions and preserves failure order. A verified reservation operation may still raise.

The implementation need not invent a new whole-program abstract interpreter. Integrate with existing stack/frame validation and trusted lowering certificates. If a protocol property depends on dynamic values, validated guarded operations and unobservable private operands must enforce it; structurally malformed paths must not be admitted as ordinary valid programs. Unsupported paths must not receive unchecked authority. No guest-visible value may carry a private builder.

## Invocation and window authority

Invocation layouts are separately validated private transport, not a proper Tuple recipe. Verify argument counts, lane labels/order, mapping, selected call authority, applicable rest domains, frame bounds and actual runtime selector capacity. A subscript setter value is a separate operand and must not be absorbed into structural argument lanes. A residual rest shape in 27 establishes the semantic binding, not a lifetime certificate.

Virtual windows may only refer to live, stable backing content under 17. On overlapping argument movement, reentry, closure/store/return escape or exceptional unwinding, preserve required values or realize before the backing becomes invalid. No portable artifact contains raw frame pointers. No fixed call must allocate a Tuple solely to conform to a portable shape encoding.

Executable verification must preserve evaluation and failure order across reserve/fill, expand, forward, finalize and invocation. A private dynamic super send or subscript setter uses the same protocol wherever applicable. The optimizer may bypass builders only with equivalent checked authority and effects.

## Executable validation stages

| Stage | Responsibility |
| --- | --- |
| Decode | Version, opcode/tag, operand encoding, bounded counts |
| Local prototype validation | Table references, instruction boundaries, stack/frame effects, control flow |
| Semantic linkage | Relocated checked operation and recipe authority (27/29) |
| Representation/lifetime | Operand roles, builder lifecycle, slot/layout and window safety |
| Publication | Validated executable and complete dependency closure (31) |
| Runtime defense | Actual dynamic keys, duplicates, capacity, carrier checks and user errors |

Production receiving entry points include validate_package_executable_image_with_proof_snapshot, validate_package_executable_image and validate_executable_image in telos-core/src/artifact/validate.rs. Use them and the existing executable prototype/image verifier as appropriate; no codec-only fast path authorizes new instructions. Validate independently loaded images and any transformed or relocated instruction tables before publication.

## Optimization boundary

Specs 36–39 own optional plan validation, projection closure, evaluation barriers and rooted consuming transfer. Their compiler-local plans are not executable authority; the receiving proof and builder lifecycle remain governed here.

Optimization can eliminate representation work but cannot change checked types, callable identity, evaluated effects, failure timing or result recipe. Preserve the existing optimizer's materialization authority and prove each new optimized form under the same executable contract. A physical fallback must retain semantic result specialization, not revert to a broad API type.

When optional physical acceleration cannot be validated, emit/use the ordinary checked operation if the receiving architecture can authenticate it independently. Malformed or missing semantic authority is not permission to fall back to an invented broad checked result. See 31 for reject/invalidate/recompute distinctions.

## Qualification obligations

- Positive opcode round trips, checked stack and control flow, independent VM install.
- Projection mutations: wrong site, receiver provenance, lane, coordinate, payload, generic environment or result recipe; operand-width boundary and hidden view coordinates.
- Builder mutations: missing/faulty reservation, cross-builder fill, pending finalization, duplicate consumption, branch join mismatch, guest escape, invalid scratch lifetime and exceptional cleanup.
- Legitimate dynamic duplicate failure before payload effects; nested builders/reentry, expansion mode and failure parity.
- Rest forwarding and overlapping windows with GC/escape stress; fixed calls retain no extra carrier allocation.
- Ordinary checked and optimized forms agree on result values, runtime types, errors and effect traces; performance measured separately from observational fixtures.
- Unsupported old opcode/ABI combinations rejected before publication. Legacy private assembly may survive only with authenticated compatible semantics.

A successful stack-effect check, parser run or codec round trip alone cannot certify these obligations.
