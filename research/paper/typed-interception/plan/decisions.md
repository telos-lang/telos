# Decisions

Each entry has a recommendation that the plan already assumes. Overrule one by editing its **Decision** line. "Owner" is the author unless stated.

## D1. Venue

- **Due:** M0
- **Recommendation:** OOPSLA 2027 Round 2, 7 April 2027.
- **Why:** The topic fits, and the limit of 23 pages leaves room for the evaluation. A Round 2 rejection may be resubmitted to OOPSLA 2028 Round 1.
- **Alternative:** ECOOP 2027 Round 2. Listing sites give 11 February 2027, which has not been confirmed on the official page. That leaves too little time for G1, G6 and G7.
- **Source:** [SIGPLAN call for papers](https://www.sigplan.org/announce/2026-09-19-oopsla-2027/), read 2026-12-30.
- **Decision:** open

## D2. Static enforcement of the handler rule

- **Due:** M2
- **Recommendation:** Fix the checker if the [W2](workstreams/W2-static-handler-typing.md) census shows contained fallout. Otherwise narrow the claim.
- **Why:** The fix touches every generic body in the language, not only interceptors. The paper should not depend on it landing.
- **Decision:** open

## D3. Non-identity argument maps

- **Due:** M1
- **Recommendation:** Keep them in the theorems and leave them out of the implementation claim.
- **Why:** The archived implementation was never qualified end to end. Integrating it means new VM control states, garbage-collection roots and Universe surface.
- **Cost:** This weakens one motivation. The strongest reason to select the exposed arm first is that mapped arguments have no source call to select from. The paper must say that the prototype does not exercise this case.
- **Decision:** open

## D4. Dependence on the first paper

- **Due:** M1
- **Recommendation:** Make this paper self-contained. State the publication invariant that TI-P8 uses, and put the supporting development in the anonymous supplement.
- **Why:** [Behavior-world refinement](../../behavior-world-refinement/README.md) is unpublished, and reviewers cannot be asked to trust it.
- **Check:** If both papers are under review at once, each must disclose the overlap as the venue requires.
- **Decision:** open

## D5. Name of the system in the submission

- **Due:** M3
- **Recommendation:** Use a neutral name for the language, and strip repository paths, commit hashes and rule identifiers from the text.
- **Why:** Review is double-blind and the repository can be found by name.
- **Decision:** open

## D6. Performance thresholds

- **Due:** M3, before any measurement used in the paper
- **Recommendation:** Adopt the existing kill criterion as the starting point: a no-op proxy should cost at most 3 times a direct send in a release build. Set a separate threshold for transforming proxies after a pilot, and record both before the real run.
- **Why:** The threshold comes from the [opportunity analysis](../../../../docs/work/analyses/2026-11-13-research-paper-opportunities.md), written before any measurement. Missing it does not invalidate the theorems. It means the paper makes no efficiency claim.
- **Decision:** open
