# Closure representation and invocation

[MIR builder as_rvalue.rs](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/compiler/rustc_mir_build/src/builder/expr/as_rvalue.rs#L245-L344): closure expression has closure_id, args, upvars, fake_reads. Fake reads are emitted before operands to preserve borrow-checking information. Each capture becomes an operand: places consumed by copy/move directly, borrow captures lowered through operand/borrow helpers. The result is Rvalue::Aggregate(AggregateKind::Closure(def_id,args), operands). Coroutine variants are separate. This is a typed aggregate, not a mandatory heap allocation.

Conceptual representation (not rustc struct definitions):
```text
ClosureType = definition identity + generic arguments
ClosureValue = ordered capture operands
Call = resolved Fn implementation + receiver/environment + argument tuple
```

[Fn traits](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/library/core/src/ops/function.rs#L70-L79), [FnMut](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/library/core/src/ops/function.rs#L150-L166), [FnOnce](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/library/core/src/ops/function.rs#L240-L250) distinguish shared, mutable and consuming receiver conventions; the actual call methods use rust-call ABI and tupled arguments. A closure implementing Fn can also satisfy FnMut/FnOnce via the trait hierarchy. Captures by move do not necessarily force FnOnce-only; actual use of captures matters. The MIR inliner checks RustCall tuple/receiver compatibility before importing a body.

A closure with no captures can have zero-sized representation; the pair_fold probe unoptimized MIR passes a zero-sized closure constant. Concrete capturing closures in pipeline MIR have fields referencing threshold/factor. The dynamic probe accepts borrowed dyn FnMut objects: optimized IR contains separate data and vtable pointers and loads two callback entries. Borrowed trait objects need not allocate on heap; dynamic dispatch is distinct from closure allocation.

Telos correspondence: canonical block code plus runtime capture cells, environment and home context must remain distinct. Existing Closure and Block wrappers are not necessary solely because a callback exists, but may be required by observable block semantics. Investigate exact specialized entry with explicit proven captures instead of treating all closures as trait objects or introducing Rust's ownership model.
