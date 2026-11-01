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
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use telos_type_meta::generic::StableAssociatedTypeRequirementRef;
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDataComponentRef, StableDeclarationRef, StableDispatchSide, StableFieldRef, StableModuleRef,
    StableProjectRef, StableStaticDomainDeclarationRef, StableTypeMemberRef, StableVariantFieldRef, StableVariantRef,
};
use serde::Serialize;

/// Schema version of the rich `PRESENTATION` section payload.
pub const PRESENTATION_SCHEMA_V2: u32 = 2;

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
                telos_type_meta::identity::StableCallableOwnerRef::Declaration(d) => {
                    out.insert(d.module.project.clone());
                }
                telos_type_meta::identity::StableCallableOwnerRef::Variant(v) => {
                    out.insert(v.owner.module.project.clone());
                }
                telos_type_meta::identity::StableCallableOwnerRef::Conformance(c) => {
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

fn callable_owner_project(owner: &telos_type_meta::identity::StableCallableOwnerRef) -> &StableProjectRef {
    use telos_type_meta::identity::StableCallableOwnerRef;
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

/// Canonical stable identity of an API entity in a portable presentation image.
/// Display names and route keys never participate in identity equality.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub enum PortableApiEntityRefV1 {
    Module(StableModuleRef),
    Declaration(StableDeclarationRef),
    Metaclass(StableDeclarationRef),
    Callable(StableCallableRef),
    Field(StableFieldRef),
    DataComponent(StableDataComponentRef),
    Variant(StableVariantRef),
    VariantField(StableVariantFieldRef),
    AssociatedType {
        owner: StableDeclarationRef,
        name: Box<str>,
    },
    TypeMember(StableTypeMemberRef),
    TypeParameter {
        owner: PortableApiBinderOwnerV1,
        index: u32,
    },
    StaticDomain(StableStaticDomainDeclarationRef),
    StaticCase {
        domain: StableStaticDomainDeclarationRef,
        selector: Box<str>,
    },
    ModuleBinding {
        module: StableModuleRef,
        name: Box<str>,
    },
    Foundation(PortableApiFoundationV1),
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub enum PortableApiBinderOwnerV1 {
    Declaration(StableDeclarationRef),
    Callable(StableCallableRef),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiFoundationV1 {
    Any = 0,
    Never = 1,
    Unit = 2,
    Dynamic = 3,
    Type = 4,
}

impl Wire for PortableApiFoundationV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Any),
            1 => Ok(Self::Never),
            2 => Ok(Self::Unit),
            3 => Ok(Self::Dynamic),
            4 => Ok(Self::Type),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown foundation type tag {tag}")).into()),
        }
    }
}

impl Wire for PortableApiBinderOwnerV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Declaration(value) => {
                out.write_u8(0);
                value.write(out)?;
            }
            Self::Callable(value) => {
                out.write_u8(1);
                value.write(out)?;
            }
        }
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Declaration(StableDeclarationRef::read(input)?)),
            1 => Ok(Self::Callable(StableCallableRef::read(input)?)),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown binder owner tag {tag}")).into()),
        })
    }
}

impl Wire for PortableApiEntityRefV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Module(v) => {
                out.write_u8(0);
                v.write(out)?;
            }
            Self::Declaration(v) => {
                out.write_u8(1);
                v.write(out)?;
            }
            Self::Metaclass(v) => {
                out.write_u8(2);
                v.write(out)?;
            }
            Self::Callable(v) => {
                out.write_u8(3);
                v.write(out)?;
            }
            Self::Field(v) => {
                out.write_u8(4);
                v.write(out)?;
            }
            Self::DataComponent(v) => {
                out.write_u8(5);
                v.write(out)?;
            }
            Self::Variant(v) => {
                out.write_u8(6);
                v.write(out)?;
            }
            Self::VariantField(v) => {
                out.write_u8(7);
                v.write(out)?;
            }
            Self::AssociatedType { owner, name } => {
                out.write_u8(8);
                owner.write(out)?;
                name.write(out)?;
            }
            Self::TypeMember(v) => {
                out.write_u8(9);
                v.write(out)?;
            }
            Self::TypeParameter { owner, index } => {
                out.write_u8(10);
                owner.write(out)?;
                index.write(out)?;
            }
            Self::StaticDomain(v) => {
                out.write_u8(11);
                v.write(out)?;
            }
            Self::StaticCase { domain, selector } => {
                out.write_u8(12);
                domain.write(out)?;
                selector.write(out)?;
            }
            Self::ModuleBinding { module, name } => {
                out.write_u8(13);
                module.write(out)?;
                name.write(out)?;
            }
            Self::Foundation(v) => {
                out.write_u8(14);
                v.write(out)?;
            }
        }
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Module(StableModuleRef::read(input)?)),
            1 => Ok(Self::Declaration(StableDeclarationRef::read(input)?)),
            2 => Ok(Self::Metaclass(StableDeclarationRef::read(input)?)),
            3 => Ok(Self::Callable(StableCallableRef::read(input)?)),
            4 => Ok(Self::Field(StableFieldRef::read(input)?)),
            5 => Ok(Self::DataComponent(StableDataComponentRef::read(input)?)),
            6 => Ok(Self::Variant(StableVariantRef::read(input)?)),
            7 => Ok(Self::VariantField(StableVariantFieldRef::read(input)?)),
            8 => Ok(Self::AssociatedType {
                owner: StableDeclarationRef::read(input)?,
                name: Box::<str>::read(input)?,
            }),
            9 => Ok(Self::TypeMember(StableTypeMemberRef::read(input)?)),
            10 => Ok(Self::TypeParameter {
                owner: PortableApiBinderOwnerV1::read(input)?,
                index: u32::read(input)?,
            }),
            11 => Ok(Self::StaticDomain(StableStaticDomainDeclarationRef::read(input)?)),
            12 => Ok(Self::StaticCase {
                domain: StableStaticDomainDeclarationRef::read(input)?,
                selector: Box::<str>::read(input)?,
            }),
            13 => Ok(Self::ModuleBinding {
                module: StableModuleRef::read(input)?,
                name: Box::<str>::read(input)?,
            }),
            14 => Ok(Self::Foundation(PortableApiFoundationV1::read(input)?)),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown API entity reference tag {tag}")).into()),
        })
    }
}

fn declaration_project(value: &StableDeclarationRef) -> &StableProjectRef {
    &value.module.project
}
impl PortableApiEntityRefV1 {
    fn project(&self) -> Option<&StableProjectRef> {
        match self {
            Self::Module(v) | Self::ModuleBinding { module: v, .. } => Some(&v.project),
            Self::Declaration(v) | Self::Metaclass(v) => Some(declaration_project(v)),
            Self::Callable(v) => Some(callable_owner_project(&v.owner)),
            Self::Field(v) => Some(declaration_project(&v.owner)),
            Self::DataComponent(v) => Some(declaration_project(&v.owner)),
            Self::Variant(v) => Some(declaration_project(&v.owner)),
            Self::VariantField(v) => Some(declaration_project(&v.variant.owner)),
            Self::AssociatedType { owner, .. } => Some(declaration_project(owner)),
            Self::TypeMember(v) => Some(declaration_project(&v.owner)),
            Self::TypeParameter {
                owner: PortableApiBinderOwnerV1::Declaration(v),
                ..
            } => Some(declaration_project(v)),
            Self::TypeParameter {
                owner: PortableApiBinderOwnerV1::Callable(v),
                ..
            } => Some(callable_owner_project(&v.owner)),
            Self::StaticDomain(StableStaticDomainDeclarationRef::Nominal(v)) => Some(declaration_project(v)),
            Self::StaticDomain(StableStaticDomainDeclarationRef::Associated(v)) => Some(declaration_project(&v.owner)),
            Self::StaticCase {
                domain: StableStaticDomainDeclarationRef::Nominal(v),
                ..
            } => Some(declaration_project(v)),
            Self::StaticCase {
                domain: StableStaticDomainDeclarationRef::Associated(v),
                ..
            } => Some(declaration_project(&v.owner)),
            Self::Foundation(_) => None,
        }
    }
    pub fn collect_project_refs(&self, out: &mut BTreeSet<StableProjectRef>) {
        if let Some(project) = self.project() {
            out.insert(project.clone());
        }
    }
}

macro_rules! simple_wire_enum {
    ($name:ident { $($tag:literal => $variant:ident),+ $(,)? }) => {
        impl Wire for $name {
            fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> { out.write_u8(*self as u8); Ok(()) }
            fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
                match input.reader.read_u8()? { $($tag => Ok(Self::$variant),)+ tag => Err(ValidationError::ReferentialIntegrity(format!("unknown {} tag {tag}", stringify!($name))).into()) }
            }
        }
    };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiSymbolKind {
    Module = 0,
    Class = 1,
    Metaclass = 2,
    Trait = 3,
    Data = 4,
    TypeAlias = 5,
    Constant = 6,
    Function = 7,
}
simple_wire_enum!(PortableApiSymbolKind { 0 => Module, 1 => Class, 2 => Metaclass, 3 => Trait, 4 => Data, 5 => TypeAlias, 6 => Constant, 7 => Function });

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiMemberKindV1 {
    InstanceField = 0,
    ClassField = 1,
    DataComponent = 2,
    Variant = 3,
    VariantField = 4,
    Constructor = 5,
    Method = 6,
    Operator = 7,
    Property = 8,
    AssociatedType = 9,
    TypeMember = 10,
    StaticCase = 11,
}
simple_wire_enum!(PortableApiMemberKindV1 { 0 => InstanceField, 1 => ClassField, 2 => DataComponent, 3 => Variant, 4 => VariantField, 5 => Constructor, 6 => Method, 7 => Operator, 8 => Property, 9 => AssociatedType, 10 => TypeMember, 11 => StaticCase });

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiVisibility {
    Public = 0,
    Internal = 1,
    Private = 2,
}
simple_wire_enum!(PortableApiVisibility { 0 => Public, 1 => Internal, 2 => Private });

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiTokenRoleV1 {
    Keyword = 0,
    Declaration = 1,
    NominalType = 2,
    TypeParameter = 3,
    Kind = 4,
    Member = 5,
    Receiver = 6,
    Parameter = 7,
    Mutability = 8,
    Operator = 9,
    Punctuation = 10,
    Literal = 11,
    Text = 12,
}
simple_wire_enum!(PortableApiTokenRoleV1 { 0 => Keyword, 1 => Declaration, 2 => NominalType, 3 => TypeParameter, 4 => Kind, 5 => Member, 6 => Receiver, 7 => Parameter, 8 => Mutability, 9 => Operator, 10 => Punctuation, 11 => Literal, 12 => Text });

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiGroupRoleV1 {
    Declaration = 0,
    GenericParameters = 1,
    Parameters = 2,
    ReturnType = 3,
    WhereClause = 4,
    Constraint = 5,
    Member = 6,
}
simple_wire_enum!(PortableApiGroupRoleV1 { 0 => Declaration, 1 => GenericParameters, 2 => Parameters, 3 => ReturnType, 4 => WhereClause, 5 => Constraint, 6 => Member });

pub type PortableApiReferenceIndex = u32;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub enum PortableApiSignatureElementV1 {
    Atom {
        role: PortableApiTokenRoleV1,
        text: Box<str>,
        reference: Option<PortableApiReferenceIndex>,
        anchor: Option<Box<str>>,
    },
    GroupStart(PortableApiGroupRoleV1),
    GroupEnd,
    Break {
        flat: Box<str>,
    },
}
impl Wire for PortableApiSignatureElementV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Atom { role, text, reference, anchor } => {
                out.write_u8(0);
                role.write(out)?;
                text.write(out)?;
                reference.write(out)?;
                anchor.write(out)?;
            }
            Self::GroupStart(role) => {
                out.write_u8(1);
                role.write(out)?;
            }
            Self::GroupEnd => out.write_u8(2),
            Self::Break { flat } => {
                out.write_u8(3);
                flat.write(out)?;
            }
        }
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Atom {
                role: PortableApiTokenRoleV1::read(input)?,
                text: Box::<str>::read(input)?,
                reference: Option::<u32>::read(input)?,
                anchor: Option::<Box<str>>::read(input)?,
            }),
            1 => Ok(Self::GroupStart(PortableApiGroupRoleV1::read(input)?)),
            2 => Ok(Self::GroupEnd),
            3 => Ok(Self::Break {
                flat: Box::<str>::read(input)?,
            }),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown signature element tag {tag}")).into()),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub struct PortableApiSignature {
    pub id: Box<str>,
    pub elements: Box<[PortableApiSignatureElementV1]>,
}
impl Wire for PortableApiSignature {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.id.write(out)?;
        self.elements.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                id: Box::<str>::read(input)?,
                elements: Box::<[PortableApiSignatureElementV1]>::read(input)?,
            })
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiReferenceKindV1 {
    Module = 0,
    Declaration = 1,
    Type = 2,
    TypeParameter = 3,
    Member = 4,
    Foundation = 5,
}
simple_wire_enum!(PortableApiReferenceKindV1 { 0 => Module, 1 => Declaration, 2 => Type, 3 => TypeParameter, 4 => Member, 5 => Foundation });

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub struct PortableApiReferenceV1 {
    pub target: PortableApiEntityRefV1,
    pub display_name: Box<str>,
    pub qualified_name: Box<str>,
    pub kind: PortableApiReferenceKindV1,
}
impl Wire for PortableApiReferenceV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.target.write(out)?;
        self.display_name.write(out)?;
        self.qualified_name.write(out)?;
        self.kind.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                target: PortableApiEntityRefV1::read(input)?,
                display_name: Box::<str>::read(input)?,
                qualified_name: Box::<str>::read(input)?,
                kind: PortableApiReferenceKindV1::read(input)?,
            })
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiSuperclassOriginV1 {
    Explicit = 0,
    ImplicitObject = 1,
    Root = 2,
}
simple_wire_enum!(PortableApiSuperclassOriginV1 { 0 => Explicit, 1 => ImplicitObject, 2 => Root });

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub enum PortableApiDeclarationShapeV1 {
    Module,
    Class {
        effective_superclass: Option<PortableApiReferenceIndex>,
        superclass_origin: PortableApiSuperclassOriginV1,
        metaclass: PortableApiReferenceIndex,
    },
    Metaclass {
        instance_class: PortableApiReferenceIndex,
        effective_superclass: PortableApiReferenceIndex,
    },
    DataProduct,
    DataSum,
    Trait {
        refines: Box<[PortableApiReferenceIndex]>,
    },
    TypeAlias,
    Constant,
    Function,
}
impl Wire for PortableApiDeclarationShapeV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Module => out.write_u8(0),
            Self::Class {
                effective_superclass,
                superclass_origin,
                metaclass,
            } => {
                out.write_u8(1);
                effective_superclass.write(out)?;
                superclass_origin.write(out)?;
                metaclass.write(out)?;
            }
            Self::Metaclass {
                instance_class,
                effective_superclass,
            } => {
                out.write_u8(2);
                instance_class.write(out)?;
                effective_superclass.write(out)?;
            }
            Self::DataProduct => out.write_u8(3),
            Self::DataSum => out.write_u8(4),
            Self::Trait { refines } => {
                out.write_u8(5);
                refines.write(out)?;
            }
            Self::TypeAlias => out.write_u8(6),
            Self::Constant => out.write_u8(7),
            Self::Function => out.write_u8(8),
        }
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Module),
            1 => Ok(Self::Class {
                effective_superclass: Option::<u32>::read(input)?,
                superclass_origin: PortableApiSuperclassOriginV1::read(input)?,
                metaclass: u32::read(input)?,
            }),
            2 => Ok(Self::Metaclass {
                instance_class: u32::read(input)?,
                effective_superclass: u32::read(input)?,
            }),
            3 => Ok(Self::DataProduct),
            4 => Ok(Self::DataSum),
            5 => Ok(Self::Trait {
                refines: Box::<[u32]>::read(input)?,
            }),
            6 => Ok(Self::TypeAlias),
            7 => Ok(Self::Constant),
            8 => Ok(Self::Function),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown declaration shape tag {tag}")).into()),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiMutabilityV1 {
    Immutable = 0,
    Mutable = 1,
}
simple_wire_enum!(PortableApiMutabilityV1 { 0 => Immutable, 1 => Mutable });
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiTypeProvenanceV1 {
    Declared = 0,
    CompilerInferred = 1,
    TrustedNative = 2,
    Generated = 3,
    Unknown = 4,
    Dynamic = 5,
}
simple_wire_enum!(PortableApiTypeProvenanceV1 { 0 => Declared, 1 => CompilerInferred, 2 => TrustedNative, 3 => Generated, 4 => Unknown, 5 => Dynamic });

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub struct PortableApiMemberFlagsV1 {
    pub is_abstract: bool,
    pub is_final: bool,
    pub is_native: bool,
    pub is_primitive: bool,
}
impl Wire for PortableApiMemberFlagsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        for bit in [self.is_abstract, self.is_final, self.is_native, self.is_primitive] {
            out.write_u8(u8::from(bit));
        }
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let mut read = || -> Result<bool, ArtifactError> {
                match input.reader.read_u8()? {
                    0 => Ok(false),
                    1 => Ok(true),
                    _ => Err(ValidationError::ReferentialIntegrity("invalid API member flag".into()).into()),
                }
            };
            Ok(Self {
                is_abstract: read()?,
                is_final: read()?,
                is_native: read()?,
                is_primitive: read()?,
            })
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub struct PortableApiMember {
    pub entity: PortableApiEntityRefV1,
    pub parent: Option<PortableApiEntityRefV1>,
    pub anchor: Box<str>,
    pub name: Box<str>,
    pub kind: PortableApiMemberKindV1,
    pub dispatch_side: Option<StableDispatchSide>,
    pub mutability: Option<PortableApiMutabilityV1>,
    pub type_provenance: Option<PortableApiTypeProvenanceV1>,
    pub signature_id: Option<Box<str>>,
    pub flags: PortableApiMemberFlagsV1,
    pub deprecated: Option<Box<str>>,
    pub summary: Option<Box<str>>,
    pub body_markdown: Option<Box<str>>,
}
impl Wire for PortableApiMember {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.entity.write(out)?;
        self.parent.write(out)?;
        self.anchor.write(out)?;
        self.name.write(out)?;
        self.kind.write(out)?;
        self.dispatch_side.write(out)?;
        self.mutability.write(out)?;
        self.type_provenance.write(out)?;
        self.signature_id.write(out)?;
        self.flags.write(out)?;
        self.deprecated.write(out)?;
        self.summary.write(out)?;
        self.body_markdown.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                entity: PortableApiEntityRefV1::read(input)?,
                parent: Option::<PortableApiEntityRefV1>::read(input)?,
                anchor: Box::<str>::read(input)?,
                name: Box::<str>::read(input)?,
                kind: PortableApiMemberKindV1::read(input)?,
                dispatch_side: Option::<StableDispatchSide>::read(input)?,
                mutability: Option::<PortableApiMutabilityV1>::read(input)?,
                type_provenance: Option::<PortableApiTypeProvenanceV1>::read(input)?,
                signature_id: Option::<Box<str>>::read(input)?,
                flags: PortableApiMemberFlagsV1::read(input)?,
                deprecated: Option::<Box<str>>::read(input)?,
                summary: Option::<Box<str>>::read(input)?,
                body_markdown: Option::<Box<str>>::read(input)?,
            })
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub struct PortableApiSymbol {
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
    pub shape: PortableApiDeclarationShapeV1,
    pub members: Box<[PortableApiMember]>,
}
impl Wire for PortableApiSymbol {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.entity.write(out)?;
        self.id.write(out)?;
        self.module.write(out)?;
        self.name.write(out)?;
        self.kind.write(out)?;
        self.visibility.write(out)?;
        out.write_u8(u8::from(self.documented));
        self.signature_id.write(out)?;
        self.summary.write(out)?;
        self.body_markdown.write(out)?;
        self.shape.write(out)?;
        self.members.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                entity: PortableApiEntityRefV1::read(input)?,
                id: Box::<str>::read(input)?,
                module: Box::<[Box<str>]>::read(input)?,
                name: Box::<str>::read(input)?,
                kind: PortableApiSymbolKind::read(input)?,
                visibility: PortableApiVisibility::read(input)?,
                documented: match input.reader.read_u8()? {
                    0 => false,
                    1 => true,
                    _ => return Err(ValidationError::ReferentialIntegrity("invalid API symbol documented flag".into()).into()),
                },
                signature_id: Option::<Box<str>>::read(input)?,
                summary: Option::<Box<str>>::read(input)?,
                body_markdown: Option::<Box<str>>::read(input)?,
                shape: PortableApiDeclarationShapeV1::read(input)?,
                members: Box::<[PortableApiMember]>::read(input)?,
            })
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[repr(u8)]
pub enum PortableApiRelationshipKind {
    Contains = 0,
    Inherits = 1,
    ConformsTo = 2,
    Refines = 3,
    Requires = 4,
    Implements = 5,
    Overrides = 6,
    MetaclassOf = 7,
    InstanceOf = 8,
    Subtypes = 9,
}
simple_wire_enum!(PortableApiRelationshipKind { 0 => Contains, 1 => Inherits, 2 => ConformsTo, 3 => Refines, 4 => Requires, 5 => Implements, 6 => Overrides, 7 => MetaclassOf, 8 => InstanceOf, 9 => Subtypes });

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
pub struct PortableApiRelationship {
    pub source: Box<str>,
    pub target: Box<str>,
    pub kind: PortableApiRelationshipKind,
    pub source_entity: PortableApiEntityRefV1,
    pub target_entity: PortableApiEntityRefV1,
}
impl Wire for PortableApiRelationship {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.source.write(out)?;
        self.target.write(out)?;
        self.kind.write(out)?;
        self.source_entity.write(out)?;
        self.target_entity.write(out)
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
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown signature root role {tag}")).into()),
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
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown signature graph reference tag {tag}")).into()),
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
record!(
    #[derive(Serialize)]
    SignatureTypeFactV1 {
        owner: PortableApiEntityRefV1,
        role: SignatureRootRoleV1,
        ordinal: u32,
        knowledge: SignatureFactKnowledgeV1
    }
);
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
record!(
    #[derive(Serialize)]
    SignatureConstraintV1 {
        owner: PortableApiEntityRefV1,
        ordinal: u32,
        kind: SignatureConstraintKindV1
    }
);

fn signature_role_matches_owner(role: SignatureRootRoleV1, owner: &PortableApiEntityRefV1) -> bool {
    match role {
        SignatureRootRoleV1::Superclass | SignatureRootRoleV1::Alias => matches!(owner, PortableApiEntityRefV1::Declaration(_)),
        SignatureRootRoleV1::GenericParameter | SignatureRootRoleV1::GenericKind | SignatureRootRoleV1::Constraint => {
            matches!(owner, PortableApiEntityRefV1::Declaration(_) | PortableApiEntityRefV1::Callable(_))
        }
        SignatureRootRoleV1::ParameterDeclared
        | SignatureRootRoleV1::ParameterResolved
        | SignatureRootRoleV1::ParameterContract
        | SignatureRootRoleV1::ReturnDeclared
        | SignatureRootRoleV1::ReturnResolved => matches!(owner, PortableApiEntityRefV1::Callable(_)),
        SignatureRootRoleV1::FieldDeclared | SignatureRootRoleV1::FieldResolved => {
            matches!(owner, PortableApiEntityRefV1::Field(_) | PortableApiEntityRefV1::DataComponent(_))
        }
    }
}

fn signature_role_is_singleton(role: SignatureRootRoleV1) -> bool {
    matches!(
        role,
        SignatureRootRoleV1::Superclass
            | SignatureRootRoleV1::Alias
            | SignatureRootRoleV1::ReturnDeclared
            | SignatureRootRoleV1::ReturnResolved
            | SignatureRootRoleV1::FieldDeclared
            | SignatureRootRoleV1::FieldResolved
    )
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
    /// Canonical references consumed by signatures and declaration shapes.
    pub references: Vec<PortableApiReferenceV1>,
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
    /// Validates the rich presentation graph and all bounded cross-references.
    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        if self.schema_version != PRESENTATION_SCHEMA_V2 {
            return Err(ValidationError::ReferentialIntegrity(format!("unsupported presentation section schema {}", self.schema_version)).into());
        }
        if self.references.len() > limits.max_presentation_references
            || self.relationships.len() > limits.max_presentation_relationships
            || self
                .signatures
                .iter()
                .any(|signature| signature.elements.len() > limits.max_elements_per_signature)
        {
            return Err(ValidationError::ReferentialIntegrity("presentation section exceeds configured structural limits".into()).into());
        }
        let budget_bytes = usize::try_from(limits.max_presentation_bytes).unwrap_or(usize::MAX);
        let mut allocations = AllocationBudget::new(budget_bytes);
        self.validate_references(limits, &mut allocations)
    }

    /// Checks that each retained identity belongs to an admitted project.
    pub fn validate_project_admission(&self, is_admitted: impl Fn(&StableProjectRef) -> bool) -> Result<(), ArtifactError> {
        let validate = |project: &StableProjectRef| -> Result<(), ArtifactError> {
            if matches!(project, StableProjectRef::Session { .. } | StableProjectRef::SourceArtifact { .. }) || !is_admitted(project) {
                Err(ValidationError::ReferentialIntegrity(format!("presentation references unlisted or non-persistent project {project:?}")).into())
            } else {
                Ok(())
            }
        };
        let validate_entity = |entity: &PortableApiEntityRefV1| -> Result<(), ArtifactError> {
            if let Some(project) = entity.project() {
                validate(project)?;
            }
            Ok(())
        };
        for symbol in &self.symbols {
            validate_entity(&symbol.entity)?;
            for member in &symbol.members {
                validate_entity(&member.entity)?;
                if let Some(parent) = &member.parent {
                    validate_entity(parent)?;
                }
            }
        }
        for relationship in &self.relationships {
            validate_entity(&relationship.source_entity)?;
            validate_entity(&relationship.target_entity)?;
        }
        for reference in &self.references {
            validate_entity(&reference.target)?;
        }
        for record in &self.records {
            validate(record.owner.project())?;
        }
        for fact in &self.type_facts {
            let state = match &fact.knowledge {
                SignatureFactKnowledgeV1::Declared { state, .. } | SignatureFactKnowledgeV1::Inferred { state, .. } => state,
            };
            if let SignatureTypeStateV1::SelfType { value } = state {
                validate(&value.owner.module.project)?;
            }
        }
        for constraint in &self.constraints {
            let validate_term = |term: &SignatureConstraintTermV1| -> Result<(), ArtifactError> {
                if let SignatureConstraintTermV1::SelfType { value } = term {
                    validate(&value.owner.module.project)?;
                }
                Ok(())
            };
            match &constraint.kind {
                SignatureConstraintKindV1::Subtype { lower, upper } => {
                    validate_term(lower)?;
                    validate_term(upper)?;
                }
                SignatureConstraintKindV1::Equivalent { left, right } => {
                    validate_term(left)?;
                    validate_term(right)?;
                }
                SignatureConstraintKindV1::Conforms { subject, trait_owner, .. } => {
                    validate_term(subject)?;
                    validate(&trait_owner.module.project)?;
                }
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
            schema_version: PRESENTATION_SCHEMA_V2,
            retention,
            coverage,
            symbols: Vec::new(),
            signatures: Vec::new(),
            references: Vec::new(),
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
            schema_version: PRESENTATION_SCHEMA_V2,
            retention,
            coverage,
            symbols,
            signatures,
            references: Vec::new(),
            type_graph: None,
            type_roots: Vec::new(),
            type_facts: Vec::new(),
            parameters: Vec::new(),
            constraints: Vec::new(),
            relationships,
            records,
        }
    }

    /// Creates a complete presentation section with a canonical reference table.
    pub fn with_references(mut self, references: Vec<PortableApiReferenceV1>) -> Self {
        self.references = references;
        self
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
        let mut reference_targets = allocations
            .vector::<&PortableApiEntityRefV1>(self.references.len())
            .map_err(ArtifactError::Allocation)?;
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
            if signature.elements.len() > limits.max_elements_per_signature {
                return Err(ValidationError::ReferentialIntegrity(format!(
                    "signature {} exceeds element limit {}",
                    signature.id, limits.max_elements_per_signature
                ))
                .into());
            }
            let mut groups = Vec::new();
            for element in signature.elements.iter() {
                match element {
                    PortableApiSignatureElementV1::Atom { reference: Some(index), .. } if *index as usize >= self.references.len() => {
                        return Err(ValidationError::ReferentialIntegrity("signature reference index is out of bounds".into()).into());
                    }
                    PortableApiSignatureElementV1::GroupStart(_) => {
                        groups.push(());
                        if groups.len() > limits.max_signature_group_depth {
                            return Err(ValidationError::ReferentialIntegrity("signature group depth exceeds configured limit".into()).into());
                        }
                    }
                    PortableApiSignatureElementV1::GroupEnd => {
                        if groups.pop().is_none() {
                            return Err(ValidationError::ReferentialIntegrity("signature group end has no matching start".into()).into());
                        }
                    }
                    PortableApiSignatureElementV1::Break { .. } if groups.is_empty() => {
                        return Err(ValidationError::ReferentialIntegrity("signature break occurs outside a group".into()).into());
                    }
                    _ => {}
                }
            }
            if !groups.is_empty() {
                return Err(ValidationError::ReferentialIntegrity("unclosed signature group".into()).into());
            }
        }
        for reference in &self.references {
            if reference.display_name.is_empty() || reference.qualified_name.is_empty() {
                return Err(ValidationError::ReferentialIntegrity("API reference has an empty display or qualified name".into()).into());
            }
            let kind_matches = match &reference.target {
                PortableApiEntityRefV1::Module(_) => reference.kind == PortableApiReferenceKindV1::Module,
                PortableApiEntityRefV1::ModuleBinding { .. } => reference.kind == PortableApiReferenceKindV1::Module,
                PortableApiEntityRefV1::TypeParameter { .. } => reference.kind == PortableApiReferenceKindV1::TypeParameter,
                PortableApiEntityRefV1::Foundation(_) => reference.kind == PortableApiReferenceKindV1::Foundation,
                PortableApiEntityRefV1::Declaration(_) | PortableApiEntityRefV1::Metaclass(_) => {
                    matches!(reference.kind, PortableApiReferenceKindV1::Declaration | PortableApiReferenceKindV1::Type)
                }
                _ => matches!(reference.kind, PortableApiReferenceKindV1::Member | PortableApiReferenceKindV1::Type),
            };
            if !kind_matches {
                return Err(ValidationError::ReferentialIntegrity("API reference kind does not match its typed target".into()).into());
            }
            reference_targets.push(&reference.target);
        }
        for record in &self.records {
            record_owners.push(&record.owner);
        }

        reject_duplicate_keys(&mut symbol_ids, "API symbol id")?;
        reject_duplicate_keys(&mut source_symbols, "API symbol route")?;
        symbols_by_entity.sort_unstable();
        reject_duplicate_keys(&mut entity_refs, "API entity identity")?;
        reject_duplicate_keys(&mut signature_ids, "API signature id")?;
        reject_duplicate_keys(&mut reference_targets, "API reference target")?;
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

        let reference_at = |index: u32| -> Result<&PortableApiEntityRefV1, ArtifactError> {
            self.references
                .get(index as usize)
                .map(|reference| &reference.target)
                .ok_or_else(|| ValidationError::ReferentialIntegrity("declaration shape reference index is out of bounds".into()).into())
        };
        for symbol in &self.symbols {
            let shape_ok = match (&symbol.kind, &symbol.entity, &symbol.shape) {
                (PortableApiSymbolKind::Module, PortableApiEntityRefV1::Module(_), PortableApiDeclarationShapeV1::Module) => true,
                (
                    PortableApiSymbolKind::Class,
                    PortableApiEntityRefV1::Declaration(owner),
                    PortableApiDeclarationShapeV1::Class {
                        effective_superclass,
                        superclass_origin,
                        metaclass,
                    },
                ) => {
                    let meta_ok = matches!(reference_at(*metaclass)?, PortableApiEntityRefV1::Metaclass(target) if target == owner);
                    let superclass_ok = match effective_superclass {
                        Some(index) => matches!(reference_at(*index)?, PortableApiEntityRefV1::Declaration(_)),
                        None => true,
                    };
                    let super_ok = match (superclass_origin, effective_superclass) {
                        (PortableApiSuperclassOriginV1::Root, None) => true,
                        (PortableApiSuperclassOriginV1::Root, Some(_)) => false,
                        (_, Some(_)) => true,
                        (_, None) => false,
                    };
                    let root_ok = *superclass_origin != PortableApiSuperclassOriginV1::Root
                        || (effective_superclass.is_none() && owner.path.last().is_some_and(|name| name.as_ref() == "Object"));
                    meta_ok && superclass_ok && super_ok && root_ok
                }
                (
                    PortableApiSymbolKind::Metaclass,
                    PortableApiEntityRefV1::Metaclass(owner),
                    PortableApiDeclarationShapeV1::Metaclass {
                        instance_class,
                        effective_superclass,
                    },
                ) => {
                    let instance_ok = matches!(reference_at(*instance_class)?, PortableApiEntityRefV1::Declaration(target) if target == owner);
                    let root_object = owner.path.last().is_some_and(|name| name.as_ref() == "Object");
                    let superclass_ok = match (root_object, reference_at(*effective_superclass)?) {
                        (true, PortableApiEntityRefV1::Declaration(target)) => target.path.last().is_some_and(|name| name.as_ref() == "Class"),
                        (false, PortableApiEntityRefV1::Metaclass(_)) => true,
                        _ => false,
                    };
                    instance_ok && superclass_ok
                }
                (PortableApiSymbolKind::Trait, PortableApiEntityRefV1::Declaration(_), PortableApiDeclarationShapeV1::Trait { refines }) => {
                    for index in refines.iter() {
                        if !matches!(reference_at(*index)?, PortableApiEntityRefV1::Declaration(_)) {
                            return Err(ValidationError::ReferentialIntegrity("trait refinement target is not a declaration".into()).into());
                        }
                    }
                    true
                }
                (
                    PortableApiSymbolKind::Data,
                    PortableApiEntityRefV1::Declaration(_),
                    PortableApiDeclarationShapeV1::DataProduct | PortableApiDeclarationShapeV1::DataSum,
                ) => true,
                (PortableApiSymbolKind::TypeAlias, PortableApiEntityRefV1::Declaration(_), PortableApiDeclarationShapeV1::TypeAlias) => true,
                (PortableApiSymbolKind::Constant, PortableApiEntityRefV1::ModuleBinding { .. }, PortableApiDeclarationShapeV1::Constant) => true,
                (PortableApiSymbolKind::Function, PortableApiEntityRefV1::ModuleBinding { .. }, PortableApiDeclarationShapeV1::Function) => true,
                _ => false,
            };
            if !shape_ok {
                return Err(ValidationError::ReferentialIntegrity(format!("API symbol {} has an incompatible declaration shape", symbol.id)).into());
            }
            let symbol_declaration = match &symbol.entity {
                PortableApiEntityRefV1::Declaration(owner) => Some(owner),
                _ => None,
            };
            for member in &symbol.members {
                if let Some(parent) = &member.parent {
                    let parent_matches = match (&member.entity, parent) {
                        (PortableApiEntityRefV1::Field(field), PortableApiEntityRefV1::Declaration(owner)) => {
                            &field.owner == owner && Some(owner) == symbol_declaration
                        }
                        (PortableApiEntityRefV1::DataComponent(component), PortableApiEntityRefV1::Declaration(owner)) => {
                            &component.owner == owner && Some(owner) == symbol_declaration
                        }
                        (PortableApiEntityRefV1::Callable(callable), PortableApiEntityRefV1::Declaration(owner)) => {
                            callable.owner.enclosing_declaration() == Some(owner) && Some(owner) == symbol_declaration
                        }
                        (PortableApiEntityRefV1::Callable(callable), PortableApiEntityRefV1::Variant(variant)) => {
                            matches!(&callable.owner, StableCallableOwnerRef::Variant(found) if found == variant) && symbol_declaration == Some(&variant.owner)
                        }
                        (PortableApiEntityRefV1::Variant(variant), PortableApiEntityRefV1::Declaration(owner)) => {
                            &variant.owner == owner && Some(owner) == symbol_declaration
                        }
                        (PortableApiEntityRefV1::VariantField(field), PortableApiEntityRefV1::Variant(variant)) => {
                            &field.variant == variant && symbol_declaration == Some(&variant.owner)
                        }
                        (PortableApiEntityRefV1::AssociatedType { owner, .. }, PortableApiEntityRefV1::Declaration(parent)) => {
                            owner == parent && Some(parent) == symbol_declaration
                        }
                        (PortableApiEntityRefV1::TypeMember(member), PortableApiEntityRefV1::Declaration(owner)) => {
                            &member.owner == owner && Some(owner) == symbol_declaration
                        }
                        (PortableApiEntityRefV1::StaticCase { .. }, PortableApiEntityRefV1::Declaration(owner)) => Some(owner) == symbol_declaration,
                        _ => false,
                    };
                    if !parent_matches {
                        return Err(ValidationError::ReferentialIntegrity(format!(
                            "API member {}#{} has a parent identity that does not match its owner",
                            symbol.id, member.anchor
                        ))
                        .into());
                    }
                }
                let valid = match member.kind {
                    PortableApiMemberKindV1::InstanceField => {
                        matches!(&member.entity, PortableApiEntityRefV1::Field(field) if field.side == StableDispatchSide::Instance && matches!(&symbol.entity, PortableApiEntityRefV1::Declaration(owner) if &field.owner == owner))
                            && member.dispatch_side == Some(StableDispatchSide::Instance)
                            && member.mutability.is_some()
                    }
                    PortableApiMemberKindV1::ClassField => {
                        matches!(&member.entity, PortableApiEntityRefV1::Field(field) if field.side == StableDispatchSide::Class && matches!(&symbol.entity, PortableApiEntityRefV1::Declaration(owner) if &field.owner == owner))
                            && member.dispatch_side == Some(StableDispatchSide::Class)
                            && member.mutability.is_some()
                    }
                    PortableApiMemberKindV1::DataComponent => {
                        matches!(&member.entity, PortableApiEntityRefV1::DataComponent(component) if matches!(&symbol.entity, PortableApiEntityRefV1::Declaration(owner) if &component.owner == owner))
                            && member.mutability == Some(PortableApiMutabilityV1::Immutable)
                    }
                    PortableApiMemberKindV1::Variant => {
                        matches!(&member.entity, PortableApiEntityRefV1::Variant(variant) if matches!(&symbol.entity, PortableApiEntityRefV1::Declaration(owner) if &variant.owner == owner))
                            && member.mutability.is_none()
                            && member.dispatch_side.is_none()
                    }
                    PortableApiMemberKindV1::VariantField => {
                        matches!((&member.entity, &member.parent), (PortableApiEntityRefV1::VariantField(field), Some(PortableApiEntityRefV1::Variant(variant))) if &field.variant == variant)
                            && member.mutability.is_none()
                            && member.dispatch_side.is_none()
                    }
                    PortableApiMemberKindV1::Constructor => {
                        matches!(&member.entity, PortableApiEntityRefV1::Callable(callable) if callable.side == StableDispatchSide::Class)
                            && member.dispatch_side == Some(StableDispatchSide::Class)
                            && member.mutability.is_none()
                    }
                    PortableApiMemberKindV1::Method | PortableApiMemberKindV1::Operator | PortableApiMemberKindV1::Property => {
                        matches!(&member.entity, PortableApiEntityRefV1::Callable(callable) if Some(callable.side) == member.dispatch_side)
                            && member.dispatch_side.is_some()
                            && member.mutability.is_none()
                    }
                    PortableApiMemberKindV1::AssociatedType => {
                        matches!(&member.entity, PortableApiEntityRefV1::AssociatedType { owner, .. } if symbol.kind == PortableApiSymbolKind::Trait && matches!(&symbol.entity, PortableApiEntityRefV1::Declaration(trait_owner) if owner == trait_owner))
                            && member.mutability.is_none()
                            && member.dispatch_side.is_none()
                    }
                    PortableApiMemberKindV1::TypeMember => {
                        matches!(&member.entity, PortableApiEntityRefV1::TypeMember(_)) && member.mutability.is_none() && member.dispatch_side.is_none()
                    }
                    PortableApiMemberKindV1::StaticCase => {
                        matches!(&member.entity, PortableApiEntityRefV1::StaticCase { .. }) && member.mutability.is_none() && member.dispatch_side.is_none()
                    }
                };
                if !valid {
                    return Err(
                        ValidationError::ReferentialIntegrity(format!("API member {}#{} has an invalid semantic shape", symbol.id, member.anchor)).into(),
                    );
                }
            }
        }

        for symbol in &self.symbols {
            match (&symbol.kind, &symbol.entity, &symbol.shape) {
                (PortableApiSymbolKind::Class, PortableApiEntityRefV1::Declaration(owner), PortableApiDeclarationShapeV1::Class { metaclass, .. }) => {
                    let target = reference_at(*metaclass)?;
                    if !matches!(target, PortableApiEntityRefV1::Metaclass(instance) if instance == owner)
                        || self
                            .symbols
                            .iter()
                            .find(|candidate| candidate.entity == *target)
                            .is_none_or(|candidate| candidate.kind != PortableApiSymbolKind::Metaclass || !candidate.members.is_empty())
                    {
                        return Err(ValidationError::ReferentialIntegrity(format!("class {} has an invalid metaclass symbol", symbol.id)).into());
                    }
                }
                (
                    PortableApiSymbolKind::Metaclass,
                    PortableApiEntityRefV1::Metaclass(owner),
                    PortableApiDeclarationShapeV1::Metaclass { instance_class, .. },
                ) => {
                    let target = reference_at(*instance_class)?;
                    if !matches!(target, PortableApiEntityRefV1::Declaration(instance) if instance == owner)
                        || self
                            .symbols
                            .iter()
                            .find(|candidate| candidate.entity == *target)
                            .is_none_or(|candidate| candidate.kind != PortableApiSymbolKind::Class)
                    {
                        return Err(ValidationError::ReferentialIntegrity(format!("metaclass {} has no matching class symbol", symbol.id)).into());
                    }
                }
                _ => {}
            }
        }

        let mut root_keys = allocations
            .vector::<(&PortableApiEntityRefV1, SignatureRootRoleV1, u32)>(self.type_roots.len())
            .map_err(ArtifactError::Allocation)?;
        let mut lambda_roots = allocations
            .vector::<ArtifactTypeLambdaId>(self.type_roots.len())
            .map_err(ArtifactError::Allocation)?;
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
            let graph = self
                .type_graph
                .as_ref()
                .ok_or_else(|| ValidationError::ReferentialIntegrity("signature type root has no graph".into()))?;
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
        let mut fact_keys = allocations
            .vector::<(&PortableApiEntityRefV1, SignatureRootRoleV1, u32)>(self.type_facts.len())
            .map_err(ArtifactError::Allocation)?;
        for fact in &self.type_facts {
            if entity_refs.binary_search(&&fact.owner).is_err()
                || !signature_role_matches_owner(fact.role, &fact.owner)
                || (signature_role_is_singleton(fact.role) && fact.ordinal != 0)
            {
                return Err(ValidationError::ReferentialIntegrity("signature fact has an invalid owner or role".into()).into());
            }
            let (state, declared) = match &fact.knowledge {
                SignatureFactKnowledgeV1::Declared { state, .. } => (state, true),
                SignatureFactKnowledgeV1::Inferred { state, status, origin } => {
                    if matches!(state, SignatureTypeStateV1::SelfType { .. } | SignatureTypeStateV1::Inference)
                        || matches!(state, SignatureTypeStateV1::Canonical) != (status.is_some() && origin.is_some())
                        || status.is_some() != origin.is_some()
                    {
                        return Err(ValidationError::ReferentialIntegrity("signature inferred evidence is inconsistent".into()).into());
                    }
                    (state, false)
                }
            };
            let allowed = match fact.role {
                SignatureRootRoleV1::ParameterDeclared
                | SignatureRootRoleV1::ParameterContract
                | SignatureRootRoleV1::ReturnDeclared
                | SignatureRootRoleV1::FieldDeclared => declared,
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
        let mut parameter_keys = allocations
            .vector::<(&PortableApiEntityRefV1, u32)>(self.parameters.len())
            .map_err(ArtifactError::Allocation)?;
        for parameter in &self.parameters {
            if !matches!(parameter.owner, PortableApiEntityRefV1::Callable(_))
                || entity_refs.binary_search(&&parameter.owner).is_err()
                || parameter.local_name.is_empty()
            {
                return Err(ValidationError::ReferentialIntegrity("invalid signature parameter owner or name".into()).into());
            }
            let fixed = matches!(parameter.contract, SignatureParameterContractV1::Fixed);
            if fixed != matches!(parameter.rest, SignatureRestModeV1::None) {
                return Err(ValidationError::ReferentialIntegrity("signature parameter rest and contract disagree".into()).into());
            }
            let contract_root = root_keys
                .binary_search(&(&parameter.owner, SignatureRootRoleV1::ParameterContract, parameter.ordinal))
                .is_ok();
            let contract_fact = fact_keys
                .binary_search(&(&parameter.owner, SignatureRootRoleV1::ParameterContract, parameter.ordinal))
                .is_ok();
            match &parameter.contract {
                SignatureParameterContractV1::Fixed | SignatureParameterContractV1::Element if !contract_fact => {
                    return Err(ValidationError::ReferentialIntegrity("signature parameter contract fact is missing".into()).into());
                }
                SignatureParameterContractV1::Lane if !contract_root || contract_fact => {
                    return Err(ValidationError::ReferentialIntegrity("signature parameter lane and graph root disagree".into()).into());
                }
                SignatureParameterContractV1::Unconstrained | SignatureParameterContractV1::Invalid { .. } if contract_root || contract_fact => {
                    return Err(ValidationError::ReferentialIntegrity("signature parameter has an unexpected contract type".into()).into());
                }
                _ => {}
            }
            if fact_keys
                .binary_search(&(&parameter.owner, SignatureRootRoleV1::ParameterDeclared, parameter.ordinal))
                .is_err()
            {
                return Err(ValidationError::ReferentialIntegrity("signature parameter declaration fact is missing".into()).into());
            }
            parameter_keys.push((&parameter.owner, parameter.ordinal));
        }
        reject_duplicate_keys(&mut parameter_keys, "signature parameter slot")?;
        for fact in &self.type_facts {
            if matches!(
                fact.role,
                SignatureRootRoleV1::ParameterDeclared | SignatureRootRoleV1::ParameterResolved | SignatureRootRoleV1::ParameterContract
            ) && parameter_keys.binary_search(&(&fact.owner, fact.ordinal)).is_err()
            {
                return Err(ValidationError::ReferentialIntegrity("signature parameter fact has no parameter".into()).into());
            }
        }
        for root in &self.type_roots {
            if matches!(
                root.role,
                SignatureRootRoleV1::ParameterDeclared
                    | SignatureRootRoleV1::ParameterResolved
                    | SignatureRootRoleV1::ReturnDeclared
                    | SignatureRootRoleV1::ReturnResolved
                    | SignatureRootRoleV1::FieldDeclared
                    | SignatureRootRoleV1::FieldResolved
            ) && fact_keys.binary_search(&(&root.owner, root.role, root.ordinal)).is_err()
            {
                return Err(ValidationError::ReferentialIntegrity("signature type root has no semantic fact".into()).into());
            }
        }

        let mut constraint_keys = allocations
            .vector::<(&PortableApiEntityRefV1, u32)>(self.constraints.len())
            .map_err(ArtifactError::Allocation)?;
        let mut constraint_roots = allocations
            .vector::<(&PortableApiEntityRefV1, SignatureRootRoleV1, u32)>(self.type_roots.len())
            .map_err(ArtifactError::Allocation)?;
        for constraint in &self.constraints {
            if entity_refs.binary_search(&&constraint.owner).is_err() || !signature_role_matches_owner(SignatureRootRoleV1::Constraint, &constraint.owner) {
                return Err(ValidationError::ReferentialIntegrity("signature constraint has invalid owner".into()).into());
            }
            constraint_keys.push((&constraint.owner, constraint.ordinal));
            let mut check_term = |term: &SignatureConstraintTermV1| -> Result<(), ArtifactError> {
                if let SignatureConstraintTermV1::TypeRoot { ordinal } = term {
                    let key = (&constraint.owner, SignatureRootRoleV1::Constraint, *ordinal);
                    if root_keys.binary_search(&key).is_err() {
                        return Err(ValidationError::ReferentialIntegrity("constraint operand root is missing".into()).into());
                    }
                    if constraint_roots.len() >= self.type_roots.len() {
                        return Err(ValidationError::ReferentialIntegrity("too many signature constraint operands".into()).into());
                    }
                    constraint_roots.push(key);
                }
                Ok(())
            };
            match &constraint.kind {
                SignatureConstraintKindV1::Subtype { lower, upper } => {
                    check_term(lower)?;
                    check_term(upper)?;
                }
                SignatureConstraintKindV1::Equivalent { left, right } => {
                    check_term(left)?;
                    check_term(right)?;
                }
                SignatureConstraintKindV1::Conforms { subject, arguments, .. } => {
                    check_term(subject)?;
                    for ordinal in arguments {
                        check_term(&SignatureConstraintTermV1::TypeRoot { ordinal: *ordinal })?;
                    }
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
            if let Ok(index) = source_symbols.binary_search_by_key(&source, |(id, _)| *id) {
                if source_symbols[index].1 != &relationship.source_entity {
                    return Err(ValidationError::ReferentialIntegrity(format!("relationship source identity does not match {}", relationship.source)).into());
                }
            } else if relationship.kind == PortableApiRelationshipKind::Overrides && matches!(&relationship.source_entity, PortableApiEntityRefV1::Callable(_))
            {
                let local = self.symbols.iter().any(|symbol| {
                    relationship
                        .source
                        .strip_prefix(&format!("{}#", symbol.id))
                        .and_then(|anchor| symbol.members.iter().find(|member| member.anchor.as_ref() == anchor))
                        .is_some_and(|member| member.entity == relationship.source_entity)
                });
                if !local {
                    return Err(ValidationError::ReferentialIntegrity(format!("override source {} is not a declared API member", relationship.source)).into());
                }
            } else if let PortableApiEntityRefV1::Foundation(foundation) = &relationship.source_entity {
                let expected = match foundation {
                    PortableApiFoundationV1::Any => "Any",
                    PortableApiFoundationV1::Never => "Never",
                    PortableApiFoundationV1::Unit => "Unit",
                    PortableApiFoundationV1::Dynamic => "Dynamic",
                    PortableApiFoundationV1::Type => "Type",
                };
                if source != expected {
                    return Err(ValidationError::ReferentialIntegrity(format!("foundation relationship source identity does not match {source}")).into());
                }
            } else {
                return Err(ValidationError::ReferentialIntegrity(format!(
                    "relationship source {} is not an API symbol or foundation node",
                    relationship.source
                ))
                .into());
            }
            if let Ok(index) = symbols_by_entity.binary_search_by(|(entity, _)| entity.cmp(&&relationship.target_entity))
                && symbols_by_entity[index].1 != relationship.target.as_ref()
            {
                return Err(ValidationError::ReferentialIntegrity(format!("relationship target identity does not match {}", relationship.target)).into());
            } else {
                let target_member = self.symbols.iter().find_map(|symbol| {
                    relationship
                        .target
                        .strip_prefix(&format!("{}#", symbol.id))
                        .and_then(|anchor| symbol.members.iter().find(|member| member.anchor.as_ref() == anchor))
                });
                if target_member.is_some_and(|member| member.entity != relationship.target_entity) {
                    return Err(
                        ValidationError::ReferentialIntegrity(format!("relationship target member identity does not match {}", relationship.target)).into(),
                    );
                }
                let matching_member_route = self.symbols.iter().any(|symbol| {
                    symbol.members.iter().any(|member| member.entity == relationship.target_entity)
                        && relationship
                            .target
                            .strip_prefix(&format!("{}#", symbol.id))
                            .and_then(|anchor| symbol.members.iter().find(|member| member.anchor.as_ref() == anchor))
                            .is_some_and(|member| member.entity == relationship.target_entity)
                });
                let entity_is_local_member = self
                    .symbols
                    .iter()
                    .any(|symbol| symbol.members.iter().any(|member| member.entity == relationship.target_entity));
                if entity_is_local_member && !matching_member_route {
                    return Err(
                        ValidationError::ReferentialIntegrity(format!("relationship target route does not identify {:?}", relationship.target_entity)).into(),
                    );
                }
            }
            match relationship.kind {
                PortableApiRelationshipKind::MetaclassOf => {
                    if !matches!((&relationship.source_entity, &relationship.target_entity), (PortableApiEntityRefV1::Declaration(source), PortableApiEntityRefV1::Metaclass(target)) if source == target)
                    {
                        return Err(ValidationError::ReferentialIntegrity("metaclassOf edge does not join a class with its metaclass".into()).into());
                    }
                }
                PortableApiRelationshipKind::InstanceOf => {
                    if !matches!((&relationship.source_entity, &relationship.target_entity), (PortableApiEntityRefV1::Metaclass(_), PortableApiEntityRefV1::Declaration(target)) if target.path.last().is_some_and(|name| name.as_ref() == "Metaclass"))
                    {
                        return Err(ValidationError::ReferentialIntegrity(
                            "instanceOf edge does not join a metaclass with the canonical Metaclass declaration".into(),
                        )
                        .into());
                    }
                }
                PortableApiRelationshipKind::Subtypes => {
                    let supports_subtyping = |entity: &PortableApiEntityRefV1| {
                        matches!(
                            entity,
                            PortableApiEntityRefV1::Declaration(_) | PortableApiEntityRefV1::Metaclass(_) | PortableApiEntityRefV1::Foundation(_)
                        )
                    };
                    if !supports_subtyping(&relationship.source_entity) || !supports_subtyping(&relationship.target_entity) {
                        return Err(ValidationError::ReferentialIntegrity("subtypes edge has a non-type endpoint".into()).into());
                    }
                }
                _ => {}
            }
        }

        Ok(())
    }

    /// Encodes unordered API tables and records in canonical order (`TLD-I1`).
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        self.validate(&ValidationLimits::default())?;
        let mut references = self.references.clone();
        references.sort_unstable_by(|left, right| left.target.cmp(&right.target));
        let canonical_positions: std::collections::BTreeMap<_, _> = references
            .iter()
            .enumerate()
            .map(|(index, reference)| (reference.target.clone(), index as u32))
            .collect();
        let remap_reference = |old_index: u32| -> Result<u32, ArtifactError> {
            let target = &self
                .references
                .get(old_index as usize)
                .ok_or_else(|| ValidationError::ReferentialIntegrity("presentation reference index is out of bounds".into()))?
                .target;
            canonical_positions
                .get(target)
                .copied()
                .ok_or_else(|| ValidationError::ReferentialIntegrity("presentation reference target is missing from canonical table".into()).into())
        };
        let mut symbols_owned = self.symbols.clone();
        for symbol in &mut symbols_owned {
            symbol.members.sort_unstable_by(|left, right| {
                (left.kind, left.dispatch_side, &left.anchor, &left.entity).cmp(&(right.kind, right.dispatch_side, &right.anchor, &right.entity))
            });
            match &mut symbol.shape {
                PortableApiDeclarationShapeV1::Class {
                    effective_superclass,
                    metaclass,
                    ..
                } => {
                    if let Some(index) = effective_superclass {
                        *index = remap_reference(*index)?;
                    }
                    *metaclass = remap_reference(*metaclass)?;
                }
                PortableApiDeclarationShapeV1::Metaclass {
                    instance_class,
                    effective_superclass,
                } => {
                    *instance_class = remap_reference(*instance_class)?;
                    *effective_superclass = remap_reference(*effective_superclass)?;
                }
                PortableApiDeclarationShapeV1::Trait { refines } => {
                    for index in refines.iter_mut() {
                        *index = remap_reference(*index)?;
                    }
                }
                _ => {}
            }
        }
        let mut signatures_owned = self.signatures.clone();
        for signature in &mut signatures_owned {
            for element in signature.elements.iter_mut() {
                if let PortableApiSignatureElementV1::Atom { reference: Some(index), .. } = element {
                    *index = remap_reference(*index)?;
                }
            }
        }
        let mut out = BinaryWriter::new();
        out.write_u32(PRESENTATION_SCHEMA_V2);
        out.write_u8(self.retention as u8);
        out.write_u32(self.coverage.documented_symbols);
        out.write_u32(self.coverage.total_symbols);

        out.write_u32(u32::try_from(symbols_owned.len()).map_err(|_| ValidationError::ReferentialIntegrity("symbols count overflow".into()))?);
        let mut symbols: Vec<_> = symbols_owned.iter().collect();
        symbols.sort_unstable_by(|a, b| (&a.id, &a.entity).cmp(&(&b.id, &b.entity)));
        for symbol in symbols {
            symbol.write(&mut out)?;
        }

        out.write_u32(u32::try_from(references.len()).map_err(|_| ValidationError::ReferentialIntegrity("references count overflow".into()))?);
        for reference in &references {
            reference.write(&mut out)?;
        }

        out.write_u32(u32::try_from(signatures_owned.len()).map_err(|_| ValidationError::ReferentialIntegrity("signatures count overflow".into()))?);
        let mut signatures: Vec<_> = signatures_owned.iter().collect();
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
        for root in roots {
            root.write(&mut out)?;
        }
        let mut facts: Vec<_> = self.type_facts.iter().collect();
        facts.sort_unstable_by(|a, b| (&a.owner, a.role, a.ordinal).cmp(&(&b.owner, b.role, b.ordinal)));
        out.write_u32(u32::try_from(facts.len()).map_err(|_| ValidationError::ReferentialIntegrity("signature fact count overflow".into()))?);
        for fact in facts {
            fact.write(&mut out)?;
        }
        let mut parameters: Vec<_> = self.parameters.iter().collect();
        parameters.sort_unstable_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
        out.write_u32(u32::try_from(parameters.len()).map_err(|_| ValidationError::ReferentialIntegrity("signature parameter count overflow".into()))?);
        for parameter in parameters {
            parameter.write(&mut out)?;
        }
        let mut constraints: Vec<_> = self.constraints.iter().collect();
        constraints.sort_unstable_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
        out.write_u32(u32::try_from(constraints.len()).map_err(|_| ValidationError::ReferentialIntegrity("signature constraint count overflow".into()))?);
        for constraint in constraints {
            constraint.write(&mut out)?;
        }

        Ok(out.into_vec())
    }

    /// Decodes a section, enforcing the byte, record-count, and allocation limits.
    pub fn decode_with_allocation_budget(bytes: &[u8], limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes.min(limits.max_presentation_bytes))
            .map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
        let mut section_budget = allocations.child(section_limit);

        let section = {
            let mut input = Decode {
                reader: BinaryReader::new(bytes),
                limits: *limits,
                allocations: &mut section_budget,
                items_left: limits.max_semantic_entries_per_family,
                depth: 0,
                semantic_world_schema: None,
            };

            let schema = input.reader.read_u32()?;
            if schema != PRESENTATION_SCHEMA_V2 {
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
            let references = read_presentation_items::<PortableApiReferenceV1>(&mut input, limits.max_presentation_references, "API references")?;
            let signatures = read_presentation_items::<PortableApiSignature>(&mut input, limits.max_semantic_entries_per_family, "API signatures")?;
            let relationships = read_presentation_items::<PortableApiRelationship>(&mut input, limits.max_presentation_relationships, "API relationships")?;
            let records = read_presentation_items::<PortableDocumentationRecordV1>(&mut input, limits.max_documentation_records, "documentation records")?;
            let type_graph = match input.reader.read_u8()? {
                0 => None,
                1 => {
                    let bytes = input
                        .reader
                        .read_bytes_with_len(usize::try_from(limits.max_presentation_bytes).unwrap_or(usize::MAX))?;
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
                references,
                type_graph,
                type_roots,
                type_facts,
                parameters,
                constraints,
                relationships,
                records,
            };
            section.validate_references(limits, input.allocations)?;
            section
        };
        allocations.commit_child(section_budget).map_err(ArtifactError::Allocation)?;
        Ok(section)
    }

    /// Adds every project referenced by API identities and record owners into `out`.
    pub fn collect_external_projects(&self, out: &mut BTreeSet<StableProjectRef>) -> Result<(), ArtifactError> {
        for symbol in &self.symbols {
            symbol.entity.collect_project_refs(out);
            for member in &symbol.members {
                member.entity.collect_project_refs(out);
                if let Some(parent) = &member.parent {
                    parent.collect_project_refs(out);
                }
            }
        }
        for relationship in &self.relationships {
            relationship.source_entity.collect_project_refs(out);
            relationship.target_entity.collect_project_refs(out);
        }
        for reference in &self.references {
            reference.target.collect_project_refs(out);
        }
        for record in &self.records {
            record.owner.collect_project_refs(out);
        }
        for fact in &self.type_facts {
            let state = match &fact.knowledge {
                SignatureFactKnowledgeV1::Declared { state, .. } | SignatureFactKnowledgeV1::Inferred { state, .. } => state,
            };
            if let SignatureTypeStateV1::SelfType { value } = state {
                out.insert(value.owner.module.project.clone());
            }
        }
        for constraint in &self.constraints {
            let mut collect_term = |term: &SignatureConstraintTermV1| {
                if let SignatureConstraintTermV1::SelfType { value } = term {
                    out.insert(value.owner.module.project.clone());
                }
            };
            match &constraint.kind {
                SignatureConstraintKindV1::Subtype { lower, upper } => {
                    collect_term(lower);
                    collect_term(upper);
                }
                SignatureConstraintKindV1::Equivalent { left, right } => {
                    collect_term(left);
                    collect_term(right);
                }
                SignatureConstraintKindV1::Conforms { subject, trait_owner, .. } => {
                    collect_term(subject);
                    out.insert(trait_owner.module.project.clone());
                }
            }
        }
        if let Some(graph) = &self.type_graph {
            out.extend(graph.collect_project_refs()?);
        }
        Ok(())
    }
}
