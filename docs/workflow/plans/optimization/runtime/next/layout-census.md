# From layout requests to avoidable builds

[Priority 2](layout-decision.md) · [T1 patch](layout-patches.md#t1-count-real-builder-requests) · [Observer commands](runtime-runbook.md#independent-observers)

**Owner and deliverable.** The runtime measurement owner will add a disposable observer in the frozen source copy and a decoder in `$W/tools`. G1 will end with a count of builds the proposed table could avoid per invocation and a cost estimate for those exact requests. This document specifies future files. The [worked numbers](#worked-replay) are synthetic.

## T1.1. Establish the event order

The observer will be inert unless the private build receives both [diagnostic variables](runtime-runbook.md#independent-observers). It will open one stream per process under `TELOS_LAYOUT_OUTPUT`. Each record will carry a schema version, monotonic event number, registry serial, phase, invocation number and kind. The stream will preserve actual event order. Submission order from buffered writers or timestamps alone cannot establish it.

1. Start before [package installation](../../../../../../telos-core/src/modules/package_executable.rs#L1584). Assign a new registry serial on construction or clone. If a registry already contains pools on attachment, enumerate only the installed references and flag the missing history. That stream cannot establish setup costs or complete writer coverage.
2. At [direct entry](../../../../../../telos-core/src/modules/package_executable.rs#L2136), mark the first warmup as `first`, the next two as `warm` and each timed invocation as `measured`. Use the real loop bounds. Housekeeping, installation and teardown will have separate phases. Reset the existing VM counters in place. Keep the dictionary, predecessor positions and simulated table across resets of those counters.
3. On entering [resolution](../../../../../../telos-core/src/typing/runtime_conformance.rs#L1210), allocate a visit number. Close it either with one pre-layout exit or with a request and a terminal result. Allocate a request number only after the required ID succeeds. Record the lookup before calling the builder and the fill point after a successful build and surface check. A later proof failure will remain a later failure.
4. Use a scoped stack to associate builder observations with the visit. A nested default, unrelated compiler query, validation call or reentrant visit will have its own label. Pop on every return, including errors. No borrow of a log buffer will span a VM call. If a writer or another lookup intervenes between a lookup and its fill, record both events in place and skip that fill. Investigate the interleaving before proposing use.
5. Close the stream after the final relevant lifetime event. An incomplete write, skipped event, unclosed visit, unknown tag, counter wrap, unobserved registry or missing trailer will disqualify the row. Preserve the prefix and the guest error. Never turn logging failure into an apparent zero or a different guest result.

## T1.2. Separate identity from invalidation

A key will be the tuple `(process, registry, authority kind, authority serial, complete CallableId)`. Use structural equality when assigning compact key numbers. Preserve the [owner, selector, side and local ID](../../../../../../telos-semantic/src/identity.rs#L545) as typed fields, including module project and path, variant selector and implementation identity where present. Store exact strings with lengths and slot tags. A rendered selector, digest or pointer cannot determine equality.

| Observation | Identity used for counting repeats | Effect on the simulated table |
|---|---|---|
| A pool has an installed snapshot | Assign a view serial. A second pool holding the same live Arc can refer to that serial. Record both pool ordinals. | Pool selection will always bypass. Every successful pool append will clear the table. |
| A publication succeeds | Issue a fresh aggregate serial even if composition returns the same anchor. Use a separate namespace from pool views. | Drop the table and begin a new empty interval. |
| A metadata-only pool arrives or a module or nominal binding is written | Keep the active publication serial if the selected authority survives. Reproject the ID as usual. | Advance the reset interval. Count the first refill as a lost opportunity if the same key recurs. |
| A newer source snapshot masks the aggregate | Follow the actual selector, keeping the stored publication distinct from every pool. | The pool write will already have cleared the table. A masked authority cannot supply a hit. |
| Publication fails | Keep the previous serial. Preserve earlier successful writes in the sequence. | No extra reset for the failed operation. |
| A method changes, an alias redirects or scope changes | Reread the leaf and reference, project the ID again and record the new selection. | No lookup by leaf. Only an exact match under the active publication can hit. |
| Registry clone, retirement or VM drop | End live associations on retirement. A clone starts its own namespace even when sharing Arcs. | Start cold or release all storage, respectively. |

Use the [writer ledger](layout-authority.md#writer-and-lifetime-ledger) to tag each real mutation once. A delegation to module registration will produce one reset at the writer. Keep a monotonic **interval** per registry in addition to the authority serial. Counting intervals as new authorities would hide the cost of conservative invalidation. The observer will never keep a strong reference alive to recognize a later address.

## T1.3. Record enough to replay

| Future file | Contents |
|---|---|
| `manifest.json` | Row, policy, mode, attempt, source and guest manifests, patch and binary hashes, registration, command, schema, byte order, event count, file lengths, checksums, overflow status and last complete event. |
| `keys.jsonl` | First occurrence of each exact key, its typed identity, authority, originating pool and record, and bucket choices for 16, 64 and 256 slots. Include a registry-local serial for each selected pool view. |
| `events.bin` | Length-delimited records for registry and authority lifetime, reset and reason, phase, visit, pre-layout exit, lookup, build result, fill decision, hit and terminal result. Use explicit widths with bounds checks. Never dump a Rust struct or a VM address. |
| `products.jsonl` | Per distinct observed builder outcome and provenance, with request references in the event stream. Keep failure category, origin and diagnostic separately. G2 will compare the complete in-memory products. |
| `inventory.csv` | Installed pool, view, key, definition and signature presence, selected origin and competing origins. Collect in a separate diagnostic pass over the same writer sequence. Mark coverage and unused records. |
| `shadow.jsonl` | From G2 onward, counts by interval and reason plus the first differing visit, key, writer, product field and control observation. Keep diagnostic copies outside table charges. |

The lookup event will include the original and leaf references as local ordinals, alias hops, entry mode, projection presence, selected branch and actual definition and signature probe counts. The compiler tag will record owner source, trait receiver, signature, initializer factory or exact variant fallback, and [domain lookup](../../../../../../telos-core/src/modules/compile.rs#L1840). Separate a non-inherent definition, no usable native source, impl mismatch, zero matches, one match and at least two matches. Count only members visited before the iterator stops. Record header planning and nested evidence outside the outer builder.

For each successful result, read [constraints, conformances and layout](../../../../../../telos-semantic/src/generic_evidence.rs#L942). Record ordered constraint kinds, origin tags and direct slot count. Cross-tabulate each class with instance trait-default surface presence. A builder error will have no fabricated surface decision.

| Mutually exclusive class | Test in this order |
|---|---|
| No constraints | `constraints().is_empty()`. Only the surface-absent subset can take the early return. |
| Direct slots | At least one ordered direct slot. Keep the full constraint mix. |
| Marker only | Every constraint is `Conforms` and each resolved surface has zero requirements. Record header obligations separately. |
| Other zero-slot | Subtype, equivalence, mixed conditions, unavailable surfaces or any unresolved classification. Keep the exact reasons. |

The [slot builder](../../../../../../telos-semantic/src/generic_evidence.rs#L317) can skip a missing surface. The observer will verify marker status against the same immutable view in a separate classification pass. An uncertain marker will remain unclassified within the last row. A slot count of zero alone will never authorize reuse.

The diagnostic budget will cover dictionary keys, output buffers, product records in memory and the event stack. Stream closed blocks to disk. Check the proposed 65,536-key and 64 MiB limits before growth. Exceeding either will leave the whole row incomplete. Offline analysis may use a disk index. Sampling is acceptable for a labelled competition inventory only, never for exact distinct counts or the hit forecast.

## T1.4. Replay the policy

The decoder will process one registry at a time, retaining the phase of each request. For every key, record its first position and last position. At request `i` with predecessor `j` the repeat distance is `i - j - 1`. To count distinct intervening keys, maintain a prefix tree of counts with a one at each key's latest position. Query positions strictly between `j` and `i` before moving the mark from `j` to `i`. First requests have no distance. Do not average them in as zero.

Run three simulations over the identical order for each proposed outcome.

1. **Unlimited per authority.** Admit the first successful eligible fill per exact key. Retain it for that publication. This gives an upper bound on saved builds under the proposed eligibility rules.
2. **Unlimited per reset interval.** Clear on every [specified writer](#t12-separate-identity-from-invalidation). The difference from the first simulation isolates lost hits from resets.
3. **Direct table.** At lookup check active aggregate and bucket. Compare the full ID on an occupied slot. Unequal occupancy will always decline. A vacant slot will still need one successful eligible build, the [fill checks and byte charge](layout-retention.md) and an unchanged interval. No replacement or retry. Run 64 slots as proposed, then 16 and 256 as sensitivity checks with the same byte cap. An unpriced candidate will get an upper bound only.

The diagnostic and candidate will use the same private bucket function on the pinned toolchain. A fresh `DefaultHasher::new()` over the complete ID with the low bits selected by `capacity - 1` will suffice for this trial. Store the actual bucket numbers. The decoder will consume those numbers directly and reject a change for the same ID within the run. A planned forced-collision test will use a labelled test override only. Neither hash nor dictionary ordinal will establish identity across runs.

Replay from installation through teardown. Attribute every decision to the phase in which it occurred. Also show a hypothetical cold start at the first measured lookup, labelled separately. Check eligibility on every prospective hit against the recorded outcome. A hit contradicting its oracle or provenance will block the design even if the aggregate totals agree.

### Worked replay

The following miniature stream assumes a large enough byte budget. During the three warmups, only the first two issue a request. `A` and `B` have different full IDs but share a bucket. The other keys occupy distinct buckets. Both have eligible empty results. `M` is a zero-slot marker and `E` fails to build. A missing-method visit between requests 3 and 4 returns its projection before layout. It contributes one visit and no request.

| Request | Publication | Interval | ID | Event immediately before lookup | Bounded outcome |
|---|---|---|---|---|---|
| 1 | 1 | 1 | A | First use | Fill |
| 2 | 1 | 1 | B | Same bucket | Collision, build |
| 3 | 1 | 1 | A | Measured phase begins | Hit |
| 4 | 1 | 1 | M | No write | Ineligible, build |
| 5 | 1 | 1 | B | Same bucket | Collision, build |
| 6 | 1 | 1 | A | No write | Hit |
| 7 | 1 | 2 | A | Metadata-only append | Refill |
| 8 | 1 | 2 | A | Rejected publication | Hit |
| 9 | 2 | 3 | A | Successful republication of same anchor | Fill |
| 10 | 2 | 3 | A | No write | Hit |
| 11 | 2 | 3 | E | No write | Error, no fill |

Expected totals will be 12 visits, 11 requests, five distinct authority and ID pairs, nine empty successes, one marker and one error. The unlimited model gives six hits. The metadata reset costs one hit and collision costs one further hit. Two collision **attempts** cost only one repeat. The bounded result is four hits and seven builds, including three fills. The measured suffix has nine requests, four hits and five builds. A simulation starting cold at request 3 would miss that warm hit. The intervening request and distinct counts at request 6 are both two. Request 7 has distance zero and misses. Request 9 has no predecessor in its publication.

Before accepting real data, replay this fixture and perturb one fact at a time. Replace `M` with an equality, an absent surface and an instance trait default. None can become an empty hit. Move `B` to a free bucket and expect an extra hit at request 5. Give request 1 an oversized key and require no partial charge. Truncate the trailer, duplicate a request or swap a successful publication for a failed one without updating the serial. The decoder must reject each malformed stream.

## G1. Reconcile and decide

The decoder will emit the following tables with common columns `attempt, row, policy, mode, registry, phase, invocation`. For any aggregate it will state the grouping and denominator. Do not add distinct counts across overlapping groups.

| File and grouping | Required fields |
|---|---|
| `requests.csv` by entry mode, selection, outcome and surface | Visits, pre-layout exits by reason, requests, build successes and errors, early returns, completions, later failures, conditional visits and header plans. Include a zero row for a covered but unused path. |
| `reuse.csv` by authority, interval, trial, capacity and key | Frequency, first/last positions, predecessor distances, eligible count, unlimited hits, reset losses, actual or simulated hits, fills and declines by reason. Report median, p90, p99 and maximum on repeats only. |
| `costs.csv` by phase, key and cost region | Calls, bracket overhead, inclusive and exclusive ns, requested bytes, peak live bytes, committed charges, unpriced bytes, reclaims, refills and first-use costs. Keep modeled and observed quantities in separate columns. |

For the [historical five measured entries](priority-1/work.csv), the qualifying counts in row order are 41,615, 0, 20,515, 50,035, 48,770, 100,000 and 1,000,000 under supervision. Unrestricted Slotmap has 48,765. All other counts match. Compare to actual requests only after checking failed ID conversions. A changed baseline will need its own reconciliation. A valid zero requires the selected guest, policy, full phase stream and completed observer.

For census, off and shadow, require `requests = builder calls = successes + build errors`. For enabled, require `requests = hits + builder calls`. In all modes require `visits = pre-layout exits + requests` and one terminal result per request. Shadow hits will predict avoided work and will save zero builds in that mode. Successes will partition into the four classes above. After enablement, check predicted versus actual fills, every decline reason and total searches including the extra inherent eligibility scan.

The cost pass will time the original selection, identity and builder separately. Isolate nested domain time inside the builder. Measure empty brackets on the same path and report resolution limits. In a separate untimed-by-the-guest replay, use real keys and observed bucket occupancy to time probes, key copies, admission and retirement. Keep allocation tracing separate from both clocks. Match the sequences by writer order and typed identities before combining estimates. A missing region or a mismatched sequence will leave the estimate open.

For each measured invocation, sum exclusive savings for the predicted hits, counting the domain component once. Subtract **all** additional probes, eligibility reads, fill work and resets. Charge setup and teardown once per lifetime in the [payback calculation](runtime-runbook.md#resource-accounting). Compare the estimated net ns with the same guest's uninstrumented Priority 1 ns per entry and check against independent profiles. This estimate can justify a [trial](layout-patches.md#g1-choose-the-smallest-useful-outcome) or rule it out. Only a matched release comparison can establish a speedup.
