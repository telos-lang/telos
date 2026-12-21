# Tuple conformance cases

Each source declares its test phase and carries its own TelosDoc expectations.
The corpus runs these cases with product optimization disabled and enabled.
The mixed-expansion regression is an additional driver alongside the original
38 cases. The package sources live in `tests/fixtures/modules/tuples/`.

The folders cover construction, access, slicing, projection, reflection,
typing, rejection and optimization. Runtime failures are in `negative/` with
`@!phase.run`. Parse and semantic rejections declare their own phases.

Use the tuple test with `TELOS_CORPUS_CASE=tuples/` to select the group, or
`TELOS_CORPUS_CASE=tuples/negative` to select rejections. Set
`TELOS_CORPUS_MODE=disabled` or `enabled` to select a single product mode.

The independent relation and membership data live in
`telos-semantic/tests/fixtures/tuples/relations.json`. Lookup and slicing
matrices live in `telos-semantic/tests/fixtures/tuples/operations/`. The
semantic tests consume these witnesses. Physical allocation and bytecode
assertions belong in the uninstrumented host tests.
