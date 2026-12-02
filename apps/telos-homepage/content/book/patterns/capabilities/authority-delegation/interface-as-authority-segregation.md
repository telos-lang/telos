# Interface as Authority Segregation

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

A warehouse clerk and finance reviewer receive different access to the same underlying service.

## Design

Construct independent confined surfaces for stock operations and financial observation. Give each role only its intended executable capability; enforce scope and record issuance in the trusted coordinator.

![Attenuated receiver authority](diagrams/capabilities-authority-delegation-overview.diagram.svg)

### Owner, delegated surface and admission boundary

![Owner, delegated surface and admission boundary](diagrams/restricted-authority-boundaries.diagram.svg)

Illustrative separation of owner authority, a restricted read-only grant and a dynamic admission gate. A retained reference is not automatically confined by static typing; returned values may carry authority of their own.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/capability_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("an attenuated facet exposes only the entries it names") || {
  let accounts = Accounts()
  accounts.open("a", balance: 8)
  let readonly = Capability.attenuate<protocol { balance(_ id: String) -> Option<Int> }, Accounts>(accounts)
  Test.expectEqual(readonly.balance("a"), Option::Some(8), "permitted entry")
  let mirror = Mirror.of(readonly)
  Test.expect(mirror.responds(Selector.parse("balance(_)").unwrap), "balance is stubbed")
  Test.expect(not mirror.responds(Selector.parse("deposit(_,amount)").unwrap), "deposit is not stubbed")
  let attempt = Send.erased<Pack<String, amount: Int>, Int>(readonly, Selector.parse("deposit(_,amount)").unwrap, "a", amount: 1)
  match attempt {
    Result::Ok(_) => Test.expect(false, "an erased send must not reach an omitted selector")
    Result::Error(_) => Test.expect(true, "terminal miss on the proxy")
  }
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): A balance-only facet returns Some(8); erased deposit returns Error. This miniature demonstrates attenuation rather than the full warehouse scenario.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

The clerk can reserve stock but cannot post journals; the reviewer can read permitted financial data but cannot reserve stock.

The design scenario remains a broader demonstration obligation; the package-backed case above tests a concrete subset without claiming successful execution.

## Guarantees, obligations and alternatives

Ordinary interface segregation expresses dependencies, not necessarily confinement. Use generated restricted surfaces or wrappers with verified authority boundaries.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/authority.md)
- [Related source or design material](../../../../../../../docs/spec/lang/dispatch/capabilities.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
