# Errors, limits, security, and compatibility

**Status:** Draft normative proposal

## Error categories

JSON separates syntax errors from target-type decode errors and encode failures.

`json.ParseError` reports malformed JSON or parser resource-limit failure.

`json.DecodeError` may wrap a ParseError and additionally reports type-level failures such as:

- type mismatch;
- missing required member;
- unknown member under Reject policy;
- unknown variant;
- numeric representability/integrality failure;
- custom codec validation failure.

`json.EncodeError` reports failures such as:

- non-finite Float;
- invalid/custom key representation;
- duplicate encoded map key;
- custom codec failure.

The concrete sum variants may evolve, but errors are structured immutable data rather than formatted Strings.

## Positions

Source positions are zero-based UTF-8 byte offsets.

Line/column/snippet rendering is presentation derived from source text and byte offset. It is not the canonical stored coordinate.

## Paths

Nested typed errors carry `json.Pointer`-compatible paths.

Example:

```text
/users/3/address/zip
```

A human renderer may additionally display a friendlier notation, but the structured pointer remains machine-usable.

## Value redaction

Errors do not embed arbitrary source values by default.

A normal diagnostic reports:

```text
expected Int
found String
at /credentials/token
```

rather than echoing the actual credential value.

Explicit debug rendering may opt into value excerpts under user control.

## Resource limits

Parsing hostile JSON is a resource-management problem. The package exposes immutable operational limits conceptually including:

- maximum input bytes;
- maximum nesting depth;
- maximum decoded string bytes;
- maximum numeric token digits;
- maximum array items;
- maximum object members;
- maximum Raw capture bytes.

The exact initial field names may track broader I/O conventions, but all core parser paths must account for the same policy.

## Default limits

Convenience APIs use a documented safe default policy suitable for ordinary application input.

Applications may explicitly select different limits. There is no mutable process-global JSON configuration.

Static evaluation additionally obeys compiler static-execution budgets; JSON Limits do not override compiler budgets.

## Duplicate-key security

Duplicate object member names are always rejected. The rule cannot be disabled in standard `json` because different last/first/preserve behaviors across systems are a known parser-differential hazard.

## Unicode security

Member matching is exact after JSON escape decoding.

There is:

- no case folding;
- no locale-aware matching;
- no Unicode normalization;
- no loose identifier matching.

Aliases must be declared explicitly.

## Primitive coercion

Default typed decoding performs no String/number/Bool coercion. Protocol-specific coercion is an explicit codec.

## Unknown members

Unknown-member policy is separate from parser strictness.

Policies:

- Reject — report undeclared member;
- Ignore — validate and skip undeclared member without materialization;
- Capture — preserve undeclared members in a designated rest value.

Closed structural Records use Reject semantics from their type shape.

Nominal derived object codecs default to Reject unless metadata selects Ignore or Capture.

## Compatibility aliases

Decode aliases may accept historical field/variant names. The encoder emits only the canonical current name.

If both canonical and alias forms for the same logical field occur in one object, decoding reports a duplicate logical field rather than preferring one.

## Complete-document guarantee

Successful ordinary decode means the complete source value was syntactically valid and fully consumed apart from permitted outer whitespace.

Partial/on-demand semantics, if added later, require a separately named API.
