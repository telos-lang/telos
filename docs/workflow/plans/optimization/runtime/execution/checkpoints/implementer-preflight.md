# Runtime optimization implementer preflight

Run this checklist before starting any RTO implementation patch.

## 1. Establish source state

Record:

```text
branch
HEAD
dirty-tree status if local
Cargo.lock hash
relevant feature flags
Universe/artifact revision
```

The planning source anchor is not authority over later code.

## 2. Re-read the canonical owner

Use `analysis/canonical-program-map.md`.

Examples:

- bilateral operator change -> LANG003;
- data/product change -> LANG005;
- DispatchKey -> PERF004;
- GC -> MEMM001/opt.heap.guest-allocation-and-collection;
- source-free metadata -> artifact programs.

Do not implement from RTO prose alone when a canonical program already owns semantics.

## 3. Re-read named symbols

Use `analysis/source-symbol-index.md`.

Confirm:

- symbol still exists;
- responsibility has not moved;
- plan assumption is still true.

If current source already implements the proposed work, update/close the ticket instead of duplicating it.

## 4. Capture before evidence

At minimum:

- focused disassembly/counter output;
- mechanism microbenchmark;
- relevant Ecom benchmark;
- release profile if the patch is nontrivial.

The before run must use the same benchmark protocol intended for after.

## 5. Write the semantic authority statement

Before code, write 3–10 lines answering:

```text
What fact lets this fast path skip generic work?
Who proves that fact?
How is it represented at runtime?
What invalidates it?
What generic fallback runs on invalidation?
```

If these questions cannot be answered, the patch is not ready.

## 6. Bound the patch

Prefer one mechanism per patch.

Good examples:

- predecode fixed ordinary invocation layout;
- specialize one Int operator;
- cache one exact live Family target by world generation;
- eliminate duplicate Data descriptor lookup;
- eliminate the full CallFrame source copy before considering local IP.

Avoid combining:

- call-site schema + direct call + DispatchKey;
- numeric quickening + frame rewrite;
- product-optimizer changes + new Value tag + GC rewrite.

Attribution matters.

## 7. Define structural acceptance before timing

Examples:

```text
selector decode count per warm fixed call -> 0
generic bilateral probes for specialized site -> 0 on valid fast path
Family hierarchy lookup -> 0 on cache hit
Data descriptor lookup -> one or zero, not duplicated
reactor OS poll -> not per opcode
Money materialization count -> reduced by N
```

Timing is secondary to proving the mechanism changed.

## 8. Add forced fallback tests

A fast path that never exercises its miss path is not verified.

Force:

- method/world invalidation;
- wrong numeric operand;
- reflected candidate;
- generic Data specialization;
- represented storage;
- fiber switch;
- reactor race;
- GC.

depending on ticket.

## 9. Preserve source-free parity

If executable metadata changes, run or add a source-denied artifact test before declaring completion.

No hidden source/checker fallback.

## 10. Reprofile after success

A successful optimization changes the bottleneck.

Update:

- RTO status;
- counter ranking;
- next ticket priority.

Do not automatically implement the next original ticket.
