//! Canonical, deferred diagnostic attributes. Layout is acquired in a private
//! candidate. Only ordinary checked impls can supply Error or Display evidence.
mod bind;
mod generate;
mod projection;
pub use projection::{DescriptionPart, ErrorDescription, HostErrorDescription, HostPart};

use crate::cli_derive_plan::PreSemanticScope;
use crate::core_surface::{registered_error_trait, universe_module};
use crate::diagnostic::{DiagnosticCode, DiagnosticSeverity, SemanticDiagnostic};
use crate::identity::{CallableId, ConformanceHeadId, DataComponentId, DeclarationId, ModuleId, VariantFieldId, VariantId};
use crate::impls::{ConformanceCompleteness, ConformanceTarget};
use crate::snapshot::SemanticSnapshot;
use crate::workspace::SemanticWorkspaceInput;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_ast::ast::{AlgebraicDef, AlgebraicShapeSyntax, Attribute, Statement};
use telos_common::range::SourceRange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Component {
    Product(DataComponentId),
    Case(VariantFieldId),
}

impl Component {
    pub(crate) fn index(&self) -> usize {
        match self {
            Self::Product(id) => id.index as usize,
            Self::Case(id) => id.index as usize,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    Literal(String),
    Field {
        component: Component,
        name_range: SourceRange,
        spec: Option<Box<str>>,
        spec_range: Option<SourceRange>,
        formatter: DeclarationId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cause {
    pub component: Component,
    pub optional: bool,
    pub range: SourceRange,
    /// Consent only. No FromError conformance is issued here.
    pub conversion: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub constructor: CallableId,
    pub variant: Option<VariantId>,
    pub range: SourceRange,
    pub message: Vec<Segment>,
    pub help: Vec<Segment>,
    pub code: Option<(String, SourceRange)>,
    pub cause: Option<Cause>,
    pub forward: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorRecipe {
    /// Derived from the owning module's checked exports on each publication.
    /// This permission is never accepted from a portable recipe.
    pub(crate) exported: bool,
    pub sites: Vec<Site>,
    pub display: ConformanceHeadId,
    pub error: ConformanceHeadId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeAlias {
    pub name: String,
    pub provider: ModuleId,
    pub range: SourceRange,
}

pub(crate) fn attribute_id() -> DeclarationId {
    DeclarationId::new(universe_module(&["diagnostic", "attributes"]), "error".into())
}

pub(crate) fn valid_code(code: &str) -> bool {
    code.as_bytes().first().is_some_and(u8::is_ascii_uppercase) && code.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
}

pub(crate) fn formatter(name: &str) -> DeclarationId {
    DeclarationId::new(universe_module(&["text", "format"]), name.into())
}

fn invalid(module: &ModuleId, range: SourceRange, message: impl Into<String>) -> SemanticDiagnostic {
    SemanticDiagnostic::error_in(module.clone(), DiagnosticCode::AttributeInvalidArgs, message, range)
}

struct Draft {
    definition: AlgebraicDef,
    attributes: Vec<(Option<VariantId>, Attribute)>,
}

#[derive(Default)]
pub(crate) struct Recipes {
    pending: BTreeMap<DeclarationId, Draft>,
    plans: BTreeMap<DeclarationId, Vec<Site>>,
    generated: BTreeMap<DeclarationId, generate::Generated>,
    pub aliases: BTreeMap<ModuleId, Vec<RecipeAlias>>,
    pub diagnostics: BTreeMap<ModuleId, Vec<SemanticDiagnostic>>,
}

impl Recipes {
    pub fn targets(&self, modules: &BTreeSet<ModuleId>) -> BTreeMap<ModuleId, BTreeMap<SourceRange, crate::identity::SemanticTargetId>> {
        use crate::identity::SemanticTargetId;
        let mut result = BTreeMap::new();
        for (owner, sites) in &self.plans {
            if !modules.contains(&owner.module) {
                continue;
            }
            let fields = result.entry(owner.module.clone()).or_insert_with(BTreeMap::new);
            let mut record = |range, component: &Component| {
                fields.insert(
                    range,
                    match component {
                        Component::Product(id) => SemanticTargetId::DataComponent(id.clone()),
                        Component::Case(id) => SemanticTargetId::VariantField(id.clone()),
                    },
                );
            };
            for site in sites {
                for segment in site.message.iter().chain(&site.help) {
                    if let Segment::Field { component, name_range, .. } = segment {
                        record(*name_range, component)
                    }
                }
                if let Some(cause) = &site.cause
                    && !cause.conversion
                    && !site.forward
                {
                    record(
                        SourceRange {
                            start: cause.range.start + 1,
                            end: cause.range.end,
                        },
                        &cause.component,
                    );
                }
            }
        }
        result
    }

    fn report(&mut self, diagnostic: SemanticDiagnostic) {
        self.diagnostics.entry(diagnostic.primary.module.clone()).or_default().push(diagnostic);
    }

    /// Extract just the resolved applications. All unrelated attributes keep
    /// their original argument packs and go through ordinary static staging.
    pub fn collect(input: &mut SemanticWorkspaceInput) -> Self {
        let mut result = Self::default();
        let canonical = attribute_id();
        let scope = PreSemanticScope {
            linked: &input.linked,
            semantic_linked: input.semantic_linked.as_deref(),
            sources: &input.sources,
            interfaces: &input.interfaces,
        };
        let mut changed = BTreeMap::new();
        for (module, unit) in &input.sources {
            if !unit.text.contains('@') {
                continue;
            }
            let is_recipe = |a: &Attribute| a.kind.is_user() && scope.resolve_unqualified(module, a.kind.lexical_root()).as_ref() == Some(&canonical);
            for (index, stmt) in unit.program.statements.iter().enumerate() {
                let Statement::Data(def) = stmt else {
                    let attrs = match stmt {
                        Statement::Class(c) => &c.attributes,
                        Statement::Function(f) => f.behavior.attributes(),
                        Statement::Trait(t) => &t.attributes,
                        _ => continue,
                    };
                    for attr in attrs.iter().filter(|a| is_recipe(a)) {
                        result.report(invalid(module, attr.range, "an error recipe requires a data product or an exact sum case"));
                    }
                    continue;
                };
                let owner = DeclarationId::new(module.clone(), def.name.clone().into());
                let mut sites = Vec::new();
                let mut failed = false;
                let mut take = |attrs: &[Attribute], variant: Option<VariantId>| {
                    let mut matches = attrs.iter().filter(|a| is_recipe(a));
                    if let Some(first) = matches.next() {
                        sites.push((variant, first.clone()));
                        for duplicate in matches {
                            failed = true;
                            result.report(invalid(module, duplicate.range, "duplicate error recipe").with_label(first.range, "first recipe"));
                        }
                    }
                };
                take(&def.attributes, None);
                if let Some(cases) = def.cases() {
                    for case in cases {
                        take(
                            &case.attributes,
                            Some(VariantId::new(owner.clone(), telos_ast::selector::selector_from_case(case))),
                        );
                    }
                }
                if sites.is_empty() {
                    continue;
                }
                let new = changed.entry(module.clone()).or_insert_with(|| (**unit).clone());
                let Statement::Data(clean) = &mut Arc::make_mut(&mut new.program).statements[index] else {
                    unreachable!()
                };
                clean.attributes.retain(|a| !is_recipe(a));
                if let AlgebraicShapeSyntax::Sum(sum) = &mut clean.shape {
                    if sites[0].0.is_none() {
                        result.report(invalid(module, sites[0].1.range, "put an error recipe on each case, not the sum root"));
                        failed = true;
                    }
                    for case in &mut sum.cases {
                        let before = case.attributes.len();
                        case.attributes.retain(|a| !is_recipe(a));
                        if before == case.attributes.len() {
                            failed = true;
                            result.report(
                                invalid(module, case.name_range, "missing error recipe for this exact case").with_label(sites[0].1.range, "sum opted in here"),
                            );
                        }
                    }
                }
                if !failed {
                    result.pending.insert(
                        owner,
                        Draft {
                            definition: def.clone(),
                            attributes: sites,
                        },
                    );
                }
            }
        }
        input.sources.extend(changed.into_iter().map(|(id, unit)| (id, Arc::new(unit))));
        result
    }

    pub fn has_candidates(&self) -> bool {
        self.needs_layout() || !self.plans.is_empty()
    }

    fn needs_layout(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn elaborate(&mut self, input: &mut SemanticWorkspaceInput) {
        self.generated.clear();
        self.aliases.clear();
        if self.needs_layout() {
            return;
        }
        for (owner, sites) in &self.plans {
            let unit = Arc::make_mut(input.sources.get_mut(&owner.module).expect("local recipe module"));
            let aliases = self
                .aliases
                .entry(owner.module.clone())
                .or_insert_with(|| generate::aliases(&unit.program, sites[0].range));
            match generate::elaborate(unit, owner, sites, aliases) {
                Ok(range) => {
                    self.generated.insert(owner.clone(), range);
                }
                Err(d) => self.diagnostics.entry(owner.module.clone()).or_default().push(d),
            }
        }
        self.plans.retain(|owner, _| self.generated.contains_key(owner));
        for (module, aliases) in &self.aliases {
            for alias in aliases {
                crate::cli_derive::inject_synthetic_module_binding(&mut input.linked, module, &alias.name, &alias.provider);
            }
        }
    }

    /// A retry either finishes layout binding or strictly shrinks the set
    /// of owners. Neither the layout pass nor a failed witness can escape.
    pub fn finish(&mut self, snapshot: &mut SemanticSnapshot) -> bool {
        if self.needs_layout() {
            self.bind(snapshot);
            return false;
        }
        let mut verified = BTreeMap::new();
        let mut rejected = Vec::new();
        for (owner, sites) in &self.plans {
            let span = self.generated[owner].range;
            let anchor = sites[0].range;
            let mut errors = Vec::new();
            if let Some(diags) = snapshot.diagnostics.get(&owner.module) {
                for d in diags
                    .iter()
                    .filter(|d| d.severity == DiagnosticSeverity::Error && span.contains(d.primary_range.start))
                {
                    let mut d = d.clone();
                    d.primary_range = self.generated[owner].source_range(d.primary_range).unwrap_or(anchor);
                    d.primary.range = d.primary_range;
                    d.labels.retain(|l| l.span.module != owner.module || !span.contains(l.span.range.start));
                    errors.push(d);
                }
            }
            let witness = |trait_id: &DeclarationId| {
                snapshot.conformance_index.iter().find_map(|(head, c)| {
                    (c.target == ConformanceTarget::Declaration(owner.clone())
                        && &c.trait_ref.declaration == trait_id
                        && c.eligible
                        && snapshot
                            .conformance_witness_plans
                            .get(head)
                            .is_some_and(|plan| matches!(plan.completeness, ConformanceCompleteness::Complete)))
                    .then(|| head.clone())
                })
            };
            if let (Some(error), Some(display)) = (witness(&registered_error_trait().declaration), witness(&formatter("Display")))
                && errors.is_empty()
            {
                verified.insert(
                    owner.clone(),
                    ErrorRecipe {
                        exported: snapshot.module_products.linked_interface(&owner.module).is_some_and(|interface| {
                            interface
                                .routes
                                .values()
                                .any(|route| route.symbol().is_some_and(|s| s.module == owner.module && s.name == owner.name))
                        }),
                        sites: sites.clone(),
                        display,
                        error,
                    },
                );
            } else {
                if errors.is_empty() {
                    errors.push(invalid(&owner.module, anchor, "error recipe requires complete Display and Error witnesses"))
                }
                rejected.push((owner.clone(), errors));
            }
        }
        if !rejected.is_empty() {
            for (owner, errors) in rejected {
                self.plans.remove(&owner);
                for error in errors {
                    self.report(error)
                }
            }
            return false;
        }
        snapshot.error_recipes = Arc::new(verified);
        snapshot.recipe_aliases = Arc::new(self.aliases.clone());
        true
    }

    fn bind(&mut self, snapshot: &SemanticSnapshot) {
        let mut codes = BTreeMap::new();
        let mut rejected = BTreeSet::new();
        for (owner, draft) in std::mem::take(&mut self.pending) {
            let sites = match bind::owner(snapshot, &owner, &draft) {
                Ok(sites) => sites,
                Err(error) => {
                    self.report(*error);
                    continue;
                }
            };
            for site in &sites {
                if let Some((code, range)) = &site.code {
                    let key = (owner.module.project.clone(), code.clone());
                    if let Some((other, prior)) = codes.insert(key, (owner.clone(), *range)) {
                        let message = format!("duplicate error code {code} in this package");
                        self.report(invalid(&owner.module, *range, message.clone()).with_label_in(other.module.clone(), prior, "other declaration"));
                        self.report(invalid(&other.module, prior, message).with_label_in(owner.module.clone(), *range, "other declaration"));
                        rejected.insert(other);
                        rejected.insert(owner.clone());
                    }
                }
            }
            self.plans.insert(owner, sites);
        }
        self.plans.retain(|owner, _| !rejected.contains(owner));
    }
}
