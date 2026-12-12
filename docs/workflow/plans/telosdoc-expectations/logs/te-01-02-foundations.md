# TE-01/02 initial implementation tranche

HEAD at start: c444b3e76. Existing dirty Stable Tuples edits preserved. No commits or staging.

## Implemented

- telos-ast parser/lib: public parse_module_header, using the existing lexer and metadata parser with a prefix envelope, offset-aware inner docs, first body boundary, header-only diagnostics. Factor shared Parser::from_tokens. Stops before processing remaining body, never discovers registrations past a body token. For malformed/unclosed arguments the lexical envelope may reach EOF. Existing inert metadata grammar remains authoritative. Explicitly reject unsupported dotted/variant module header forms as header errors, never truncate them to a simple name.
- AST/parser/structural_hash: AttrKind::UserMember with structured root/member spans and terminal getter-versus-call distinction, full existing argument Pack. Old variants and structural hashes remain unchanged. Distinct qualified forms hash independently; qualified builtin-like final name is not a builtin.
- semantic attribute_analysis: same construction helper emits ordinary Var/GetProperty/MethodCall expression rather than a dotted unqualified constructor; retains owner-scoped construction identity and full call arguments. phase_evidence uses lexical root and conservatively marks incomplete missing checked evidence. core compiler/attributes handles new user-attribute kind.
- Added nine parser tests (prefix recovery, lexical body error, doc-only header, malformed header, no body search, legacy parity, getter/factory distinction, Pack retention, qualified module header rejection) and two semantic construction-site tests.

## Evidence

All commands used an isolated mktemp Cargo target, CARGO_INCREMENTAL=0, CARGO_PROFILE_DEV_DEBUG=0, CARGO_PROFILE_TEST_DEBUG=0; --offline -j 2. Normal target was locked by concurrent work; only our blocked Cargo invocation was terminated. Raw logs adjacent.

| Command | Result |
| --- | --- |
| cargo test -p telos-ast --test integration attribute_syntax:: | initial 39 passed; final 42 passed, 414 filtered |
| cargo test -p telos-ast --test integration | 450 passed, 4 failed, 1 ignored (before final guard regression) |
| cargo check -p telos-semantic --lib | passed before final header-only guard |
| cargo test -p telos-semantic --lib qualified_attribute | 2 passed, 821 filtered, before final header-only guard |

Broad parser failures: parser::data_tuple_shape_accepts_a_defaulted_value_property_body (unexpected brace); parser::record_row_type_tail_requires_explicit_double_asterisk (old expected rejection); parser::for_loop_over_list and parser::multiple_statements_semicolon_separated (snapshot differences type_arguments [] -> None). These inputs do not use qualified attributes, and failures are consistent with existing concurrent AST/parser changes, but no independent baseline replay was performed; not certified unrelated. No snapshot acceptance. No full core compile, static getter admission or runtime reflection qualification. No testkit/Archon changes. Parser suite not globally green.

## Remaining

TE-01 partial: structured module policy expression representation, including member chains and lossless NumericSuffix arguments, authenticated preflight policy authority, ordinary metadata/interface/artifact compatibility, discovery integration. Current dotted module header intentionally rejects until new form is admitted; @!test alone remains inert metadata, not test registration. Prefer distinguishing typed header expressions from inert metadata and fail closed rather than encode policy expressions into old LiteralV1 or discard them. Audit source/import metadata consumers before changing schema.
TE-02 partial: source-level static getter admission, typed policy getter definitions, canonical registration and static evaluation, dependency evidence, executable/reflection/artifact roundtrip. Current construction-site tests verify AST/semantic input, not full evaluation.
TE-03 onward untouched. Next tranche should complete structured module-header policy syntax and early authority, then qualify actual const Self getter publication and duration bindings. Existing specification files unchanged in this tranche.
