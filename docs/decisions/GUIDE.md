# Writing a Telos Decision Record

Write for the maintainer who has a plausible reason to undo the decision.
What example would change their mind? What evidence would change yours?
Preserve enough of both arguments for someone to judge a new case years later.

Use the [template](./TEMPLATE.md) for the shape of the record and
[TDR-0001](./0001-classes-are-closed-by-default.md) for the level of detail.

## Choosing the question

Record choices that affect the language people write, constrain several
subsystems, or would be costly to reverse. A useful test is whether two
implementations could pass today's examples and still disagree on something
important. Write down the case that separates them.

Keep one independently reversible choice per file. For example, forbidding
class reopening and requiring permission to subclass both sound like
"classes are closed." Either rule can change while the other survives. A
record about subclassing needs to explain the distinction. It need not
decide reopening again.

Start with a current program, interface, artifact or failure. Read the
[specification owner](../spec/README.md), trace the relevant implementation
and check what the nearest tests actually assert. Consult history for reasons
the current code cannot reveal. A familiar implementation can still be a bug.

## Identifying the decision

Use the template headings in order. Replace the title and table cells, remove
the quoted prompts, and add descriptive subheadings where readers will need
to cite an individual ruling. A short answer can occupy one paragraph.

| Field | How to fill it |
| --- | --- |
| Status | Use `Draft` while the question is open. Numbered records start as `Accepted`. Later states are `Superseded` and `Retired`. |
| Basis | Use `Existing rule` to explain an established choice in the current system. Use `New decision` for an approved change, including an amendment. |
| Recorded | Give the date the numbered record enters this series, in `YYYY-MM-DD` form. Put any earlier decision date and its source in History. |
| Authority | Link the specific governing sections. If no specification owns the choice, identify the responsible project decision and its source. Flag any pending adoption in the specification. |

For an existing rule, explain which evidence establishes that the behavior is
intentional. For a new decision, cite the approval and say how current behavior
differs. If all you have is an observation, keep the question open. Neither
the presence of code nor the act of writing a TDR confers approval.

## Writing the argument

### Decision and problem

Give the answer first. Use the vocabulary of the owning specification and
define any word with two plausible readings. Describe the situation that
forced a choice. What could the author of a program see? Which assumption
caused trouble? Write established behavior in the present tense and historical
behavior in the past tense. Identify proposals and counterfactuals explicitly.

### Rules and boundaries

Use named subjects and concrete verbs. Replace "inheritance is checked" with
"for a sealed parent, the checker compares the declaring modules of the child
and its direct parent." Specify whose identity matters, when the check runs
and what a failed check prevents. State whether a condition is necessary,
sufficient or both. Identify independent rules that a reader might confuse.

### Worked cases

Use the smallest example that isolates the choice. Identify the module,
caller, version or runtime state if it changes the answer. Pair an allowed
case with a rejected one, or show two different successful outcomes. For a
rejection, say where it occurs, what the user sees and whether anything has
already changed. Distinguish diagnostic codes from message text.
A table works well when one input varies. Use a short trace when order matters.

### Reasons and alternatives

Explain how the constraint leads to the outcome. "Simpler" leaves the reader
guessing which check, assumption or cost disappears. Show what the best
alternative buys and where it fails under the same conditions. Call an
option *rejected* only if a source records that judgment. Label a comparison
you supply today as analysis.

### Consequences

Follow a change through one real dependency. Would an existing program stop
compiling, a cached answer become invalid, or a reader misinterpret old
bytes? Identify who pays that cost. Give a condition under which a different
choice would be worth it. Distinguish a reason to reconsider the rule from
a defect in its implementation.

## When the model cannot express the distinction

State which question the available representation answers, then show what it
loses. Imagine storing just one bit per class, `canSubclass`. It can tell us
whether a class permits any children. It cannot distinguish a parent that
admits children only in its module from one that admits them elsewhere.
A child in another module exposes the lost information.

| Situation | What to preserve |
| --- | --- |
| The decision deliberately leaves freedom | State the observable guarantee and give two permissible implementations. |
| The rule is settled but a representation loses information | Show the two inputs it conflates, the wrong outcome and the boundary where the information disappears. |
| The choice is still open | Give the competing readings, the case on which they differ and who can settle it. Keep the record in draft if this is its central question. |
| The original reason is missing | Say what is known and where the evidence ends. A present-day justification can stand on its own if clearly attributed. |

## Evidence and history

Keep claims close to their evidence. Use repository-relative Markdown links
and name the section, symbol or fixture in the text. A path alone rarely
explains which fact to look for. Anchor a source reading to a revision and
identify any relevant uncommitted changes.

- For a language rule, link its owner and explain the part of the contract
  that decides the example. Put grammar and exhaustive definitions in the spec.
- For implementation behavior, trace the fact to the consumer that could
  violate it. Record any disagreement with the specification, its visible
  effect and the limit of the investigation.
- For verification, say what a fixture asserts. Claim a passing result only
  with a completed check, its scope and revision. Link a durable result or
  give the command and outcome. Keep run logs and implementation plans outside
  the record.
- For historical material, qualify the series and link the exact record.
  Recover lost reasoning from a named revision when possible. Explain which
  parts still hold and which have changed. Never infer a date, vote or reason
  from the ordering of files.

## Changing a decision

Correct links, wording and factual mistakes in place. Date substantial new
implementation evidence so an older observation keeps its original scope.
If a reader would now reach a different ruling on the same facts, write a new
record.

| Change | What happens to the earlier record |
| --- | --- |
| Amends | Keep it `Accepted`. Link the new ruling beside the affected passage and name the part that survives. |
| Supersedes | Mark it `Superseded` and link the replacement at the top. Preserve the original argument. |
| Retires without replacement | Mark it `Retired`. Give the date, authority and reason the choice no longer applies. |

Link back from a successor's History and update the [index](./README.md) so
readers can find the current answer. A reference to the archive conveys
provenance only. Leave archived files alone.

## Review before registration

Read the record once with the links hidden. Can you predict the outcome of a
case the author did not include, explain the cost of the other answer and tell
which facts are uncertain? Then follow the links. Check that the cited text
supports each claim and that the number, filename, title and index agree.
