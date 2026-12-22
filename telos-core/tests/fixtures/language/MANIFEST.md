# Language corpus manifest

The table records source drivers by their most specific registered directory. Counts describe files and do not establish passing execution. Drivers in `pending/` are retained for investigation and excluded from execution.

**1040 drivers**, 39 registered directories, 1 imported helpers.

| Directory | Cargo selector | Parse | Check | Compile | Run | Pending |
|---|---|---:|---:|---:|---:|---:|
| `arithmetic` | `corpus::arithmetic` | 0 | 9 | 0 | 44 | 0 |
| `bindings` | `corpus::bindings` | 0 | 3 | 0 | 23 | 0 |
| `booleans` | `corpus::booleans` | 0 | 0 | 0 | 9 | 0 |
| `bytes` | `corpus::bytes` | 0 | 3 | 0 | 12 | 0 |
| `classes` | `corpus::classes` | 19 | 9 | 0 | 92 | 0 |
| `classes/implementations` | `corpus::classes_implementations` | 0 | 0 | 0 | 2 | 0 |
| `classes/traits` | `corpus::classes_traits` | 0 | 0 | 0 | 3 | 0 |
| `collections` | `corpus::collections` | 6 | 15 | 0 | 127 | 0 |
| `collections/ranges` | `corpus::collections_ranges` | 0 | 0 | 0 | 21 | 0 |
| `concurrency` | `corpus::concurrency` | 0 | 8 | 0 | 97 | 2 |
| `control_flow` | `corpus::control_flow` | 0 | 0 | 0 | 18 | 0 |
| `control_flow/loops` | `corpus::control_flow_loops` | 0 | 0 | 0 | 1 | 0 |
| `data` | `corpus::data` | 1 | 5 | 0 | 21 | 0 |
| `decorators` | `corpus::decorators` | 3 | 5 | 0 | 8 | 0 |
| `dispatch` | `corpus::dispatch` | 0 | 13 | 0 | 63 | 0 |
| `dispatch/dnu` | `corpus::dispatch_dnu` | 0 | 0 | 0 | 4 | 0 |
| `errors` | `corpus::errors` | 0 | 2 | 0 | 28 | 0 |
| `functional` | `corpus::functional` | 0 | 0 | 0 | 12 | 0 |
| `functions` | `corpus::functions` | 0 | 1 | 0 | 31 | 0 |
| `indexing` | `corpus::indexing` | 0 | 0 | 0 | 13 | 0 |
| `iteration` | `corpus::iteration` | 0 | 3 | 0 | 37 | 0 |
| `iteration/protocols` | `corpus::iteration_protocols` | 0 | 0 | 0 | 5 | 0 |
| `lexical` | `corpus::lexical` | 15 | 1 | 0 | 12 | 0 |
| `math` | `corpus::math` | 0 | 0 | 0 | 5 | 0 |
| `membership` | `corpus::membership` | 0 | 0 | 0 | 20 | 0 |
| `option` | `corpus::option` | 0 | 7 | 0 | 30 | 0 |
| `option/combinators` | `corpus::option_combinators` | 0 | 0 | 0 | 9 | 0 |
| `path` | `corpus::path` | 0 | 3 | 0 | 2 | 0 |
| `patterns` | `corpus::patterns` | 0 | 1 | 0 | 4 | 0 |
| `random` | `corpus::random` | 0 | 0 | 0 | 2 | 0 |
| `reflection` | `corpus::reflection` | 0 | 0 | 0 | 8 | 0 |
| `reflection/methods` | `corpus::reflection_methods` | 0 | 0 | 0 | 1 | 0 |
| `streams` | `corpus::streams` | 0 | 0 | 0 | 10 | 0 |
| `strings` | `corpus::strings` | 0 | 3 | 0 | 28 | 0 |
| `system` | `corpus::system` | 0 | 0 | 0 | 9 | 0 |
| `time` | `corpus::time` | 0 | 4 | 0 | 38 | 0 |
| `tuples` | `tuples::tuple_cases_in_both_product_modes` | 1 | 13 | 0 | 25 | 0 |
| `typing` | `corpus::typing` | 0 | 2 | 0 | 2 | 0 |
| `values` | `corpus::values` | 0 | 0 | 0 | 9 | 0 |

## Namespace inventory

| Namespace | Drivers |
|---|---:|
| `arithmetic.negative` | 19 |
| `arithmetic.operators` | 33 |
| `arithmetic.special_values` | 1 |
| `bindings.core` | 20 |
| `bindings.negative` | 6 |
| `booleans.core` | 6 |
| `booleans.negative` | 3 |
| `bytes.core` | 5 |
| `bytes.negative` | 10 |
| `classes.declarations` | 54 |
| `classes.fields` | 2 |
| `classes.fields.initialization` | 1 |
| `classes.implementations` | 2 |
| `classes.inheritance` | 18 |
| `classes.metaclass` | 7 |
| `classes.negative` | 38 |
| `classes.traits` | 3 |
| `collections.buffer_vector` | 1 |
| `collections.indexed_dict` | 1 |
| `collections.list` | 16 |
| `collections.literals` | 27 |
| `collections.map` | 25 |
| `collections.mutable_bag` | 1 |
| `collections.negative` | 38 |
| `collections.ordered_set` | 1 |
| `collections.ranges` | 21 |
| `collections.record` | 1 |
| `collections.sequence` | 28 |
| `collections.sequence.negative` | 2 |
| `collections.set` | 2 |
| `collections.string_builder` | 1 |
| `collections.tuple` | 4 |
| `concurrency.async` | 1 |
| `concurrency.control` | 13 |
| `concurrency.fibers` | 1 |
| `concurrency.futures` | 29 |
| `concurrency.legacy_fibers` | 34 |
| `concurrency.negative` | 14 |
| `concurrency.pending` | 2 |
| `concurrency.scheduling` | 11 |
| `control_flow.conditionals` | 10 |
| `control_flow.loops` | 7 |
| `control_flow.negative` | 2 |
| `data.adts` | 14 |
| `data.negative` | 6 |
| `data.products` | 1 |
| `data.static_data` | 5 |
| `data.variant_execution` | 1 |
| `decorators.core` | 7 |
| `decorators.negative` | 9 |
| `dispatch.dnu` | 4 |
| `dispatch.family` | 22 |
| `dispatch.inline_cache` | 3 |
| `dispatch.legacy_selectors` | 1 |
| `dispatch.messages` | 17 |
| `dispatch.negative` | 18 |
| `dispatch.rest` | 9 |
| `dispatch.typed_routes` | 6 |
| `errors.core` | 25 |
| `errors.negative` | 5 |
| `functional.core` | 12 |
| `functions.closures` | 18 |
| `functions.module_functions` | 9 |
| `functions.negative` | 5 |
| `indexing.core` | 7 |
| `indexing.negative` | 6 |
| `iteration.iterators` | 7 |
| `iteration.loops` | 19 |
| `iteration.negative` | 14 |
| `iteration.protocols` | 5 |
| `lexical.core` | 12 |
| `lexical.negative` | 16 |
| `math.complex` | 1 |
| `math.elementary` | 1 |
| `math.foundation` | 1 |
| `math.integer` | 1 |
| `math.special_values` | 1 |
| `membership.core` | 20 |
| `option.absence` | 19 |
| `option.combinators` | 9 |
| `option.construction` | 8 |
| `option.matching` | 3 |
| `option.negative` | 7 |
| `path.core` | 2 |
| `path.negative` | 3 |
| `patterns.core` | 2 |
| `patterns.negative` | 1 |
| `patterns.nominal_products` | 1 |
| `patterns.type_membership` | 1 |
| `random.foundation` | 2 |
| `reflection.core` | 8 |
| `reflection.methods` | 1 |
| `streams.core` | 9 |
| `streams.negative` | 1 |
| `strings.characters` | 1 |
| `strings.interpolation` | 4 |
| `strings.negative` | 11 |
| `strings.operations` | 9 |
| `strings.text_model` | 6 |
| `system.core` | 4 |
| `system.negative` | 1 |
| `system.output` | 4 |
| `time.core` | 13 |
| `time.negative` | 29 |
| `tuples.access` | 3 |
| `tuples.construction` | 11 |
| `tuples.negative` | 16 |
| `tuples.optimization` | 1 |
| `tuples.projection` | 3 |
| `tuples.reflection` | 3 |
| `tuples.slicing` | 1 |
| `tuples.typing` | 1 |
| `typing.negative` | 1 |
| `typing.soundness` | 1 |
| `typing.soundness.negative` | 2 |
| `values.core` | 8 |
| `values.output` | 1 |

## Imported helpers

- `classes/lib/point_holder.telos`

## Selection and verification

Run `cargo test -p telos-core --test language-corpus corpus::corpus_inventory -- --exact` to authenticate headers and check inventory. Run `corpus::corpus_selection_rules` for selector boundary checks.

Set `TELOS_CORPUS_GROUP` to comma-separated namespace prefixes or `TELOS_CORPUS_CASE` to relative paths. A namespace prefix matches the whole namespace or a descendant separated by a dot. See [the test guide](../../README.md) for commands.
