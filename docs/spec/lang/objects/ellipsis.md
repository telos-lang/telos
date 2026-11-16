# Ellipsis

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the runtime `Ellipsis` value/type and the value-producing
use of the `...` expression token.

## 1. Runtime value

Universe declares:

```telos
data Ellipsis()
const ellipsis = Ellipsis()
```

`Ellipsis` is a nullary data type. It therefore has one structural value per
exact applied type and needs no identity-bearing singleton class.

The exported `ellipsis` binding is the canonical compatibility value and is
equal to `Ellipsis()`.

The earlier buildwork proposal to remove the `ellipsis` binding is not current
semantics.

## 2. Value-producing ellipsis

Where the grammar admits `...` as an expression, it denotes the Ellipsis
value.

Its string and representation forms are `"..."`, and its hash is stable for
the nullary value.

## 3. Metasyntax is not the Ellipsis value

The same token participates in several non-value grammars. Those uses do not
construct `Ellipsis()`:

- selector-pattern rest syntax;
- type/Pack/Tuple remainder syntax;
- other grammar positions where `...` is a structural marker.

Whether a token occurrence is a value or metasyntax is determined by the
owning grammar before ordinary value evaluation.

## 4. Normative invariants

| ID | Rule |
|---|---|
| ELLIPSIS-DATA | Ellipsis is nullary data, not a singleton class |
| ELLIPSIS-COMPAT-BINDING | the exported `ellipsis` binding denotes `Ellipsis()` |
| ELLIPSIS-VALUE-TOKEN | expression `...` denotes the Ellipsis value |
| ELLIPSIS-GRAMMAR-SPLIT | rest/remainder/pattern uses of `...` are metasyntax, not value construction |
