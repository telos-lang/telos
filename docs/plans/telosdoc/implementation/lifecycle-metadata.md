# Telosdoc lifecycle metadata implementation

**Status:** implementation-ready design; production source remains untouched.

This package implements the accepted lifecycle split:

```text
Telosdoc metadata
  @since MAJOR.MINOR.PATCH

declaration metadata
  @deprecated(...)
```

There is deliberately no Telosdoc `@deprecated` and no `@experimental`.

---

# 1. Shared release-version value

## V1 grammar

Use one canonical grammar:

```text
MAJOR.MINOR.PATCH
```

Each component is an unsigned decimal integer representable as `u32`.

Examples:

```text
0.1.0
1.0.0
12.34.56
```

Reject in v1:

- `1`;
- `1.2`;
- `v1.2.3`;
- prerelease labels such as `1.2.3-beta.1`;
- build metadata;
- arbitrary release names;
- leading zeroes except the single digit `0`.

This is intentionally narrower than full SemVer. It gives artifacts and tooling
a canonical normalized value and leaves room for a later schema extension.

## Owner

Add a shared value in `telos-common`, for example:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ReleaseVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}
```

Provide strict `FromStr` and canonical `Display` implementations.

Do not preserve authored zero padding or free-form labels.

## Tests

- valid numeric triples;
- overflow;
- missing/excess components;
- leading-zero rejection;
- non-ASCII digits rejected;
- `parse(display(v)) == v`.

---

# 2. `@since` Telosdoc directive

## Source syntax

Canonical:

```telos
/// Returns a frozen view.
///
/// @since 0.7.0
freeze() -> FrozenList<T>
```

Exactly one version token follows `@since`. No prose continuation is allowed.

## Parser syntax model

### File

`telos-doc/src/directive.rs`

Add:

```rust
Since {
    version: ReleaseVersion,
    range: SourceRange,
}
```

Update `DocDirectiveSyntax::range()` and public exports as required.

Keep `Since` in the directive list rather than adding an unrelated top-level
field to `DocDocumentSyntax`; authored ordering remains preserved and parser
architecture stays uniform.

## Parser

### File

`telos-doc/src/parser.rs`

Add `@since` handling that:

1. requires exactly one argument;
2. parses with `ReleaseVersion`;
3. rejects trailing text;
4. does not consume continuation lines;
5. emits `DocDirectiveSyntax::Since`.

Malformed `@since` must not silently degrade to an unknown directive or prose.

## Diagnostics

### File

`telos-doc/src/diagnostic.rs`

Add stable codes:

```text
telosdoc.invalid_since
telosdoc.duplicate_since
```

Suggested enum variants:

```rust
InvalidSince
DuplicateSince
```

Use `InvalidSince` for grammar/content errors. Enforce singularity during
semantic documentation resolution, where the full declaration document is known.

---

# 3. Semantic documentation representation

### File

`telos-semantic/src/documentation.rs`

Add:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedSinceDoc {
    pub version: ReleaseVersion,
    pub range: SourceRange,
}
```

and:

```rust
ResolvedDocDirective::Since(ResolvedSinceDoc)
```

During documentation resolution:

- retain the first valid `@since`;
- diagnose every additional occurrence as `DuplicateSince`;
- never merge versions or choose a min/max;
- preserve source ranges for editor diagnostics.

## Module docs

Allow `@since` on module docs as well as declaration/member docs.

A module-level value means the documented module/API surface first appeared in
that release. It does not implicitly assign the same version to child declarations.

---

# 4. Portable documentation artifacts

### File

`telos-compiler-artifact/src/presentation.rs`

Add a normalized portable triple, for example:

```rust
pub struct PortableReleaseVersionV1 {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}
```

Add:

```rust
PortableDocDirectiveV1::Since {
    version: PortableReleaseVersionV1,
}
```

Use the next directive wire tag after the existing Param/TypeParam/Returns/
Raises/See tags.

## Presentation schema

Adding a directive capability changes the PRESENTATION payload.

Recommended writer schema:

```rust
PRESENTATION_SCHEMA_V3
```

New readers should retain compatibility with V2 presentation sections that
contain only the old directive variants. Follow the repository's global artifact
compatibility rules if they require a broader version transition.

## Validation

Artifact validation must reject duplicate `Since` directives in one record.

Because versions are normalized integers, this feature adds no unbounded version
string allocation.

## Export/import

Round-trip:

```text
ResolvedSinceDoc
  <-> PortableDocDirectiveV1::Since
```

exactly.

---

# 5. Generated docs and editor presentation for `@since`

Render structured metadata once, outside prose:

```text
Since 0.7.0
```

The original directive line must remain removed from Markdown body text.

IDE hover priorities remain:

1. signature;
2. useful first-paragraph summary;
3. lifecycle metadata in the standard metadata region.

`@since` must never crowd out the summary that developers need at the use site.

---

# 6. `@deprecated` is declaration metadata

## V1 source syntax

Canonical:

```telos
@deprecated(
  since: "0.9.0",
  message: "Use `newApi` instead.",
)
oldApi() -> Value
```

V1 fields:

```text
message
  required String literal

since
  optional String literal containing canonical MAJOR.MINOR.PATCH
```

Also allow:

```telos
@deprecated(message: "Use `newApi` instead.")
```

Do not add `replacement` in v1.

A structured replacement declaration reference is desirable later, but an
unchecked string is not. Add replacement only after attribute arguments have a
canonical declaration-reference syntax that handles overloads/member sides/
generic declarations safely.

---

# 7. AST built-in attribute support

### File

`telos-ast/src/ast.rs`

Add:

```rust
BuiltinAttr::Deprecated
```

to the enum, `ALL`, `name()`, and `parse()`.

## Per-builtin argument policy

Current compiler-builtin attributes are documented/validated as positional-only.
`@deprecated` intentionally needs labeled arguments.

Do not globally weaken built-in validation.

Introduce per-builtin policy, for example:

```rust
pub enum BuiltinAttributeArgumentPolicy {
    PositionalOnly,
    LabeledOnly,
}
```

or an equivalent `BuiltinAttr::argument_policy()` method.

Existing builtins remain positional-only.

`Deprecated` uses a closed labeled schema:

- `message`;
- `since`.

Reject:

- positional arguments;
- expansion arguments;
- duplicate labels;
- unknown labels;
- missing `message`.

The parser validates argument shape; semantic analysis validates literal types
and the release-version value.

---

# 8. Semantic deprecation metadata

Do not encode source deprecation directly in `NativeLifecycleSpec`.

`NativeLifecycleSpec` contains `&'static str` and is native-catalog metadata.

Add an owned semantic value, for example:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeprecationInfo {
    pub since: Option<ReleaseVersion>,
    pub message: Box<str>,
    pub source_range: SourceRange,
}
```

## V1 legal targets

Use the existing attribute-host model rather than widening syntax solely for
deprecation.

V1 supports:

- class declarations;
- trait declarations;
- data declarations;
- declared data components;
- data cases/variants through their canonical callable/case identity;
- fields and stored properties;
- methods;
- initializers, getters, setters, and index/subscript callables.

V1 explicitly does **not** support:

- callable parameters;
- modules/packages;
- type members/associated types;
- delegation clauses;
- declaration forms that do not currently carry attributes through the canonical
  attribute-analysis pipeline.

Parameters are excluded even though they can carry other attributes: a parameter
is not an independently addressable API lifecycle unit. Modules/packages and
type-level members can be added later with a deliberate canonical owner/syntax
design.

## Canonical owner

Deprecation must attach to canonical API identities, not textual names.

Prefer a lifecycle owner enum aligned with existing semantic target/documentation
identities, for example:

```rust
pub enum LifecycleOwnerId {
    Declaration(DeclarationId),
    Callable(CallableId),
    Field(FieldId),
    DataComponent(DataComponentId),
    StoredProperty(/* canonical property identity */),
}
```

The exact enum should reuse existing canonical IDs where possible; do not invent
a textual owner key for properties or data cases.

Reuse an existing canonical owner enum if it has the right artifact semantics.

## Snapshot index

Add immutable snapshot-owned lifecycle metadata, e.g. `ApiLifecycleIndex`.

Changing only deprecation metadata should invalidate:

- use-site deprecation diagnostics;
- editor symbol presentation;
- API/presentation artifacts;
- generated docs;

without forcing unrelated type inference or runtime lowering.

---

# 9. Attribute resolution

Use the existing semantic attribute-analysis pipeline, but treat
`BuiltinAttr::Deprecated` as compiler metadata rather than executable user code.

It must produce:

- no runtime-retained attribute object;
- no hidden storage slots;
- no arbitrary attribute callable execution;
- no static-evaluation effects.

Validation:

```text
message
  compile-time String literal
  non-empty after literal decoding

since
  optional compile-time String literal
  parsed through ReleaseVersion
```

Reject computed strings. Lifecycle metadata must be available without executing
user code.

---

# 10. Use-site deprecation diagnostics

A use of a deprecated API should warn when semantic resolution identifies the
canonical target.

Add one centralized helper, conceptually:

```rust
fn diagnose_deprecated_use(
    target: &SemanticTargetId,
    use_site: SourceRange,
    current_owner: Option<&SemanticTargetId>,
    lifecycle: &ApiLifecycleIndex,
    diagnostics: &mut ...,
)
```

Integrate at canonical resolution boundaries rather than duplicating checks for
every syntax form.

Coverage must include:

- type/declaration references;
- free-function calls;
- method/member selection;
- constructors;
- fields/properties;
- variants/cases;
- imports/re-exports when the resolved target is deprecated;
- dependency-artifact symbols.

## Diagnostic shape

Use a stable code such as:

```text
deprecated.use
```

Default severity: warning.

Example message:

```text
`oldApi` is deprecated since 0.9.0: Use `newApi` instead.
```

When no version is present, omit the version clause.

At minimum suppress the warning for self-reference inside the deprecated
declaration's own implementation.

Do not automatically suppress every deprecated caller; that can hide real
migration bugs.

---

# 11. Artifact retention and cross-package diagnostics

Deprecation must survive dependency compilation even when documentation is not
retained.

This separation is critical:

```text
@since
  PRESENTATION/documentation retention

@deprecated
  semantic/API lifecycle metadata independent of docs
```

Do not store deprecation only in `DocumentationRecord`.

Add a bounded portable form in the API/semantic artifact owner, e.g.:

```rust
pub struct PortableDeprecationV1 {
    pub since: Option<PortableReleaseVersionV1>,
    pub message: Box<str>,
}
```

Attach it to the exported canonical API symbol/declaration representation that
is loaded for downstream semantic resolution.

Validate message size against artifact limits.

Downstream source using an artifact-only deprecated declaration must receive the
same warning as source-to-source compilation.

---

# 12. Native lifecycle normalization

Native metadata already provides:

```rust
NativeLifecycleSpec {
    since: Option<&'static str>,
    deprecated_since: Option<&'static str>,
    replacement: Option<&'static str>,
}
```

Do not delete this mechanism.

At catalog generation/loading:

- validate `since` with `ReleaseVersion` when present;
- validate `deprecated_since` with `ReleaseVersion` when present;
- preserve the existing replacement-requires-deprecation invariant;
- reject invalid native lifecycle metadata early.

At semantic/API presentation boundaries:

- source `@deprecated` creates owned semantic lifecycle metadata;
- native-only declarations normalize their static lifecycle values into the
  same public presentation/deprecation model;
- source declarations anchoring native implementations must not acquire two
  conflicting lifecycle authorities.

Add a coherence check when source metadata and native catalog metadata disagree
for one canonical callable.

Native `since` remains native declaration lifecycle metadata; Telosdoc `@since`
remains documentation provenance. They may render similarly but are not the same
authoring channel.

---

# 13. Generated documentation

Generated docs combine two independent channels:

```text
DocumentationRecord
  @since

ApiLifecycleIndex / DeprecationInfo
  @deprecated
```

Render conceptually:

```text
Since 0.4.0
Deprecated since 0.9.0 — Use `newApi` instead.
```

The deprecation banner appears even if Telosdoc contains no migration sentence.

Do not synthesize deprecation into `ResolvedDocDirective` or
`PortableDocDirectiveV1`.

---

# 14. Test matrix

## `@since` parser

- valid canonical triple;
- missing version;
- extra trailing text;
- malformed version;
- duplicate in one documentation record.

## Semantic documentation

- module `@since`;
- declaration `@since`;
- callable/member `@since`;
- duplicate singularity diagnostics.

## Presentation artifact

- new schema encode/decode;
- backward read of prior schema;
- Since directive round-trip;
- duplicate portable Since rejected;
- docs retention `None` omits Since as expected.

## `@deprecated` parser/AST

- built-in classification;
- labeled argument policy;
- unknown/duplicate labels;
- missing message;
- positional/expansion rejection.

## Semantic deprecation

- message-only valid;
- since + message valid;
- invalid version rejected;
- computed/nonliteral message rejected;
- unsupported declaration target rejected.

## Use-site warnings

- type use;
- call;
- method;
- field;
- variant;
- import/re-export;
- artifact dependency;
- self-reference suppression.

## Incremental lifecycle behavior

1. compile an ordinary declaration;
2. add `@deprecated`;
3. dependent use-site warning appears;
4. edit only the message;
5. diagnostic/presentation update without broad type invalidation;
6. remove the attribute;
7. warning retires.

## Native lifecycle

- valid native versions accepted;
- malformed native version rejected by generator/catalog validation;
- incompatible source/native lifecycle metadata diagnosed.

## Combined metadata

A declaration may carry:

```telos
/// Creates the legacy value.
///
/// @since 0.4.0
@deprecated(
  since: "0.9.0",
  message: "Use `newApi` instead.",
)
oldApi() -> Value
```

and must retain independently:

```text
introduced = 0.4.0
deprecated = 0.9.0
```

---

# 15. Migration policy

Do not populate first-wave Universe comments with `@since` merely because the
feature exists.

Only add release provenance when it is known.

Never manufacture:

- `0.0.0`;
- `initial`;
- repository-history guesses.

Likewise, do not mark old-looking APIs deprecated without an accepted migration
decision.

Feature implementation and metadata population are separate changes.

---

# 16. Recommended implementation order

## M1 — ReleaseVersion + `@since` syntax

1. shared ReleaseVersion;
2. Telosdoc directive/parser/diagnostics;
3. semantic resolved directive;
4. focused tests.

## M2 — portable Since

1. portable version triple;
2. PortableDocDirective Since;
3. presentation schema transition/backward reader;
4. export/import;
5. render tests.

## M3 — deprecated attribute syntax

1. BuiltinAttr::Deprecated;
2. per-builtin argument policy;
3. parser/AST tests.

## M4 — semantic lifecycle index

1. DeprecationInfo and owner identity;
2. compiler-metadata attribute validation;
3. incremental fingerprints;
4. editor/API exposure.

## M5 — use-site diagnostics

1. centralized target hook;
2. type/call/member/import coverage;
3. incremental retirement/update tests.

## M6 — artifacts/native normalization

1. portable deprecation metadata independent of docs;
2. dependency warnings;
3. native lifecycle validation/normalization;
4. source/native coherence.

## M7 — generated docs

1. Since presentation;
2. deprecation banner;
3. combined rendering;
4. no duplication.

---

# Exit criteria

Lifecycle metadata is complete only when:

- `@since MAJOR.MINOR.PATCH` parses, validates, resolves, survives artifacts,
  and renders;
- duplicate/invalid Since has stable diagnostics;
- `@deprecated` is compiler declaration metadata, never authoritative Telosdoc;
- deprecation warnings work across source and artifact dependencies;
- docs retention cannot erase semantic deprecation metadata;
- native lifecycle metadata projects coherently into public presentation;
- no `@experimental` Telosdoc directive exists;
- first-wave docs remain free of fabricated lifecycle values.