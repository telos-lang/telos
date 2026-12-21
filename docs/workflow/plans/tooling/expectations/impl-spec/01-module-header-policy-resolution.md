# Recoverable module-header policy resolution

**Implements:** ../spec/01-module-registration-and-discovery.md, 02. **Owns:** early syntax and policy boundary.

## Existing path

telos-ast/src/ast.rs has Module { program, range }, Program { preamble, statements }, ModulePreamble { metadata, dependencies, range }. ModuleMetadataAttribute has name:String, arguments:Vec<MetadataLiteral>, range. MetadataLiteral includes Unit, Bool, Int(String), Float, String, Symbol, Tuple, Record. parser.rs parse_program runs parse_module_metadata_header, parse_module_preamble_deps, then body recovery. parse_module_metadata_header consumes Token::AtBang and an identifier plus optional inert literal arguments. It cannot parse mode.release or NumericSuffix in its current literal argument grammar. Public parse() returns recovered program/errors, parse_source() discards it on first error. scan_comment_trivia is fallible. The body can therefore already be recovered in some cases, but that is not a reliable prefix-only discovery API.

telos-modules/src/metadata.rs ModuleMetadata::from_ast assigns Module/Package target; explicitly treats unknown metadata as inert data, not semantics. interface.rs calls it during interface construction; structural_hash.rs, fingerprint.rs, compiler_artifact.rs and clone_with_allocation_budget participate in retention/serialization. Ordinary metadata consumers must remain compatible. Do not make every @! entry a user-executed registration hook.

## Target

Factor a public prefix parser using the same lexer and header parser, returning retained module docs, original spans, structured metadata, first body offset and header errors. Stop at first nonheader token; do not require a successfully lexed body. Inspect Parser::new's tokenization/recovery before factoring: ensure an unterminated body string or other lexical error cannot destroy the preceding valid header. Maintain exact source byte offsets and comment ownership. Use same parser for full program and prefix, avoiding grammar divergence. No regex scanning. If lexing the first body token fails after a terminated valid header, classify that as body failure, not malformed policy. Unclosed header argument list is a configuration error.

Logical API:

~~~rust
struct RecoveredModuleHeader {
    source: SourceId,
    revision: SourceRevision,
    metadata: Vec<ModuleMetadataAttribute>,
    // retained inner docs and original spans
    body_start: usize,
    // typed header-only diagnostics
}
struct ResolvedTestModulePolicy {
    registration: ModuleRegistration, // implicit suite, explicit suite, module test
    compilation: EffectiveCompilationPolicy,
    execution: EffectiveExecutionPolicy,
    authority: PolicyAuthorityIdentity,
    header_digest: SourceDigest,
}
~~~

Use structured member path segments with individual ranges; preserve simple metadata names. Extend inert argument syntax only with admitted forms, including a lossless numeric suffix representation (coefficient, suffix, ranges) and literal calls required by the approved header profile. Do not encode arbitrary AST expressions into an inert MetadataLiteral or silently stringify them. Prefer a separate header-policy syntax form alongside existing inert metadata if preserving old wire contracts makes this cleaner. Inventory every exhaustive AST/metadata match, hash, allocation clone and artifact decoder. Version changed schemas; reject incompatible or malicious imports; do not permit header data to authenticate itself.

## Bootstrap authority

Resolve reserved testing header names in an explicitly admitted tests world using canonical toolchain-owned policy descriptors. Existing telos-modules/src/project.rs tracks authenticated TestingFrameworkPackage identity; telos-semantic/src/testing_attribute.rs TestingPackageAuthority resolves testkit/hypothesis owners for ordinary registrations. Reuse this identity discipline, but a header policy cannot require loading the invalid subject's semantic snapshot. Establish the canonical test policy table from the toolchain/approved framework product, version and hash it; bind each getter/factory to its actual canonical declaration and typed contribution. No source-spelling-only privilege for arbitrary imported names. This is a special early resolution environment, not general user-code evaluation. Unknown ordinary inert metadata remains inert; unknown members/options of recognized policy families or malformed recognized test policy are configuration errors. Outside admitted testing worlds, testing registration must not silently create targets.

Ordinary header testing names need no imports. Explicitly reject collisions in the reserved header environment; unrelated lexical declaration of s/mode in body does not redefine early meaning. For successful subject analysis, verify ordinary canonical policy construction where applicable against the preflight typed result, in an isolated policy context, not in the subject's arbitrary lexical scope. For intended invalid source use the authenticated early policy record alone. No assertion of arbitrary module-level Attribute support yet.

Freeze source bytes/digest, source-world identity, effective policy and authority before plan. Recheck identity on acquisition and refuse stale plan. Parse-negative diagnostic matching consumes actual full-parser diagnostics, never the discovery parser's configuration errors.

## Qualification

Existing @! inert metadata roundtrip; valid @!test plus malformed body string; incomplete header; header-looking strings/comments; dotted getter and variadic tags; unknown members; spoofed authority; conflicting suite/test; policy mismatch after full parse; stale source; empty helper; package-level vs module-level target; codec mutation and allocation-budget checks.
