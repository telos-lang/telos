# Architecture: Prelude Function Families, Intrinsics, Deprecation, and Semantic Artifacts

> **Future Location:** `docs/spec/arch/prelude-families-and-intrinsics.md`
> **Status:** Ratified Architectural Specification
> **Affected Crates:** `telos-ast`, `telos-common`, `telos-semantic`, `telos-modules`, `telos-lsp`

## 1. `PreludeFamilyMap` (`telos-semantic/src/prelude.rs`)

`PreludeTypeMap` resolves implicit prelude **type** declarations (`DeclarationId`) from `UNIVERSE_BINDINGS.prelude` and canonical Universe source exceptions, but it has no concept of receiverless module function families (`ModuleFunctionFamily`). To expose `print`, `eprint`, `dbg`, `pprint`, and `epprint` cleanly without synthetic AST nodes or parser keywords, we introduce a parallel `PreludeFamilyMap`.

### 1.1 Data Structure & Bootstrap Invariant

```rust
static CANONICAL_UNIVERSE_PRELUDE_FAMILIES: OnceLock<Arc<PreludeFamilyMap>> = OnceLock::new();

/// Canonical source-visible module function families supplied implicitly by the
/// Telos prelude (`print`, `eprint`, `dbg`, `pprint`, `epprint`).
///
/// Contains only stable `ModuleId` ownership mappings — no store-local `TypeId`
/// or workspace mutation state — so process-wide sharing is safe and prevents
/// resolver/editor drift.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PreludeFamilyMap {
    /// Maps prelude family base name -> canonical owning Universe `ModuleId`.
    entries: BTreeMap<Box<str>, ModuleId>,
}

impl PreludeFamilyMap {
    pub const CANONICAL_CONSOLE_FAMILIES: [&'static str; 5] = [
        "print",
        "eprint",
        "dbg",
        "pprint",
        "epprint",
    ];

    pub fn canonical_universe() -> Self {
        let console_module = crate::core_surface::universe_module(&["io", "console"]);
        let entries = Self::CANONICAL_CONSOLE_FAMILIES
            .into_iter()
            .map(|name| (Box::<str>::from(name), console_module.clone()))
            .collect();
        Self { entries }
    }

    /// Initializes and validates the process-stable prelude family map against
    /// an authoritative `SemanticSnapshot`. Panics if any canonical prelude
    /// family is missing or has conflicting module declarations.
    pub fn initialize_from_snapshot(snapshot: &crate::snapshot::SemanticSnapshot) {
        let expected = Arc::new(Self::canonical_universe());
        for (name, module) in &expected.entries {
            let table = snapshot.module_functions.get(module).unwrap_or_else(|| {
                panic!("PreludeFamilyMap: missing ModuleFunctionTable for canonical module `{module}`")
            });
            assert!(
                table.by_base(name).is_some_and(|family| !family.callables().is_empty()),
                "PreludeFamilyMap: mandatory prelude family `{name}` missing from `{module}`"
            );
        }
        let existing = CANONICAL_UNIVERSE_PRELUDE_FAMILIES.get_or_init(|| expected.clone());
        assert_eq!(
            existing.entries, expected.entries,
            "PreludeFamilyMap: incompatible initialization across snapshots"
        );
    }

    pub fn shared_canonical_universe() -> Arc<Self> {
        CANONICAL_UNIVERSE_PRELUDE_FAMILIES
            .get_or_init(|| Arc::new(Self::canonical_universe()))
            .clone()
    }

    pub fn get(&self, name: &str) -> Option<&ModuleId> {
        self.entries.get(name)
    }
}
```

### 1.2 Lexical Resolution & Shadowing Invariant (`telos-semantic/src/resolver.rs`)

For any unqualified identifier in `Expr::UnqualifiedCall`, `Expr::Var`, or `Expr::CallableReference` (`&name`), lookup proceeds strictly in this order:
1. **Lexical scope chain** (block locals, parameters, pattern bindings, captured upvalues).
2. **Current module scope** (top-level `let`/`const`, local `ModuleFunctionTable::by_base`, selective/module imports, local types).
3. **`PreludeFamilyMap`** -> resolves to `snapshot.module_functions[&console_module].by_base(name)`.
4. **`PreludeTypeMap`** -> resolves to `DeclarationId` (types, `Unit`, `Display`, `Debug`, etc.).

**Shadowing guarantee**: Any local `let print = ...`, parameter `print`, local `fn print(...)`, or `from custom import print` resolves at step 1 or 2. Because `RuntimeIntrinsicRegistry` authorizes strictly by complete `CallableId` (whose owner is `universe.io.console`), shadowed calls never match the registry and never lower to `InvokeIntrinsic`.

## 2. `ImplementationKind::Intrinsic` & `RuntimeIntrinsicRegistry`

### 2.1 Privilege Gate (`telos-semantic/src/module_functions.rs`)
`FunctionDef` already carries `method.implementation: ImplementationKind` (`Telos | Native | Intrinsic | Foreign`). During `collect_module_functions`:
- If `function.method.implementation == ImplementationKind::Intrinsic` and `!module.project.is_universe()`:
  - Emit `SemanticDiagnostic::error_in(module, DiagnosticCode::IntrinsicOutsideUniverse, "intrinsic functions may only be declared inside canonical Universe modules", function.fn_range)`.
  - Exclude the declaration from `ModuleFunctionTable`.
- Inside `universe.io.console`, `intrinsic fn` declarations have no `.telos` body and are admitted normally into `ModuleFunctionTable` and `CallableSignatureTable`.

### 2.2 Canonical `RuntimeIntrinsicRegistry`
Mirroring `StaticIntrinsicRegistry` (`telos-semantic/src/static_intrinsic.rs`), create `telos-semantic/src/runtime_intrinsic.rs`:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicId {
    PrintOne,
    PrintOptions,
    EprintOne,
    EprintOptions,
    DbgOne,
    DbgLabeled,
    DbgMany,
    PprintOptions,
    PprintConfig,
    PprintConfigToWriter,
    EpprintOptions,
    EpprintConfig,
    FormatOptions,
    PformatOptions,
    PformatConfig,
}

#[derive(Clone, Debug, Default)]
pub struct RuntimeIntrinsicRegistry {
    operations: BTreeMap<CallableId, RuntimeIntrinsicId>,
}
```

**Bootstrap completeness invariant**: Every `CallableId` in `universe.io.console` with `ImplementationKind::Intrinsic` must have a 1-to-1 entry in `RuntimeIntrinsicRegistry`. Any unmapped `intrinsic fn` panics during Universe snapshot verification—preventing silent runtime dispatch failures. Each family has at most one rest declaration (satisfying `resolve_local_module_rest_extension`'s single-rest-per-base invariant) and unique minimum selectors: zero-argument `print()` / `eprint()` and multi-argument `print(a, b, ...)` / `eprint(a, b, ...)` resolve directly to `PrintOptions` / `EprintOptions` (which own `print()` / `eprint()`) and lower to `ExecutableIntrinsicSpec::Print { .. }`; labeled `dbg(value, label: "...")` resolves cleanly to exact selector `dbg(_,label)` (`DbgLabeled`), disjoint from `dbg(_,_)` (`DbgMany`).

## 3. Semantic Checking of Intrinsic Calls & `**options`

### 3.1 `IntrinsicCallResolution` (`telos-semantic/src/checker/call.rs`)

When `check_unqualified_call` resolves a callee whose selected `CallableId` is registered in `RuntimeIntrinsicRegistry`, it produces an `IntrinsicCallResolution` stored in `SemanticSnapshot` keyed by `ExpressionId`:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArgFormatPlan {
    /// Statically proven `Display` conformance (canonical or user).
    DisplayWitness { ty: TypeId, conformance: ConformanceId },
    /// Statically proven `Debug` conformance (explicit or auto-derived).
    DebugWitness { ty: TypeId, conformance: ConformanceId },
    /// Plain `class` with no explicit `impl Debug` -> VM structural fallback.
    StructuralDebug { ty: TypeId },
    /// Static type `Dynamic` on `print`/`eprint`/`format` -> Display -> Debug -> Structural.
    DynamicDisplayFallback,
    /// Static type `Dynamic` on `dbg`/`pprint`/`epprint`/`pformat` -> Debug -> Structural.
    DynamicDebugFallback,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntrinsicCallResolution {
    pub expression: ExpressionId,
    pub callable: CallableId,
    pub intrinsic: RuntimeIntrinsicId,
    pub positional_plans: Box<[ArgFormatPlan]>,
    pub spread_plans: Box<[SpreadFormatPlan]>,
    pub validated_options: BTreeMap<Box<str>, ExpressionId>,
    pub has_dynamic_option_spread: bool,
}
```

### 3.2 Per-Argument Heterogeneous Checking
- For each positional argument `i` with type `T_i`:
  - **`print` / `eprint` / `format`**: If `T_i == Dynamic`, emit `ArgFormatPlan::DynamicDisplayFallback`. Else query the conformance solver for `Conforms(T_i, Display)`. If missing, emit `DiagnosticCode::MissingConformance` with a targeted `help` note (`implement 'impl Display for <T_i>' for user-facing output, or use 'dbg(...)' / 'print(<expr>.toDebug)'`).
  - **`dbg` / `pprint` / `epprint` / `pformat`**: If `T_i == Dynamic`, emit `ArgFormatPlan::DynamicDebugFallback`. Else query `Conforms(T_i, Debug)`; if satisfied (explicit or auto-derived), emit `ArgFormatPlan::DebugWitness`; if `T_i` is a plain nominal `class` with no explicit `impl Debug`, emit `ArgFormatPlan::StructuralDebug`.
- For `dbg<T>(_ value: T) -> T`: return type is strictly `T` (never widened to `Object` or `Debug`).
- For `dbg<*Ts>(_ first, _ second, *rest) -> Tuple<*Ts>`: return type is the exact heterogeneous `Tuple<T_0, T_1, ..., T_{n-1}>`.

### 3.3 Single-Schema `**options` Validation
Rather than hardcoding option names in two places, `telos-semantic` derives the allowed `**options` schema for `pprint`/`epprint`/`pformat` directly from the canonical `Data` declaration `universe.io::PrettyOptions`:
- Reads every field `(name, expected_type)` of `universe.io::PrettyOptions`.
- Adds `to: universe.text.writer::TextWriter` for `pprint` (omitted on `epprint`, which is strictly stderr, and on `pformat`).
- For `print` / `eprint` / `format`, validates against `{separator: String, terminator: String, to: TextWriter}` plus `flush: Bool` (on `print` only).
- **Compile-time literal range checks**: If a constant integer literal is passed for `indent` (`< 0`), `width` (`<= 0`), `depth` (`< 0`), `maxItems` (`< 0`), or `maxStringLength` (`< 0`), emit a compile-time `DiagnosticCode::InvalidIntrinsicOptionValue` error.
- **Typo diagnostics**: Unknown labels run `diagnostics/suggest.rs` Levenshtein lookup against the schema keys.
- **Dynamic `**record` spread**: The intrinsic call checker handles `PackItem::Expand { mode: Labeled }` directly (bypassing `can_bind_expansion`'s `RestValueContractKnowledge::Lane`-only gate on general callables). If the spread operand has a statically known closed `Record` row type, validate all row keys/types and reject overlaps with explicit labels at compile time; if `Dynamic`, set `has_dynamic_option_spread = true` so `InvokeIntrinsicPack` validates keys, types, and duplicate labels at runtime.

## 4. Interpolation Format Specifiers (`telos-semantic`)

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FormatAlign { Left, Center, Right }

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FormatSign { Plus, Minus }

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FormatType { Default, Debug, LowerHex, UpperHex, Binary, Octal, LowerExp, UpperExp }

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FormatSpec {
    pub fill: Option<char>,
    pub align: Option<FormatAlign>,
    pub sign: Option<FormatSign>,
    pub alternate: bool,
    pub zero_pad: bool,
    pub width: Option<u32>,
    pub precision: Option<u32>,
    pub fmt_type: FormatType,
}
```

During interpolation hole checking (`telos-semantic/src/checker/expression.rs`):
1. Parse `FormatSpec` from the AST hole node (syntax errors already reported by parser).
2. Validate flag compatibility against `fmt_type` and `T` (e.g., reject `+`/`0` on non-numeric types, reject `#` on `Default`/`LowerExp`/`UpperExp`).
3. Resolve the required trait conformance (`Display`, `Debug`, `LowerHex`, `UpperHex`, `Binary`, `Octal`, `LowerExp`, `UpperExp`) and attach `(ArgFormatPlan, FormatSpec)` to `InterpolationHoleResolution` keyed by `InterpolationSiteId`.

## 5. `@deprecated` Metadata & `LintCode` Architecture

```rust
// telos-semantic/src/diagnostic.rs
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LintCode {
    Deprecated,
    DbgInRelease,
}

// telos-semantic/src/attribute_analysis.rs
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DeprecationInfo {
    pub message: Option<Box<str>>,
    pub replacement: Option<Box<str>>,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DeprecatedTargetKey {
    Declaration(DeclarationId),
    Callable(CallableId),
    Variant(VariantId),
    Field(DeclarationId, FieldKey),
}
```

- `SemanticSnapshot` stores `deprecations: BTreeMap<DeprecatedTargetKey, DeprecationInfo>`.
- `CheckerContext` tracks `inside_deprecated_item: bool` (propagated into nested closures/blocks within a `@deprecated` declaration/callable) to suppress self-deprecation noise.
- `LintCode::DbgInRelease` is emitted when `CompileMode::Release | CompileMode::Unchecked` is active on a `dbg(...)` call site.
- `telos-lsp` maps `DiagnosticCode::Lint(LintCode::Deprecated)` -> `DiagnosticTag::DEPRECATED`, prepends a deprecation banner in hover markdown, and tags completions with `CompletionItemTag::DEPRECATED`.

## 6. Canonical Artifacts & Incremental Fingerprinting

All new semantic products participate in Telos's canonical artifact and incremental invalidation pipelines:
- **`telos-semantic/src/artifact/export.rs` & `import.rs`**:
  - Export/import `deprecations` map (`DeprecatedTargetKey -> DeprecationInfo`) so cross-package callers see `@deprecated` metadata identically to in-package callers.
  - Export/import auto-derived `Debug` conformances for `data`/`enum` declarations through the existing `conformance_import.rs` / `derived_import.rs` pipeline.
- **`telos-semantic/src/db/fingerprint.rs`**:
  - Hash `DeprecationInfo` into `DeclarationFingerprint` and `CallableFingerprint` so adding, editing, or removing `@deprecated` invalidates dependent caller diagnostics on incremental rebuild.
  - Hash `PreludeFamilyMap` entries into Universe baseline fingerprint so cached Universe artifacts never drift from `packages/universe/src/io/console.telos`.
