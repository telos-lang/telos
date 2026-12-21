# G4 W3.3 — mandatory symbolic Tuple.at result authority

Base: 2419e4ca6, feat/const-data; existing dirty work preserved. This qualifies the restricted immutable parameter / exact Int-key producer profile, not the entire G4 gate.

## Implementation

- Semantic result formation retains canonical \`At<I>\` under unresolved generic component inhabitance. \`TupleAtSourceObservation::recipe_types\` exposes resolved or symbolic recipe roots without manufacturing concrete presence/slot evidence. The same mandatory producer gate and clean call publication are used.
- Semantic world V64 appends \`RequiredSymbolic { payload, result }\` (tag 5). V63 and earlier reject this mandatory disposition. Export/import, independent obligation census, declaration-prefix replay and executable recipe collection preserve it.
- \`validate_tuple_at_observation_prefix\` reacquires the canonical Tuple subscript type-member declaration and rebuilds the symbolic result using the admitted prefix. The prefix composer in \`external_base.rs\` now includes type-member declarations from immutable admitted generations; otherwise source-denied admission could not reacquire that product.
- Checked-result executable capture in \`artifact/semantic.rs\` preserves canonical metadata digests even for dependent templates. The validator independently checks canonical digest and Closed/Template mode; ordinary structural runtime templates are not changed. Executable schema/bytecode ABI unchanged.
- Existing native checked result machinery reifies against caller environment, validates receiver membership, recomputes G3 lookup payload/presence, then constructs exact Option specialization. No observed runtime value determines a type recipe.

## Diagnosis and regression correction

The original generic fixture annotated \`Option<T>\` while the canonical symbolic result was \`Option<(T, String)::At<0>>\`. Its result relation was blocked and revoked the observation, although dispatch and symbolic result formation succeeded. The fixture now declares the actual dependent contract. No global covariance/equality rule was added; experimental relation change and debug traces were removed. Exact carrier assertions were retained, not replaced with membership checks. General blocked-return handling and dependent-to-nondependent assignability were not changed.

## Qualification

- Focused semantic integration 19/19 (includes generic source publication).
- Source execution test passes: exact generic Int/Bool, miss Never, signed last String; retained runtime ADT specialization asserted.
- Source-denied portable package regression passes: three RequiredSymbolic rows, V63 downgrade rejected, missing executable descriptor rejected, semantic obligation flag downgrade and row removal rejected, canonical payload digest with forged Closed mode rejected. Exact Int/Bool/Never/String carriers and both conditional outcomes checked.
- Artifact-backed focused core integration 11/11 (explicit current Universe artifact for both source compilation and package loading). All adjacent G4/G5 focused regressions pass.
- V61 legacy candidate wire round-trip and mutation regression passes (1/1).
- Affected crates all targets: cargo check -p telos-core -p telos-semantic -p telos-compiler-artifact --all-targets passes.
- Full workspace all-target check failed twice with E0463 (xtask cannot find telos_toolchain_info; retry also telos-cli cannot find telos_doc_site). No unrelated source or build-cache cleanup attempted. Full workspace qualification remains open.
- Universe artifact automatically refreshed and left modified.

## Remaining work

General variadic/concatenated/open pack templates and dependent value-classified key producers are not covered by the restricted scalar profile. Typed Symbol get, raising Int/Symbol subscript, Range slicing, dependent first/last and unrestricted producer/control-flow regions remain open. Full release and wider hostile artifact/GC qualification remain open.

Local logs: /tmp/telos-g4/{semantic,prefix2,mutations,source,core-suite,affected-check,workspace,workspace-retry,legacy-wire}. Earlier logs under /tmp were cleared between continuations; this record is durable. No staging, commit, push or reset.
