# Risks

| ID | Risk | Likelihood | Impact | Early signal | Response |
|---|---|---|---|---|---|
| R1 | Prior work already has the result. Join Point Interfaces dispatches advice in a way its authors compare to multimethods. | Medium | Fatal | W5.2 finds typed around advice whose result depends on the runtime-selected join point type | Narrow to the exact boundary (N2) and index precision (N3), or stop |
| R2 | A reviewer finds that the compiler accepts ill-typed handlers | Certain if undisclosed | Severe | Already known ([F1](baseline.md#f1-the-checker-accepts-ill-typed-handlers)) | Fix or disclose; never leave implicit |
| R3 | The checker fix breaks large parts of the Universe and packages | High | Medium | W2.2 census | Take the fallback wording by M2 |
| R4 | The calculus looks like a toy: no branching handlers, one event at a time | High | High | Already known ([F7](baseline.md#f7-the-calculus-is-narrower-than-the-language-it-models)) | W4.1 and W4.2 |
| R5 | Mediation is very slow even in release builds | Medium | Medium | W6.4 pilot | Report the cost and its cause; make no efficiency claim |
| R6 | "Must be indexed by the arm" is read as a claim about all designs | Medium | Medium | Reviewer confusion in W7.6 | State the hypotheses of N3 next to the title claim |
| R7 | The counterexample looks contrived | Medium | High | No realistic transform by M2 | W6.2: replicated calls that return both answers, with a caller that relies on the pair |
| R8 | The tree keeps moving and evidence goes stale again | High | High | Any commit to the interception path after M2 | Pin one revision in its own worktree; re-acquire only on purpose |
| R9 | Overlap with the first paper raises a double-submission concern | Low | High | Both papers under review together | D4 |
| R10 | The submission can be traced to its author through names, paths or hashes | High | High | W7.5 anonymity check | D5 and a scripted scan |

R8 is already happening. On the day this plan was written, uncommitted work in the same tree broke 53 of the 60 interception tests that ran.
