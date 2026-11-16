# Runtime type errors

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: structured failures produced by runtime type-contract
checks.

## Check site

```telos
data TypeCheckSite {
  Argument(_ selector: Selector, _ slot: Int)
  Assigned(_ selector: Selector)
  Result(_ selector: Selector)
  Field(_ owner: TypeDescriptor, _ name: Symbol)
  Cast
  Boundary
}
```

## Failure value

```telos
data TypeError(
  expected: TypeDescriptor,
  actual: TypeDescriptor,
  site: TypeCheckSite,
)
```

`expected` is the required semantic type descriptor; `actual` is the most
specific reified type available for the supplied value; `site` records where
the dynamic/runtime check failed.

`TypeError` is currently data with inherent `message` behavior. It is not a
subclass of class `Error` because data values are not class instances.

When an exact selector exists but the chosen route set has no arm admitting
the runtime argument, the failed entry/argument check reports `TypeError`
rather than treating the existing selector as absent. The expected descriptor
is the normalized admitted-domain union, the actual descriptor is the
reified value type, and the site is `Argument` or `Assigned` as applicable.
A genuinely absent selector instead follows terminal miss and
`doesNotUnderstand` rules; a visibility/access failure is not a terminal
miss. These distinctions are constrained by
[route sets](../dispatch/route-sets.md) and
[typed dispatch](../dispatch/typed-dispatch.md).

Dynamic-send entry/result checks are additionally constrained by the
[typed-dispatch specification](../dispatch/typed-dispatch.md).

**TYPEERR-STRUCTURED.** Runtime type mismatch reporting carries structured type
descriptors rather than only diagnostic strings.
