# Weave benchmark results

> Inherited from `packages/weave`. These measurements do not include the
> `weave-composable-api` namespace copy and are not its performance baseline.

Measured 2026-11-20 in `/Users/altunhasanli/telos-lang/.worktrees/next` on an
Apple M1 Pro, macOS 26.5. The worktree was initially at `31ac4c8f3`; it moved
to `5483f1931` during the run. The benchmark scripts and `weave` source were
unchanged between those revisions. Archon's package builder sets
`CompileMode::Debug`, so these numbers describe the debug portable VM.

## Method

The normal `archon bench --bench <name>` run included unrelated benchmark
modules in the same development world. The artifact's module inventory
contained every benchmark module, and the VM initializes modules in dependency
order. I therefore used a temporary copy of `packages/weave` and exposed one
benchmark module at a time. No benchmark source or harness changes were made
in the worktree.

The stock harness uses 20,000 operations per round and seven rounds for
`Bench.micro`. That was impractical for interception: the first wrapped call
took over five minutes without finishing at that sample size. The full
interception table below uses 10 operations, three rounds, and two warmups;
dispatch uses 100 operations, five rounds, and ten warmups. Reflection uses
100 operations and five rounds for micro rows, with lower counts for its
explicit `Bench.run` cases. These reduced samples are directional and are not
release measurements.

Fields below are median nanoseconds per operation (ns/op), with the observed
best/worst range and drift percentage. The tables preserve what printed in the
`##bench` records; they do not imply precision beyond the short samples.

## Interception overhead

| Case | Median ns/op | Best–worst ns/op | Drift |
|---|---:|---:|---:|
| Direct send | 48,916 | 40,495–49,691 | 82% |
| No-op interceptor ×1 | 32,084,287 | 31,229,066–43,240,283 | 138% |
| No-op interceptor ×2 | 62,721,029 | 62,492,975–64,631,404 | 97% |
| No-op interceptor ×4 | 123,385,566 | 122,839,691–124,359,754 | 100% |
| No-op interceptor ×8 | 250,981,391 | 248,653,870–263,022,437 | 104% |
| No-op interceptor ×16 | 502,838,645 | 500,181,787–528,243,962 | 99% |
| No-op interceptor ×32 | 1,006,706,754 | 999,593,637–1,035,736,666 | 103% |
| Aspect: no-op | 32,228,025 | 31,106,770–33,677,333 | 92% |
| Timing, failure-aware | 32,531,304 | 32,338,845–32,630,400 | 100% |
| Timing, lean | 32,183,166 | 32,147,100–35,608,900 | 110% |
| Tracing, message materialized | 35,071,258 | 34,109,425–38,099,833 | 89% |
| Spy, growing log | 31,919,095 | 31,555,370–32,161,808 | 98% |
| Memoize hit | 34,653,441 | 34,278,300–34,831,120 | 99% |
| Retry success | 31,661,883 | 31,179,050–31,721,250 | 101% |
| Circuit breaker, closed | 32,385,787 | 32,007,720–32,775,758 | 102% |
| Rate limiter, admitting | 32,781,208 | 31,602,416–35,799,233 | 113% |
| Contracts, empty | 31,750,683 | 31,652,404–32,143,608 | 98% |
| Five-layer stack, memoized hit | 285,953,087 | 285,736,116–286,400,925 | 100% |

The printed no-op/direct ratio was 65,884%, or about 659×. The per-layer
overhead stayed near 31.4 ms across depths 1–32 in this sample.

## Dispatch paths

| Case | Median ns/op | Best–worst ns/op | Drift |
|---|---:|---:|---:|
| Direct send | 27,328 | 26,490–28,587 | 92% |
| Typed `send<C>` | 32,994 | 32,562–35,882 | 90% |
| Dynamic send | 27,289 | 26,934–29,729 | 91% |
| Prebuilt `Message#send(to:)` | 58,050 | 56,942–58,282 | 97% |
| `resolveDynamic` only | 605,408 | 538,838–681,839 | 111% |
| Prebuilt `DynamicMethod#invoke` | 74,497 | 73,162–75,513 | 101% |
| Allocate message, then send | 121,841 | 120,512–122,573 | 100% |
| `Send.erased` | 213,001 | 209,844–277,502 | 102% |
| Composite, second delegate | 2,310,047 | 2,282,177–2,367,275 | 97% |
| Multimethod, cached arm | 797,923 | 794,873–805,251 | 99% |
| Multimethod, cache cleared each call | 131,228,821 | 130,449,558–133,977,715 | 100% |
| Registry, cached binding | 944,439 | 834,249–1,490,055 | 124% |
| Build `MethodIndex` | 9,313,739 | 7,883,493–10,112,882 | 105% |
| `MethodIndex` lookup | 128,733 | 109,249–255,255 | 117% |

## Reflection and reification

An isolated stock-size run (20,000 × 7) completed these two descriptor rows
before the next row failed:

| Case | Median ns/op | Best–worst ns/op | Drift |
|---|---:|---:|---:|
| `TypeDescriptor(of: Int)` | 33,009 | 32,677–35,821 | 100% |
| `TypeDescriptor(of: List<Int>)` | 68,707 | 63,785–74,936 | 99% |

`TypeDescriptor.reflect<Map<String, List<Int>>>` then failed at runtime:
`generic type T cannot be reified exactly: Blocked(UndeclaredHead(... universe::traits::Hash ...))`.
For diagnostic coverage, I reran the remaining cases in the reduced harness,
omitting only that failing row in the temporary copy.

| Case | Median ns/op | Best–worst ns/op | Drift |
|---|---:|---:|---:|
| `TypeDescriptor(of: Int)` | 34,044 | 32,705–35,942 | 95% |
| `TypeDescriptor(of: List<Int>)` | 65,880 | 63,785–69,056 | 97% |
| Descriptor equality, interned | 607,720 | 598,156–618,337 | 102% |
| `surface(viewedFrom:)`, small | 911,361 | 837,816–977,750 | 106% |
| `surface(viewedFrom:)`, large | 2,321,912 | 2,310,738–2,495,123 | 99% |
| Surface lookup, small | 51,125 | 50,776–52,619 | 96% |
| Surface lookup, large | 62,094 | 60,518–62,600 | 96% |
| Surface rest resolution, large | 167,226 | 167,070–170,555 | 100% |
| `isSubtype`, nominal hit | 31,576,299 | 30,769,302–38,686,451 | 122% |
| `is`, nominal | 23,094 | 18,485–24,660 | 90% |
| `is`, protocol | 31,017,395 | 30,642,107–32,644,107 | 97% |
| Protocol conformance agrees with `is` | 73,847,964 | 72,768,798–81,183,175 | 100% |
| `SurfaceCompat.between`, VM relation | 346,443,795 | 337,649,761–358,738,460 | 101% |
| `SurfaceCompat.oracle`, Telos side | 458,671,072 | 456,752,769–461,505,657 | 99% |
| `TypeText.render(List<Int>)` | 2,403,497 | 2,343,177–2,868,887 | 118% |
| `TypeText.surface`, large | 108,220,746 | 96,765,633–129,466,257 | 119% |
| `Mirror.of(accounts).selectors` | 14,782,107 | 14,010,196–19,028,749 | 94% |
| `MethodIndex.of(Accounts)` | 14,581,899 | 13,801,979–18,290,678 | 132% |
| Inspector, depth 1 on Circle | 13,549,514 | 12,238,443–16,019,747 | 84% |
| Inspector, depth 3 on Accounts | 21,475,548 | 21,090,824–22,195,577 | 102% |

## Memory churn

The reduced proxy churn scenario completed at 300 operations, five rounds, and
30 warmups:

| Case | Median ns/op | Best–worst ns/op | Drift |
|---|---:|---:|---:|
| Proxy churn, create/call/drop | 32,532,575 | 32,270,258–33,706,954 | 100% |

The 16-layer churn case was omitted because the separate layer benchmark
already measured about 31 ms per layer. A longer memoization-churn sample ran
for roughly six minutes without producing a result and was stopped. A second
pass used 10 operations, three rounds, and two warmups for the remaining cases:

| Case | Median ns/op | Best–worst ns/op | Drift |
|---|---:|---:|---:|
| Proxy churn, create/call/drop | 31,616,391 | 31,550,029–31,622,375 | 100% |
| Memoization churn, unique keys | 47,627,783 | 39,183,954–56,766,533 | 144% |
| Tracer without clear | 32,334,904 | 32,332,120–32,372,695 | 99% |
| Tracer with clear | 32,402,504 | 32,232,383–33,827,645 | 104% |
| `TypeDescriptor(of:)` churn | 71,570 | 69,854–77,737 | 97% |
| Snapshot churn | 11,955,150 | 11,897,658–12,007,279 | 99% |
| Mirror churn | 105,575,875 | 102,936,612–105,873,283 | 97% |
| Histogram churn | 31,772,970 | 31,753,700–32,578,095 | 97% |

The short run retained 32 memo entries (capacity 256), 32 tracer entries before
clear, and one histogram selector. These counts include the two warmups and
are not a memory-leak test. Peak RSS was not collected.

## Expected shape checks

| Expected shape from `docs/DESIGN.md` | Result |
|---|---|
| Per-layer cost stays constant as depth grows | Holds in the short sample: about 31.4 ms/layer from depth 1 through 32. |
| `LeanTiming` < `Timing` < `Tracing` ≈ `Spy` | Partly holds: LeanTiming < Timing < Tracing; Spy measured below Tracing by about 9%, so the full ordering fails in this sample. |
| Dispatch rows 4–7 distinguish lookup, invoke, and message allocation | Holds: 605 μs lookup, 74 μs invoke, 58 μs prebuilt send, 122 μs allocated message plus send. |
| Surface lookup is cached per world; large vs small shows copy cost | Directionally holds: repeated query drift was 106% small and 99% large; large surface cost 2.55× small. |
| Tracer grows linearly without clear, stays flat with clear; other memory cases stay flat | Not established by 10 × 3 samples. Memo churn drift was 144%; peak RSS and a longer growth curve were not measured. |

## Published comparison

Hazelcast's 2025 JMH article reports 0.5 ns/op for direct access, 6.5 ns/op
for a simple reflective call, 4.1 ns/op for `MethodHandle.invoke`, and 2.7
ns/op for `invokeExact` with a primitive result. Its workload is a synthetic
Java method-access benchmark, not a like-for-like Telos VM test:
[Turbocharging Java Reflection Performance with MethodHandle](https://hazelcast.com/blog/turbocharging-java-reflection-performance-with-methodhandle/).

A separate 2017 JMH suite reports roughly 9–11 ns/op for warmed reflective
method invocation and 0.24–0.39 μs/op for cached `Class.getMethod()` lookup.
The author documents a flaw in the lookup benchmark: it repeatedly looks up
the same method, which may benefit from caching. Its hardware and JDK are also
old, so the numbers are context, not a current Java baseline:
[JVM dynamic invocation benchmark results](https://github.com/martinmo/dynvoke-jmh-benchmark/blob/master/results.md).

These published figures are native/JIT Java measurements. The local results
come from Archon's debug portable VM on an M1 Pro, use a different benchmark
harness, and several use short samples. Raw ratios would be misleading. The
within-Telos results do show a large cost for interceptors and uncached
reflection, but they do not yet establish optimized-runtime performance.

## Still outstanding

- `memory_churn` uses short samples for most rows; its long memoization sample
  did not finish, and the 16-layer churn row was omitted.
- The default-size dispatch run stopped during the uncached multimethod row;
  results above are from the reduced isolated rerun.
- The stock reified `Map<String, List<Int>>` descriptor case fails at runtime,
  so it has no timing result.
- No release-mode comparison or equivalent Telos-vs-Java workload has been
  measured.
