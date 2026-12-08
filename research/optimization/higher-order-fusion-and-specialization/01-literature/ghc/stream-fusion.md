# HOF-R004 - Stream fusion

Primary reference: Coutts, Leshchinskiy, Stewart, "Stream Fusion: From Lists to Streams to Nothing at All", ICFP 2007.

Current implementation cross-check: haskell/vector master 313568c7ac1f078a385c6efadd7e1f85b2bbbfa9, vector-stream/src/Data/Stream/Monadic.hs.

## Representation

Classic stream fusion uses:

```haskell
data Stream a = exists s. Stream (s -> Step a s) s
data Step a s = Done | Skip s | Yield a s
```

Current vector-stream retains the same structure in monadic form.

## Why Skip matters

The paper's critical implementation property is that stream producers are non-recursive. Filter does not recursively pull until it finds a match; a rejected item becomes Skip. The terminal consumer owns the recursive loop.

Current vector-stream follows this directly:
- map transforms one upstream step;
- filter maps rejected Yield to Skip;
- take adds count state;
- zip uses product/partial-element state;
- folds/searches own recursive consumption.

This exposes simple control flow so inlining/case optimization can erase Step constructors.

## Telos correspondence

Telos already has a public lazy Iter state machine, so a new public stream abstraction is unnecessary.

But current Telos adapters are dynamic objects and FilterIter.next internally loops until it finds a value. That is precisely the sort of recursion stream fusion avoids exposing inside producers.

Keep two internal candidates:

### A. Consumer-passing/direct terminal specialization

Inline/specialize the adapter chain into one terminal loop. Filter becomes a branch/continue. No persistent Step representation.

This matches the Rust result and should be tried first.

### B. Compiler-only Step lowering

Lower proven Iter chains to an internal Yield/Skip/Done state machine with virtual state, then inline and case-simplify it.

This may scale better to zip, flatMap, inspect, nested adapters and resumable state.

## Decision

Do not add a public pipeline IR. Do not rule out a small compiler-only stepper representation. E006-E010 measurements/prototypes must decide between A and B.
