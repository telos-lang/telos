# `reactive.attr`

The M4 contract is in [../../../spec/attributes.md](../../../spec/attributes.md).

All four attributes work on nominal classes, across package boundaries and next to explicit signal fields. The [consumer fixture](../../tests/contracts/attr_test.telos) imports them into a separate project.

`@reactive` applies to a mutable stored property. It replaces the property's physical storage with a cell. The cell allocates its change signal on the first tracked read. Stores through the property and through its backing field both notify. A write inside a computed value is rejected before it reaches the cell.

A constructor's first assignment initializes the cell. If the property also has a default, that assignment is a second store and counts as a write. Such an object cannot be constructed inside a computed value. Omit the default when the constructor always assigns the property.

Do not declare `@reactive` properties in both a class and its subclass on this toolchain. The VM can silently drop the inherited property's storage representation, so its writes stop notifying. [This fixture](../../tests/contracts/inherited_storage_test.telos) reproduces the defect without the package. See [the open contracts](../../../STATUS.md).

## Source files

| File | Responsibility |
|---|---|
| `reactive_prop.telos` | `@reactive` attribute (`StorageRepresentation<T>` on `StorageTarget<R, T>`, admitted only where `MutablePropertyTarget<R, T>` applies). |
| `computed_getter.telos` | `@computed` attribute (`LayoutDerive` + `GetterImplementationTransform<R, T>` on `GetterTarget<R, T>`). |
| `action_method.telos` | `@action` attribute (`ImplementationTransform` wrapping methods in `ReactiveRuntime.current.batch`). |
| `untracked_member.telos` | `@untracked` attribute (`ImplementationTransform` / `GetterImplementationTransform` wrapping reads in `untracked`). |
