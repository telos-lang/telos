# ATTR001.C1.P3 — Partial implementation handoff

Status: IN_PROGRESS. Completion: PARTIAL. Verification: UNVERIFIED for P3 as a whole.

## Established slice

Bilateral direct and reflected source sends publish separate instruction-indexed
`ExecutableSendSite` rows. `TryInvokeExact` activates the selected method through
`call_selected_method_at_site`, retaining its binding and frozen world. The
existing metadata-pool relocation loop handles both ordinary and bilateral rows.
The reflected-only lowering branch uses the reflected orientation.

The source regression checks the declared caller surface with subclass receivers
and asserts results for direct, reflected-only, and direct-decline/reflected
fallback sends. A missing relocation initially produced unavailable membership
evidence; extending the existing relocation loop resolved that failure.

## Verification acquired

All commands used `RUSTFLAGS=''`:

- `cargo test -p telos-core --test core bilateral_dynamic_attribute_preserves_declared_caller_surface -- --nocapture`: 1 passed.
- `cargo test -p telos-core --test core modules_universe::dynamic_attribute_mediators_repeat_proceed_forward_and_mutate_hidden_slots -- --nocapture`: 1 passed.
- `cargo test -p telos-core --test core modules_universe::implementation_attributes_execute_chains_replacements_and_providers -- --nocapture`: 1 passed.
- `cargo test -p telos-core --test core language::native_decline:: -- --nocapture`: 19 passed.

No workspace or release certification was run. No unsupported-shape guard was
removed. Executable schema and bytecode operands were unchanged.

## Remaining work

G2 still needs constrained generic bilateral coverage and a mediated first
candidate that declines. T2 target-certified forwarding, T4 dynamic rest, T5
class-side mediation, and T6 frozen effective publication closure remain open.
The checkpoint records pre-existing architectural stops for T2, T4, and T6;
resolve those under the consultation protocol before changing their authority
boundaries. P5 must wait for P3 acceptance.
