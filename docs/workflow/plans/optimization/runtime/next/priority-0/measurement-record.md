# Priority 0 measurement record

The subject is the working copy in `consolidation-candidate`, on `candidate/foundational-consolidation-20261216`. [Starting state](before.txt) records the revision, dirty diff digest, machine, power, free space and compiler. [File digests](edits.csv) separate these edits from the pre-existing changes. [Guest inputs](guest-inputs.csv) cover the copied sources, manifests, starting locks and Universe. The [source inventory](audit.txt) hashes sorted SHA-256 and path pairs over the input set in [audit.py](audit.py). It detects drift in that set. It cannot recreate the uncommitted worktree.

## Design fixed before timing

Use the same optimized executable for every timing pair. A is the normal Archon controller. B removes the controller for an isolated benchmark with no watchdog or entry timeout. Pricing stress is the primary scaling row. Enterprise pricing checks the smaller run. Fiscal exercises a different numeric path. Generic dispatch is a control for changes in ordinary method calls. It also pays supervision costs and can respond to the policy change.

Each run selects one registered V2 benchmark. Both arms use Archon package loading, a new VM, host setup, execution-control baseline scan, event sinks and the same nullary adapter. The opt-in driver clears the control only for B, before warmup. It emits the policy and TestId to stderr outside timing. The runner requires those to match the selected registration. Normal builds have no policy switch. The guard cases cover a deadline, an unset environment variable, supervised and unrestricted operation. The script also requests unrestricted operation while running ordinary tests to exercise the exclusion.

Use the `BENCH` elapsed total divided by measured iterations. Each observation is a new process with three warmups and a single measured window. The timer includes the repeated invocation adapter and guest work, including collections. It excludes Archon startup, resolution, compilation, loading, admission, initialization, warmups and result rendering. The process residual includes **all** work outside the interval. It cannot isolate compilation. Time from any observer build, debug binary, parity copy, guard or test goes outside the throughput comparison.

Two supervised A/A pairs per row check order noise. Then ten independent A/B pairs per row alternate AB and BA with a row offset to balance order. Times are paired by row and round. Report medians of the within-pair B/A ratios, range, directions and a paired percentile bootstrap of the median with 20,000 draws and seed 20261229. The upper and lower endpoints use sorted ranks 19,500 and 500. A/A is a small diagnostic sample. Treat close effects as unresolved. This comparison changes policy, so no throughput threshold can authorize removing supervision. For a subsequent optimization, require matching policy and semantics, lower target event counts and a repeatable improvement above the noise floor.

## What the probes mean

[Labels](labels.csv) compare the original names and actual numeric arms with the new shared definition. The Rust match stays exhaustive. Constant evaluation rejects duplicate and out-of-range indices. Single and adjacent-pair reporting share the table. The numeric index has no new serialization role. Only same-closure consecutive IPs count as adjacent. The histogram prints its top twenty pairs. Unprinted pairs can be nonzero.

[Writers](writers.csv) identifies writer candidates for the 80 originally audited fields. A writer is weaker evidence than a positive observation. The feature-gated JSON line contains the VM aggregates, per-operation counts, guest heap fields, descriptor histogram and frame sites. Diagnostic maps can allocate and change cost. Counters reset after warmup. The heap's weak, generation-keyed set of generated closures survives a reset, drops dead entries at sweep and never roots or authorizes dispatch.

| Probe | Interpretation and exclusions |
|---|---|
| Send | Ordinary `invoke_at` attempts include early gateways. IC hit and miss need not sum to invokes. DNU counts entries to forwarding. The two main leaf-activation branches record calls and true results of the environment predicate. A negative test may still have cost. Nonempty type binding requests include closed reuses. Nonempty conformance requests count the materializer, before slot completion. |
| Callable | Count entries to bound, method-Family, unbound binding, associated, exact and pattern helpers. Captured authority activation can follow a shape check. Exact lookup counts every use of that helper, including acquisition. Decode is the exact activation branch. Proxy specialization counts entry to the symbolic rest branch. These are overlapping events. |
| Frames | Count successful pushes after entry validation and pops at Return. The sampled site uses the parent continuation minus one where available. It can be a resume location. Module and closure tokens are VM-local generational IDs. A three-opcode shape and a registration tag are separate observations. A checked frame has a caller or callee return boundary. Neither identity nor shape proves eligibility for a direct projection. |
| Transfers | Count raised transfers entering the control reducer, live nonlocal returns, native reentry and VM fiber switches. An exception unwind is a transfer event, not the count of truncated frames. Declines have their own counter. |
| Bilateral | Direct and reflected count successful candidate jumps over the matching unsupported instruction. Unknown shapes or shared selector indices stay unclassified. Fallback counts transfers to a decline or missing continuation, including a last miss. Exhaustion counts executed raises. Never add fallback to successful outcomes. |
| Route | Count actual fallback slot sorts and each linear predicate search, including validation. Shared route readers use VM-local cells. Prepared arm selection has separate probes. |
| Transform | Heads are actual calls with a plan. First denial order is observer, controller, GC, reactor. Applied plans include guarded misses that used the transform. Bypassed producers are the index distance to the intrinsic. Count consumed branches separately. Wrapper policy denial is independent. Histograms inhibit batching. |
| Products | Constructor and singleton counts are opcode executions. Product allocation counts the VM data constructor. Heap data allocations include every arena insertion. Buckets are local descriptor IDs. Bytes estimate guest allocations and exclude host allocations. |
| Collection | Runs count completed heap collections including explicit requests. Marked objects are survivors, swept objects are reclaimed. Time runs from heap collection entry through retention and accounting. It excludes root gathering and VM cleanup. Safepoint GC requests have a different scope. |
| Tuple and string | Count rest windows, forwarded tuple slices, nonempty captures, layout cache hits, successful pattern labels and Tuple.at fast hits. String bytes are copied output bytes for concatenation, slicing and raw join. Raw join borrows a list. The unused clone bucket has been replaced by a borrow count. |

## Reproduction

Use a fresh output directory for each campaign. Run the following commands from the checkout root with the pinned toolchain. The scripts write only into the new directory and scratch target during this sequence. The two input CSVs carry the static writer and opcode names needed by the analysis. The workload directory lives next to the target. Archon can refresh scratch locks. Keep the original files untouched. The shared target reuses dependency builds to conserve disk. [build.sh](build.sh) copies each feature-specific executable and records its digest before the next build.

```sh
origin=docs/workflow/plans/optimization/runtime/next/priority-0
scratch="$(mktemp -d)"
P="$scratch/records"
mkdir -p "$P"
cp "$origin"/*.py "$origin"/*.sh "$origin"/*.telos "$origin"/writers.csv "$origin"/labels.csv "$P/"
export CARGO_TARGET_DIR="$scratch/target"
unset GUEST_ROOT ARCHON_BENCH_CONTROL TELOS_UNIVERSE_ARTIFACT TELOS_UNIVERSE_STATE
export RUSTFLAGS='' RUSTC_WRAPPER='' TELOS_UNIVERSE_ARTIFACT_STRICT=1
python3 "$P/prepare.py"
sh "$P/build.sh" time
python3 "$P/slice.py"
python3 "$P/localize.py"
python3 "$P/run.py" guards test parity suite
sh "$P/focused.sh"
python3 "$P/run.py" aa pairs
sh "$P/build.sh" count
python3 "$P/fresh.py" counter-guests
GUEST_ROOT=counter-guests python3 "$P/run.py" count
sh "$P/build.sh" mix
python3 "$P/fresh.py" mix-guests
GUEST_ROOT=mix-guests python3 "$P/run.py" mix
python3 "$P/analyze.py"
python3 "$P/census.py"
python3 "$P/positive.py" dispatch_pricing commercial_units fiber forwarding exhaustion singleton
python3 "$P/test-coverage.py"
```

The [preparation script](prepare.py) creates a separate [asserting guest](parity.telos). The ten-order sum is 9,405 minor units. The fiscal reference rounds each exact 7/40 share to the nearest even integer on ties. The additional negative checks cover -3.5 and -10.5. The [runner](run.py) captures command, wall duration, load, binary digest, policy, registration ID, iteration counts, stdout and stderr. The [analysis](analyze.py) checks for a consistent unit artifact per row and build, validates the reported values and emits tables. Rerunning a stage over a previous JSONL is an error.

The commands recreate the retained comparison. They assume the source files and [initial guest digests](guest-inputs.csv) still match. Confirm the [implementation hashes](edits.csv) before comparing to this run. Two deliberately unsuccessful bound-call attempts in [the control record](positive.jsonl) can be repeated with `python3 "$P/positive.py" frozen bound` before the coverage step. The [full library failure](full-test.jsonl) is separate. Immediately after building the timing binary, run the following in subshells rooted at the guest directory to check it. Capture the exit status and diagnostic. If the library now admits, repeat with the intact package and keep the reduced campaign separate.

```sh
G="$scratch/guests"
(cd "$G" && "$CARGO_TARGET_DIR/archon-time" test --toolchain "$G" --manifest-path "$G/examples/ecom/Archon.toml" --lib --offline --timeout 120)
(cd "$G" && ARCHON_BENCH_CONTROL=supervised "$CARGO_TARGET_DIR/archon-time" bench --toolchain "$G" --manifest-path "$G/examples/ecom/Archon.toml" --lib --offline --timeout 0 --filter pricingEnterpriseBatch)
```

### Recheck the existing data without Cargo

Copy the retained folder to a new directory and run the following commands there. The [analyzer](analyze.py) checks test identities, per-build hashes, window pairing, opcode totals and the difference between physical dispatch and histogram counts. The [coverage pass](test-coverage.py) reads the [focused results](focused.txt). The [profile analysis](stacks.py) uses only the retained compressed sample reports and timing margins.

```sh
python3 -B analyze.py
python3 -B census.py
python3 -B test-coverage.py
python3 -B stacks.py
```

For a new macOS profile, preserve the final release `archon-*.rcgu.o` before Cargo removes it, then link a separate `$scratch/archon-symbols` as in [the receipt](symbols.txt), using the current native archive path. Alternatively build an unstripped diagnostic release and record its settings and digest separately. With the original guest root, invoke `python3 "$P/sample.py" supervised 5.68` and `python3 "$P/sample.py" unrestricted 5.68`, then `python3 "$P/stacks.py"`. The delay in seconds is host-specific. Archive captures with a nonpositive [overlap margin](investigation.md#sampling-and-uncertainty) before retrying. Never mix a sampled time into the matched comparison.

## Where to review the changes

| Source | Responsibility |
|---|---|
| [Bytecode](../../../../../../../telos-core/src/bytecode.rs#L1017) and [histogram tests](../../../../../../../telos-core/src/opcode_stats.rs#L185) | One numeric table generates the opcode names. The test names independent witnesses and checks adjacency and reset. |
| [Archon driver](../../../../../../../archon/src/cli.rs#L4403) and [manifest](../../../../../../../archon/Cargo.toml#L16) | Opt-in policy selection on isolated benchmark registrations. No timeout exemption for normal runs. |
| [Counter definitions and sites](../../../../../../../telos-core/src/vm/runtime_counters.rs#L292), [push](../../../../../../../telos-core/src/vm/api.rs#L458), [registration](../../../../../../../telos-core/src/vm/data.rs#L118) and [heap](../../../../../../../telos-core/src/heap/mod.rs) | JSON aggregates, site attribution, weak getter identities, collection and descriptor totals. |
| [Send](../../../../../../../telos-core/src/vm/send.rs#L1301), [dispatch](../../../../../../../telos-core/src/vm/dispatch.rs#L3109), [transfers](../../../../../../../telos-core/src/vm/control.rs) and [intrinsics](../../../../../../../telos-core/src/vm/runtime_intrinsic.rs) | Activation, policy decisions, physical work, returns, bilateral branches and transfer counts. |
| [Remaining probes](writers.csv) and [edited paths](edits.csv) | Route readers, tuple products, proxy, string and fiber operations. The source scan lists writer candidates. The [witness table](coverage.csv) separates tests from measurements. |
