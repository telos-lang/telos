# Pattern chapter and recipe standard

**Status: editorial policy proposal.** This document supersedes the earlier broad grouped-chapter template for the pattern book. A named pattern is a reusable solution to a particular design problem, not merely a language feature or an application example.

## 1. Hierarchy and granularity

A category is a browsing index. A family directory contains a substantive head chapter (README.md) and named recipe chapters. For example:

```text
patterns/
  mediation/
    README.md
    decorator/
      README.md
      semantic-decorator.md
      logging-decorator.md
      memoizing-decorator.md
      examples/
        logging-decorator/
          logging.telos
          # package manifest and other modules when needed
```

The head chapter explains the general solution, how to recognize the problem, the invariants shared by the variants, a minimal complete example, and a decision guide linking to specific recipes. A reader should be able to learn the Decorator pattern without first reading every decorator recipe.

A recipe is independently useful: a concrete intent, a distinct design mechanism or semantic obligation, and a complete demonstration. A recipe may include multiple examples when they illuminate the same named pattern (for example, logging a calculator and logging a repository). Split examples into separate recipe chapters when the intent, contract, design forces or implementation mechanism materially differs. Do not make a separate recipe solely because the domain names differ.

Use recognizable names where established (Decorator, Strategy, Interpreter, Observer), and precise descriptive names for Telos-specific designs (Restricted Family, Associated-Type Join, Complete Pack Replay). Titles describe a design, not an arbitrary identifier. Stable catalogue identifiers are category/family/recipe paths; earlier CAP, D, and other IDs remain aliases for cross-reference.

## 2. Required head-chapter content

1. Intent, motivating problem, and why the pattern is distinct.
2. Design forces and relevant Telos semantic contracts.
3. Minimal complete representative source with entry point or test, and expected output.
4. Walkthrough of the implementation and interaction of participants.
5. Decision table: when to use each named sub-pattern, and when not to use the family at all.
6. Consequences, trade-offs, failure modes, and links to recipes and normative owners.

The head must not become an omnibus tutorial that repeats all recipes. Keep shared concepts there; each recipe explains just enough context to stand alone.

## 3. Required recipe structure

- **Intent** — one concrete problem and the guarantee sought.
- **Scenario** — a realistic motivating case with explicit inputs and expected behavior.
- **Design** — participants, ownership, data and control flow; explain why the mechanism fits.
- **Complete source** — show imports, declarations, helper implementations, conformance or protocol, concrete providers, composition, entry point or test. List every file if multi-module.
- **Breakdown** — explain the source in reading order; refer to specific declarations and lines rather than restating each token.
- **Demonstration** — exact calls or test commands, inputs, results, and failure examples. Label expected output separately from observed output.
- **Guarantees and obligations** — distinguish compiler evidence, runtime contracts, application laws, and external effects.
- **Variations and trade-offs** — compare the simpler solution, the nearest alternative recipe, and applicability limits.
- **Verification and references** — source identities, receipt/status, normative owner and related chapters.

Prefer a full working miniature over a large incomplete fragment. A full example should not rely on an unstated Document, Clock, Logger, test helper, or other invented API. Provide a minimal definition or actual import. Avoid ellipses as a substitute for implementation; ellipses used as language syntax must be explained.

## 4. Source layout and reuse

A self-contained example may be one Telos file, a set of named modules, or a small package. Keep a dedicated source bundle at examples/<recipe-slug>/ under its family when that is the clearest ownership. Include the actual manifest/dependencies for a package example and documented invocation from the relevant directory. Use the verified current toolchain command rather than inventing a CLI interface.

When an existing package already provides a complete suitable example, link its source and display the full relevant source bundle in the chapter or provide explicit file links for larger dependencies; do not clone an entire package. When an adapted miniature is useful, make it a separate source bundle with its own verification and provenance. Never imply that a source excerpt is complete.

The prose and its displayed source must have one source of truth. Prefer extracting fenced examples from tracked files or checking a digest of the exact displayed block. A demonstration can use several examples if the chapter explains what each adds. Do not mix independent patterns into one recipe merely to make a large demo impressive.

## 5. Demonstration and verification

A runnable chapter must include at least one meaningful positive execution. Include a negative example when the pattern promises a static or authority guarantee, and a behavioral law test where the pattern promises a semantic invariant. A rejection must be attributable to the intended error, not an unrelated parser, dependency or toolchain failure.

A complete source bundle can still be unverified. Label it accurately. For unfinished advanced features, provide a coherent spec-level or proposed design example, its missing dependencies or implementation blockers, and expected behavior; never report that it ran. If a complete example cannot yet be written without inventing language/library features, keep the chapter planned or clearly label the sketch.

Use the [verification policy](../verification/README.md) and register examples in the machine-readable inventory once source exists. Chapter authoring state and execution verification state are independent. Historical source seeds are investigation targets, not executable proof.

## 6. Example editorial contract: Logging Decorator

The head chapter Decorator defines preservation of the original operation's contract. Logging Decorator is a child because it has a particular observation policy, not because logging uses a different syntax.

A complete first example should define a small service, a recording sink, a typed decorator/interceptor, an invocation through the decorated service, and assertions over both the result and the recorded event. A second example may apply the same generic decorator to an unrelated service to demonstrate reuse. Explain whether exceptional exits are observed, whether arguments/results may be logged, and which fields are deliberately omitted. Compare a manually authored domain wrapper with a surface-generic interceptor; do not invent an unavailable logging API or imply that any interceptor can return an arbitrary substitute result.

This is a chapter contract, not source code or a passing receipt. The actual implementation must be authored against current source and typed interception rules.

## Visual documentation contract

Use the [visual system](../visuals/README.md) where a diagram reduces the reader's mental reconstruction work. Family heads should offer a bird's-eye organization when they have multiple participants or variants. Recipes should show relevant semantic relations, structure or execution without redundantly decorating every section. Keep diagram models and generated SVGs beside the owning chapter, use meaningful alt text and a prose summary, and run the freshness validator. Use ASCII or Mermaid when simpler; see [diagram selection](../visuals/diagram-selection.md). Distinguish illustrated expected behavior from observed execution.
