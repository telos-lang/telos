# Rank 15 — opt.bytecode.interpreter-frame-registerization (slice A): Interpreter Frame Hot-Loop Copy Experiment (Reverted)

- **Ticket:** `opt.bytecode.interpreter-frame-registerization` Stage A (`docs/workflow/tasks/open/opt.bytecode.interpreter-frame-registerization.md`)
- **Status:** `CLOSED_NO_CHANGE` (compiler-effective registerization; explicit `frame_index` indexing regressed)
- **Measured on:** `feat/const-data` (`7c441349ce+`)

## Experiment
Replaced `let frame = *self.frames.last().unwrap();` and `self.frames.last_mut().unwrap().ip += 1;` in `VM::run_until_inner` (`telos-core/src/vm/dispatch.rs`) with a scoped `frame_index = self.frames.len() - 1` read of `(frame.closure, frame.ip, frame.stack_offset)` and `self.frames[frame_index].ip = ip + 1;`.

## Verification & Release Ecom Benchmark
- Unit tests: `RUSTFLAGS='' cargo test -p telos-core --lib vm::dispatch::tests` -> 12 passed, 0 failed.
- Timed Release Ecom (`./target/release/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --lib --offline`):

| Benchmark | Phase 2 Baseline | `opt.bytecode.interpreter-frame-registerization (slice A)` Run 1 | `opt.bytecode.interpreter-frame-registerization (slice A)` Run 2 | Delta vs Baseline |
|---|---:|---:|---:|---|
| `pricingEnterpriseBatch` | 214.37 ms/iter | 233.75 ms/iter | 230.07 ms/iter | +15.70 to +19.38 ms (+7.3% to +9.0% slower) |
| `pricingStressBatch` | 2128.50 ms/iter | 2284.67 ms/iter | 2287.58 ms/iter | +156.17 to +159.08 ms (+7.3% to +7.5% slower) |
| `signedFiscalRoundingBatch` | 125.54 ms/iter | 138.71 ms/iter | 132.22 ms/iter | +6.68 to +13.17 ms (+5.3% to +10.5% slower) |

## Conclusion
LLVM already eliminates the dead fields of `*self.frames.last().unwrap()` via SROA, whereas indexing `self.frames[frame_index]` introduced an extra bounds check in the dispatch prefix and `InvokeLocal`/`InvokeConst`. Per `opt.bytecode.interpreter-frame-registerization` ("If assembly already keeps only the needed fields in registers and timing is neutral, close opt.bytecode.interpreter-frame-registerization as compiler-effective registerization"), the change was reverted.
