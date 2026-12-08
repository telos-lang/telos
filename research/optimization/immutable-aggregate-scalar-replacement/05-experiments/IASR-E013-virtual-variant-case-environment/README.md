# IASR-E013 — virtual variant constructor environment

## Question

Can current general-variant payload virtualization discard the materialized case object's constructor type environment while preserving generic match-arm behavior?

## Source-confirmed hazard

A materialized general AdtCaseObject retains:
- exact runtime variant identity;
- payload ProductStorage;
- optional sum specialization;
- constructor_type_environment;
- conformance_environment.

GetVariantPayload records a non-empty constructor_type_environment into the active CallFrame.case_type_environment before returning the payload.

That opened case environment participates in later generic call-environment materialization.

Current VirtualProductKind::Variant stores only VariantId plus payload Value leaves.

build_virtual_shape rejects a variant constructor when its call-environment recipe has conformance slots, but it does not reject non-empty type bindings.

The virtual match fast path reads payload leaves with GetLocal. It does not execute GetVariantPayload, does not record a case type environment, and does not push CaseWitnessScope around the branch.

## Checked case-call discriminator

Semantic checked_case_call_transfer is not trait-specific. It can certify an exact generic call where one formal/result type binder is carried by an opened constructor-local rigid.

A minimal shape is:

    data Packed {
      Pack<T>(_ value: T) -> Packed
    }

    fn identity<T>(_ value: T) -> T { value }

    let packed = Packed::Pack(7)
    match packed {
      Packed::Pack(item) => {
        let local = identity(item)
        0
      }
    }

The constructor-local T produces constructor type-binding state but no trait conformance slot.

If the binding is virtualized, compiling identity(item) can reach attach_case_checked_call_at. That helper requires an active CaseWitnessScope and otherwise returns a compiler error.

Ordinary materialized match lowering establishes CaseWitnessScope and GetVariantPayload opens the case environment.

## Conservative correction

Until virtual variants can retain/open constructor environments, reject ConstructVariant virtualization when its source call-environment recipe contains either:
- non-empty conformance slots; or
- non-empty type/value bindings required by the constructor case.

The existing conformance-only gate is insufficient.

## Optimized future model

A future virtual-case representation may retain:

    VirtualVariantValue {
      variant,
      payload_leaves,
      specialization authority,
      constructor environment state,
      conformance environment state,
    }

and reproduce the same match-arm case-opening/provenance behavior without allocating AdtCaseObject.

That is a materially larger feature than payload scalar replacement.

## Status

SOURCE-CONFIRMED compiler-state mismatch; runtime/compiler differential NOT RUN.