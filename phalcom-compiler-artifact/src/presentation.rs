//! Bounded `PRESENTATION` section definition and codec (`DOCS003.C4`).
//!
//! Presentation sections carry portable documentation images keyed by canonical
//! stable identities (`PortableDocumentationOwnerV1`). The section format is bitwise
//! deterministic: records are canonically ordered by owner on encode.

use std::collections::BTreeSet;

use crate::codec::{BinaryReader, BinaryWriter};
use crate::error::{ArtifactError, ValidationError};
use crate::limits::ValidationLimits;
use crate::module_world::{Decode, Wire, record, tagged};
use crate::semantic::type_store::{ArtifactKindId, ArtifactTypeId, ArtifactTypeLambdaId, ArtifactTypeParameterId, SelfTypeV1, TypeGraphV1};
use phalcom_type_meta::allocation::{AllocationBudget, AllocationError};
use phalcom_type_meta::generic::StableAssociatedTypeRequirementRef;
use phalcom_type_meta::identity::{
    StableCallableRef, StableDataComponentRef, StableDeclarationRef, StableFieldRef, StableModuleRef, StableProjectRef, StableStaticDomainDeclarationRef,
    StableTypeMemberRef, StableVariantFieldRef, StableVariantRef,
};
use serde::Serialize;

/// Schema version of the `PRESENTATION` section payload.
pub const PRESENTATION_SCHEMA_V1: u32 = 1;

fn read_presentation_items<T: Wire>(input: &mut Decode<'_>, limit: usize, label: &str) -> Result<Vec<T>, ArtifactError> {
    let count = input.reader.read_u32()? as usize;
    if count > limit {
        return Err(ValidationError::ReferentialIntegrity(format!("{label} count {count} exceeds limit {limit}")).into());
    }
    if count > input.reader.remaining() || count > input.items_left {
        return Err(ValidationError::ReferentialIntegrity(format!("{label} count {count} exceeds the remaining presentation budget")).into());
    }
    input.items_left -= count;
    let mut values = input.allocations.vector::<T>(count).map_err(ArtifactError::Allocation)?;
    for _ in 0..count {
        values.push(T::read(input)?);
    }
    Ok(values)
}

fn reject_duplicate_keys<T: Ord>(values: &mut [T], label: &str) -> Result<(), ArtifactError> {
    values.sort_unstable();
    if values.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(ValidationError::ReferentialIntegrity(format!("duplicate {label}")).into());
    }
    Ok(())
}

/// Documentation retention level chosen at package compilation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum DocumentationRetentionV1 {
    /// No documentation is retained and no `PRESENTATION` section is written.
    #[default]
    None = 0,
    /// Documentation of exported declarations and their members.
    Public = 1,
    /// Documentation of every documented declaration, exported or not.
    All = 2,
}

impl DocumentationRetentionV1 {
    /// Decodes a retention tag, rejecting unknown values.
    pub fn from_u8(tag: u8) -> Result<Self, ArtifactError> {
        match tag {
            0 => Ok(Self::None),
            1 => Ok(Self::Public),
            2 => Ok(Self::All),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown retention level {other}")).into()),
        }
    }
}

/// Documentation coverage statistics for an artifact.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct DocumentationCoverageV1 {
    /// Number of retained documentation records.
    pub documented_symbols: u32,
    /// Number of documentable symbols under the same retention filter.
    pub total_symbols: u32,
}

/// Portable owner key for documentation records.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PortableDocumentationOwnerV1 {
    /// A module.
    Module(StableModuleRef),
    /// A top-level declaration.
    Declaration(StableDeclarationRef),
    /// A method, getter, setter, index, or constructor.
    Callable(StableCallableRef),
    /// A stored field.
    Field(StableFieldRef),
    /// A positional component of a data declaration.
    DataComponent(StableDataComponentRef),
    /// A variant of a data declaration.
    Variant(StableVariantRef),
    /// A field of a variant.
    VariantField(StableVariantFieldRef),
    /// A static domain declaration.
    StaticDomainDeclaration(StableStaticDomainDeclarationRef),
    /// A static case: its declared domain and canonical encoded selector.
    StaticCase(StableStaticDomainDeclarationRef, Box<str>),
    /// An associated type requirement of a trait.
    AssociatedType(StableAssociatedTypeRequirementRef),
    /// A type-level member or projection.
    TypeMember(StableTypeMemberRef),
    /// A source-local binding in a module. Reserved: never written by the compiler.
    Binding(StableModuleRef, Box<str>),
    /// A top-level binding of a module, by name.
    ModuleBinding(StableModuleRef, Box<str>),
    /// A variant family: owning declaration and family base name.
    VariantFamily(StableDeclarationRef, Box<str>),
}

impl Wire for PortableDocumentationOwnerV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Module(id) => {
                out.write_u8(0);
                id.write(out)?;
            }
            Self::Declaration(id) => {
                out.write_u8(1);
                id.write(out)?;
            }
            Self::Callable(id) => {
                out.write_u8(2);
                id.write(out)?;
            }
            Self::Field(id) => {
                out.write_u8(3);
                id.write(out)?;
            }
            Self::DataComponent(id) => {
                out.write_u8(4);
                id.write(out)?;
            }
            Self::Variant(id) => {
                out.write_u8(5);
                id.write(out)?;
            }
            Self::VariantField(id) => {
                out.write_u8(6);
                id.write(out)?;
            }
            Self::StaticDomainDeclaration(id) => {
                out.write_u8(7);
                id.write(out)?;
            }
            Self::StaticCase(domain, selector) => {
                out.write_u8(8);
                domain.write(out)?;
                selector.write(out)?;
            }
            Self::AssociatedType(id) => {
                out.write_u8(9);
                id.write(out)?;
            }
            Self::TypeMember(id) => {
                out.write_u8(10);
                id.write(out)?;
            }
            Self::Binding(module, name) => {
                out.write_u8(11);
                module.write(out)?;
                name.write(out)?;
            }
            Self::ModuleBinding(module, name) => {
                out.write_u8(12);
                module.write(out)?;
                name.write(out)?;
            }
            Self::VariantFamily(owner, base_name) => {
                out.write_u8(13);
                owner.write(out)?;
                base_name.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Module(StableModuleRef::read(input)?)),
            1 => Ok(Self::Declaration(StableDeclarationRef::read(input)?)),
            2 => Ok(Self::Callable(StableCallableRef::read(input)?)),
            3 => Ok(Self::Field(StableFieldRef::read(input)?)),
            4 => Ok(Self::DataComponent(StableDataComponentRef::read(input)?)),
            5 => Ok(Self::Variant(StableVariantRef::read(input)?)),
            6 => Ok(Self::VariantField(StableVariantFieldRef::read(input)?)),
            7 => Ok(Self::StaticDomainDeclaration(StableStaticDomainDeclarationRef::read(input)?)),
            8 => Ok(Self::StaticCase(StableStaticDomainDeclarationRef::read(input)?, Box::<str>::read(input)?)),
            9 => Ok(Self::AssociatedType(StableAssociatedTypeRequirementRef::read(input)?)),
            10 => Ok(Self::TypeMember(StableTypeMemberRef::read(input)?)),
            11 => Ok(Self::Binding(StableModuleRef::read(input)?, Box::<str>::read(input)?)),
            12 => Ok(Self::ModuleBinding(StableModuleRef::read(input)?, Box::<str>::read(input)?)),
            13 => Ok(Self::VariantFamily(StableDeclarationRef::read(input)?, Box::<str>::read(input)?)),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown portable doc owner tag {other}")).into()),
        })
    }
}

impl PortableDocumentationOwnerV1 {
    fn project(&self) -> &StableProjectRef {
        match self {
            Self::Module(module) | Self::Binding(module, _) | Self::ModuleBinding(module, _) => &module.project,
            Self::Declaration(declaration) | Self::VariantFamily(declaration, _) => &declaration.module.project,
            Self::Callable(callable) => callable_owner_project(&callable.owner),
            Self::Field(field) => &field.owner.module.project,
            Self::DataComponent(component) => &component.owner.module.project,
            Self::Variant(variant) => &variant.owner.module.project,
            Self::VariantField(field) => &field.variant.owner.module.project,
            Self::StaticDomainDeclaration(domain) | Self::StaticCase(domain, _) => match domain {
                StableStaticDomainDeclarationRef::Nominal(declaration) => &declaration.module.project,
                StableStaticDomainDeclarationRef::Associated(associated) => &associated.owner.module.project,
            },
            Self::AssociatedType(associated) => &associated.owner.module.project,
            Self::TypeMember(member) => &member.owner.module.project,
        }
    }
    /// Adds every project this owner refers to into `out`.
    pub fn collect_project_refs(&self, out: &mut BTreeSet<StableProjectRef>) {
        match self {
            Self::Module(m) => {
                out.insert(m.project.clone());
            }
            Self::Declaration(d) => {
                out.insert(d.module.project.clone());
            }
            Self::Callable(c) => match &c.owner {
                phalcom_type_meta::identity::StableCallableOwnerRef::Declaration(d) => {
                    out.insert(d.module.project.clone());
                }
                phalcom_type_meta::identity::StableCallableOwnerRef::Variant(v) => {
                    out.insert(v.owner.module.project.clone());
                }
                phalcom_type_meta::identity::StableCallableOwnerRef::Conformance(c) => {
                    out.insert(c.module.project.clone());
                }
            },
            Self::Field(f) => {
                out.insert(f.owner.module.project.clone());
            }
            Self::DataComponent(dc) => {
                out.insert(dc.owner.module.project.clone());
            }
            Self::Variant(v) => {
                out.insert(v.owner.module.project.clone());
            }
            Self::VariantField(vf) => {
                out.insert(vf.variant.owner.module.project.clone());
            }
            Self::StaticDomainDeclaration(sd) => match sd {
                StableStaticDomainDeclarationRef::Nominal(d) => {
                    out.insert(d.module.project.clone());
                }
                StableStaticDomainDeclarationRef::Associated(a) => {
                    out.insert(a.owner.module.project.clone());
                }
            },
            Self::StaticCase(domain, _) => match domain {
                StableStaticDomainDeclarationRef::Nominal(d) => {
                    out.insert(d.module.project.clone());
                }
                StableStaticDomainDeclarationRef::Associated(a) => {
                    out.insert(a.owner.module.project.clone());
                }
            },
            Self::VariantFamily(owner, _) => {
                out.insert(owner.module.project.clone());
            }
            Self::AssociatedType(at) => {
                out.insert(at.owner.module.project.clone());
            }
            Self::TypeMember(tm) => {
                out.insert(tm.owner.module.project.clone());
            }
            Self::Binding(m, _) | Self::ModuleBinding(m, _) => {
                out.insert(m.project.clone());
            }
        }
    }
}

fn callable_owner_project(owner: &phalcom_type_meta::identity::StableCallableOwnerRef) -> &StableProjectRef {
    use phalcom_type_meta::identity::StableCallableOwnerRef;
    match owner {
        StableCallableOwnerRef::Declaration(declaration) => &declaration.module.project,
        StableCallableOwnerRef::Variant(variant) => &variant.owner.module.project,
        StableCallableOwnerRef::Conformance(conformance) => &conformance.module.project,
    }
}

/// Which side of a type a documented member reference names.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableDocMemberSideV1 {
    /// Instance side (`Receiver#selector`).
    Instance = 0,
    /// Class side (`Receiver::selector`).
    Class = 1,
}

impl Wire for PortableDocMemberSideV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Instance),
            1 => Ok(Self::Class),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown doc member side tag {other}")).into()),
        }
    }
}

/// Portable form of a documentation reference; carries no source range.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PortableDocReferenceV1 {
    /// A declaration named by a lexical path.
    LexicalDeclaration {
        /// Dot-separated lexical path as authored.
        path: Box<str>,
    },
    /// A member of a type.
    Member {
        /// Receiver type as authored, if any.
        owner: Option<Box<str>>,
        /// Instance or class side.
        side: PortableDocMemberSideV1,
        /// Member selector as authored.
        selector: Box<str>,
    },
    /// An external link.
    ExternalUrl {
        /// Link label.
        label: Box<str>,
        /// Link destination.
        url: Box<str>,
    },
}

impl Wire for PortableDocReferenceV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::LexicalDeclaration { path } => {
                out.write_u8(0);
                path.write(out)?;
            }
            Self::Member { owner, side, selector } => {
                out.write_u8(1);
                owner.write(out)?;
                side.write(out)?;
                selector.write(out)?;
            }
            Self::ExternalUrl { label, url } => {
                out.write_u8(2);
                label.write(out)?;
                url.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::LexicalDeclaration {
                path: Box::<str>::read(input)?,
            }),
            1 => Ok(Self::Member {
                owner: Option::<Box<str>>::read(input)?,
                side: PortableDocMemberSideV1::read(input)?,
                selector: Box::<str>::read(input)?,
            }),
            2 => Ok(Self::ExternalUrl {
                label: Box::<str>::read(input)?,
                url: Box::<str>::read(input)?,
            }),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown doc reference tag {other}")).into()),
        })
    }
}

/// How a documentation example is checked.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum PortableDocExampleModeV1 {
    /// Compiled and executed.
    Run = 0,
    /// Compiled but not executed.
    NoRun = 1,
    /// Expected to fail compilation.
    CompileFail = 2,
    /// Not checked at all.
    Ignore = 3,
}

impl Wire for PortableDocExampleModeV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Run),
            1 => Ok(Self::NoRun),
            2 => Ok(Self::CompileFail),
            3 => Ok(Self::Ignore),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown doc example mode tag {other}")).into()),
        }
    }
}

/// A fenced code example attached to a documentation record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortableDocExampleV1 {
    /// Fence language; empty means the default language.
    pub language: Box<str>,
    /// Explicit checking mode, if the fence named one.
    pub mode: Option<PortableDocExampleModeV1>,
    /// Example source text.
    pub source: Box<str>,
}

impl Wire for PortableDocExampleV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.language.write(out)?;
        self.mode.write(out)?;
        self.source.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                language: Box::<str>::read(input)?,
                mode: Option::<PortableDocExampleModeV1>::read(input)?,
                source: Box::<str>::read(input)?,
            })
        })
    }
}

/// A resolved documentation directive in portable form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PortableDocDirectiveV1 {
    /// `@param name description`.
    Param {
        /// Parameter name as authored.
        authored_name: Box<str>,
        /// Directive text.
        description: Box<str>,
    },
    /// `@typeparam name description`.
    TypeParam {
        /// Parameter name as authored.
        authored_name: Box<str>,
        /// Directive text.
        description: Box<str>,
    },
    /// `@returns description`.
    Returns {
        /// Directive text.
        description: Box<str>,
    },
    /// `@raises target description`.
    Raises {
        /// Raised error reference.
        target: PortableDocReferenceV1,
        /// Directive text.
        description: Box<str>,
    },
    /// `@see target, ...`.
    See {
        /// Referenced items.
        targets: Box<[PortableDocReferenceV1]>,
    },
}

impl Wire for PortableDocDirectiveV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Param { authored_name, description } => {
                out.write_u8(0);
                authored_name.write(out)?;
                description.write(out)?;
            }
            Self::TypeParam { authored_name, description } => {
                out.write_u8(1);
                authored_name.write(out)?;
                description.write(out)?;
            }
            Self::Returns { description } => {
                out.write_u8(2);
                description.write(out)?;
            }
            Self::Raises { target, description } => {
                out.write_u8(3);
                target.write(out)?;
                description.write(out)?;
            }
            Self::See { targets } => {
                out.write_u8(4);
                targets.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Param {
                authored_name: Box::<str>::read(input)?,
                description: Box::<str>::read(input)?,
            }),
            1 => Ok(Self::TypeParam {
                authored_name: Box::<str>::read(input)?,
                description: Box::<str>::read(input)?,
            }),
            2 => Ok(Self::Returns {
                description: Box::<str>::read(input)?,
            }),
            3 => Ok(Self::Raises {
                target: PortableDocReferenceV1::read(input)?,
                description: Box::<str>::read(input)?,
            }),
            4 => Ok(Self::See {
                targets: Box::<[PortableDocReferenceV1]>::read(input)?,
            }),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown doc directive tag {other}")).into()),
        })
    }
}

/// A single portable documentation record attached to a stable semantic owner.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortableDocumentationRecordV1 {
    /// Owner this record documents.
    pub owner: PortableDocumentationOwnerV1,
    /// First-paragraph summary, if any.
    pub summary: Option<Box<str>>,
    /// Markdown body after the summary.
    pub body_markdown: Box<str>,
    /// Directives in authored order.
    pub directives: Box<[PortableDocDirectiveV1]>,
    /// References found in the prose.
    pub references: Box<[PortableDocReferenceV1]>,
    /// Code examples in authored order.
    pub examples: Box<[PortableDocExampleV1]>,
    /// Package-relative source path; not written by the compiler, which keeps records source-free.
    pub source_relative_path: Option<Box<str>>,
}

impl Wire for PortableDocumentationRecordV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.owner.write(out)?;
        self.summary.write(out)?;
        self.body_markdown.write(out)?;
        self.directives.write(out)?;
        self.references.write(out)?;
        self.examples.write(out)?;
        self.source_relative_path.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                owner: PortableDocumentationOwnerV1::read(input)?,
                summary: Option::<Box<str>>::read(input)?,
                body_markdown: Box::<str>::read(input)?,
                directives: Box::<[PortableDocDirectiveV1]>::read(input)?,
                references: Box::<[PortableDocReferenceV1]>::read(input)?,
                examples: Box::<[PortableDocExampleV1]>::read(input)?,
                source_relative_path: Option::<Box<str>>::read(input)?,
            })
        })
    }
}

/// Declaration kind of an API symbol in portable presentation data.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiSymbolKind {
    Module = 0,
    Class = 1,
    Trait = 2,
    Data = 3,
    Enum = 4,
    TypeAlias = 5,
    Function = 6,
    Method = 7,
    Property = 8,
    Variant = 9,
    Field = 10,
    AssociatedType = 11,
    TypeMember = 12,
    StaticCase = 13,
    Constant = 14,
}

impl Wire for PortableApiSymbolKind {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Module),
            1 => Ok(Self::Class),
            2 => Ok(Self::Trait),
            3 => Ok(Self::Data),
            4 => Ok(Self::Enum),
            5 => Ok(Self::TypeAlias),
            6 => Ok(Self::Function),
            7 => Ok(Self::Method),
            8 => Ok(Self::Property),
            9 => Ok(Self::Variant),
            10 => Ok(Self::Field),
            11 => Ok(Self::AssociatedType),
            12 => Ok(Self::TypeMember),
            13 => Ok(Self::StaticCase),
            14 => Ok(Self::Constant),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown API symbol kind tag {tag}")).into()),
        }
    }
}

/// Visibility level of an API symbol.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiVisibility {
    Public = 0,
    Internal = 1,
    Private = 2,
}

impl Wire for PortableApiVisibility {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Public),
            1 => Ok(Self::Internal),
            2 => Ok(Self::Private),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown API visibility tag {tag}")).into()),
        }
    }
}

/// Token kind for semantic signature presentation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiTokenKind {
    Keyword = 0,
    Identifier = 1,
    Punctuation = 2,
    Type = 3,
    TypeParameter = 4,
    Parameter = 5,
    /// Type operand of a generic constraint.
    Constraint = 6,
    Modifier = 7,
    Literal = 8,
    Operator = 9,
    Text = 10,
}

/// Canonical stable identity of an API entity in a portable presentation image.
///
/// Human-readable API IDs remain useful as page slugs, but references between
/// API entities use this value so package and Universe declarations cannot
/// collide merely because their display paths match.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub enum PortableApiEntityRefV1 {
    /// A module owner.
    Module(StableModuleRef),
    /// A top-level declaration.
    Declaration(StableDeclarationRef),
    /// A callable member, including its exact selector and dispatch side.
    Callable(StableCallableRef),
    /// A stored field.
    Field(StableFieldRef),
    /// A positional data component.
    DataComponent(StableDataComponentRef),
    /// An exact enum variant.
    Variant(StableVariantRef),
}

impl Wire for PortableApiEntityRefV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Module(reference) => {
                out.write_u8(0);
                reference.write(out)?;
            }
            Self::Declaration(reference) => {
                out.write_u8(1);
                reference.write(out)?;
            }
            Self::Callable(reference) => {
                out.write_u8(2);
                reference.write(out)?;
            }
            Self::Field(reference) => {
                out.write_u8(3);
                reference.write(out)?;
            }
            Self::DataComponent(reference) => {
                out.write_u8(4);
                reference.write(out)?;
            }
            Self::Variant(reference) => {
                out.write_u8(5);
                reference.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Module(StableModuleRef::read(input)?)),
            1 => Ok(Self::Declaration(StableDeclarationRef::read(input)?)),
            2 => Ok(Self::Callable(StableCallableRef::read(input)?)),
            3 => Ok(Self::Field(StableFieldRef::read(input)?)),
            4 => Ok(Self::DataComponent(StableDataComponentRef::read(input)?)),
            5 => Ok(Self::Variant(StableVariantRef::read(input)?)),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown API entity reference tag {other}")).into()),
        })
    }
}

impl PortableApiEntityRefV1 {
    fn project(&self) -> &StableProjectRef {
        match self {
            Self::Module(module) => &module.project,
            Self::Declaration(declaration) => &declaration.module.project,
            Self::Callable(callable) => callable_owner_project(&callable.owner),
            Self::Field(field) => &field.owner.module.project,
            Self::DataComponent(component) => &component.owner.module.project,
            Self::Variant(variant) => &variant.owner.module.project,
        }
    }
    /// Adds the owning project of this identity to `out`.
    pub fn collect_project_refs(&self, out: &mut BTreeSet<StableProjectRef>) {
        match self {
            Self::Module(module) => {
                out.insert(module.project.clone());
            }
            Self::Declaration(declaration) => {
                out.insert(declaration.module.project.clone());
            }
            Self::Callable(callable) => match &callable.owner {
                phalcom_type_meta::identity::StableCallableOwnerRef::Declaration(declaration) => {
                    out.insert(declaration.module.project.clone());
                }
                phalcom_type_meta::identity::StableCallableOwnerRef::Variant(variant) => {
                    out.insert(variant.owner.module.project.clone());
                }
                phalcom_type_meta::identity::StableCallableOwnerRef::Conformance(conformance) => {
                    out.insert(conformance.module.project.clone());
                }
            },
            Self::Field(field) => {
                out.insert(field.owner.module.project.clone());
            }
            Self::DataComponent(component) => {
                out.insert(component.owner.module.project.clone());
            }
            Self::Variant(variant) => {
                out.insert(variant.owner.module.project.clone());
            }
        }
    }
}

impl Wire for PortableApiTokenKind {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Keyword),
            1 => Ok(Self::Identifier),
            2 => Ok(Self::Punctuation),
            3 => Ok(Self::Type),
            4 => Ok(Self::TypeParameter),
            5 => Ok(Self::Parameter),
            6 => Ok(Self::Constraint),
            7 => Ok(Self::Modifier),
            8 => Ok(Self::Literal),
            9 => Ok(Self::Operator),
            10 => Ok(Self::Text),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown token kind tag {tag}")).into()),
        }
    }
}

/// A semantic token within an exported signature.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiSignatureToken {
    pub kind: PortableApiTokenKind,
    pub text: Box<str>,
    /// Readable route key retained for legacy display and same-package routing.
    pub target: Option<Box<str>>,
    /// Canonical target identity used for package-qualified navigation.
    pub target_entity: Option<PortableApiEntityRefV1>,
}

impl Wire for PortableApiSignatureToken {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.kind.write(out)?;
        self.text.write(out)?;
        self.target.write(out)?;
        self.target_entity.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                kind: PortableApiTokenKind::read(input)?,
                text: Box::<str>::read(input)?,
                target: Option::<Box<str>>::read(input)?,
                target_entity: Option::<PortableApiEntityRefV1>::read(input)?,
            })
        })
    }
}

/// Full rendered semantic signature of a declaration or member.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiSignature {
    pub id: Box<str>,
    pub tokens: Box<[PortableApiSignatureToken]>,
}

impl Wire for PortableApiSignature {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.id.write(out)?;
        self.tokens.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                id: Box::<str>::read(input)?,
                tokens: Box::<[PortableApiSignatureToken]>::read(input)?,
            })
        })
    }
}

/// Semantic relationship kind between API symbols.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiRelationshipKind {
    Contains = 0,
    Inherits = 1,
    ConformsTo = 2,
    Refines = 3,
    Requires = 4,
    Implements = 5,
    Overrides = 6,
}

impl Wire for PortableApiRelationshipKind {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Contains),
            1 => Ok(Self::Inherits),
            2 => Ok(Self::ConformsTo),
            3 => Ok(Self::Refines),
            4 => Ok(Self::Requires),
            5 => Ok(Self::Implements),
            6 => Ok(Self::Overrides),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown relationship kind tag {tag}")).into()),
        }
    }
}

/// An explicit relationship edge between two stable symbol IDs.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiRelationship {
    /// Readable route key retained for display and same-package routing.
    pub source: Box<str>,
    /// Readable route key retained for display and same-package routing.
    pub target: Box<str>,
    pub kind: PortableApiRelationshipKind,
    /// Canonical identity of the source entity.
    pub source_entity: PortableApiEntityRefV1,
    /// Canonical identity of the target entity.
    pub target_entity: PortableApiEntityRefV1,
}

impl Wire for PortableApiRelationship {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.source.write(out)?;
        self.target.write(out)?;
        self.kind.write(out)?;
        self.source_entity.write(out)?;
        self.target_entity.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                source: Box::<str>::read(input)?,
                target: Box::<str>::read(input)?,
                kind: PortableApiRelationshipKind::read(input)?,
                source_entity: PortableApiEntityRefV1::read(input)?,
                target_entity: PortableApiEntityRefV1::read(input)?,
            })
        })
    }
}

/// A member item attached to an enclosing symbol.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiMember {
    /// Canonical stable identity. `anchor` remains a page-local presentation key.
    pub entity: PortableApiEntityRefV1,
    pub anchor: Box<str>,
    pub name: Box<str>,
    pub kind: PortableApiSymbolKind,
    pub side: Option<PortableDocMemberSideV1>,
    pub signature_id: Option<Box<str>>,
    pub summary: Option<Box<str>>,
    pub body_markdown: Option<Box<str>>,
}

impl Wire for PortableApiMember {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.entity.write(out)?;
        self.anchor.write(out)?;
        self.name.write(out)?;
        self.kind.write(out)?;
        self.side.write(out)?;
        self.signature_id.write(out)?;
        self.summary.write(out)?;
        self.body_markdown.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                entity: PortableApiEntityRefV1::read(input)?,
                anchor: Box::<str>::read(input)?,
                name: Box::<str>::read(input)?,
                kind: PortableApiSymbolKind::read(input)?,
                side: Option::<PortableDocMemberSideV1>::read(input)?,
                signature_id: Option::<Box<str>>::read(input)?,
                summary: Option::<Box<str>>::read(input)?,
                body_markdown: Option::<Box<str>>::read(input)?,
            })
        })
    }
}

/// Complete compiler-derived API symbol.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiSymbol {
    /// Canonical stable identity. `id` is a readable route key, not semantic identity.
    pub entity: PortableApiEntityRefV1,
    pub id: Box<str>,
    pub module: Box<[Box<str>]>,
    pub name: Box<str>,
    pub kind: PortableApiSymbolKind,
    pub visibility: PortableApiVisibility,
    pub documented: bool,
    pub signature_id: Option<Box<str>>,
    pub summary: Option<Box<str>>,
    pub body_markdown: Option<Box<str>>,
    pub type_params: Box<[Box<str>]>,
    pub members: Box<[PortableApiMember]>,
    pub superclass: Option<Box<str>>,
    pub conformances: Box<[Box<str>]>,
}

impl Wire for PortableApiSymbol {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.entity.write(out)?;
        self.id.write(out)?;
        self.module.write(out)?;
        self.name.write(out)?;
        self.kind.write(out)?;
        self.visibility.write(out)?;
        out.write_u8(if self.documented { 1 } else { 0 });
        self.signature_id.write(out)?;
        self.summary.write(out)?;
        self.body_markdown.write(out)?;
        self.type_params.write(out)?;
        self.members.write(out)?;
        self.superclass.write(out)?;
        self.conformances.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let entity = PortableApiEntityRefV1::read(input)?;
            let id = Box::<str>::read(input)?;
            let module = Box::<[Box<str>]>::read(input)?;
            let name = Box::<str>::read(input)?;
            let kind = PortableApiSymbolKind::read(input)?;
            let visibility = PortableApiVisibility::read(input)?;
            let documented = input.reader.read_u8()? != 0;
            let signature_id = Option::<Box<str>>::read(input)?;
            let summary = Option::<Box<str>>::read(input)?;
            let body_markdown = Option::<Box<str>>::read(input)?;
            let type_params = Box::<[Box<str>]>::read(input)?;
            let members = Box::<[PortableApiMember]>::read(input)?;
            let superclass = Option::<Box<str>>::read(input)?;
            let conformances = Box::<[Box<str>]>::read(input)?;
            Ok(Self {
                entity,
                id,
                module,
                name,
                kind,
                visibility,
                documented,
                signature_id,
                summary,
                body_markdown,
                type_params,
                members,
                superclass,
                conformances,
            })
        })
    }
}

/// Semantic role of a presentation-owned signature graph root.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[repr(u8)]
pub enum SignatureRootRoleV1 {
    /// Applied superclass type.
    Superclass = 0,
    /// Type alias right-hand side.
    Alias = 1,
    /// Generic parameter identity and mode.
    GenericParameter = 2,
    /// Kind of a generic parameter.
    GenericKind = 3,
    /// Declared callable parameter type.
    ParameterDeclared = 4,
    /// Resolved callable parameter type.
    ParameterResolved = 5,
    /// Declared callable return type.
    ReturnDeclared = 6,
    /// Inferred or resolved callable return type.
    ReturnResolved = 7,
    /// Declared field or component type.
    FieldDeclared = 8,
    /// Inferred or resolved field type.
    FieldResolved = 9,
    Constraint = 10,
    /// Type of a rest parameter's element or lane contract.
    ParameterContract = 11,
}

impl Wire for SignatureRootRoleV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Superclass),
            1 => Ok(Self::Alias),
            2 => Ok(Self::GenericParameter),
            3 => Ok(Self::GenericKind),
            4 => Ok(Self::ParameterDeclared),
            5 => Ok(Self::ParameterResolved),
            6 => Ok(Self::ReturnDeclared),
            7 => Ok(Self::ReturnResolved),
            8 => Ok(Self::FieldDeclared),
            9 => Ok(Self::FieldResolved),
            10 => Ok(Self::Constraint),
            11 => Ok(Self::ParameterContract),
            tag => Err(ValidationError::ReferentialIntegrity(format!(
                "unknown signature root role {tag}"
            ))
            .into()),
        }
    }
}

/// A graph-local reference. It is not a semantic identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
pub enum SignatureGraphRefV1 {
    /// A type node.
    Type(ArtifactTypeId),
    /// A kind node.
    Kind(ArtifactKindId),
    /// A generic parameter node.
    Parameter(ArtifactTypeParameterId),
    /// A directly rooted type lambda.
    Lambda(ArtifactTypeLambdaId),
}

impl Wire for SignatureGraphRefV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Type(id) => {
                out.write_u8(0);
                id.write(out)?;
            }
            Self::Kind(id) => {
                out.write_u8(1);
                id.write(out)?;
            }
            Self::Parameter(id) => {
                out.write_u8(2);
                id.write(out)?;
            }
            Self::Lambda(id) => {
                out.write_u8(3);
                id.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Type(ArtifactTypeId::read(input)?)),
            1 => Ok(Self::Kind(ArtifactKindId::read(input)?)),
            2 => Ok(Self::Parameter(ArtifactTypeParameterId::read(input)?)),
            3 => Ok(Self::Lambda(ArtifactTypeLambdaId::read(input)?)),
            tag => Err(ValidationError::ReferentialIntegrity(format!(
                "unknown signature graph reference tag {tag}"
            ))
            .into()),
        }
    }
}

/// Associates a retained API identity and signature slot with a graph-local root.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
pub struct SignatureTypeRootV1 {
    /// Stable identity of the retained declaration or member.
    pub owner: PortableApiEntityRefV1,
    /// Signature position represented by the root.
    pub role: SignatureRootRoleV1,
    /// Position within a repeated role, such as a parameter index.
    pub ordinal: u32,
    /// Reference into the presentation-local graph.
    pub value: SignatureGraphRefV1,
}

impl Wire for SignatureTypeRootV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.owner.write(out)?;
        self.role.write(out)?;
        self.ordinal.write(out)?;
        self.value.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                owner: PortableApiEntityRefV1::read(input)?,
                role: SignatureRootRoleV1::read(input)?,
                ordinal: u32::read(input)?,
                value: SignatureGraphRefV1::read(input)?,
            })
        })
    }
}

// Fact states are presentation data: graph roots supply canonical types, while
// unknown and inference-local values never carry process-local identifiers.
tagged!(#[derive(Serialize)] SignatureUnknownReasonV1 {
    0 => NoTypeEvidence, 1 => MissingInitializer, 2 => UnannotatedDeclaration,
    3 => UnresolvedName { name: String }, 4 => DynamicMessageSend, 5 => OpaqueNative,
    6 => RecursiveFixpoint, 7 => UncheckedExpression, 8 => SyntaxError,
    9 => UnderconstrainedTypeVariable, 10 => InferenceConflict, 11 => InferenceAmbiguous,
    12 => InferenceBlocked, 13 => InferenceCancelled, 14 => InferenceBudgetExceeded,
    15 => SuppressedByInvalidCause, 16 => ExistentialEscape
});
tagged!(#[derive(Serialize)] SignatureDynamicReasonV1 { 0 => ExplicitEscape, 1 => DynamicRestPack, 2 => RuntimeReflection });
tagged!(#[derive(Serialize)] SignatureDeclaredBasisV1 {
    0 => Unspecified, 1 => SourceAnnotation, 2 => NativeSignature, 3 => DeclarationSemantics,
    4 => ConstructorSemantics, 5 => InitializerInference, 6 => BodyInference,
    7 => ContextualTyping, 8 => PatternDecomposition
});
tagged!(#[derive(Serialize)] SignatureEvidenceStatusV1 { 0 => Established, 1 => Assumed });
tagged!(#[derive(Serialize)] SignatureEvidenceOriginV1 {
    0 => Syntax, 1 => DeclarationSemantics, 2 => ConstructorSemantics, 3 => CallableSignature,
    4 => NativeSignature, 5 => DeveloperAnnotation, 6 => GenericInference, 7 => Flow,
    8 => FieldLifecycle, 9 => ContextualDerivation, 10 => PatternDecomposition
});
tagged!(#[derive(Serialize)] SignatureTypeStateV1 {
    0 => Canonical, 1 => SelfType { value: SelfTypeV1 }, 2 => Inference,
    3 => Unknown { reason: SignatureUnknownReasonV1 }, 4 => Dynamic { reason: SignatureDynamicReasonV1 }
});
tagged!(#[derive(Serialize)] SignatureFactKnowledgeV1 {
    0 => Declared { state: SignatureTypeStateV1, basis: SignatureDeclaredBasisV1 },
    1 => Inferred { state: SignatureTypeStateV1, status: Option<SignatureEvidenceStatusV1>, origin: Option<SignatureEvidenceOriginV1> }
});
record!(#[derive(Serialize)] SignatureTypeFactV1 { owner: PortableApiEntityRefV1, role: SignatureRootRoleV1, ordinal: u32, knowledge: SignatureFactKnowledgeV1 });
tagged!(#[derive(Serialize)] SignatureRestModeV1 { 0 => None, 1 => Positional, 2 => Labeled, 3 => Complete });
tagged!(#[derive(Serialize)] SignatureParameterContractV1 {
    0 => Fixed, 1 => Unconstrained, 2 => Element, 3 => Lane,
    4 => Invalid { reason: SignatureUnknownReasonV1 }
});
record!(#[derive(Serialize)] SignatureParameterV1 {
    owner: PortableApiEntityRefV1, ordinal: u32, local_name: String, external_label: Option<String>,
    rest: SignatureRestModeV1, contract: SignatureParameterContractV1
});

tagged!(#[derive(Serialize)] SignatureConstraintTermV1 {
    0 => TypeRoot { ordinal: u32 }, 1 => SelfType { value: SelfTypeV1 }, 2 => Inference
});
tagged!(#[derive(Serialize)] SignatureConstraintKindV1 {
    0 => Subtype { lower: SignatureConstraintTermV1, upper: SignatureConstraintTermV1 },
    1 => Equivalent { left: SignatureConstraintTermV1, right: SignatureConstraintTermV1 },
    2 => Conforms { subject: SignatureConstraintTermV1, trait_owner: StableDeclarationRef, arguments: Vec<u32> }
});
record!(#[derive(Serialize)] SignatureConstraintV1 {
    owner: PortableApiEntityRefV1, ordinal: u32, kind: SignatureConstraintKindV1
});

fn signature_role_matches_owner(role: SignatureRootRoleV1, owner: &PortableApiEntityRefV1) -> bool {
    match role {
        SignatureRootRoleV1::Superclass | SignatureRootRoleV1::Alias => matches!(owner, PortableApiEntityRefV1::Declaration(_)),
        SignatureRootRoleV1::GenericParameter | SignatureRootRoleV1::GenericKind | SignatureRootRoleV1::Constraint =>
            matches!(owner, PortableApiEntityRefV1::Declaration(_) | PortableApiEntityRefV1::Callable(_)),
        SignatureRootRoleV1::ParameterDeclared | SignatureRootRoleV1::ParameterResolved | SignatureRootRoleV1::ParameterContract | SignatureRootRoleV1::ReturnDeclared | SignatureRootRoleV1::ReturnResolved =>
            matches!(owner, PortableApiEntityRefV1::Callable(_)),
        SignatureRootRoleV1::FieldDeclared | SignatureRootRoleV1::FieldResolved =>
            matches!(owner, PortableApiEntityRefV1::Field(_) | PortableApiEntityRefV1::DataComponent(_)),
    }
}

fn signature_role_is_singleton(role: SignatureRootRoleV1) -> bool {
    matches!(role, SignatureRootRoleV1::Superclass | SignatureRootRoleV1::Alias | SignatureRootRoleV1::ReturnDeclared | SignatureRootRoleV1::ReturnResolved | SignatureRootRoleV1::FieldDeclared | SignatureRootRoleV1::FieldResolved)
}

/// Canonical payload of the artifact's `PRESENTATION` section.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresentationSectionV1 {
    /// Schema version the section was decoded with.
    pub schema_version: u32,
    /// Retention level the artifact was built with.
    pub retention: DocumentationRetentionV1,
    /// Documentation coverage under that retention.
    pub coverage: DocumentationCoverageV1,
    /// Complete API surface symbols.
    pub symbols: Vec<PortableApiSymbol>,
    /// Structured semantic signatures.
    pub signatures: Vec<PortableApiSignature>,
    /// Presentation-owned portable types, independent of compiler semantic roots.
    pub type_graph: Option<TypeGraphV1>,
    /// Explicit signature roots within the presentation graph.
    pub type_roots: Vec<SignatureTypeRootV1>,
    /// Declared and inferred type states keyed by signature slot.
    pub type_facts: Vec<SignatureTypeFactV1>,
    /// Callable parameter names, labels, rest modes, and contract modes.
    pub parameters: Vec<SignatureParameterV1>,
    /// Structured generic constraints, including trait arguments.
    pub constraints: Vec<SignatureConstraintV1>,
    /// Relationship edges between symbols.
    pub relationships: Vec<PortableApiRelationship>,
    /// Records, canonically ordered by owner when encoded.
    pub records: Vec<PortableDocumentationRecordV1>,
}

impl PresentationSectionV1 {
    /// Checks that each retained identity belongs to an admitted project.
    pub fn validate_project_admission(&self, is_admitted: impl Fn(&StableProjectRef) -> bool) -> Result<(), ArtifactError> {
        let validate = |project: &StableProjectRef| -> Result<(), ArtifactError> {
            if matches!(project, StableProjectRef::Session { .. } | StableProjectRef::SourceArtifact { .. }) || !is_admitted(project) {
                Err(ValidationError::ReferentialIntegrity(format!("presentation references unlisted or non-persistent project {project:?}")).into())
            } else {
                Ok(())
            }
        };
        for symbol in &self.symbols {
            validate(symbol.entity.project())?;
            for member in &symbol.members {
                validate(member.entity.project())?;
            }
        }
        for relationship in &self.relationships {
            validate(relationship.source_entity.project())?;
            validate(relationship.target_entity.project())?;
        }
        for signature in &self.signatures {
            for token in &signature.tokens {
                if let Some(entity) = &token.target_entity {
                    validate(entity.project())?;
                }
            }
        }
        for record in &self.records {
            validate(record.owner.project())?;
        }
        for fact in &self.type_facts {
            let state = match &fact.knowledge { SignatureFactKnowledgeV1::Declared { state, .. } | SignatureFactKnowledgeV1::Inferred { state, .. } => state };
            if let SignatureTypeStateV1::SelfType { value } = state { validate(&value.owner.module.project)?; }
        }
        for constraint in &self.constraints {
            let validate_term = |term: &SignatureConstraintTermV1| -> Result<(), ArtifactError> {
                if let SignatureConstraintTermV1::SelfType { value } = term { validate(&value.owner.module.project)?; }
                Ok(())
            };
            match &constraint.kind {
                SignatureConstraintKindV1::Subtype { lower, upper } => { validate_term(lower)?; validate_term(upper)?; }
                SignatureConstraintKindV1::Equivalent { left, right } => { validate_term(left)?; validate_term(right)?; }
                SignatureConstraintKindV1::Conforms { subject, trait_owner, .. } => { validate_term(subject)?; validate(&trait_owner.module.project)?; }
            }
        }
        if let Some(graph) = &self.type_graph {
            graph.validate_project_admission(&|project| {
                !matches!(project, StableProjectRef::Session { .. } | StableProjectRef::SourceArtifact { .. }) && is_admitted(project)
            })?;
        }
        Ok(())
    }

    /// Creates a section with documentation records only (for backward-compatible tests).
    pub fn new(retention: DocumentationRetentionV1, coverage: DocumentationCoverageV1, records: Vec<PortableDocumentationRecordV1>) -> Self {
        Self {
            schema_version: PRESENTATION_SCHEMA_V1,
            retention,
            coverage,
            symbols: Vec::new(),
            signatures: Vec::new(),
            type_graph: None,
            type_roots: Vec::new(),
            type_facts: Vec::new(),
            parameters: Vec::new(),
            constraints: Vec::new(),
            relationships: Vec::new(),
            records,
        }
    }

    /// Creates a complete presentation section with API surface inventory, signatures, and relationships.
    pub fn with_api_surface(
        retention: DocumentationRetentionV1,
        coverage: DocumentationCoverageV1,
        symbols: Vec<PortableApiSymbol>,
        signatures: Vec<PortableApiSignature>,
        relationships: Vec<PortableApiRelationship>,
        records: Vec<PortableDocumentationRecordV1>,
    ) -> Self {
        Self {
            schema_version: PRESENTATION_SCHEMA_V1,
            retention,
            coverage,
            symbols,
            signatures,
            type_graph: None,
            type_roots: Vec::new(),
            type_facts: Vec::new(),
            parameters: Vec::new(),
            constraints: Vec::new(),
            relationships,
            records,
        }
    }

    fn validate_references(&self, limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        let member_count = self
            .symbols
            .iter()
            .try_fold(0usize, |count, symbol| count.checked_add(symbol.members.len()))
            .ok_or_else(|| ValidationError::ReferentialIntegrity("API member count overflow".into()))?;
        let entity_count = self
            .symbols
            .len()
            .checked_add(member_count)
            .ok_or_else(|| ValidationError::ReferentialIntegrity("API entity count overflow".into()))?;

        let mut symbol_ids = allocations.vector::<&str>(self.symbols.len()).map_err(ArtifactError::Allocation)?;
        let mut source_symbols = allocations
            .vector::<(&str, &PortableApiEntityRefV1)>(self.symbols.len())
            .map_err(ArtifactError::Allocation)?;
        let mut symbols_by_entity = allocations
            .vector::<(&PortableApiEntityRefV1, &str)>(self.symbols.len())
            .map_err(ArtifactError::Allocation)?;
        let mut entity_refs = allocations.vector::<&PortableApiEntityRefV1>(entity_count).map_err(ArtifactError::Allocation)?;
        let mut signature_ids = allocations.vector::<&str>(self.signatures.len()).map_err(ArtifactError::Allocation)?;
        let mut member_anchors = allocations.vector::<(&str, &str)>(member_count).map_err(ArtifactError::Allocation)?;
        let mut record_owners = allocations
            .vector::<&PortableDocumentationOwnerV1>(self.records.len())
            .map_err(ArtifactError::Allocation)?;

        for symbol in &self.symbols {
            if symbol.id.is_empty() || symbol.name.is_empty() {
                return Err(ValidationError::ReferentialIntegrity("API symbol has an empty id or name".into()).into());
            }
            symbol_ids.push(symbol.id.as_ref());
            source_symbols.push((symbol.id.as_ref(), &symbol.entity));
            symbols_by_entity.push((&symbol.entity, symbol.id.as_ref()));
            entity_refs.push(&symbol.entity);
            for member in &symbol.members {
                if member.anchor.is_empty() || member.name.is_empty() {
                    return Err(ValidationError::ReferentialIntegrity(format!("API member in {} has an empty anchor or name", symbol.id)).into());
                }
                member_anchors.push((symbol.id.as_ref(), member.anchor.as_ref()));
                entity_refs.push(&member.entity);
            }
        }
        for signature in &self.signatures {
            if signature.id.is_empty() {
                return Err(ValidationError::ReferentialIntegrity("API signature has an empty id".into()).into());
            }
            signature_ids.push(signature.id.as_ref());
        }
        for record in &self.records {
            record_owners.push(&record.owner);
        }

        reject_duplicate_keys(&mut symbol_ids, "API symbol id")?;
        reject_duplicate_keys(&mut source_symbols, "API symbol route")?;
        symbols_by_entity.sort_unstable();
        reject_duplicate_keys(&mut entity_refs, "API entity identity")?;
        reject_duplicate_keys(&mut signature_ids, "API signature id")?;
        reject_duplicate_keys(&mut member_anchors, "API member anchor")?;
        reject_duplicate_keys(&mut record_owners, "documentation owner")?;

        for symbol in &self.symbols {
            if let Some(signature_id) = &symbol.signature_id
                && signature_ids.binary_search(&signature_id.as_ref()).is_err()
            {
                return Err(ValidationError::ReferentialIntegrity(format!("symbol {} references missing signature {}", symbol.id, signature_id)).into());
            }
            for member in &symbol.members {
                if let Some(signature_id) = &member.signature_id
                    && signature_ids.binary_search(&signature_id.as_ref()).is_err()
                {
                    return Err(ValidationError::ReferentialIntegrity(format!(
                        "member {}#{} references missing signature {}",
                        symbol.id, member.anchor, signature_id
                    ))
                    .into());
                }
            }
        }

        let mut root_keys = allocations.vector::<(&PortableApiEntityRefV1, SignatureRootRoleV1, u32)>(self.type_roots.len()).map_err(ArtifactError::Allocation)?;
        let mut lambda_roots = allocations.vector::<ArtifactTypeLambdaId>(self.type_roots.len()).map_err(ArtifactError::Allocation)?;
        for root in &self.type_roots {
            if entity_refs.binary_search(&&root.owner).is_err() {
                return Err(ValidationError::ReferentialIntegrity("signature type root has no retained API owner".into()).into());
            }
            root_keys.push((&root.owner, root.role, root.ordinal));
            if !signature_role_matches_owner(root.role, &root.owner) || (signature_role_is_singleton(root.role) && root.ordinal != 0) {
                return Err(ValidationError::ReferentialIntegrity("signature type root role and owner disagree".into()).into());
            }
            let role_matches = match root.role {
                SignatureRootRoleV1::GenericParameter => matches!(root.value, SignatureGraphRefV1::Parameter(_)),
                SignatureRootRoleV1::GenericKind => matches!(root.value, SignatureGraphRefV1::Kind(_)),
                SignatureRootRoleV1::Alias => matches!(root.value, SignatureGraphRefV1::Type(_) | SignatureGraphRefV1::Lambda(_)),
                _ => matches!(root.value, SignatureGraphRefV1::Type(_)),
            };
            if !role_matches {
                return Err(ValidationError::ReferentialIntegrity("signature type root role and graph family disagree".into()).into());
            }
            let graph = self.type_graph.as_ref().ok_or_else(|| ValidationError::ReferentialIntegrity("signature type root has no graph".into()))?;
            let valid = match root.value {
                SignatureGraphRefV1::Type(id) => (id.0 as usize) < graph.types.len(),
                SignatureGraphRefV1::Kind(id) => (id.0 as usize) < graph.kinds.len(),
                SignatureGraphRefV1::Parameter(id) => (id.0 as usize) < graph.parameters.len(),
                SignatureGraphRefV1::Lambda(id) => {
                    lambda_roots.push(id);
                    (id.0 as usize) < graph.lambdas.len()
                }
            };
            if !valid {
                return Err(ValidationError::ReferentialIntegrity("invalid signature type root index".into()).into());
            }
        }
        reject_duplicate_keys(&mut root_keys, "signature type root slot")?;
        if let Some(graph) = &self.type_graph {
            graph.validate_scoped_binders_with_lambda_roots(limits, allocations, &lambda_roots)?;
        }
        let mut fact_keys = allocations.vector::<(&PortableApiEntityRefV1, SignatureRootRoleV1, u32)>(self.type_facts.len()).map_err(ArtifactError::Allocation)?;
        for fact in &self.type_facts {
            if entity_refs.binary_search(&&fact.owner).is_err() || !signature_role_matches_owner(fact.role, &fact.owner) || (signature_role_is_singleton(fact.role) && fact.ordinal != 0) {
                return Err(ValidationError::ReferentialIntegrity("signature fact has an invalid owner or role".into()).into());
            }
            let (state, declared) = match &fact.knowledge {
                SignatureFactKnowledgeV1::Declared { state, .. } => (state, true),
                SignatureFactKnowledgeV1::Inferred { state, status, origin } => {
                    if matches!(state, SignatureTypeStateV1::SelfType { .. } | SignatureTypeStateV1::Inference)
                        || matches!(state, SignatureTypeStateV1::Canonical) != (status.is_some() && origin.is_some()) || status.is_some() != origin.is_some() {
                        return Err(ValidationError::ReferentialIntegrity("signature inferred evidence is inconsistent".into()).into());
                    }
                    (state, false)
                }
            };
            let allowed = match fact.role {
                SignatureRootRoleV1::ParameterDeclared | SignatureRootRoleV1::ParameterContract | SignatureRootRoleV1::ReturnDeclared | SignatureRootRoleV1::FieldDeclared => declared,
                SignatureRootRoleV1::ParameterResolved | SignatureRootRoleV1::ReturnResolved | SignatureRootRoleV1::FieldResolved => !declared,
                _ => false,
            };
            if !allowed {
                return Err(ValidationError::ReferentialIntegrity("signature fact role and knowledge disagree".into()).into());
            }
            let root_present = root_keys.binary_search(&(&fact.owner, fact.role, fact.ordinal)).is_ok();
            if matches!(state, SignatureTypeStateV1::Canonical) != root_present {
                return Err(ValidationError::ReferentialIntegrity("signature fact and type root disagree".into()).into());
            }
            fact_keys.push((&fact.owner, fact.role, fact.ordinal));
        }
        reject_duplicate_keys(&mut fact_keys, "signature type fact slot")?;
        let mut parameter_keys = allocations.vector::<(&PortableApiEntityRefV1, u32)>(self.parameters.len()).map_err(ArtifactError::Allocation)?;
        for parameter in &self.parameters {
            if !matches!(parameter.owner, PortableApiEntityRefV1::Callable(_)) || entity_refs.binary_search(&&parameter.owner).is_err() || parameter.local_name.is_empty() {
                return Err(ValidationError::ReferentialIntegrity("invalid signature parameter owner or name".into()).into());
            }
            let fixed = matches!(parameter.contract, SignatureParameterContractV1::Fixed);
            if fixed != matches!(parameter.rest, SignatureRestModeV1::None) {
                return Err(ValidationError::ReferentialIntegrity("signature parameter rest and contract disagree".into()).into());
            }
            let contract_root = root_keys.binary_search(&(&parameter.owner, SignatureRootRoleV1::ParameterContract, parameter.ordinal)).is_ok();
            let contract_fact = fact_keys.binary_search(&(&parameter.owner, SignatureRootRoleV1::ParameterContract, parameter.ordinal)).is_ok();
            match &parameter.contract {
                SignatureParameterContractV1::Fixed | SignatureParameterContractV1::Element if !contract_fact =>
                    return Err(ValidationError::ReferentialIntegrity("signature parameter contract fact is missing".into()).into()),
                SignatureParameterContractV1::Lane if !contract_root || contract_fact =>
                    return Err(ValidationError::ReferentialIntegrity("signature parameter lane and graph root disagree".into()).into()),
                SignatureParameterContractV1::Unconstrained | SignatureParameterContractV1::Invalid { .. } if contract_root || contract_fact =>
                    return Err(ValidationError::ReferentialIntegrity("signature parameter has an unexpected contract type".into()).into()),
                _ => {}
            }
            if fact_keys.binary_search(&(&parameter.owner, SignatureRootRoleV1::ParameterDeclared, parameter.ordinal)).is_err() {
                return Err(ValidationError::ReferentialIntegrity("signature parameter declaration fact is missing".into()).into());
            }
            parameter_keys.push((&parameter.owner, parameter.ordinal));
        }
        reject_duplicate_keys(&mut parameter_keys, "signature parameter slot")?;
        for fact in &self.type_facts {
            if matches!(fact.role, SignatureRootRoleV1::ParameterDeclared | SignatureRootRoleV1::ParameterResolved | SignatureRootRoleV1::ParameterContract)
                && parameter_keys.binary_search(&(&fact.owner, fact.ordinal)).is_err() {
                return Err(ValidationError::ReferentialIntegrity("signature parameter fact has no parameter".into()).into());
            }
        }
        for root in &self.type_roots {
            if matches!(root.role, SignatureRootRoleV1::ParameterDeclared | SignatureRootRoleV1::ParameterResolved | SignatureRootRoleV1::ReturnDeclared | SignatureRootRoleV1::ReturnResolved | SignatureRootRoleV1::FieldDeclared | SignatureRootRoleV1::FieldResolved)
                && fact_keys.binary_search(&(&root.owner, root.role, root.ordinal)).is_err() {
                return Err(ValidationError::ReferentialIntegrity("signature type root has no semantic fact".into()).into());
            }
        }

        let mut constraint_keys = allocations.vector::<(&PortableApiEntityRefV1, u32)>(self.constraints.len()).map_err(ArtifactError::Allocation)?;
        let mut constraint_roots = allocations.vector::<(&PortableApiEntityRefV1, SignatureRootRoleV1, u32)>(self.type_roots.len()).map_err(ArtifactError::Allocation)?;
        for constraint in &self.constraints {
            if entity_refs.binary_search(&&constraint.owner).is_err() || !signature_role_matches_owner(SignatureRootRoleV1::Constraint, &constraint.owner) {
                return Err(ValidationError::ReferentialIntegrity("signature constraint has invalid owner".into()).into());
            }
            constraint_keys.push((&constraint.owner, constraint.ordinal));
            let mut check_term = |term: &SignatureConstraintTermV1| -> Result<(), ArtifactError> {
                if let SignatureConstraintTermV1::TypeRoot { ordinal } = term {
                    let key = (&constraint.owner, SignatureRootRoleV1::Constraint, *ordinal);
                    if root_keys.binary_search(&key).is_err() { return Err(ValidationError::ReferentialIntegrity("constraint operand root is missing".into()).into()); }
                    if constraint_roots.len() >= self.type_roots.len() { return Err(ValidationError::ReferentialIntegrity("too many signature constraint operands".into()).into()); }
                    constraint_roots.push(key);
                }
                Ok(())
            };
            match &constraint.kind {
                SignatureConstraintKindV1::Subtype { lower, upper } => { check_term(lower)?; check_term(upper)?; }
                SignatureConstraintKindV1::Equivalent { left, right } => { check_term(left)?; check_term(right)?; }
                SignatureConstraintKindV1::Conforms { subject, arguments, .. } => {
                    check_term(subject)?;
                    for ordinal in arguments { check_term(&SignatureConstraintTermV1::TypeRoot { ordinal: *ordinal })?; }
                }
            }
        }
        reject_duplicate_keys(&mut constraint_keys, "signature constraint slot")?;
        reject_duplicate_keys(&mut constraint_roots, "signature constraint operand root")?;
        for root in &self.type_roots {
            if root.role == SignatureRootRoleV1::Constraint && constraint_roots.binary_search(&(&root.owner, root.role, root.ordinal)).is_err() {
                return Err(ValidationError::ReferentialIntegrity("orphaned signature constraint root".into()).into());
            }
        }

        for relationship in &self.relationships {
            let source = relationship.source.as_ref();
            let index = source_symbols
                .binary_search_by_key(&source, |(id, _)| *id)
                .map_err(|_| ValidationError::ReferentialIntegrity(format!("relationship source {} is not an API symbol", relationship.source)))?;
            if source_symbols[index].1 != &relationship.source_entity {
                return Err(ValidationError::ReferentialIntegrity(format!("relationship source identity does not match {}", relationship.source)).into());
            }
            if let Ok(index) = symbols_by_entity.binary_search_by(|(entity, _)| entity.cmp(&&relationship.target_entity))
                && symbols_by_entity[index].1 != relationship.target.as_ref()
            {
                return Err(ValidationError::ReferentialIntegrity(format!("relationship target identity does not match {}", relationship.target)).into());
            }
        }

        Ok(())
    }

    /// Encodes unordered API tables and records in canonical order (`TLD-I1`).
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut out = BinaryWriter::new();
        out.write_u32(PRESENTATION_SCHEMA_V1);
        out.write_u8(self.retention as u8);
        out.write_u32(self.coverage.documented_symbols);
        out.write_u32(self.coverage.total_symbols);

        out.write_u32(u32::try_from(self.symbols.len()).map_err(|_| ValidationError::ReferentialIntegrity("symbols count overflow".into()))?);
        let mut symbols: Vec<_> = self.symbols.iter().collect();
        symbols.sort_unstable_by(|a, b| (&a.id, &a.entity).cmp(&(&b.id, &b.entity)));
        for symbol in symbols {
            symbol.write(&mut out)?;
        }

        out.write_u32(u32::try_from(self.signatures.len()).map_err(|_| ValidationError::ReferentialIntegrity("signatures count overflow".into()))?);
        let mut signatures: Vec<_> = self.signatures.iter().collect();
        signatures.sort_unstable();
        for signature in signatures {
            signature.write(&mut out)?;
        }

        out.write_u32(u32::try_from(self.relationships.len()).map_err(|_| ValidationError::ReferentialIntegrity("relationships count overflow".into()))?);
        let mut relationships: Vec<_> = self.relationships.iter().collect();
        relationships.sort_unstable();
        for rel in relationships {
            rel.write(&mut out)?;
        }

        // Sort records canonically by owner for bitwise reproducible artifacts (TLD-I1).
        let mut records: Vec<_> = self.records.iter().collect();
        records.sort_by(|a, b| a.owner.cmp(&b.owner));

        out.write_u32(u32::try_from(records.len()).map_err(|_| ValidationError::ReferentialIntegrity("records count overflow".into()))?);
        for record in records {
            record.write(&mut out)?;
        }

        match &self.type_graph {
            None => out.write_u8(0),
            Some(graph) => {
                out.write_u8(1);
                let bytes = graph.encode()?;
                let len = u32::try_from(bytes.len()).map_err(|_| ValidationError::ReferentialIntegrity("presentation graph size overflow".into()))?;
                out.write_u32(len);
                out.write_bytes(&bytes);
            }
        }
        let mut roots: Vec<_> = self.type_roots.iter().collect();
        roots.sort_unstable();
        out.write_u32(u32::try_from(roots.len()).map_err(|_| ValidationError::ReferentialIntegrity("signature root count overflow".into()))?);
        for root in roots { root.write(&mut out)?; }
        let mut facts: Vec<_> = self.type_facts.iter().collect();
        facts.sort_unstable_by(|a, b| (&a.owner, a.role, a.ordinal).cmp(&(&b.owner, b.role, b.ordinal)));
        out.write_u32(u32::try_from(facts.len()).map_err(|_| ValidationError::ReferentialIntegrity("signature fact count overflow".into()))?);
        for fact in facts { fact.write(&mut out)?; }
        let mut parameters: Vec<_> = self.parameters.iter().collect();
        parameters.sort_unstable_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
        out.write_u32(u32::try_from(parameters.len()).map_err(|_| ValidationError::ReferentialIntegrity("signature parameter count overflow".into()))?);
        for parameter in parameters { parameter.write(&mut out)?; }
        let mut constraints: Vec<_> = self.constraints.iter().collect();
        constraints.sort_unstable_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
        out.write_u32(u32::try_from(constraints.len()).map_err(|_| ValidationError::ReferentialIntegrity("signature constraint count overflow".into()))?);
        for constraint in constraints { constraint.write(&mut out)?; }

        Ok(out.into_vec())
    }

    /// Decodes a section, enforcing the byte, record-count, and allocation limits.
    pub fn decode_with_allocation_budget(bytes: &[u8], limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes.min(limits.max_presentation_bytes))
            .map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
        let mut section_budget = allocations.child(section_limit);

        let mut input = Decode {
            reader: BinaryReader::new(bytes),
            limits: *limits,
            allocations: &mut section_budget,
            items_left: limits.max_semantic_entries_per_family,
            depth: 0,
        };

        let schema = input.reader.read_u32()?;
        if schema != PRESENTATION_SCHEMA_V1 {
            return Err(ValidationError::ReferentialIntegrity(format!("unsupported presentation section schema {schema}")).into());
        }

        let retention = DocumentationRetentionV1::from_u8(input.reader.read_u8()?)?;
        let documented_symbols = input.reader.read_u32()?;
        let total_symbols = input.reader.read_u32()?;
        let coverage = DocumentationCoverageV1 {
            documented_symbols,
            total_symbols,
        };

        let symbols = read_presentation_items::<PortableApiSymbol>(&mut input, limits.max_semantic_entries_per_family, "API symbols")?;
        let signatures = read_presentation_items::<PortableApiSignature>(&mut input, limits.max_semantic_entries_per_family, "API signatures")?;
        let relationships = read_presentation_items::<PortableApiRelationship>(&mut input, limits.max_semantic_entries_per_family, "API relationships")?;
        let records = read_presentation_items::<PortableDocumentationRecordV1>(&mut input, limits.max_documentation_records, "documentation records")?;
        let type_graph = match input.reader.read_u8()? {
            0 => None,
            1 => {
                let bytes = input.reader.read_bytes_with_len(usize::try_from(limits.max_presentation_bytes).unwrap_or(usize::MAX))?;
                Some(TypeGraphV1::decode_with_allocation_budget(bytes, limits, input.allocations)?)
            }
            tag => return Err(ValidationError::ReferentialIntegrity(format!("invalid presentation type graph tag {tag}")).into()),
        };
        let type_roots = read_presentation_items::<SignatureTypeRootV1>(&mut input, limits.max_semantic_entries_per_family, "signature type roots")?;
        let type_facts = read_presentation_items::<SignatureTypeFactV1>(&mut input, limits.max_semantic_entries_per_family, "signature type facts")?;
        let parameters = read_presentation_items::<SignatureParameterV1>(&mut input, limits.max_semantic_entries_per_family, "signature parameters")?;
        let constraints = read_presentation_items::<SignatureConstraintV1>(&mut input, limits.max_semantic_entries_per_family, "signature constraints")?;

        if input.reader.remaining() != 0 {
            return Err(ValidationError::ReferentialIntegrity("trailing unread bytes in presentation section".into()).into());
        }

        let section = Self {
            schema_version: schema,
            retention,
            coverage,
            symbols,
            signatures,
            type_graph,
            type_roots,
            type_facts,
            parameters,
            constraints,
            relationships,
            records,
        };
        section.validate_references(limits, input.allocations)?;
        drop(input);
        allocations.commit_child(section_budget).map_err(ArtifactError::Allocation)?;
        Ok(section)
    }

    /// Adds every project referenced by API identities and record owners into `out`.
    pub fn collect_external_projects(&self, out: &mut BTreeSet<StableProjectRef>) -> Result<(), ArtifactError> {
        for symbol in &self.symbols {
            symbol.entity.collect_project_refs(out);
            for member in &symbol.members {
                member.entity.collect_project_refs(out);
            }
        }
        for relationship in &self.relationships {
            relationship.source_entity.collect_project_refs(out);
            relationship.target_entity.collect_project_refs(out);
        }
        for signature in &self.signatures {
            for token in &signature.tokens {
                if let Some(entity) = &token.target_entity {
                    entity.collect_project_refs(out);
                }
            }
        }
        for record in &self.records {
            record.owner.collect_project_refs(out);
        }
        for fact in &self.type_facts {
            let state = match &fact.knowledge { SignatureFactKnowledgeV1::Declared { state, .. } | SignatureFactKnowledgeV1::Inferred { state, .. } => state };
            if let SignatureTypeStateV1::SelfType { value } = state { out.insert(value.owner.module.project.clone()); }
        }
        for constraint in &self.constraints {
            let mut collect_term = |term: &SignatureConstraintTermV1| {
                if let SignatureConstraintTermV1::SelfType { value } = term { out.insert(value.owner.module.project.clone()); }
            };
            match &constraint.kind {
                SignatureConstraintKindV1::Subtype { lower, upper } => { collect_term(lower); collect_term(upper); }
                SignatureConstraintKindV1::Equivalent { left, right } => { collect_term(left); collect_term(right); }
                SignatureConstraintKindV1::Conforms { subject, trait_owner, .. } => { collect_term(subject); out.insert(trait_owner.module.project.clone()); }
            }
        }
        if let Some(graph) = &self.type_graph {
            out.extend(graph.collect_project_refs()?);
        }
        Ok(())
    }
}
