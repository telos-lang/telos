# Capability Environment

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Supply the operations a workflow needs without coupling it to a concrete runtime service container.

## Design

Separate clock, ID generation, persistence and publication capabilities. Pass their evidence or typed callable operations to the shell; use deterministic providers for simulation.

## Implementation reading

Read the [source module](../../../../../../../examples/ecom/src/simulation.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

## Demonstration and verification obligations

Expected behavior to establish: A fixed clock and deterministic ID source make repeated tests predictable. Substituting a provider retains the admitted operation contract.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Injection does not prove that effects are equivalent or that a provider is authorized.

## Alternatives and trade-offs

Pass individual operations for small consumers; aggregate capabilities only when the environment is genuinely coherent.

## References

- [Normative owner](../../../../../../../docs/spec/lang/objects/traits.md)
- [Full repository source](../../../../../../../examples/ecom/src/simulation.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
