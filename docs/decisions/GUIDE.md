# Writing a Telos Decision Record

A decision record should let a maintainer predict the outcome of an unfamiliar program and explain why Telos chose that outcome. It should also tell them what evidence would justify changing the rule.

Start with the [template](./TEMPLATE.md). Read [TDR-0001](./0001-classes-are-closed-by-default.md) for a language rule with a module boundary or [TDR-0005](./0005-interpolation-fusion-and-lint-foundation.md) for a rule that crosses the parser, checker, compiler and VM.

## Choose the question

Write a TDR when two plausible choices would affect what people can write, change an observable result or commit multiple components to the same design. Find the smallest program on which those choices disagree. If they both print the same text, look at evaluation order, identities, diagnostics, allocations or the state left after failure. Explain why the difference matters.

Give each independently reversible choice its own record. When several operations must preserve the same guarantee, give each operation a named subsection. For example, spelling a call `print(x)`, passing `&print` and binding a local named `print` all depend on how the caller identifies a function. The choice of stream belongs to a different record.

Start with the [specification index](../spec/README.md), the current source and the nearest tests. History can explain how a decision arose. Code can show where it takes effect. Neither the presence of an implementation nor the existence of a draft establishes adoption.

## Frontmatter

Use YAML frontmatter between two lines containing `---`. The registry uses a small subset of YAML so that its standalone check works with the Python standard library. Write one key per line, followed by a colon and a space. Use bare tokens for IDs and enumerated values. Use double-quoted JSON strings for dates and prose, and inline JSON arrays of strings for lists. Omit unknown optional fields. Keep each key unique.

```yaml
---
id: TDR-0001
title: "Classes are closed by default"
status: accepted
basis: existing-rule
decided: "2026-11-13"
recorded: "2026-12-31"
updated: "2027-01-01"
summary: "A class admits direct subclasses only when declared base. A sealed base class admits them only in its own module."
topics: ["classes", "inheritance", "module boundaries"]
authority: ["../spec/lang/objects/class-model.md#17-subclassability-is-opt-in", "../spec/lang/objects/source-declarations.md#1-declaration-modifiers"]
related: []
origin: "archived TDR-0110"
evidence_revision: "d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765"
---
```

| Field | Meaning |
| --- | --- |
| `id` | Permanent `TDR-NNNN` identifier. Use `draft` until registration. |
| `title` | The decision in sentence case. Match the title in the H1 and [registry](./README.md#decisions) exactly. |
| `status` | Use `draft` while unresolved. Registered values are `accepted`, `superseded` and `retired`. Capitalize the first letter in the index. |
| `basis` | `existing-rule` documents a previously established choice. `new-decision` records a newly approved choice. Identify the source of approval in History. |
| `decided` | Optional date of adoption. For a historical choice, state precisely which part was settled on that date. Omit it when no source establishes the date. |
| `recorded` | Date the record first entered this series. Keep it when revising the record. |
| `updated` | Date of the latest substantive change to this record. Use `YYYY-MM-DD` for all dates. |
| `summary` | A self-contained answer that makes sense in a search result without the surrounding document. Include the deciding condition. |
| `topics` | A short list of subject names that a reader would search for. |
| `authority` | One or more relative paths to governing sections or explicit project decisions. Link them again in the prose. If adoption is pending, keep the draft unnumbered. |
| `related` | Current TDR IDs whose rules interact with this one. Explain each relationship in the text. Use `[]` if there are none. |
| `origin` | Optional historical attribution. Keep archived identifiers out of current relationships and link the original source in History. |
| `evidence_revision` | Git revision inspected for the implementation claims. Prefer the full commit ID. Record the inspection date and relevant working-tree differences under Evidence and limits. |
| `amends`, `supersedes`, `superseded_by` | Optional lists of current IDs. A superseded record needs at least one successor in `superseded_by`. Explain the scope and dates in both histories. |

For an unnumbered draft, dates and evidence can remain open while the author investigates. Resolve every required field before assigning a number. Never infer an adoption date from a filename or invent an approver to fill a field.

## Writing the record

Use the nine second-level headings in the template, in order. Use descriptive third-level headings to give individual rules and examples stable link targets. Keep each prose paragraph on one source line and let the reader's editor wrap it. Use line breaks for paragraphs, lists, tables and code. Keep Telos indentation and significant whitespace intact.

### Decision and context

Lead with the answer. Give the default, the permitted exception and the boundary of that exception. Use the terms the owning specification defines. Introduce the example that forced the choice while the reader still has the answer in view.

A precise statement identifies who does what. “The checker compares the declaring modules of a sealed parent and its direct child” explains how to decide a case. “Inheritance is restricted” leaves both the comparison and the scope open.

### Rules

Distinguish the language guarantee from one implementation of it. Trace the deciding fact from its owner to the operation that consumes it. Include invalid input, the phase that rejects it and what has already happened by then. A short table works well for a finite set of cases. Use a numbered sequence when order is observable.

When the model loses information, show the collision. A single `canSubclass` bit can distinguish `class Token` from `base class Token`. It cannot distinguish `base class Token` from `sealed base class Token`. A child declared outside the parent's module exposes exactly where the lost information matters.

If several implementations satisfy the contract, name the observable guarantee and give two permissible implementations. If the rule itself remains unsettled, describe the competing readings and the case that separates them. Keep the record in draft until the owner resolves it.

### Examples

Write enough Telos to reproduce the decision. Prefer complete, independent programs in `telos` fences. Show imports, declarations and the call that makes the behavior visible. For a module boundary, label each file and use explicit imports. Identify excerpts, pseudocode and assumptions. Keep a rejected declaration separate from the program whose output you show.

A useful set includes a successful case, a controlled change to that case and a boundary where an apparently reasonable interpretation gives the wrong answer. Show a runtime failure when the timing of effects matters. For an internal representation decision, pair a Telos program with a trace through the relevant compiler or artifact boundary.

| Observable | What to record |
| --- | --- |
| A returned value | Give the value and its type when the distinction matters. A console side effect alone says nothing about the result of the expression. |
| Output | Separate standard output and standard error. Use `text` fences for layout and quoted escapes when a trailing newline matters. State assumptions about terminal width and color. |
| A diagnostic | Identify parser, checker or runtime, the source location, severity and stable code when available. Keep example message text separate. |
| Partial effects | Trace the steps that happened before failure. Specify which writes, assignments or published facts remain observable. |
| A performance claim | Identify what was counted and where. Equivalent program output cannot establish allocation counts. |

Label examples as **expected** unless a completed run at the stated revision established the result. Link the closest fixture. Explain any difference between that fixture and the example, especially missing imports, a different build mode or a boundary the fixture never crosses.

### Rationale and alternatives

Apply the strongest competing design to the same example. Give the benefit it offers, the constraint it fails to meet and the cost Telos accepts in return. Call an alternative rejected only when a source records the rejection. Identify a comparison supplied by the current author as analysis. If the original reason is missing, say so.

### Consequences

Trace a change through a real client, artifact, editor feature or test. Explain who benefits, who pays and which existing assumptions would become false. Give a concrete trigger for reconsideration. Distinguish a reason to revisit the decision from a defect in the current implementation.

### Evidence and limits

Link a claim to the symbol, fixture or completed check that establishes it. For a cross-layer claim, identify the producer and the consumer where a wrong value would have an effect. Include a revision and date. Describe relevant local differences and separate source inspection from execution.

When implementation and specification disagree, preserve both accounts. State the visible effect, the scope of inspection and the smallest check that could resolve the uncertainty. For example, a runtime message can establish the text of a failure while leaving the catchable exception type unknown.

### History and references

Preserve the original problem, decision and rationale in the record even when they can be recovered from a link. Give the original date if known. Explain later changes without attributing them to the earlier decision. Distinguish citations such as [archived TDR-0001](../decisions-old/accepted/0001-record-architecture-decisions.md) and [TDR-0001](./0001-classes-are-closed-by-default.md) by series and title.

Use repository-relative Markdown links and stable section anchors. Name source symbols in the text so readers can still find them after line numbers move. Use References as a short reading list with a reason to follow each link. Put supporting links beside specific claims throughout the record.

## Changing a decision

Correct errors and broken links in place. Update `updated` for substantive revisions. Date new evidence and preserve the scope of earlier observations. A different ruling on the same facts requires a new decision.

| Change | Earlier record | Later record |
| --- | --- | --- |
| Amendment | Keep `accepted`. Link the amendment beside the affected rule and identify what survives. | Set `amends` and identify exactly which cases change. |
| Replacement | Set `superseded`, fill `superseded_by` and link the successor at the top. | Set `supersedes` and explain the transition for existing clients. |
| Retirement | Set `retired`. Give the date, authority and reason in History. Preserve its number and path. | No successor is required. |

## Registration and review

1. Read the record without following links. Check whether a reader can predict a new case, identify the decisive constraint and tell what remains unverified.
2. Follow the links. Compare each example with the owning rule and fixture. Verify that each stated result is either an expectation or supported by a completed check.
3. Use the next consecutive ID in the [registry](./README.md#decisions), beginning with `TDR-0001`. Save the record directly here as `NNNN-short-title.md`. Keep drafts unnumbered. Include superseded and retired records when counting.
4. Match the filename, YAML, H1 and table row. Use `# TDR-NNNN — Title` and one registry row with ID link, title, status and a question. Link any affected records in both directions.
5. Run `python3 scripts/validate_release_gate.py --check-tdrs` from the repository root. The check verifies registration and structure. A reviewer still needs to judge the reasoning, follow external references and evaluate the evidence.
