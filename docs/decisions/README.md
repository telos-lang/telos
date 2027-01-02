# Telos Decision Records

Each record answers a design question, shows what a Telos program can observe and explains which alternatives would produce a different result. The [specification](../spec/README.md) defines the language. The records preserve the reasons behind its rules and identify places where the implementation still differs.

[Authoring guide](./GUIDE.md) · [Record template](./TEMPLATE.md) · [Worked example](./0001-classes-are-closed-by-default.md#examples)

## Decisions

| Record | Decision | Status | Question answered |
| --- | --- | --- | --- |
| [TDR-0001](./0001-classes-are-closed-by-default.md) | Classes are closed by default | Accepted | Who can authorize a subclass, and how far does that permission extend? |
| [TDR-0002](./0002-prelude-printing-intrinsics.md) | Printing uses shadowable prelude function families | Accepted | How can a call bypass method dispatch while a local `print` keeps its own meaning? |
| [TDR-0003](./0003-display-and-debug-traits.md) | Display and Debug serve different audiences | Accepted | When can Telos inspect a value that cannot appear directly in a user message? |
| [TDR-0004](./0004-paired-runtime-io-and-pretty-printing.md) | The destination determines how the VM prints a value | Accepted | Where do diagnostics go when output is piped, and which width and color settings apply? |
| [TDR-0005](./0005-interpolation-fusion-and-lint-foundation.md) | Check formatting and issue warnings before fusing output | Accepted | Which evaluations, errors and warnings must survive when formatting and writing become one operation? |

## Reading the printing decisions

Start with [name resolution](./0002-prelude-printing-intrinsics.md#rules) to find the operation a call selects. [Display and Debug](./0003-display-and-debug-traits.md#rules) determine how the value is represented. [Output and layout](./0004-paired-runtime-io-and-pretty-printing.md#rules) determine which bytes go to each stream. [Interpolation and diagnostics](./0005-interpolation-fusion-and-lint-foundation.md#examples) explain how a direct write can preserve the behavior of a string expression.

## Adding a record

1. Copy the [template](./TEMPLATE.md) to an unnumbered draft. Read the [guide](./GUIDE.md) for the metadata fields, evidence requirements and review process.
2. After adoption, take the next number in the table. Use at least four digits, starting at `0001`, and save `NNNN-short-title.md` directly in this directory. Keep the number and path permanently.
3. Add one row under **Decisions** in numerical order. Match the ID, title and status in the file. Link related records in the text and record any change to an earlier ruling in both histories.
4. From the repository root, run `python3 scripts/validate_release_gate.py --check-tdrs`. Review the cited sources and examples separately.

## Historical references

This series starts at TDR-0001 and documents the existing implementation and accepted rules. The [previous series](../decisions-old/README.md) remains available for historical research. Its numbers have a separate meaning. For example, [archived TDR-0001](../decisions-old/accepted/0001-record-architecture-decisions.md) concerned record keeping. [TDR-0001](./0001-classes-are-closed-by-default.md) concerns class inheritance.

Cite an archived decision explicitly and link its original file. A current record must be understandable even if no other historical decision is ever brought into this series. The release gate needs only the current registry and its records.
