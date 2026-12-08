# Closure capture inference

Source [upvar.rs](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/compiler/rustc_hir_typeck/src/upvar.rs): type checker determines captures from use of places, rather than assuming entire enclosing binding is captured.

[analyze_closure](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/compiler/rustc_hir_typeck/src/upvar.rs#L165-L255) extracts closure definition and generic arguments, constructs InferBorrowKind delegate and uses ExprUseVisitor.consume_body. Capture information records borrows, moves and mutations. Explicit captures are also processed. The source introduction describes borrow-kind escalation immutable -> unique immutable -> mutable; capture-by-value is a separate mode, not simply another borrow. Coroutines have extra rules; this checkpoint focuses on synchronous closures.

[compute_min_captures](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/compiler/rustc_hir_typeck/src/upvar.rs#L791-L883) groups by root HIR variable and maintains minimal captured places. For each new place, remove existing descendants if the new place is an ancestor, merge capture info with appropriate truncation; otherwise merge into equal/ancestor capture if present, or retain disjoint projection. The invariant is that no retained capture is a strict ancestor of another under the same root. Capture mutability and mode must be reconciled during merging. This avoids both redundant fields and unsound partial ownership. The complete edition compatibility, precision restrictions, drop ordering and coroutine paths are outstanding.

Original algorithm outline:
```text
collect use events (root, projection path, access kind)
adjust path and capture mode to language legality
for each event under root:
    merge equal/ancestor path with stronger use
    or remove descendant paths and merge into new ancestor
    or append independent path
publish minimum capture set
```
Cost: per-root list scans can be quadratic in number of disjoint capture candidates; not a claim of overall measured compiler complexity. Use canonical IDs and projection paths; do not infer from spelling.

Probe: edition 2024 move closure capturing pair.0 only. Unoptimized MIR explicitly creates the tuple but captures only its first i64 field. Optimized IR is add x, 3; y unused. This separates capture precision from later aggregate/closure elimination.

Telos: reuse existing binding identity and capture semantics; only project immutable product leaves where checks and capture timing are safe. Mutable bindings are shared cells, not Rust references or by-value snapshots. Capture proof must account for nonlocal return/home token, context, reentry, fibers and GC. See IASR VirtualShapePlan for candidate leaf sources; no duplicate shape domain.
