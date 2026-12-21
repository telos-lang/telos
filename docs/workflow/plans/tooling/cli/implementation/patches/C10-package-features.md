# C10 — standard-library quality CLI features

## Objective

Improve packages/cli after C5/C6 make the manual process path stable.

Every syntax feature must be represented in schema, parsing, help, completion, and persisted schema before it is called complete.

## 1 — indexed child lookup

Cli<T>.child(named:) currently scans _children linearly.

For large generated command trees, add an IndexedDict<String,Cli<T>> or equivalent frozen name index while retaining the ordered child list for presentation.

Requirements:

- duplicate names still rejected structurally;
- map/transform rebuilds or preserves the index correctly;
- help/completion order remains deterministic;
- benchmark before claiming performance benefit.

## 2 — aliases and deprecations

Represent aliases explicitly rather than as independent duplicate bindings.

Suggested conceptual record:

~~~text
Alias {
  spelling
  visibility: Visible | Hidden
  deprecation: None | Deprecated(message, replacement?)
}
~~~

Every alias resolves to one canonical binding identity.

Validate collisions across canonical long names, long aliases, short names, short aliases, and reserved help/version spellings.

## 3 — global/inherited options

Model global options in the command tree.

Before implementation decide:

- may globals appear before subcommand?
- after subcommand?
- both?
- how child-local collisions are handled;
- whether one canonical occurrence can be supplied at multiple levels;
- how constraints reference inherited bindings.

Recommendation: allow both before and after subcommand only if one deterministic binding identity is preserved.

Do not add hidden parser state that help/completion cannot describe.

## 4 — environment fallback

The passive @env attribute already exists.

After System.env exists, implement a value-source layer with precedence:

~~~text
explicit argv
  > environment fallback
  > typed declared default
  > missing/error
~~~

Keep scanner.scan pure. Environment resolution should happen in decoder/value-source logic supplied explicit environment access or a higher-level parse context.

## 5 — richer help metadata

Extend schema with data rather than formatting heuristics:

- long description;
- examples;
- default display;
- possible values;
- environment variable name;
- aliases/deprecations;
- section/group heading.

Keep renderHelp deterministic and non-TTY-specific. Styling belongs in a separate presentation layer.

## 6 — richer completion metadata

CompletionItem/schema can grow to represent:

- canonical vs alias;
- hidden/deprecated;
- value candidates;
- file/path hints;
- command ancestry;
- repeatability;
- value requirement.

Shell syntax/escaping remains a C11 tooling concern.

## 7 — suggestions

Unknown-option suggestions should be a presentation layer over structured errors.

If using edit distance, bound candidate work and keep semantic CliError identity stable unless a structured candidate field is explicitly added.

## 8 — structured constraints/errors

ConstraintViolation currently stores display text. Consider structured binding references for better diagnostics and compatibility analysis.

Because this changes public API, do it only with migration tests and a clear rendering layer.

## 9 — Unicode short-option policy

Current schema requires short.byteCount == 1.

That effectively means one byte, not one Unicode scalar. Decide whether this is intentional CLI policy. Changing it affects cluster slicing and must not be treated as a cosmetic bug fix.

## 10 — variadic decoder composition

C7 exposes the limitation of build2...build8.

Long-term recommendation: provide an ordinary Telos pack/record-based decoder composition mechanism if it remains type-checker- and runtime-efficient.

Measure semantic-analysis cost before replacing simple fixed-arity helpers with a sophisticated generic abstraction.

## Required cross-product tests

Every feature updates:

- schema validation;
- scanner/group behavior;
- help;
- completion;
- derived schema/derivation after C7/C8;
- compatibility semantics after C11.

## Forbidden shortcuts

No parser-only features invisible to schema, direct System.env calls from scanner, aliases as duplicate independent bindings, or globals implemented only in help text.

## Exit criteria

Each selected feature has one coherent descriptive model and identical semantics across parser, presentation, derivation, artifacts, and tooling.
