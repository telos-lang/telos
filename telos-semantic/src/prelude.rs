//! Canonical source-visible prelude type policy.

use crate::identity::DeclarationId;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};
use telos_modules::builtin::UniverseSourceProvider;
use telos_modules::builtin_interface::UniverseSourceDeclarationCatalog;
use telos_modules::{ModuleComponent, ModuleId, ModulePath};

static CANONICAL_UNIVERSE_PRELUDE: OnceLock<Arc<PreludeTypeMap>> = OnceLock::new();

/// Canonical source-visible type names supplied implicitly by the Telos
/// prelude.
///
/// Prelude membership comes from explicit `UNIVERSE_BINDINGS.prelude` policy,
/// plus the canonical source-backed Unit alias exception. Both are represented
/// only in this `PreludeTypeMap`; no separate alias catalog or synthetic
/// root/prelude declaration is manufactured.
#[derive(Clone, Debug, Default)]
pub struct PreludeTypeMap {
    entries: BTreeMap<Box<str>, DeclarationId>,
}

impl PreludeTypeMap {
    /// Builds the canonical prelude from explicit native policy plus canonical
    /// source identity.
    pub fn canonical_universe() -> Self {
        if let Some(prelude) = CANONICAL_UNIVERSE_PRELUDE.get() {
            return (**prelude).clone();
        }
        Self::build_source_canonical_universe()
    }

    /// Directly builds the canonical prelude by parsing Universe source files,
    /// bypassing the cached `OnceLock`.
    pub fn build_source_canonical_universe() -> Self {
        let provider = UniverseSourceProvider::new();
        let catalog = UniverseSourceDeclarationCatalog::build(&provider).expect("canonical Universe source declaration catalog must build");
        let mut entries = BTreeMap::new();

        for binding in telos_native_meta::UNIVERSE_BINDINGS.iter().filter(|binding| binding.prelude) {
            // A prelude flag alone is not declaration authority. This lookup
            // rejects stale/native-only rows while deliberately admitting
            // source-authored declarations such as Unit even if older native
            // metadata still classifies their runtime attachment specially.
            let Ok((module, name)) = catalog.declaration_for(binding.key) else {
                continue;
            };
            entries.insert(binding.name.into(), DeclarationId::new(module, name.into()));
        }

        // Unit is the source alias `Tuple<>`, not a runtime-support class. Keep
        // its implicit source name visible through this canonical catalog.
        let unit_module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("unit").expect("canonical Universe component"),
        ]));
        assert!(
            catalog.contains_declaration(&unit_module, "Unit"),
            "canonical Unit alias must exist in Universe source"
        );
        entries.insert("Unit".into(), DeclarationId::new(unit_module, "Unit".into()));

        let duration_module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("time").expect("canonical Universe component"),
            ModuleComponent::from_identifier("duration").expect("canonical Universe component"),
        ]));
        entries.insert("Duration".into(), DeclarationId::new(duration_module, "Duration".into()));
        let timestamp_module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("time").expect("canonical Universe component"),
            ModuleComponent::from_identifier("timestamp").expect("canonical Universe component"),
        ]));
        entries.insert("Timestamp".into(), DeclarationId::new(timestamp_module, "Timestamp".into()));

        let duplicate_key_error_module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("diagnostic").expect("canonical Universe component"),
            ModuleComponent::from_identifier("argument").expect("canonical Universe component"),
        ]));
        entries.insert(
            "DuplicateKeyError".into(),
            DeclarationId::new(duplicate_key_error_module.clone(), "DuplicateKeyError".into()),
        );
        entries.insert(
            "InvalidIntervalError".into(),
            DeclarationId::new(duplicate_key_error_module.clone(), "InvalidIntervalError".into()),
        );
        entries.insert(
            "RangeOverlapError".into(),
            DeclarationId::new(duplicate_key_error_module, "RangeOverlapError".into()),
        );

        let format_module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("text").expect("canonical Universe component"),
            ModuleComponent::from_identifier("format").expect("canonical Universe component"),
        ]));
        if catalog.contains_declaration(&format_module, "Display") {
            entries.insert("Display".into(), DeclarationId::new(format_module.clone(), "Display".into()));
        }
        if catalog.contains_declaration(&format_module, "Debug") {
            entries.insert("Debug".into(), DeclarationId::new(format_module, "Debug".into()));
        }

        let interval_module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("collection").expect("canonical Universe component"),
            ModuleComponent::from_identifier("interval").expect("canonical Universe component"),
        ]));
        entries.insert("Bound".into(), DeclarationId::new(interval_module.clone(), "Bound".into()));
        entries.insert("Interval".into(), DeclarationId::new(interval_module, "Interval".into()));

        let range_map_module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("collection").expect("canonical Universe component"),
            ModuleComponent::from_identifier("range_map").expect("canonical Universe component"),
        ]));
        entries.insert("RangeMap".into(), DeclarationId::new(range_map_module, "RangeMap".into()));

        let proof_module = crate::core_surface::universe_module(&["core", "proof"]);
        entries.insert("Equivalent".into(), DeclarationId::new(proof_module.clone(), "Equivalent".into()));
        entries.insert("Subtype".into(), DeclarationId::new(proof_module.clone(), "Subtype".into()));
        entries.insert("Conforms".into(), DeclarationId::new(proof_module, "Conforms".into()));

        let dispatch_module = crate::core_surface::universe_module(&["callable", "dispatch"]);
        for name in ["Behavioral", "Protocol"] {
            if catalog.contains_declaration(&dispatch_module, name) {
                entries.insert(name.into(), DeclarationId::new(dispatch_module.clone(), name.into()));
            }
        }

        // Builtin classifiers resolve as ordinary prelude references; the annotation
        // resolver recognizes them by canonical identity (`TypingBuiltins::classify`).
        if let Ok(builtins) = crate::typing_builtins::TypingBuiltins::canonical(&catalog) {
            for (name, identity) in [
                ("Any", &builtins.any),
                ("Never", &builtins.never),
                ("Dynamic", &builtins.dynamic),
                ("Type", &builtins.type_alias),
            ] {
                entries.insert(name.into(), identity.clone());
            }
        }

        Self { entries }
    }

    /// Builds the canonical prelude by validating candidate declarations against a predicate.
    pub fn from_declarations<F>(mut contains_decl: F) -> Self
    where
        F: FnMut(&DeclarationId) -> bool,
    {
        let mut entries = BTreeMap::new();

        for binding in telos_native_meta::UNIVERSE_BINDINGS.iter().filter(|binding| binding.prelude) {
            let path: Vec<crate::identity::ModuleComponent> = binding
                .key
                .source_path()
                .iter()
                .map(|component| crate::identity::ModuleComponent::from_identifier(component).expect("canonical Universe component"))
                .collect();
            let module = ModuleId::universe(crate::identity::ModulePath::from_components(path));
            let name = binding.key.name();
            let decl = DeclarationId::new(module, name.into());
            if contains_decl(&decl) {
                entries.insert(binding.name.into(), decl);
            }
        }

        let exceptional_entries = [
            (
                "Unit",
                DeclarationId::new(
                    ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("unit").expect("canonical Universe component"),
                    ])),
                    "Unit".into(),
                ),
            ),
            (
                "Duration",
                DeclarationId::new(
                    ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("time").expect("canonical Universe component"),
                        ModuleComponent::from_identifier("duration").expect("canonical Universe component"),
                    ])),
                    "Duration".into(),
                ),
            ),
            (
                "Timestamp",
                DeclarationId::new(
                    ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("time").expect("canonical Universe component"),
                        ModuleComponent::from_identifier("timestamp").expect("canonical Universe component"),
                    ])),
                    "Timestamp".into(),
                ),
            ),
            (
                "DuplicateKeyError",
                DeclarationId::new(
                    ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("diagnostic").expect("canonical Universe component"),
                        ModuleComponent::from_identifier("argument").expect("canonical Universe component"),
                    ])),
                    "DuplicateKeyError".into(),
                ),
            ),
            (
                "InvalidIntervalError",
                DeclarationId::new(
                    ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("diagnostic").expect("canonical Universe component"),
                        ModuleComponent::from_identifier("argument").expect("canonical Universe component"),
                    ])),
                    "InvalidIntervalError".into(),
                ),
            ),
            (
                "RangeOverlapError",
                DeclarationId::new(
                    ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("diagnostic").expect("canonical Universe component"),
                        ModuleComponent::from_identifier("argument").expect("canonical Universe component"),
                    ])),
                    "RangeOverlapError".into(),
                ),
            ),
            (
                "Bound",
                DeclarationId::new(
                    ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("collection").expect("canonical Universe component"),
                        ModuleComponent::from_identifier("interval").expect("canonical Universe component"),
                    ])),
                    "Bound".into(),
                ),
            ),
            (
                "Interval",
                DeclarationId::new(
                    ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("collection").expect("canonical Universe component"),
                        ModuleComponent::from_identifier("interval").expect("canonical Universe component"),
                    ])),
                    "Interval".into(),
                ),
            ),
            (
                "RangeMap",
                DeclarationId::new(
                    ModuleId::universe(ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("collection").expect("canonical Universe component"),
                        ModuleComponent::from_identifier("range_map").expect("canonical Universe component"),
                    ])),
                    "RangeMap".into(),
                ),
            ),
            (
                "Equivalent",
                DeclarationId::new(crate::core_surface::universe_module(&["core", "proof"]), "Equivalent".into()),
            ),
            (
                "Subtype",
                DeclarationId::new(crate::core_surface::universe_module(&["core", "proof"]), "Subtype".into()),
            ),
            (
                "Conforms",
                DeclarationId::new(crate::core_surface::universe_module(&["core", "proof"]), "Conforms".into()),
            ),
            (
                "Behavioral",
                DeclarationId::new(crate::core_surface::universe_module(&["callable", "dispatch"]), "Behavioral".into()),
            ),
            (
                "Protocol",
                DeclarationId::new(crate::core_surface::universe_module(&["callable", "dispatch"]), "Protocol".into()),
            ),
            (
                "Display",
                DeclarationId::new(crate::core_surface::universe_module(&["text", "format"]), "Display".into()),
            ),
            (
                "Debug",
                DeclarationId::new(crate::core_surface::universe_module(&["text", "format"]), "Debug".into()),
            ),
        ];

        for (name, decl) in &exceptional_entries {
            let present = contains_decl(decl);
            if !present
                && matches!(
                    *name,
                    "Unit" | "Duration" | "Timestamp" | "DuplicateKeyError" | "Equivalent" | "Subtype" | "Conforms"
                )
            {
                panic!("Mandatory prelude declaration {:?} ({:?}) not found in semantic authority", name, decl);
            }
            if present {
                entries.insert((*name).into(), decl.clone());
            }
        }

        if let Some(builtins) = crate::typing_builtins::TypingBuiltins::shared() {
            for (name, identity) in [
                ("Any", &builtins.any),
                ("Never", &builtins.never),
                ("Dynamic", &builtins.dynamic),
                ("Type", &builtins.type_alias),
            ] {
                entries.insert(name.into(), identity.clone());
            }
        }

        Self { entries }
    }

    /// Initializes the process-stable canonical prelude map from an authoritative snapshot.
    pub fn initialize_from_snapshot(snapshot: &crate::snapshot::SemanticSnapshot) {
        crate::typing_builtins::TypingBuiltins::initialize_from_snapshot(snapshot);
        let snapshot_prelude = Arc::new(Self::from_declarations(|decl| {
            snapshot.declarations.contains(decl)
                || snapshot.type_aliases.contains_key(decl)
                || snapshot.trait_headers.contains(decl)
                || crate::checker::proof_predicate::is_proof_predicate_declaration(decl).is_some()
        }));
        let existing = CANONICAL_UNIVERSE_PRELUDE.get_or_init(|| snapshot_prelude.clone());
        if existing.entries != snapshot_prelude.entries {
            let missing_authority = existing
                .entries
                .iter()
                .filter(|(name, _)| !snapshot_prelude.entries.contains_key(*name))
                .map(|(name, declaration)| {
                    let diagnostics = snapshot
                        .diagnostics
                        .get(&declaration.module)
                        .into_iter()
                        .flat_map(|diagnostics| diagnostics.iter())
                        .filter(|diagnostic| diagnostic.severity == crate::diagnostic::DiagnosticSeverity::Error)
                        .map(|diagnostic| format!("{}: {}", diagnostic.code.as_str(), diagnostic.message))
                        .collect::<Vec<_>>();
                    (
                        name,
                        declaration,
                        snapshot.declarations.contains(declaration),
                        snapshot.type_aliases.contains_key(declaration),
                        snapshot.trait_headers.contains(declaration),
                        snapshot.sources.contains_key(&declaration.module),
                        diagnostics,
                    )
                })
                .collect::<Vec<_>>();
            panic!(
                "PreludeTypeMap: incompatible initialization — \
                 entries_only_in_global={:?}, entries_only_in_snapshot={:?}, missing_authority={:?}",
                existing
                    .entries
                    .keys()
                    .filter(|k| !snapshot_prelude.entries.contains_key(*k))
                    .collect::<Vec<_>>(),
                snapshot_prelude
                    .entries
                    .keys()
                    .filter(|k| !existing.entries.contains_key(*k))
                    .collect::<Vec<_>>(),
                missing_authority,
            );
        }
    }

    /// Returns the single process-stable canonical prelude map.
    ///
    /// The map contains only stable source declaration identities; it carries
    /// no store-local `TypeId` or workspace mutation state, so sharing it is
    /// safe and prevents resolver/editor policy drift.
    pub fn shared_canonical_universe() -> Arc<Self> {
        CANONICAL_UNIVERSE_PRELUDE.get_or_init(|| Arc::new(Self::canonical_universe())).clone()
    }

    pub fn entries(&self) -> &BTreeMap<Box<str>, DeclarationId> {
        &self.entries
    }

    pub fn get(&self, name: &str) -> Option<&DeclarationId> {
        self.entries.get(name)
    }

    pub fn contains_name(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &DeclarationId)> {
        self.entries.iter().map(|(name, declaration)| (name.as_ref(), declaration))
    }
}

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
    /// an authoritative `SemanticSnapshot`.
    pub fn initialize_from_snapshot(snapshot: &crate::snapshot::SemanticSnapshot) {
        let expected = Arc::new(Self::canonical_universe());
        for (name, module) in &expected.entries {
            let table = snapshot.module_function_tables.get(module).unwrap_or_else(|| {
                panic!("PreludeFamilyMap: missing ModuleFunctionTable for canonical module `{module}`")
            });
            assert!(
                table.family_by_base(name).is_some_and(|family| !family.callables().is_empty()),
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

    pub fn contains_name(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &ModuleId)> {
        self.entries.iter().map(|(name, module)| (name.as_ref(), module))
    }
}
