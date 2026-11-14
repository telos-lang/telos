# P21 — Real update histories and practical permissiveness

**Status:** NOT RUN. Machine-readable preregistration validation, deterministic sampling, and corpus-funnel analysis are authored; no repository history has been sampled or replayed.

## Research question

Does the gate admit useful compatible behavior changes, or does accumulated dependency precision effectively freeze the program? Hand-designed examples establish possibility but cannot answer prevalence. Acceptance percentage needs an explicit sampling frame and denominator.

## Current non-runtime tooling

The evidence directory now contains a machine-readable corpus protocol template,
a frozen-protocol validator, a candidate-manifest template, and a deterministic
sampler. Sampling is permitted only after the protocol is explicitly frozen and
a complete immutable candidate population has been enumerated. The sampler uses
only candidate identities and the preregistered mode/seed; it does not inspect
diff contents or admission verdicts.

`analysis/summarize_corpus.py` reads completed `corpus-records.csv` rows,
preserves unavailable/outside-model candidates in the funnel, reports
reason-coded verdict counts, and computes a Wilson interval only for the
explicit denominator "accepted over replayable behavior-only records" under one
selected policy. It deliberately does **not** infer independent semantic
compatibility from the gate's own verdict.

Authored controls cover invalid/unfrozen protocols, deterministic seeded
sampling, complete-population mode, overlarge samples, duplicate candidates,
repository drift, unavailable funnel retention, duplicate candidate/policy
rows, rejection reasons, and Wilson boundary cases. None was executed in this
continuation.

## Sampling protocol

Before inspecting verdicts, record repositories, immutable revision range, branch/merge policy, inclusion rules, random seed, desired precision, and adjudication procedure in [evidence/corpus-protocol.md](../../probes/evidence/corpus-protocol.md). Use consecutive parent-child changes or a seeded sample from a fully enumerated range. Do not pick only changes that already compile on the new system. Deduplicate logical changes spanning several mechanical commits and report both commit and logical-change counts.

Classify every sampled change: behavior-only within fixed type universe; new type/hierarchy; layout/state migration; infrastructure-only; unreadable/unbuildable; mixed. Preserve excluded records with reason. Two reviewers should independently classify a sample and adjudicate disagreement while blinded to gate outcomes. An agent's classifier is a convenience, not ground truth.

For eligible updates, preserve the old caller workload, artifacts, certificates, and active roots, then replay the candidate. Compare four policies: semantic certificate validation; reject every relevant behavior change; signature/ABI-only admission; and recompile/recheck affected modules. The signature-only policy is a deliberately potentially unsound comparator, never a deployment recommendation. Report its unsound admissions separately from admission volume.

Separate real histories from synthetic stress generators. A Julia corpus can characterize method-addition shapes, but it does not become a statically typed Telos update corpus without an explicit semantics-preserving translation and type assumptions.

## Outcome schema and oracle

Use [evidence/corpus-records.csv](../../probes/evidence/corpus-records.csv). Retain all candidates as accepted, rejected-incompatible, rejected-unknown, requires-recompile, outside-model, or unavailable. An independent manual/finite semantic adjudication of a subset estimates conservatism; agreement with the gate itself is not an independent oracle. Useful compatible changes rejected because of retained exact bindings are an optimization/evolution tradeoff, not automatically a checker bug.

## Acceptance and reporting

Report the funnel from all sampled histories to eligible, replayable, semantically compatible, and accepted updates. Give uncertainty for rates and reason-coded rejection counts. Missing builds remain unavailable and visible in the funnel. A practical threshold such as “half of compatible changes accepted” is a provisional project decision, not a theorem; preregister it or label it exploratory. Do not redefine compatibility after seeing a rejection.

Save revision pairs, diffs, classifications, reviewer disagreements, manifests, verdicts, workloads, and all exclusions. No percentage is warranted until those records exist. P25 checks whether the resulting evidence supports the exact words in the paper.
