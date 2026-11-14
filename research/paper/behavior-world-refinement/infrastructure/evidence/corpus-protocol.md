# Corpus protocol to freeze before execution

Status: UNFILLED, NOT RUN. This is a preregistration template, not a result.

- Research question and primary endpoint: to be selected before sampling verdicts.
- Repository identities and immutable start/end revisions: unselected.
- Parent/merge policy and complete candidate enumeration procedure: unselected.
- Consecutive versus random sampling, seed, size, stopping rule: unselected.
- Behavior-only eligibility rule, type-universe/layout exclusions: fixed in P20/P21; operational classifier pending.
- Logical-change deduplication rule: pending.
- Reviewers, blinding, disagreement/adjudication protocol: pending.
- Baseline variants and optimization/trust configurations: pending.
- Workloads and retained-code roots: pending.
- Confirmatory versus exploratory hypotheses: pending.
- Practical thresholds and justification: pending; earlier 50%/5% suggestions are not automatically confirmatory thresholds.
- Handling unavailable builds, timeouts, unsupported language features, and missing artifacts: retain records and reasons.
- Freeze date, protocol revision, and any later amendment with rationale: not yet frozen.

Do not fill these fields retrospectively as if they had been fixed before observing results.


## Machine-readable companion

The source tree now includes
`corpus-protocol-template.json` and `corpus_protocol.py`. The JSON file is a
machine-readable companion to this human-facing preregistration, not a
replacement for substantive review. It remains intentionally invalid until all
required fields are filled, `template_only` is set to false, `status` is
`FROZEN`, and `frozen_at` records the actual pre-verdict freeze time.

`candidate-manifest-template.json` and `corpus_sampling.py` separate complete
candidate enumeration from sampling. The sampler refuses an unfrozen protocol,
duplicate candidate/revision pairs, repository identities outside the frozen
protocol, or a sample size larger than the fully enumerated population.

No protocol or candidate manifest has been filled or sampled in this
continuation.
