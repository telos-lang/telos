# Finalization plan: *Interception Must Be Indexed by the Arm*

Plan for taking [the manuscript](../paper.md) from its November state to a submitted paper with an artifact.
Written 2026-12-30 against `candidate/foundational-consolidation-20261216` at `201284b75`, with uncommitted changes in the tree.

## Where things stand

The theory is in good shape: the Coq gate passes today with 236 of 236 theorems closed. Three things stand between that and a submission.

1. **The compiler does not enforce the paper's typing rule.** The checker accepts an interceptor that returns `"nope"` where `Arm::Result` is `Int`. Only a runtime check stops it. The paper's selling point is that arm indexing makes such a check unnecessary. See [baseline, finding F1](baseline.md#f1-the-checker-accepts-ill-typed-handlers).
2. **The paper describes an implementation that no longer exists.** Section 9 says the transforming path is missing and `Rekey` still runs. Both changed after November, so the implementation story is better than the paper claims, but it has no current evidence behind it.
3. **Novelty, evaluation and related work are not started** in publishable form. Join Point Interfaces is the main novelty threat and has not been compared.

## Goal

Submit to **OOPSLA 2027 Round 2, due Wednesday 7 April 2027 (AoE)**. The venue is a planning assumption, recorded as decision D1. The plan still works for another venue; the dates and page budget would change.

## Read in this order

| File | Question it answers |
|---|---|
| [baseline.md](baseline.md) | What is true today, how was it checked, and where is the paper wrong? |
| [claims.md](claims.md) | What will the paper claim, what evidence does each claim need, and what is the fallback wording? |
| [schedule.md](schedule.md) | What happens when, what can be cut, and when do we stop? |
| [decisions.md](decisions.md) | Which choices are open, what is recommended, and when is each due? |
| [risks.md](risks.md) | What could sink or weaken the paper? |
| [STATUS.md](STATUS.md) | What is done? This is the only file that tracks progress. |

## Workstreams

| ID | Workstream | Outcome | Closes gate |
|---|---|---|---|
| [W1](workstreams/W1-evidence-rebaseline.md) | Evidence rebaseline | Ledgers and audits match one frozen revision | G4, G8 |
| [W2](workstreams/W2-static-handler-typing.md) | Static handler typing | Ill-typed handlers rejected at compile time, or the claim narrowed | G4 |
| [W3](workstreams/W3-production-correspondence.md) | Production correspondence | Traces and experiments for every production claim kept | G4, G5, G6 |
| [W4](workstreams/W4-formal-closure.md) | Formal closure | Calculus covers handlers that branch and are generic over `Site` and `Arm` | G2, G3 |
| [W5](workstreams/W5-novelty.md) | Novelty and related work | A verdict against the closest prior work | G1 |
| [W6](workstreams/W6-evaluation.md) | Evaluation | Corpus, agreement and cost results under a frozen protocol | G5, G6, G7 |
| [W7](workstreams/W7-manuscript.md) | Manuscript | A 23-page anonymous paper | all |
| [W8](workstreams/W8-artifact-and-submission.md) | Artifact and submission | One-command artifact and a submitted paper | G8 |

Gates G1 to G8 are defined in [paper-requirements.md](../paper-requirements.md).

## Order of work

```text
W5 novelty ───────────────┐
W1 rebaseline ─┬─ W2 static typing ─┬─ W3 production ─┬─ W6 evaluation ─┐
               │                    │                 │                 ├─ W7 manuscript ── W8 submission
W4 formal ─────┴────────────────────┴─────────────────┴─────────────────┘
```

W5, W1 and W4 start together. W5 comes first because its result can end the paper. W4 needs nothing from production.

## Rules

- Evidence labels follow [EVIDENCE-CONTRACT.md](../../probes/EVIDENCE-CONTRACT.md). A document never upgrades a claim; a run record does.
- When evidence fails, narrow the prose. Do not weaken the model to fit.
- Task state lives only in [STATUS.md](STATUS.md).
- This plan replaces the "next steps" lists in [CHECKPOINT.md](../CHECKPOINT.md) and [status-report-2026-11-19.md](../status-report-2026-11-19.md). The [full-closure plan](../work/typed-interception-full-closure-implementation-plan.md) remains the reference for implementation design, but its baseline is out of date.
