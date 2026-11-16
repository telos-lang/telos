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

Dynamic-send entry/result checks are additionally constrained by the
[typed-dispatch specification](../dispatch/typed-dispatch.md).

**TYPEERR-STRUCTURED.** Runtime type mismatch reporting carries structured type
descriptors rather than only diagnostic strings.
