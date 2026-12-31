# Baseline, 2026-12-30

What was observed while writing this plan. These are planning observations, not run records. [W1](workstreams/W1-evidence-rebaseline.md) must re-acquire anything the paper cites.

Revision: `201284b75` plus uncommitted changes. The driver was the existing `target/debug/telos` (built 2026-12-30).

## What was run

| Check | Result |
|---|---|
| `probes/formal/gate-p3.sh all` (Coq 8.20.1) | 22/22 libraries compile, 236/236 theorems closed; about 8 s |
| `probes/quick_typed_interception_checks.py` | 115 tests, all pass |
| `probes/report_typed_interception_readiness.py` | 7 blockers, several of them false (see [F3](#f3-the-static-audits-report-false-blockers)) |
| `telos check` with the committed `artifacts/universe.telosc` | Fails: native catalog fingerprint mismatch with this driver |
| `telos universe build` to a scratch path | Succeeds in 73 s and gives a driver and artifact that match |
| Handler typing probes with that matched pair | See [F1](#f1-the-checker-accepts-ill-typed-handlers) |
| `telos check` on the Aegis application | 3 errors (see [F4](#f4-the-aegis-application-no-longer-checks)) |
| Existing `core` test binary, `language::typed_interception` | 7 pass, 53 fail, 1 ignored; no evidence either way (see [F8](#f8-the-production-tests-are-blocked-by-unrelated-work)) |

No Rust code was built or changed for this plan. Other work was editing and rebuilding this tree at the same time, so the driver reflects an uncommitted state.

## Findings

### F1. The checker accepts ill-typed handlers

Each program below passes `telos check` and `telos compile` with no errors.

| Handler returns | Declared result | `check` | `run` |
|---|---|---|---|
| `inv.proceed()` | `Arm::Result` (`Int`) | accepted | succeeds |
| `"nope"` | `Arm::Result` (`Int`) | accepted | VM rejects |
| `Dual(result, result)` | `ExposedArm::Result` | accepted | succeeds |
| `Dual<BuildResult>(ExprResult(), StmtResult())`, the paper's mixed pair | `ExposedArm::Result` | accepted | VM rejects |
| `result`, the unmapped source result (Theorem 7) | `ExposedArm::Result` | accepted | VM rejects |
| `"nope"` | `ExposedArm::Result` | accepted | VM rejects |

The gap is wider than interception. This also checks cleanly, and `y` then holds a `String`:

```telos
class C {
  init Self() {}
  f<T>(_ x: T) -> T { "nope" }
}
let c = C()
let y: Int = c.f(1)
```

Ordinary mismatches are still rejected: `let x: Int = "nope"` and `f() -> Int { "nope" }` both report errors.

**Likely cause.** `apply_relation_outcome` ([context.rs:4775](../../../../telos-semantic/src/checker/context.rs)) emits a diagnostic only when a relation is definitively refuted. Comparing `String` with a type parameter is probably `Blocked`, which records a status but reports nothing. This comes from reading the code; it has not been traced.

**Corroboration.** The committed test `transforming_proxy_rejects_site_only_mixed_result` expects the same thing: its comment says the mixed-pair handler "passes static checking". The 15 December receipt for that program also records a clean `check`.

**Why it matters.** The paper says arm indexing "removes the lie without a runtime check". That holds in the calculus. In Telos today, `finish_interception_handler` checks every handler result, and that check is the only thing enforcing the rule.

### F2. The implementation has moved past the paper

| The paper or ledger says | Current source |
|---|---|
| The transforming path is the withdrawn Rekey design | `Rekey` is gone. `Transformation`, `MappedArmOf` and `TransformedSurface` exist in [dispatch.telos](../../../../packages/universe/src/callable/dispatch.telos), and `Proxy.transforming` uses them |
| Transforming tests fail to compile | `transforming_proxy_returns_the_selected_exposed_arm_result` and the mixed-pair control exist, along with generic, aliased and stacked cases |
| A subclass `intercept(around)` is never reached (TI-P4 blocked) | `subclass_intercept_override_is_observed_live` is no longer ignored |
| No symbolic rest stub (TI-P9 blocked) | Positional, labeled, split and whole-pack symbolic proxies have tests |
| Proxy creation cannot be stored in an artifact | `PortableProxyCreationSpecV1` exists, with source-free loading and tamper tests |
| Structural `S` selects on the target class (TI-P1d) | `structural_proven_site_uses_the_compiler_recorded_surface_contract` covers a structural `S` |
| Proven sites carry no caller contract (TI-P1a) | `ExecutableSendSite::Proven` has an optional `caller_contract`; some sites still have none |

Test names show that code exists. They do not promote a claim.

**Still missing in this tree:**

- A non-identity argument map. `Proxy.transforming` rejects it at creation ([proxy.rs:74](../../../../telos-core/src/primitive/proxy.rs)).
- `LowerArguments` and `lowered(using:)`. Both are ratified and neither is in the Universe. An unqualified version survives only in archive commit `0a75a182d`.
- An allocation-free path (TI-E1). Each intercepted call still allocates an `Invocation` and an `Arc<InterceptionCall>`.
- Production traces for anything beyond the four November fixtures.

### F3. The static audits report false blockers

The audits look for fixed strings, and the source has been renamed under them. One example: the portable proxy pool is reported missing although `PortableProxyCreationSpecV1` exists. "Transformation surface missing" is partly right, because only `LowerArguments` is absent. The handler-text blocker fires on requirement names used as keys, not on a text-based lookup path.

The canonical subclaim ledger is stale too. It still lists all eight TI-P2 children as blocked.

### F4. The Aegis application no longer checks

[Aegis](../resources/telos/aegis/README.md) fails in two modules:

- `native_arguments.telos:92` needs the missing argument-map support.
- `scheduling.telos:170` and `:181` report initializer mismatches on overloaded `schedule` calls. The cause is unknown. It is either a stale source or a checker regression.

The older transform fixtures check and compile, but fail at run time because class declarations now need `()`.

### F5. The only timings are debug pilots

The mediated pilot ran a debug build on a shared machine. The native transform's median was about 55 times the direct call (20.8 ms against 0.38 ms per operation). Profiling attributes most of that to rebuilding type metadata during capture. None of these numbers can go in the paper, but they show that cost is a real risk.

### F6. The manuscript contradicts itself

- Section 7.5 says the explicit-forward rule is not modelled. Sections 8 and 11 say it is.
- The conclusion still lists "an updated reference model" as future work. Section 9 reports that model as done.
- Section 4.5, contribution 5 and Appendix B correct an earlier draft that no reader has seen.

### F7. The calculus is narrower than the language it models

Handler programs are straight lists of three instructions: return a value, proceed, return the last result ([TypedInterceptionMachine.v:276](../../probes/formal/TypedInterceptionMachine.v)). A handler cannot inspect a result and decide what to do next, so retry and memoization cannot be expressed. Typing is also stated for one event at a time, while real handlers are generic over every `Site` and `Arm`. A reviewer will find both quickly.

### F8. The production tests are blocked by unrelated work

All 53 failures have the same cause. The Universe module `collection.bytes` does not pass the checker in that binary ("throw requires the final Error.raise() witness"), so the fixtures never compile. The files involved have uncommitted edits. The failures say nothing about interception, and neither do the seven passes, most of which only expect a rejection. A clean revision is needed before any production evidence can be collected.

## Reproduce

From the repository root:

```bash
PATH=$HOME/.opam/telos-coq/bin:$PATH research/paper/probes/formal/gate-p3.sh all
```

```bash
python3 research/paper/probes/quick_typed_interception_checks.py
```

```bash
target/debug/telos universe build --state /tmp/ti-uni/state --output /tmp/ti-uni/universe.telosc
```

For the F1 probes, save this as `src/main.telos` next to a `src/.telos` containing `expose .main`. Then run `check`, `compile` and `run` against that Universe.

```telos
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

class Target {
  init Self() {}
  compute(_ n: Int) -> Int { n }
}
class Gate { init Self() {} }

impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let got = inv.proceed()
    "nope"
  }
}
let proxy = Proxy(of: Target(), via: Gate())
let out = proxy.compute(1)
```

The transforming cases substitute the handler result in `DUAL_BUILDER_PRELUDE` from [typed_interception.rs](../../../../telos-core/tests/core/language/typed_interception.rs).
