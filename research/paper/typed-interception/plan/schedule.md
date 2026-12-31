# Schedule

Dates are latest acceptable dates, counted back from the 7 April 2027 deadline. They are not effort estimates.

## Milestones

| ID | Date | Milestone | Exit test |
|---|---|---|---|
| M0 | Fri 8 Jan | Baseline | Clean frozen revision chosen; interception tests run on it; D1 decided |
| M1 | Fri 22 Jan | Novelty verdict and claim freeze | [Comparison matrix](workstreams/W5-novelty.md) complete; [claims.md](claims.md) frozen; D3 and D4 decided |
| M2 | Fri 12 Feb | Production evidence | Every production claim kept has a trace or experiment record; D2 decided |
| M3 | Fri 26 Feb | Theory closed, protocol frozen | New theorems pass the gate; evaluation protocol and thresholds committed; D5 and D6 decided |
| M4 | Fri 12 Mar | Evaluation complete | Corpus, agreement, opacity and cost results recorded |
| M5 | Fri 19 Mar | Full draft | Complete in the ACM template, at most 23 pages |
| M6 | Fri 26 Mar | Review complete | Hostile internal review answered; artifact runs on a clean machine |
| M7 | Fri 2 Apr | Frozen | Only typo fixes after this |
| – | **Wed 7 Apr** | **Submission** | HotCRP confirmation |

Later venue dates: author response 15–19 June, notification 2 July, revision due 30 July, final notification 13 August, camera ready 27 August.

## Critical path

W1 → W2 decision → W3 → W6 → W7. The frozen revision (W1.1) blocks all production evidence, so it is the first task.

W5 and W4 run beside this path. W5 can end the project, so it must finish by M1.

## Go or no-go

| At | Continue if | Otherwise |
|---|---|---|
| M1 | No prior work proves an equivalent result for runtime-selected overloads | Narrow to what remains. If C1 does not survive, stop and consider a tool or experience paper |
| M2 | Plain and result-transforming mediation both have passing traces | Present Telos as a case study and lean on the theory; drop C5 to one section |
| M4 | At least one realistic transform, beyond the minimal pair, breaks the join | Move the paper toward its theory and choose a venue to match |
| M6 | Every number and theorem in the draft has a run record | Cut the unsupported claim. Do not ship it with a caveat |

If M6 slips past 2 April, do not submit. The next OOPSLA round is better than a rejection.

## Cut order

When time runs short, cut from the top:

1. Non-identity argument maps in the implementation (already cut by D3)
2. Cross-language comparison timings
3. Generic and rest routes in the cost study; keep them in the agreement study
4. Live republication experiment (W3.5); keep the theorem and scope the claim
5. Checker fix (W2.3); use the fallback wording

Never cut the novelty review, the static-enforcement disclosure, the handler-tree theorem or the clean-machine artifact run.
