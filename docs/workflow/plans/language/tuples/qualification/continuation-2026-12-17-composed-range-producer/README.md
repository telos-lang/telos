# Composed getter and RangeSlice producer authority

Baseline 08088fb944b6c39bfe2d0e97c4ff3c940a99dd1b on the isolated
feat/stable-tuples-pack-authority-candidate. No new wire schema, compiler,
or runtime behavior is introduced by this qualification slice.

Source-backed checked fixture:
```telos
fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }
class Probe {
    Self.run(_ p: (Int, String), _ spare: (Int, String), _ l: (name: Symbol, ready: Bool)) -> (Int, Int, name: Symbol, ready: Bool) {
        return complete(7, *p.positionals[0..1], **l)
    }
}
```

Independently constructed executable instructions and exact semantic recipe
roots exercise the production ordering: validate_tuple_at_literal_sites
then validate_checked_pack_call_environments. The checker must publish both
ordered projection edges and the mandatory RangeSlice observation. The
actual getter, receiver, range key, endpoint constants, exact descriptor
roots, and final pack mutation must agree. Nine controlled mutations are
rejected: literal payload, same-typed receiver, getter selector, upper
endpoint value, inclusivity flag, missing descriptor, incorrect receiver
slot, wrong upper endpoint recipe, and slice selector.

Debug cargo test -p telos-core --lib stable_tuple_checked_pack -- --nocapture
passed 5/5. Existing sccache configuration and shared target retained;
CARGO_INCREMENTAL=0 RUST_MIN_STACK=33554432. No release build.

This qualifies the composed chain at the independent executable producer
boundary, not compiler-emitted image capture, actual RangeSlice VM
execution, full package admission or source-denied execution. V74 is
still a proposed allocation. V47 foreign-provider gate unchanged.
