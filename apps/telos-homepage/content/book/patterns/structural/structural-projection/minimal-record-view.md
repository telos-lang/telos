# Minimal Record View

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A reporting function needs order and total, not customer, dates or internal references.

## Design

Specify the required record coordinates at the consumer boundary. Admit a wider shape only under the actual row/subtyping rules; do not erase the input to Any and recover fields by string.

### Named coordinate projection

![Named coordinate projection](diagrams/record-coordinate-projection.diagram.svg)

A consumer requires order and total. The left side shows the flat InvoiceFields alias from the Ecom source; the right side is an illustrative required view. The arrows show matching coordinates; they do not establish width subtyping.

### Record view preserves named coordinates

![Record view preserves named coordinates](diagrams/record-view-lanes.diagram.svg)

Illustrative consumer view selects required named fields; additional fields may exist in the source. Width admission is controlled by the row contract, not by this drawing.

## Implementation reading

Read the [source module](../../../../../../../examples/ecom/src/product_shapes.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

The following bounded excerpt is from examples/ecom/src/product_shapes.telos (line 6). It is **not** a complete standalone program. The linked file supplies the surrounding declarations and imports.

```telos
export type DocumentIdentity = {
  order: OrderId
  customer: CustomerId
}

export type DocumentDates = {
  issuedAt: OrderTime
  dueAt: OrderTime
}

export type InvoiceFields = {
  **DocumentIdentity
  **DocumentDates
  total: Money
}

```

## Demonstration and verification obligations

Expected behavior to establish: A record with the required fields and a permitted extra field produces the same report; a missing total or incompatible total type is rejected.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A named getter is not necessarily a structural component. Exact closed shape and width-admitting shape are different contracts.

## Alternatives and trade-offs

Use a nominal invoice if consumers require invoice identity rather than only its shape.

## References

- [Normative owner](../../../../../../../docs/spec/lang/typing/tuple-and-record-typing.md)
- [Full repository source](../../../../../../../examples/ecom/src/product_shapes.telos) — locate `export type DocumentIdentity`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
