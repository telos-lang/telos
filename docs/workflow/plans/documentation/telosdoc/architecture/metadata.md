# Documentation metadata architecture

## Separation of concerns

Telos should keep documentation provenance separate from declaration state.

### Documentation metadata

`@since` answers: **When did this documented API first become available?**

It belongs to Telosdoc because:

- it does not change program semantics;
- it should survive into generated API documentation;
- it is useful to documentation search/filtering and release tooling;
- the compiler does not need it to decide whether ordinary source is valid.

### Declaration metadata

`@deprecated` answers: **Should use of this declaration produce migration-aware tooling behavior?**

It belongs to the declaration attribute system because deprecation should be visible to:

- semantic analysis and diagnostics;
- editor completion and symbol presentation;
- generated documentation;
- reference/navigation tools;
- API compatibility and migration tooling;
- reflection only if Telos intentionally exposes declaration attributes there.

Documentation text must not become the control channel for compiler warnings.

## `@since` pipeline

The planned data flow is:

```text
source doc block
  -> telos-doc raw/structural parser
  -> DocDirectiveSyntax::Since
  -> validation / normalized version value
  -> compiler artifact portable documentation metadata
  -> doc-site/API presentation
```

Required implementation surfaces include at least:

- `telos-doc` directive syntax/parser;
- diagnostics for malformed/duplicate `@since`;
- resolved/portable documentation representation;
- artifact serialization versioning;
- doc-site rendering;
- tests for declaration/module docs and artifact round trips.

`@since` is singular per documented owner. Duplicate entries are diagnosed rather than merged.

V1 uses one normalized release-version grammar: `MAJOR.MINOR.PATCH`, with
unsigned decimal components, no shorthand, no `v` prefix, and no prerelease/
build/free-form labels.

## `@deprecated` pipeline

The planned data flow is:

```text
declaration attribute syntax
  -> attribute resolution / validation
  -> semantic declaration metadata
  -> artifact/native-surface propagation as required
  -> use-site diagnostic
  -> IDE/presentation metadata
  -> generated documentation banner
```

The repository audit is complete. V1 uses the existing compiler built-in attribute
pipeline with a per-builtin argument policy, because existing builtins are
positional-only while `@deprecated` uses a closed labeled schema.

Canonical v1 source shape:

```telos
@deprecated(
  since: "0.9.0",
  message: "Use `newApi` instead.",
)
oldApi()
```

`message` is required. `since` is optional and uses the same normalized release
version grammar as `@since`.

Structured `replacement` metadata is deferred until attribute arguments have a
safe canonical declaration-reference representation; v1 does not accept an
unchecked replacement string.

Deprecation v1 is limited to existing canonical attribute-host API units:
classes, traits, data declarations/components/cases, fields/stored properties,
and callable members. Parameters, modules/packages, type members, and other
unsupported hosts are deferred.

Deprecation is retained in semantic/API lifecycle metadata independently of
documentation retention. `@since` remains in documentation/PRESENTATION data.

Native lifecycle metadata is validated and normalized into the same public
presentation model but remains a distinct native authoring channel.

## Generated documentation

Generated docs should present metadata without requiring authors to duplicate prose.

A declaration carrying:

```text
@since 0.4.0
@deprecated(since: 0.9.0, ...)
```

should render conceptually as:

```text
Since 0.4.0
Deprecated since 0.9.0 — Use ... instead.
```

The deprecation banner comes from declaration metadata; `@since` comes from Telosdoc metadata.

## Explicit non-goals

- No `@experimental` Telosdoc directive.
- No `/// @deprecated` as an authoritative deprecation mechanism.
- No free-form arbitrary metadata tags.
- No requirement for the compiler to parse ordinary prose to determine API state.
- No duplication of deprecation state in both an attribute and a doc directive.