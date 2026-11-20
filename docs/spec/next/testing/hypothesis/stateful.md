# Stateful and model-based property testing

Status: **candidate advanced library specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Goal

Some failures require a sequence of operations rather than one generated value.

Hypothesis therefore supports replayable/shrinkable typed action programs.

## 2. State-machine abstraction

Conceptually:

```telos
trait StateMachine<Model, Action, System> {
  initial -> Model

  precondition(
    _ model: Model,
    _ action: Action,
  ) -> Bool

  step(
    _ model: Model,
    _ action: Action,
  ) -> Model

  execute(
    _ system: System,
    _ action: Action,
  ) -> Unit

  invariant(
    _ model: Model,
    _ system: System,
  ) -> Unit
}
```

The final API may introduce command result/observation associated types.

## 3. Typed action sums

```telos
data BankAction {
  Create(_ AccountId),
  Deposit(_ AccountId, _ Money),
  Withdraw(_ AccountId, _ Money),
  Close(_ AccountId),
}
  deriving(Arbitrary)
```

## 4. Counterexample program

A failure might minimize to:

```text
Create(7)
Deposit(7, 100)
Close(7)
Deposit(7, 1)
```

## 5. Stateful shrinking

Candidate simplifications may:

```text
remove actions
remove ranges
simplify action payloads
change a sum variant to a simpler action
repair/recompute downstream model state
shrink generated fault policies
```

Every candidate replays from a fresh initial system/model under the common
isolation policy.

## 6. Model-dependent generation

Action generation may depend on the current model.

The engine must still record sufficient decisions so the dependent choice path
is replayable and fingerprinted.

## 7. Failure identity

The invariant/assertion `SourceIdentity` belongs to failure identity.

Sequence indexes do not, by themselves, define semantic failure identity
because indexes change during shrinking.
