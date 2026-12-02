# State-Transition Interpreter

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Return the updated state as explicit data instead of changing an implicit service.

## Scenario

A deposit of 5 updates an account from 10 to 15 while retaining the previous snapshot.

## Design and breakdown

Command<R> is not needed for this uniform result algebra; apply interprets a Deposit into a new Account value.

## Complete source

File: [main.telos](examples/state-transition-interpreter/main.telos). Requires a compatible Universe.

```telos
data Account(_ balance: Int)
data Command {
  Deposit(_ amount: Int)
  Withdraw(_ amount: Int)
}

fn apply(_ command: Command, on account: Account) -> Account {
  match command {
    Deposit(amount) => Account(account.balance + amount)
    Withdraw(amount) => Account(account.balance - amount)
  }
}
let old = Account(10)
let updated = apply(Deposit(5), on: old)
System.print(old.balance)
System.print(updated.balance)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/algebraic/interpreter/examples/state-transition-interpreter/main.telos
```

Expected output (not observed):

```text
10
15
```

## Guarantees and obligations

Persistence of the model is not persistence of external records. Atomic commit is a separate boundary.

## Alternatives and trade-offs

Use an indexed command when different commands return different domains.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/commands.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
