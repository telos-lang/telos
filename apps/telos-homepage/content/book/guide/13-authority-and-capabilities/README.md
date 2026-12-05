# 13. Authority and capabilities

**Guide Chapter 13 · programmer guide · source-backed implementation preview**

Telos keeps a distinction that is easy to blur in conventional object-oriented and structurally typed code:

```text
a value's contract
        !=
the authority carried by a runtime value
```

A type can limit what a piece of code is *statically allowed to assume*. That does not necessarily make the underlying object less powerful.

Consider a service that supports both reading and mutation:

```telos
protocol AccountReader {
  balance() -> Int
  ...
}

class Account {
  mut _balance: Int

  init Self(_ balance: Int) {
    _balance = balance
  }

  balance() -> Int {
    _balance
  }

  withdraw(_ amount: Int) -> Unit {
    _balance = _balance - amount
  }
}

let account = Account(100)
let reader: AccountReader = account
```

The assignment gives this use site an `AccountReader` view. It does not remove `withdraw(_)` from `account`, change its identity, or construct a runtime authority boundary.

Telos has separate mechanisms for those jobs. In particular:

```telos
let reader =
  Capability.attenuate<AccountReader, Account>(account)
```

constructs a new generated object whose extension surface contains the admitted `AccountReader` operations and omits the target's surplus operations.

```text
Static protocol view

reader ----------------------------------+
                                         | same object
                                         v
                                      Account
                                      balance()
                                      withdraw(_)


Runtime attenuation

reader
  |
  v
Generated capability
  |-- balance() ---------> hidden Account
  |
  '-- no withdraw(_) route
```

That difference is the starting point for this chapter.

## A vocabulary for reading Telos authority

| Term | Question it answers |
|---|---|
| **Contract** | What behavior does a type or protocol describe? |
| **Evidence** | What relationship has the compiler established? |
| **Viewer** | Under whose lexical visibility rules was an acquisition or proof made? |
| **Authority** | What operation may this value actually activate? |
| **Capability** | What identity-bearing runtime value carries bounded authority? |
| **Possession** | Who currently has a reference to that capability? |

These dimensions interact, but they are deliberately not interchangeable. A trait witness is not an ambient permission token. A protocol is not a sandbox. A method descriptor can describe code without granting the right to execute that exact implementation.

## The chapter path

1. [Contracts, evidence and authority](01-contracts-evidence-and-authority.md) separates structural contracts, nominal evidence, domain permission values and executable authority.
2. [Authority-bearing values](02-authority-bearing-values.md) introduces `Family`, `Method`, restricted families, proxies and other identity-bearing operation capabilities.
3. [Runtime attenuation](03-attenuation.md) walks through `Capability.attenuate` and why erasing the result to `Dynamic` does not recover omitted selectors.
4. [Operation, snapshot and implementation authority](04-operation-snapshot-and-implementation-authority.md) explains the difference between live operation capabilities, frozen inventories and exact implementations.
5. [Possession and delegation](05-possession-and-delegation.md) shows how an authorized context can issue a capability for a private operation without making the original receiver public.
6. [Confinement is not transitive](06-confinement-is-not-transitive.md) defines the boundary of attenuation and explains why returned capabilities may need separate mediation.
7. [Authority under the hood](07-authority-under-the-hood.md) connects source semantics to compiler evidence, generated stubs and runtime activation.

## One mental model

```text
contract
   |
   v
compiler evidence
   |
   v
authorized acquisition
   |
   v
identity-bearing capability
   |
   v
possession
   |
   +----> activation of exactly the acquired authority
   |
   '---> restriction may make that authority smaller
```

The reverse direction does not follow. Knowing a selector exists does not acquire it. Possessing a narrow capability does not recover its hidden receiver. Restricting a capability does not authorize the holder to reacquire omitted operations.

## Scope of this chapter

This chapter explains the language model, not a complete application-security system. Attenuation confines the generated receiver surface; it does not recursively sanitize every object returned from that surface, revoke raw references already leaked elsewhere, authenticate principals, or constrain arbitrary native code.

Application patterns such as revocable grants, protection proxies and behavioral membranes build on these language mechanisms. They remain in the [capability pattern catalogue](../../patterns/capabilities/README.md).

## Implementation status

The examples in this chapter are written against `feat/const-data` and deliberately follow current production regression sources rather than speculative syntax. Exact-selector attenuation, private `Family` acquisition and `Family.restrict` have direct runtime regression coverage. Generic attenuation wrappers and full symbolic-rest attenuation remain narrower than the ratified capability model; those limits are called out where they matter.

Normative owners: [authority](../../../../../../docs/spec/lang/dispatch/authority.md), [capability attenuation](../../../../../../docs/spec/lang/dispatch/capabilities.md), [typed callables](../../../../../../docs/spec/lang/dispatch/typed-callables.md), and [surfaces](../../../../../../docs/spec/lang/dispatch/surfaces.md).
