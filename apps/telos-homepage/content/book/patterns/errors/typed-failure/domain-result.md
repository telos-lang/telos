# Domain Result

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Preserve recoverable domain failure separately from unexpected runtime exceptions.

## Scenario

A withdrawal of 3 from 10 succeeds; a withdrawal of 11 fails with Insufficient.

## Design and breakdown

Result<Int, WithdrawalFailure> records a successful balance or a typed domain error. The failure need not inherit Error.

## Complete source

File: [main.telos](examples/domain-result/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data WithdrawalFailure {
  InvalidAmount
  Insufficient
}

fn withdraw(_ balance: Int, amount: Int) -> Result<Int, WithdrawalFailure> {
  if amount <= 0 { return Result::Error(WithdrawalFailure::InvalidAmount) }
  if amount > balance { return Result::Error(WithdrawalFailure::Insufficient) }
  Result::Ok(balance - amount)
}

fn describe(_ result: Result<Int, WithdrawalFailure>) -> String {
  match result {
    Result::Ok(balance) => "\(balance)"
    Result::Error(reason) => match reason {
      InvalidAmount => "invalid"
      Insufficient => "insufficient"
    }
  }
}
System.print(describe(withdraw(10, amount: 3)))
System.print(describe(withdraw(10, amount: 11)))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/errors/typed-failure/examples/domain-result/main.telos
```

Expected output (not observed execution):

```text
7
insufficient
```

## Guarantees and obligations

Result::Error is the current variant name; a domain failure is not necessarily a thrown exception.

## Alternatives and trade-offs

Use a dedicated domain sum when there are more than two meaningful outcomes.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/diagnostic/result.md)
- [Related repository source](../../../../../../../examples/ecom/src/workflows.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
