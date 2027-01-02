---
id: draft
title: "State the decision in one sentence"
status: draft
basis: existing-rule
recorded: "YYYY-MM-DD"
updated: "YYYY-MM-DD"
summary: "What changes for a caller or implementer, under which conditions?"
topics: ["primary topic", "affected subsystem"]
authority: ["../spec/path/to/owner.md#governing-section"]
related: []
evidence_revision: "Git revision inspected"
---

# TDR-NNNN — State the decision in one sentence

<!-- Copy this file to an unnumbered draft. Follow GUIDE.md, replace the prompts, and remove the comments before registration. Add decided, origin and amendment or replacement fields when applicable. -->

## Decision

**State the rule in language a caller can use.** Identify the default, who can change it and how far an exception extends. Link the governing section at the point where its wording matters.

## Context

Describe a real program, API or failure that forced the choice. What could two reasonable implementations do differently? Who would observe the difference, and what would it cost them?

## Rules

### Name the operation and its owner

Define the inputs and the fact that determines the outcome. Say where that fact comes from, which component checks it and when a result becomes visible.

| Condition | Outcome | Reason |
| --- | --- | --- |
| Ordinary case | What the caller observes | Which rule applies |
| Boundary case | What changes | Which input changed |
| Invalid case | Where the operation stops | What remains unchanged |

### Name the limit or interaction

Explain which nearby rule remains independent. If a representation loses information, give two cases it treats alike and identify the point where a consumer needs to tell them apart.

## Examples

### A complete successful program

Give the module or file name and any assumptions about imports, execution mode or destination. Replace this illustration with Telos source that demonstrates the decision.

```telos
base class Greeting {
  text() -> String { "hello" }
}

class Welcome() is Greeting {}
print(Welcome().text())
```

**Expected standard output**

```text
hello
```

Explain the step that produces this result. Link the nearest fixture and say which part it covers.

### Change one fact

Keep the surrounding program fixed. Here only the permission on the parent changes. Run this as a separate program.

```telos
class Greeting {
  text() -> String { "hello" }
}

class Welcome() is Greeting {}
print(Welcome().text())
```

**Expected rejection.** Semantic checking reports `class.not_base` on the attempted inheritance. Execution never reaches `print`. Replace this paragraph with the relevant phase, stable code, location and surviving effects.

### Show the case most likely to be misread

Use another module, a dynamic value, a nested call, an artifact boundary or a different destination when it changes the outcome. Include the source and walk through the result in order.

## Rationale and alternatives

Explain which constraint decided the question. Give the strongest alternative its best case and apply it to the same example. Identify which arguments come from the original discussion and which are present-day analysis.

## Consequences

Identify a real beneficiary and a real cost. Trace a change through a dependent program, stored representation or tool. Give a concrete reason to reconsider this choice and say which guarantees could survive the change.

## Evidence and limits

Give the date and scope of the review. Identify relevant local changes on top of `evidence_revision`. Separate the specified outcome from what source inspection and completed checks establish.

| Claim | Source or check | What the evidence establishes |
| --- | --- | --- |
| Rule at its owner | Link to a section and symbol | The fact established here |
| Behavior at a consumer | Link to code or a fixture | The result this consumer would accept or reject |

Describe discrepancies, unresolved cases and the smallest observation that would settle each one. Label checks that were inspected but never executed.

## History

Record the date and basis for adoption when known. Explain what changed, what survived and why. Link any affected record in both directions. Qualify an archived source explicitly and preserve its material reasoning here.

## References

- **Authority.** Link the governing specification sections and explain which question each settles.
- **Related decisions.** Link the current records a reader needs and name the boundary between them.
- **Further evidence.** Point to a representative application or fixture when it helps reproduce the example.
