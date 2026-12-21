# Second-pass gap analysis

Observed at same HEAD d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8 on feat/const-data; scoped packages/weave status empty. This pass adds concrete API inventory, composition representation ladder, policy transition contracts, symbol migration, source sketches and case-level evidence.

| Gap | Disposition |
|---|---|
| Generic Output<S> trait sketch assumes parameterized associated types | Authoritative associated-types.md §20.2 explicitly does not define this; choose trait Decorator<S> with ordinary Output as probe baseline. Generic evidence remains unverified. |
| Ordinary Proxy source vs explicit S spec | Confirmed mismatch from packages/universe/src/proxy.telos and proxies.md §1; direct ordinary wrapper release blocked until explicit proof/inference migration or proven safe adapter. Transforming source already explicit S. |
| Recorder root collision | Existing metadata CallSink Recorder in intercept/record.telos is distinct from tape instrument; select CallRecorder for metadata and Recorder<S> for instrument; legacy domain import during transition. |
| Spy(log) vs Spy(on: target) | Existing exported interceptor is non-generic; new instrument requires migration, not overloading unrelated types under same root name. |
| Module index | Root src/.telos and domain .telos explicitly expose/import/export; migration must edit authored indexes and test exact selector exports, not merely move files. |
| Duration | Existing const data Duration has private constructor and ordinary factory methods; suffix names are lexical binding-backed, not automatically available. Verify const factory/suffix/artifact separately. |
| Ambiguous cache defaults | Explicit rules or broad opt-in; reject empty rules and invalid ttl. |
| Retry example broad scope | Canonical examples revised to match selected route; explicit opt-in needed for all calls. |
| Policy control handle vs plain S | Plain function intentionally returns only surface; instrument/explicit product for management, choose one at C2. |
| Retention and invalidation race | Specify in-flight generation check, bounded metadata and no safety-reset eviction. |
| Error cause/telemetry failure | Structured fields and sink failure policy recorded; diagnostic support needs probe. |
| Unclear closure | Add per-case expected results, checkpoint mapping and evidence template. |

Remaining blockers are implementation/evidence gates, not permission to invent syntax. No compiler/runtime probes were run during this planning pass. Source draft files are deliberately not added to production manifests.
