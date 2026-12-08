# Exact-inline product integration — provisional design

Status: SOURCE-GROUNDED / DERIVED. This refines the T0070 -> T0022 -> T0026 dependency for IASR.

## Why exact semantic selection is not enough

`InvokeResolvedAssociated` still:
- captures the current dispatch world;
- binds the behavioral target in that world;
- preserves current-world publication/override semantics;
- materializes call/conformance environments;
- enforces checked boundaries and access authority.

Therefore an exact semantic callable identity does not automatically authorize replacing the call with a frozen body.

T0022 must consume the same executable-target authority as `opt.call.statically-selected-direct-invoke` (T0070):

    stable/closed target
        -> inline directly

    current-world target
        -> guard authority dependency
        -> inline on hit
        -> selected/live fallback on miss

Do not guard only receiver class when the authority depends on world publication, route selection, evidence, or other state.

## Current source-free body availability

The semantic artifact preserves rich checked callable authority:
- expression analyses;
- bindings and binding origins;
- flow graph;
- pattern/match proofs;
- exact call/resolution facts;
- exits/return facts;
- generic/case certificates.

`EffectiveCallableDefinition` additionally preserves:
- callable identity;
- origin;
- canonical contract;
- source member index;
- body provenance (SourceBody / generated delegation / generated Data component projection).

But imported artifacts do **not** contain a general executable runtime statement/expression body.

The manifest explicitly replaces raw ParsedModuleUnit/AST syntax with checked operational authority. The only portable operational body program today is the restricted static-callable subset.

Thus an imported `CallableAnalysis` is proof authority, not enough by itself to compile arbitrary runtime body semantics into the caller.

## Initial body lanes

### Lane A — source-backed body

When the current compiler snapshot retains the defining ParsedModuleUnit and the accepted definition's source member is available/current:
- recover the source body through canonical definition provenance;
- pair every node with already-checked semantic analysis/lowering;
- do not re-run type/dispatch inference.

This is the simplest first T0022 implementation lane.

### Lane B — generated portable body provenance

Some bodies can be reconstructed from portable provenance without source syntax:
- `GeneratedDataComponentProjection { component }`;
- simple generated delegation when its exact target/field authority is fully specified.

These are attractive source-free inline candidates because the body semantics are already encoded as a small stable recipe.

Do not generalize SourceBody from `source_member_index` when source is absent.

### Lane C — general source-free SourceBody

Current status: unavailable.

Initial behavior:

    reject inline: SourceFreeBodyUnavailable
    execute T0070 selected/direct fallback

This is semantically correct and matches T0022's stated rejection taxonomy.

## Future portable inline body product

If source-free exact inlining matters after measurement, add a dedicated checked runtime body projection rather than serializing the raw AST wholesale.

A suitable product should contain only the executable subset needed by the bytecode compiler/inliner:

    CheckedInlineBody {
        stable callable
        parameters / receiver bindings
        structured executable statements/expressions
        local BindingIds
        source spans
        semantic operation references
        explicit return/throw/control nodes
        proof references into imported callable analysis
        fingerprint/version
    }

Requirements:
- deterministic/stable identities;
- source-free validation;
- no VM-local IDs/ObjRefs;
- no semantic re-inference at import;
- body product fingerprint changes on any executable semantic change;
- bounded import allocation.

Prefer a small checked core tree/structured program over raw parser AST if it avoids carrying source-only syntax trivia.

## Argument evaluation and publication

Inlining must preserve normal call evaluation:

1. evaluate receiver exactly once;
2. evaluate arguments exactly once in source order;
3. complete any required call-boundary checks/evidence;
4. only then execute inline body semantics.

Do not substitute parameter reads directly with source argument AST expressions; that duplicates side effects.

### Ordinary parameter

Stage once into a caller local/operand and map:

    callee BindingId(parameter)
      -> caller ValueRef

### Virtual product parameter / receiver

When exact product propagation is authorized:

    callee BindingId(parameter/receiver)
      -> caller VirtualProductRef

This uses the same BindingId/value map as T0024 alias propagation.

No whole product Value is necessary solely for the inline boundary.

## Mutable callee locals

Callee-local mutable scalar/product bindings become compiler-owned inline locals/virtual values with caller-unique identities.

Their lexical scope must not collide with caller bindings.

T0145 can scalarize an eligible mutable product local inside the inlined body using the same stable-region/staging rules.

## Returns

Never compile an inlined callee `return` as caller `Bytecode::Return`.

Create an inline return destination/continuation.

### Scalar/Value result

Each normal return:
- computes/checks the result;
- writes a result destination;
- jumps to inline continuation.

### Virtual product result

T0026 supplies a virtual destination:

    InlineProductResultDestination {
        shape
        leaf destinations
    }

Each compatible normal return transfers leaves to the same destination and jumps to the continuation.

This is T0147 structured join machinery, not a separate inline phi representation.

### Product destructuring destination

When caller immediately destructures the result (E014), the destination can be the pattern binding plan directly rather than an intermediate virtual aggregate.

## Exceptions / runtime errors

Throw/error behavior remains ordinary caller-frame execution after physical inlining, but diagnostic provenance must retain the logical callee.

Use an inline-origin side table:

    emitted instruction range
      -> caller call site
      -> callee callable
      -> callee source span

First implementation may reject bodies with unsupported diagnostic/control requirements rather than emit misleading tracebacks.

## Call environment and evidence

The inline body sees the same generic/conformance bindings as selected activation would.

Preferred order:
1. compile-time substitute stable bindings;
2. map remaining runtime evidence reads to caller prepared evidence;
3. preserve checked argument/result boundaries not statically discharged.

Do not allocate a real frame solely to carry evidence.

## Current-world guard

For a guardable live target:

    guard exact authority
    inline body
    jump continuation

    miss:
      evaluate/use already-staged receiver + arguments
      invoke T0070 selected/live fallback
      convert/decompose result into the same caller destination

Argument evaluation must not be repeated on guard miss.

This strongly favors staging receiver/arguments before the guard when the guard can fail after their evaluation in canonical semantics.

## Safepoints/execution control

Inline bytecodes execute through the ordinary dispatch loop and retain per-opcode GC/execution-control service.

What disappears is the call-frame boundary.

Audit and preserve any required:
- checked send/result boundary;
- access/interception transition;
- result integrity boundary;
- home-frame token behavior;
- foreign receiver guard;
- traceback frame/provenance.

Do not inline bodies that need physical frame identity in the first lane.

## Recursion

Maintain inline stack by stable callable identity.

Reject:
- direct recursion;
- mutual recursive SCC entry already on inline stack;
- depth/code-growth excess.

No recursive fixpoint inliner is required for IASR's first Ecom target.

## Ecom target sequence

### reporting.summarize

`Money.plus` is defined in `foundation.telos` and imported by `reporting.telos`.

The body is ideal:

    Money(minorUnits + other.minorUnits)

For a source-backed workspace compile:

    gross virtual leaf
    line.net canonical/virtual Money
      -> exact Money.plus inline
      -> scalar Int add
      -> Money result leaves
      -> T0145 gross staging/commit

No loop-time result Money object is required after T0026.

For a source-free imported foundation artifact, current general runtime body availability is insufficient; fall back until a portable inline-body product exists.

### stress.priceBatch

The `total.plus(...)` boundary is the same Money.plus target.

The nested `apply(...)` path first goes through a bound live callable capability. T0023/devirtualization determines whether DiscountPolicy.apply becomes an inline candidate.

Do not make T0031 responsible for that boundary before capability devirtualization/inlining is measured.

## Implementation dependency

For the strongest Ecom IASR result:

    C0-C4 correctness containment
      -> T0019 attribution
      -> T0070 selected/direct target seam
      -> T0022 source-backed exact inline
      -> T0145 mutable Money storage
      -> T0026 product receiver/argument/result propagation

T0145 and T0026 can be implemented in either local order, but the integrated acceptance result requires both plus exact inline.

T0023 is required for the priceBatch bound-`apply` leg, not for the cleaner reporting.summarize target.

## Source-free finish gate

Do not claim general T0022 source-free parity merely because call target proofs survive artifacts.

Parity requires either:
- a validated portable runtime inline-body product; or
- an explicitly documented source-free fallback policy with inlining disabled for SourceBody callables.

The latter can be an acceptable first implementation stage but not the final optimization parity target.
