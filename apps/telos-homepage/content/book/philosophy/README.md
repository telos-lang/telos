# Development philosophy

Status: chapter plan; principles are proposed developer guidance.

| Chapter | Core thesis | Example |
|---|---|---|
| PHI-01 Meaning before representation | Model semantic distinctions before storage | OrderId vs CustomerId |
| PHI-02 Values and identity | Data and objects solve different problems | Snapshot vs live repository |
| PHI-03 Make invalid states difficult to express | Use closed sums and validated construction where appropriate | Payment lifecycle |
| PHI-04 Independent composition | Shape, behavior, evidence and authority are distinct dimensions | Audited records and reader capabilities |
| PHI-05 Capability-oriented programming | Require what consumers need, preserve relationships | Typed processing pipeline |
| PHI-06 Information preservation | Avoid erasure unless a boundary actually requires it | Typed queries and Families |
| PHI-07 Controlled dynamism | Checked boundaries are deliberate | External input normalization |
| PHI-08 Computation across phases | Use eligible static computation when beneficial | Exact unit tariffs |
| PHI-09 Authority and trust | Knowledge does not grant access | Attenuated repository |
| PHI-10 Simplicity and measurement | Escalate abstraction only for a demonstrated need | Direct function vs generic proxy |

Each chapter should describe the guarantee and the corresponding non-guarantee. Data is shallowly immutable, not automatically deeply immutable. Type-state is not linearity. Explicit capabilities are not a complete effect system. Identity-free values do not guarantee zero allocation. Static computation is bounded and eligibility-dependent.

References: [data model](../../../../../docs/spec/lang/product/model.md), [traits](../../../../../docs/spec/lang/objects/traits.md), [static evaluation](../../../../../docs/spec/lang/typing/static-evaluation.md), [capability attenuation](../../../../../docs/spec/lang/dispatch/capabilities.md).

## Draft chapters

- [Meaning before representation](meaning-before-representation.md) — PHI-01
- [Values and identity](values-and-identity.md) — PHI-02
- [Capabilities, evidence and authority](capabilities-and-evidence.md) — PHI-05
