//! Authorized views of a checked recipe, shared by live and imported snapshots.
//! Neither view exposes source positions, local field names or guest callables.
use super::{Component, DeclarationId, Segment, SemanticSnapshot, Site, VariantId};
use crate::console_intrinsic::{FormatSpec, FormatType};
use crate::core_surface::universe_declaration;
use crate::surface::MemberVisibility;
use telos_native_meta::UniverseKey;

#[derive(Debug, PartialEq, Eq)]
pub enum DescriptionPart<'a> {
    Literal(&'a str),
    Placeholder,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ErrorDescription<'a> {
    pub code: Option<&'a str>,
    pub message: Vec<DescriptionPart<'a>>,
    pub help: Vec<DescriptionPart<'a>>,
    pub forward: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum HostPart<'a> {
    Literal(&'a str),
    Int { index: usize, format: FormatSpec },
}

/// A missing message requests the public identity fallback. Never run a guest
/// getter or formatter during unwind, even for one unsupported segment.
#[derive(Debug, PartialEq, Eq)]
pub struct HostErrorDescription<'a> {
    pub code: Option<&'a str>,
    pub message: Option<Vec<HostPart<'a>>>,
    pub help: Option<Vec<HostPart<'a>>>,
    pub forward: bool,
}

impl SemanticSnapshot {
    fn exported_error_site(&self, owner: &DeclarationId, case: Option<&VariantId>) -> Option<&Site> {
        let recipe = self.error_recipes.get(owner).filter(|r| r.exported)?;
        if let Some(id) = case {
            let visibility = &self.enum_semantics.variant_info(id)?.visibility;
            if visibility.name != MemberVisibility::Public || visibility.payload != MemberVisibility::Public {
                return None;
            }
        }
        recipe.sites.iter().find(|s| s.variant.as_ref() == case)
    }

    pub fn public_error_description(&self, owner: &DeclarationId, case: Option<&VariantId>) -> Option<ErrorDescription<'_>> {
        let site = self.exported_error_site(owner, case)?;
        fn parts(segments: &[Segment]) -> Vec<DescriptionPart<'_>> {
            segments
                .iter()
                .map(|s| match s {
                    Segment::Literal(text) => DescriptionPart::Literal(text),
                    Segment::Field { .. } => DescriptionPart::Placeholder,
                })
                .collect()
        }
        Some(ErrorDescription {
            code: site.code.as_ref().map(|c| c.0.as_str()),
            message: parts(&site.message),
            help: parts(&site.help),
            forward: site.forward,
        })
    }

    pub fn host_error_description(&self, owner: &DeclarationId, case: Option<&VariantId>) -> Option<HostErrorDescription<'_>> {
        let site = self.exported_error_site(owner, case)?;
        Some(HostErrorDescription {
            code: site.code.as_ref().map(|c| c.0.as_str()),
            message: self.trusted_parts(owner, case, &site.message),
            help: self.trusted_parts(owner, case, &site.help),
            forward: site.forward,
        })
    }

    fn trusted_parts<'a>(&self, owner: &DeclarationId, case: Option<&VariantId>, segments: &'a [Segment]) -> Option<Vec<HostPart<'a>>> {
        if segments.is_empty() {
            return None;
        }
        segments
            .iter()
            .map(|s| match s {
                Segment::Literal(text) => Some(HostPart::Literal(text)),
                Segment::Field { component, spec, .. } => {
                    let index = component.index();
                    let ty = match component {
                        Component::Product(id) => {
                            let data = self.data_semantics.data_info(owner)?;
                            if !data.constructor.visibility.is_public() {
                                return None;
                            }
                            data.components
                                .get(index)
                                .filter(|c| &c.id == id && c.is_projectable())?
                                .declared_type
                                .canonical_type()?
                        }
                        Component::Case(id) => self
                            .enum_semantics
                            .variant_info(case?)?
                            .fields
                            .get(index)
                            .filter(|c| &c.id == id && c.is_projectable())?
                            .declared_type
                            .canonical_type()?,
                    };
                    let format = FormatSpec::parse(spec.as_deref().unwrap_or("")).ok()?;
                    if self.store.nominal_origin_declaration(ty) != Some(&universe_declaration(UniverseKey::Int))
                        || !matches!(
                            format.fmt_type,
                            FormatType::Default | FormatType::LowerHex | FormatType::UpperHex | FormatType::Binary | FormatType::Octal
                        )
                    {
                        return None;
                    }
                    Some(HostPart::Int { index, format })
                }
            })
            .collect()
    }
}
