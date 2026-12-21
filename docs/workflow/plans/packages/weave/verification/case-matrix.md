# Executable case matrix and closure evidence

Every case has stable local ID. Implement as focused tests or isolated compile probes; no case marked passed from source review. Capture exact compiler and artifact provenance. Baseline may be blocked by unrelated changes; record and continue independent cases.

| Case | Setup / action | Required result |
|---|---|---|
| W-V01 | Two targets same selector, args, output type, distinct result; reuse config | distinct values, independent counters and cache |
| W-V02 | Explicit shared Budget across two attachments | combined admissions consume same budget; default independent |
| W-V03 | Same target concrete and narrowed structural surface, explicit S | only promised entries; no private/open-tail expansion; nominal assignment rejected |
| W-V04 | Static Dynamic target without narrowing | compile diagnostic; no proxy synthesis |
| W-V05 | Nested direct wrappers vs compose/weave trace | same entry/exit order and result; old builder remains reversed |
| W-V06 | Cache hit below gate/audit vs above | inner skipped, outer runs, revocation cannot bypass when placed outside |
| W-V07 | catching outside retry vs retry outside catching | first retries errors; second sees Result as normal return |
| W-V08 | Deferring: construct, call twice | no delivery at thunk creation, twice at execution |
| W-V09 | Mapping generic/rest/final/getter routes and reserved root | correct transformed types, exact/rest precedence, root local |
| W-V10 | Memo ttl exactly deadline, failure, invalidation during callback | miss at deadline; errors uncached; no stale reinsert |
| W-V11 | Memo clear/reset separately, signed zero/NaN/identity, generic args | specified stats and key law retained |
| W-V12 | 10k distinct selector invalidations and dispatch failures | bounded cache/metadata/trie, no retained failed nodes |
| W-V13 | Retry transient/permanent/WeaveError, 1/3 attempts, sleeper failure | expected attempts; terminal error unchanged, cause preserved on exhaustion |
| W-V14 | invalid backoff/positive delay no sleeper, overflow, token refill | rejection or safe saturation; fractional refill not lost |
| W-V15 | Circuit half-open reentrant probe, neutral rejection, failure/success | no duplicate admission, correct transitions; query does not mutate |
| W-V16 | quota zero, refill, downstream failure, scope | correct admitted count; no refund by default |
| W-V17 | exact contract wrong pack/result; family matching multiple arms | strict registration/reported mismatch; not-applicable distinguished |
| W-V18 | Spy snapshot mutation, stub wrong result, strict unexpected call | no state corruption; typed rejection; no unintended forwarding |
| W-V19 | tape replay same/different implementations, mutable arguments | explicit capture policy, structured divergences, replay effects documented |
| W-V20 | multimethod 4+ args, incomparable candidates, repeated missing | exact most specific or structured ambiguity, no retention |
| W-V21 | command handler wrong return and duplicate discovery | rejection before execution, atomic registration or explicit partial report |
| W-V22 | event hierarchy and unrelated types | stable specificity order and documented failure mode |
| W-V23 | mirror from two viewers, live proxy, exact/rest | authorized metadata only; no nominal widening |
| W-V24 | inspector getter mutates, cycles, wide graph, redaction | metadata mode no invocation; active mode explicit and bounded |
| W-V25 | old and renamed attributes, alias metadata, negative setter/const | distinct identities documented or same proven; no double mediation |
| W-V26 | static Duration suffix imported/unimported, negative cooldown | ordinary lexical suffix rules, checked static evaluation |
| W-V27 | source/incremental/semantic artifact/executable artifact | same observable behavior and fresh attachment slots |
| W-V28 | root/domain exact function exports, Recorder/Spy transition | canonical imports resolve; old path preserved as documented |
| W-V29 | testkit split and fixture migration, attribute-lab consumer | manifests and all consumers compile; no hidden dependency |
| W-V30 | benchmark original vs functional composition same depth | comparable measurements; no extra layer or unintended erasure |

## Evidence template

For each case record: case ID; task/checkpoint; test path and fixture; exact command; expected diagnostic/behavior; actual output and exit status; toolchain HEAD/artifact; PASS/FAIL/BLOCKED/NOT_RUN; blocker ticket; follow-up. For negative tests assert the intended diagnostic rather than any compiler failure. For performance record workload, warmup, repetitions, median and drift, peak RSS and retained counters; compare same artifact and machine.

## Checkpoint closure

C0 requires inventory and measured baseline; C1 W-V01/02/10–17/20; C2 W-V03/04/08/09/28 scoped; C3 W-V05–09 plus reusable config; C4 W-V25–27 scoped; C5 W-V17–22; C6 W-V23/24/28/29; C7 full rerun and W-V27/30. Cases spanning checkpoints are rerun after migration. No gate is waived merely because a previous toolchain passed.
