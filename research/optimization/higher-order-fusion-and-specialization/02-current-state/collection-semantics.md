# Telos collection and iterator semantic split

Source/test-confirmed against `feat/const-data` HEAD `89fa9338f45d`, 2026-12-08.

## Two distinct layers

Telos currently exposes both eager collection operations and explicitly lazy iterator pipelines.

### Direct collection operations

`telos-core/tests/fixtures/language/iterator/iterator_direct_map_still_eager.telos` is a passing fixture asserting that calling `map` directly on a `List` executes the callback immediately and returns a `List`.

The broader `eager_operations_d1.telos` fixture exercises direct `List.map`, `filter`, `find`, `fold` and `each` as immediate collection operations.

### Iterator operations

`packages/universe/src/iteration/iter.telos` defines `Iter.map`, `filter`, `filterMap`, `flatMap`, `take`, `takeWhile`, `mapWhile`, `inspect`, and `zip` as lazy cursor adapters.

`iterator_iter_is_lazy_and_idempotent.telos` verifies that constructing `[1,2,3].iter.map(...)` performs no mapper calls before consumption and that an iterator's `iter` is itself.

`iterator_take_zero_does_not_touch_source.telos` verifies that `take(0)` consumes no upstream values and executes no mapper callback.

## Consequence for fusion

Rust-style consumer/iterator fusion maps directly to Telos's lazy `Iter` contract.

It cannot be used as semantic justification for changing eager direct collection operations. Eager collection deforestation requires its own proof that intermediate materialization is unobservable for the specific pipeline.

The research must therefore maintain separate lanes:

```text
lazy Iter fusion
eager collection deforestation
```

rather than treating method spelling such as `map` or `filter` as sufficient evidence.
