# ATTR001.C1 component representation slice walkthrough

The P5 component fixture previously used `StorageTarget` for a data component,
although staging issues a `DataComponentTarget`. Following the INC-01 ruling,
`LayoutContext.representComponent` now accepts that issued target and is
registered as the existing representation effect. The effect host retains the
exact-target check and checked conformance evidence.

The corrected fixture first failed because the operation did not exist. After
the API and registry changes, it passed through semantic staging and compiler
projection, retaining the component identity and checked physical type root.
A semantic test also checked that a different target is rejected without an
effect. The candidate API and layout documents now describe the component
operation and do not expose a conversion to a field target.

The live VM already accepts a compatible class-object receiver for attribute
chains. The existing class-side source test was strengthened to verify two
body executions from repeated `proceed()`. A new negative source test verifies
hidden instance state is rejected during module bytecode compilation. Both
tests passed with a temporary refreshed Universe artifact. A class-side getter
fixture also passed with an implementation transform that changes its result.

This slice does not activate represented component execution. P3 and P5 remain
partial, and the generic physical-type identity incident remains unresolved.
The checkpoint and accompanying handoff record the focused commands and next
dependencies.
