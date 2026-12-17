# Python Aegis — initial qualification

## Reproduction

Run `bash verify.sh` from the project root. The locked development environment
was resolved and installed with uv using CPython 3.12.11 (macOS arm64).
The full command completed with exit code 0. The checked-in log preserves
both expected negative diagnostics and exploratory probe results.

## Results

| Gate | Result |
|---|---|
| Runtime demonstrations | 6/6 |
| pytest | 21/21 |
| mypy 2.4.1 strict positive suite | 15 source files, no issues |
| Pyright 1.1.414 strict positive suite | 0 errors, warnings or information |
| Expected static rejection | 5/5 per checker, diagnostic-specific |
| Ruff 0.17.7 | 24 formatted Python files, no lint violations |

## Exploratory probes

| Probe | mypy 2.4.1 | Pyright 1.1.414 |
|---|---|---|
| Swapped overload body | Accepted | Accepted |
| Generic ParamSpec mapping over both overloaded bound methods | First overload retained; six diagnostics at three other call sites | All tested overloads and union result retained |

The overloaded callable probe checks three concrete job kinds, keyword
arguments and a union-typed job. Pyright accepts every exact assert_type
assertion, including the union of homogeneous pairs. Mypy accepts the
expression calls but rejects statement, module and union calls. This is
evidence about these versions and this formulation, not a universal
restriction of Python or of ParamSpec.

The inconsistent overload probe is accepted by both checkers, and when run
it prints a StatementArtifact for an Expression input and an
ExpressionArtifact for a Statement input. The declared interface is
branch-correlated, but the implementation body is checked against its broad
union return annotation. This distinguishes caller-side precision from
verification of the runtime branch's result.

## Scope

The explicit typed operation, decorator and correlated union baselines are
positive controls, not failed approaches. Dynamic mediation uses an explicit
unchecked protocol cast. The runtime validation registry reconstructs
selected-arm evidence from the modeled service signatures, including nested
proxy calls, and a synthetic Key carries a concrete witness. Neither mechanism
is a general type-level surface mapping or arbitrary generic reification.

The fourth-arm extension experiment, generated interface/wrapper comparison,
multidimensional dispatch, and performance measurements remain unperformed.
The runtime model is deterministic and in-process; wrappers are not a
security sandbox.
