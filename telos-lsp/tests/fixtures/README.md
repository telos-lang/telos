# LSP fixtures

Markers are `/*@name*/`. `tests/support/fixture.rs` removes them before sending source to Telos and records their UTF-16 cursor positions.

Prefer complete source such as:

```telos
person./*@completion*/greet()
```

Only `incomplete/` is intentionally malformed.

`workspace/` paths are semantically significant; do not flatten that directory.
