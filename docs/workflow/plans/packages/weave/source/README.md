# Candidate source drafts

These are planning-only source sketches. They are not in packages/weave/src, are not compiled automatically, and are not assertions of current syntax support.

- direct-transform.telos: concrete direct transforming wrapper shape using existing Universe explicit-S API.
- decorator-contract.telos: candidate trait-parameter design that avoids unsupported parameterized associated types.
- consumer.telos: target developer usage; intentionally includes future APIs and quantity literal syntax.

The direct transform draft reuses current weave.intercept transformer types while migration is pending. Explicit S and T evidence is required. C0/C2 should convert drafts to isolated runnable probes, document diagnostics, and only then introduce production modules. Ordinary Proxy explicit-S mismatch is tracked in architecture/composition-realization.md; no false implementation stub.
