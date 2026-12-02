# Forwarding

**Status: substantive design head; standalone representative implementation pending.**

## Central pattern

Compose behavioral providers without reproducing every method.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Delegation retains explicit recipients](diagrams/mediation-forwarding-overview.diagram.svg)

Forwarding points from delegator to recipient; it is not superclass inheritance.

## Representative design

Expose a selected portion of an implementation without duplicating its behavior.

Choose a finite set of selector contracts and specify their destination. A local override or competing forwarding entry must be resolved by the authoritative forwarding rules; forwarding creates no new ancestry.

## Guarantees and trade-offs

Forwarding is not automatically authority confinement; results, dynamic sends and reflection must respect the delegated boundary. Use an explicit wrapper when behavior needs adaptation instead of direct forwarding.

## Representative walkthrough

Read [Selective Delegation](selective-delegation.md) for the source-oriented design and expected demonstration. Calls to retained selectors reach the intended target. A selector omitted from the advertised surface is unavailable through that surface. This is not an execution receipt.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Compile-Time Facade | Storage and search forwarding; explicit local override | [compile-time-facade.md](compile-time-facade.md) |
| Selective Delegation | Expose only chosen protocol entries | [selective-delegation.md](selective-delegation.md) |
| Prototype-Like Delegation | Delegate behavior without inventing ancestry | [prototype-like-delegation.md](prototype-like-delegation.md) |
| Forwarding Conflict | Reject competing forwarded selector contracts | [forwarding-conflict.md](forwarding-conflict.md) |

## Source and verification notes

- Source seed: [docs/spec/lang/dispatch/forwarding.md](../../../../../../../docs/spec/lang/dispatch/forwarding.md). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/forwarding.md](../../../../../../../docs/spec/lang/dispatch/forwarding.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: P02, CAP14.
