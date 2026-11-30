# ATTR001.C1 component representation slice handoff

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

## State

P3 and P5 remain `IN_PROGRESS / PARTIAL / UNVERIFIED`. The component API and
its semantic-to-compiler projection are implemented and focused-tested;
represented component execution is not implemented by this slice.

## Takeover

- `LayoutContext.representComponent` accepts the issued
  `DataComponentTarget<D,T>` and records the existing `Represent` effect.
  Its target and representation evidence are checked by the same staging path
  as `represent` for fields.
- The component fixture checks the canonical `DataComponentId`, physical type
  root, and projected recipe. The semantic context test rejects a different
  target and records no effect.
- The class-side dynamic method fixture proves repeated `proceed()` by
  observing two body executions. A class-side getter fixture proves an
  implementation transform changes the result. A separate source fixture
  checks that a class-side hidden-slot request fails during module bytecode
  compilation, before initializer execution. Program entry compilation alone
  prepares the program and does not perform that bytecode compilation.
- The generic `Physical = List<T>` parameter-identity incident INC-03 remains
  open. Do not weaken its assertion, substitute identities by name, or remove
  the representation guard.
- Complete P3's forwarding, open-rest, and effective-publication work before
  activating P5 representation callbacks or claiming runtime physicalization.

## Verification

- `cargo test -p telos-semantic --lib attribute_context::tests`: 4 passed.
- `cargo test -p telos-core --lib represented_data_component_projects_its_checked_physical_type_root`: 1 passed.
- `cargo test -p telos-core --test core dynamic_attribute_mediates_stateless_class_method`: 1 passed.
- `cargo test -p telos-core --test core implementation_attribute_transforms_stateless_class_getter`: 1 passed.
- `cargo test -p telos-core --test core class_side_attribute_rejects_hidden_instance_state_before_execution`: 1 passed.

Commands used `RUSTFLAGS='' RUSTC_WRAPPER=''`. Core tests used a temporary
Universe artifact and state under `/tmp`; the artifact was refreshed after the
Universe source changed. The first component run failed because the new API
was absent. Broad suites and runtime representation execution were not run.
