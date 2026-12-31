# W7. Manuscript

**Goal:** an anonymous paper of at most 23 pages that stands without the repository.
**Due:** draft at M5, reviewed at M6. **Depends on:** W5 for the introduction, W4 for Sections 3 to 5, W3 and W6 for Sections 6 and 7.

References and the data-availability statement do not count toward the limit. Reviewers need not read appendices, so nothing essential goes there.

## Target structure

| § | Section | Pages | Source in [paper.md](../../paper.md) | Main change |
|---|---|---|---|---|
| 1 | Introduction | 2 | §1 | Open with the bug in code; four contributions, not five |
| 2 | Background: runtime-selected overloads | 1.5 | §2 | Assume no knowledge of Telos |
| 3 | Why the call site is not enough | 3 | §3 | Keep; add the realistic example |
| 4 | Arm-indexed interception | 2.5 | §4 | Present the design directly; drop its history |
| 5 | Calculus and metatheory | 5 | §5, §6 | Handler trees, generic handlers, compact finite instantiation |
| 6 | Composition and implementation | 3 | §7, §9 | One paragraph per extension; rewrite the implementation story |
| 7 | Evaluation | 3.5 | new | RQ1 to RQ4 |
| 8 | Related work | 1.5 | §10 | From the W5 matrix |
| 9 | Limitations and conclusion | 1 | §11, §12 | Current limits only |

The Coq library table and the rule index move to the supplement.

## Tasks

### W7.1 Correct what is wrong now
Do this in [paper.md](../../paper.md) before converting it:

- Replace Section 9 with the W1.4 re-audit.
- Settle the contradiction between Section 7.5 and Sections 8 and 11 about the explicit-forward rule.
- Remove "an updated reference model" from the conclusion.
- Remove the draft history: contribution 5, "Why not Rekey", the vacuity argument in Section 4.5, and Appendix B. Readers never saw the earlier draft.
- Apply the wording from [claims.md](../claims.md#the-sentence-that-must-be-right) wherever the text says no runtime check is needed.

### W7.2 Convert to the ACM template
Use the PACMPL format and a BibTeX file. No LaTeX source for this paper exists yet. Verify each citation against the paper itself, not a listing.

### W7.3 Write the new sections
Evaluation, implementation and related work are new text. Write each only after its evidence is recorded.

### W7.4 Make the figures
1. One call through a proxy, showing the site, exposed arm, source arm and target arm
2. The counterexample as types: the site's result, the branch envelope and the value in the gap
3. Calculus rules, on one page
4. Cost relative to a direct send

### W7.5 Anonymize
Apply [D5](../decisions.md#d5-name-of-the-system-in-the-submission). Remove author names, repository paths, commit hashes, branch names, internal rule names and dates. Scan the PDF text and metadata with a script.

### W7.6 Review it hostilely
Give the draft to at least one reader outside the project. Ask these questions:

- Is this just typed around advice?
- Why not check the result at run time and move on?
- Does anyone write the unsound handler?
- Does the implementation enforce the rule?
- What does the calculus leave out that would break the theorem?

*Done when:* each has an answer in the paper, not only in a reply.

## Definition of done

- At most 23 pages in the review format, with every theorem, number and trace linked to a run record in the supplement.
- The abstract claims nothing beyond [claims.md](../claims.md).
- A reader can follow Sections 1 to 3 without knowing Telos.
