# Telosdoc review checklist

Use this checklist when adding or substantially revising public Telos documentation. Not every item applies to every declaration.

## Contract

- [ ] Does the first paragraph say what the declaration means, not merely restate its name?
- [ ] Can the declaration be used correctly without reading `docs/spec`, compiler code, or an implementation plan?
- [ ] Are all important observable guarantees stated at the correct strength?
- [ ] Are failure conditions, mutation, consumption, laziness, ordering, identity, or ownership described when relevant?
- [ ] Are performance characteristics documented when they materially affect API choice?

## Developer guidance

- [ ] Does the comment explain when to use the declaration when a choice is non-obvious?
- [ ] Does it contrast the nearest easily-confused abstraction?
- [ ] Would a developer arriving through editor hover understand the category of value/type/form/class object involved?
- [ ] Is there an example when an example would clarify semantics rather than merely repeat syntax?

## Type-system and Universe declarations

- [ ] Is the relevant domain explicit: value, proper type, type-level form, kind, class object, metaclass, or reflection object?
- [ ] Are unfamiliar but essential public terms defined locally?
- [ ] Are stable semantic laws expressed as developer obligations rather than specification invariants?
- [ ] Have compiler internals, invariant IDs, lowering terminology, witness machinery, and representation details been removed?
- [ ] If the declaration is `AnyForm`, `Kind`, `Meta<C>`, `Class`, or `Metaclass`, does it include the required contrasts from [Universe guidance](universe.md)?

## Prose

- [ ] Is the summary concise and useful on its own?
- [ ] Is the prose direct, present-tense, and free of filler?
- [ ] Are terms used consistently?
- [ ] Are headings specific rather than generic (`When to use`, `Complexity`, `Relationship to ...`)?
- [ ] Is controlled repetition limited to important distinctions rather than duplicated chapters?

## Directives

- [ ] Are only supported Telosdoc directives used?
- [ ] Are new comments using canonical `@returns` and `@raises` spellings?
- [ ] Does each `@param` or `@typeparam` add information beyond the signature?
- [ ] Does each `@raises` state the condition that raises the error?
- [ ] Is `@see` supplemental rather than a replacement for explanatory prose?

## Examples

- [ ] Does each example demonstrate a real semantic point or idiomatic use?
- [ ] Is the example minimal and readable?
- [ ] Does it avoid internal compiler APIs and unstable implementation details?
- [ ] Is a checked example mode used when appropriate?
- [ ] Is `ignore` avoided unless checking is genuinely impractical?

## Final anti-pattern scan

Reject or rewrite documentation containing patterns such as:

| Anti-pattern | Why it is harmful |
| --- | --- |
| 'Represents X' with no semantics | Merely renames the declaration. |
| 'Gets/sets X' | Usually repeats the accessor name. |
| 'Internally the compiler...' | Exposes non-contractual machinery. |
| `TYPE-...`, `DOM-...`, or other invariant IDs | Requires specification context. |
| 'See the spec for details' for basic behavior | Makes Telosdoc non-self-contained. |
| Historical migration narrative | Documents development history instead of current API. |
| Production `@since` before parser/tooling support lands | Produces unrecognized metadata; `@since` is planned but not yet implemented. |
| Telosdoc `@deprecated` | Deprecation belongs to declaration metadata and must drive diagnostics/tooling from one source of truth. |
| Exhaustive parameter boilerplate | Adds volume without guidance. |
| Unchecked pseudo-code presented as normal source | Misleads developers about supported syntax. |
| Vague words such as 'usually' for guaranteed behavior | Weakens the contract. |

## Richness test

Before finalizing, ask:

> Could a competent Telos developer misuse this declaration because the comment assumes a larger concept they have not yet learned?

If yes, teach the missing concept locally or state the necessary relationship to another documented abstraction.

Then ask the inverse:

> Is this paragraph explaining how the compiler happens to implement the concept rather than what developers can rely on?

If yes, remove it or move it to implementation documentation.

## Merge standard

A public comment is ready when it is:

- semantically correct;
- self-contained for normal use;
- proportionate to the declaration's semantic density;
- consistent with neighboring documentation;
- free of implementation leakage;
- useful from both source browsing and generated API documentation.

Documentation quality is not measured by line count. A five-line comment can be complete; a fifty-line comment can still fail if it never explains the developer's actual choice or contract.