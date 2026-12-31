# Claims

What the submitted paper will say. Freeze this file at milestone M1. After that, a claim may get narrower but not wider.

## Thesis

> When a call can select an overload more precise than its caller knows, a result-transforming interceptor typed by the call site is unsound exactly when the transform fails to preserve the join of the branch results. Indexing the handler by the selected arm restores type preservation without a dynamic result check.

"Exactly when" applies to the exact join. For a wider caller type only one direction is proved (Theorem N2, part 4), and the abstract must respect that.

## Headline claims

| ID | Claim | Evidence today | Needed for submission | If it fails |
|---|---|---|---|---|
| C1 | Site-only typing of result transformers is unsound, with an exact boundary (TI-N1, N2, N3) | Checked proof | Survive the novelty review ([W5](workstreams/W5-novelty.md)) | Withdraw novelty and reconsider the paper |
| C2 | Arm-indexed mediation preserves types; proven sites need no result check (TI-P4, P5, P5C) | Checked proof for straight-line handlers | Handlers that branch, typed for all events ([W4](workstreams/W4-formal-closure.md)) | State the theorem for the smaller calculus and list the limit |
| C3 | The premises follow from ordinary least-arm dispatch (TI-P1, P2, P3) | Checked proof in the finite kernel | Nothing more | – |
| C4 | The design composes: stacks, live continuations, rest selectors (TI-P6, P6T, P8, P9) | Checked proof | A self-contained statement of what TI-P8 imports from the first paper | Move TI-P8 to the supplement |
| C5 | Telos realizes the design | November traces for four plain cases | Current traces, and a truthful account of where the rule is enforced ([W2](workstreams/W2-static-handler-typing.md), [W3](workstreams/W3-production-correspondence.md)) | "A prototype that enforces the rule dynamically" |
| C6 | Useful interceptors need no casts and no manual arm enumeration | None | Corpus study ([W6](workstreams/W6-evaluation.md)) | Report the casts that remain |
| C7 | The cost of mediation is known and explained | Debug pilots only | Release measurements under a frozen protocol ([W6](workstreams/W6-evaluation.md)) | Report the cost; make no performance claim |

## The sentence that must be right

C2 and C5 meet at "without a runtime check". Use the wording that matches the evidence at milestone M2.

| State of the compiler | Wording |
|---|---|
| Rejects ill-typed handlers | "The checker rejects the site-only handler. The VM keeps a redundant check, whose cost we measure." |
| Does not reject them | "The calculus shows the check is unnecessary for well-typed handlers. Our prototype does not yet enforce the handler rule statically, so it keeps the check." |

The second version is publishable. Claiming the first while the second is true is not.

## Out of scope

State these in the limitations section:

- Non-identity argument maps in the implementation. The theorems cover them; Telos rejects them ([D3](decisions.md#d3-non-identity-argument-maps)).
- Zero-allocation interception (TI-E1). Report allocation counts only.
- Relational parametricity, and authority beyond the scoped no-forgery theorem.
- Effects, exceptions and non-termination in handler bodies.
- Equivalence with a direct send while the program is being republished. The live claim is type safety only.
- Cross-language speed comparisons.

## Evidence map

| Gate | Claims | Tasks | Evidence that closes it |
|---|---|---|---|
| G1 novelty | C1 | W5.1–W5.5 | Comparison matrix from primary sources, signed verdict |
| G2 negative theorem | C1 | W4.4 | Gate run at the frozen revision; already met in November |
| G3 metatheory | C2, C3, C4 | W4.1–W4.4 | Gate run including the handler-tree theorems |
| G4 correspondence | C5 | W1, W2, W3.1–W3.5 | Oracle-checked traces and updated subclaim ledger |
| G5 dispatch agreement | C5 | W3.6 | Differential run record with seeds |
| G6 opacity and finality | C5 | W3.7 | Attack suite run record |
| G7 performance | C7 | W6.4–W6.6 | Raw samples plus the frozen protocol |
| G8 reproducibility | all | W1.6, W8.1–W8.3 | Clean-machine artifact run |

C6 has no gate of its own; it comes from the evaluation corpus in [paper-requirements.md](../paper-requirements.md) and is covered by W6.1 to W6.3.
