# F-008: dispatch tests write to bare `_val` fields that the checker treats as immutable

**Status:** investigating.
**Index:** [README](../README.md). **Run:** [2026-10-31 partial run](../2026-10-31-telos-partial-run-s01-member-const.md).

## Symptom

`compiler_declaration_dispatch::test_dispatch_setter_name_put_value` fails with:

```text
called `Result::unwrap()` on an `Err` value: "cannot assign to `const` field '_val' outside a constructor."
```

Location: `telos-core/tests/core/compiler/declaration_dispatch.rs:439`.

## Analysis

- The test source declares `_val` bare, then assigns `_val = v` inside the setter `val=(_ v)`. Under the current field rules, a bare `_field` is immutable. Mutable storage is `mut _field`.
- The message comes from field-mutability checking. The S01 change does not touch that code, so the failure is most likely a test written before the `_field` / `mut _field` split.
- Two other failures in the same file show the same shape and are not yet confirmed: `test_dispatch_subscript_getter_and_setter` and `test_subscript_getter_and_setter_do_not_trigger_duplicate_selector`.

## Reproduction

```bash
cargo test -p telos-core --test core -- --exact compiler_declaration_dispatch::test_dispatch_setter_name_put_value
```

Run through cargo. A direct run of the test binary skips `RUST_MIN_STACK` and overflows the stack.

## Ruled out

- The member `const` parse path: the test source has no `const` member.
- A stack overflow: the overflow seen during the probe came from running the binary directly, not from the test.

## Next steps

1. Confirm the other two dispatch failures show the same message.
2. Check the same command at `d70b637c8` to see whether the failure is pre-existing.
3. If the mutable setter is intended, change the test source to `mut _val` and re-run. If not, rewrite the test around a constructor or an explicit mutable field.
