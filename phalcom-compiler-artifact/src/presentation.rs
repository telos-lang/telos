//! Bounded `PRESENTATION` section definition and codec (`DOCS003.C4` / `ARTF005`).
//!
//! Presentation sections carry portable documentation images keyed by canonical
//! stable identities (`PortableDocumentationOwnerV1`) as well as the compiler-owned
//! semantic presentation graph (`PortableApiTargetV1`, `PortableApiReferenceV1`,
//! `PortableApiSymbol`, `PortableApiMember`, `PortableApiSignature`, `PortableApiRelationship`).
//!
//! The section format is bitwise deterministic: references, symbols, signatures,
//! relationships, and documentation records are canonically ordered on encode.

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};
use std::hash::{Hash, Hasher};

use crate::codec::{BinaryReader, BinaryWriter};
use crate::error::{ArtifactError, ValidationError};
use crate::limits::ValidationLimits;
use crate::module_world::{Decode, Wire};
use phalcom_type_meta::allocation::{AllocationBudget, AllocationError};
use phalcom_type_meta::generic::StableAssociatedTypeRequirementRef;
use phalcom_type_meta::identity::{
    StableCallableRef, StableDataComponentRef, StableDeclarationRef, StableFieldRef, StableModuleRef, StableProjectRef, StableStaticDomainDeclarationRef,
    StableTypeMemberRef, StableVariantFieldRef, StableVariantRef,
};

/// Schema version of the `PRESENTATION` section payload.
pub const PRESENTATION_SCHEMA_V1: u32 = 1;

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

// ---------------------------------------------------------------------------
// Semantic Presentation Model (ARTF005 / DS-I1..12)
// ---------------------------------------------------------------------------

/// Owner of a generic binder in presentation data.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PortableApiBinderOwnerV1 {
    /// Declared by a nominal module-level declaration.
    Declaration(StableDeclarationRef),
    /// Declared by a callable.
    Callable(StableCallableRef),
}

impl Wire for PortableApiBinderOwnerV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Declaration(d) => {
                out.write_u8(0);
                d.write(out)?;
            }
            Self::Callable(c) => {
                out.write_u8(1);
                c.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Declaration(StableDeclarationRef::read(input)?)),
            1 => Ok(Self::Callable(StableCallableRef::read(input)?)),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown binder owner tag {other}")).into()),
        })
    }
}

impl PortableApiBinderOwnerV1 {
    /// Collects project references into `out`.
    pub fn collect_project_refs(&self, out: &mut BTreeSet<StableProjectRef>) {
        match self {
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
        }
    }
}

/// A foundational or intrinsic type with no ordinary module declaration site.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiFoundationV1 {
    /// The universal top type.
    Any = 0,
    /// The bottom empty type.
    Never = 1,
    /// The single-value unit type.
    Unit = 2,
    /// Gradual dynamic type.
    Dynamic = 3,
    /// Kind of proper types.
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
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown foundation type tag {other}")).into()),
        }
    }
}

/// Stable semantic identity for any linkable or relational atom.
#[derive(Clone, Debug)]
pub enum PortableApiTargetV1 {
    /// A module-level declaration: class, trait, data, type alias, function, constant.
    Declaration(StableDeclarationRef),
    /// The class object of a declaration (its metaclass).
    Metaclass(StableDeclarationRef),
    /// A callable (carries dispatch side).
    Callable(StableCallableRef),
    /// A stored field (carries dispatch side).
    Field(StableFieldRef),
    /// A data component of a product data declaration.
    DataComponent(StableDataComponentRef),
    /// A variant of a sum data declaration.
    Variant(StableVariantRef),
    /// A payload field of a variant.
    VariantField(StableVariantFieldRef),
    /// An associated type declared by a trait (identified by owner trait + source name).
    AssociatedType {
        /// Owning trait declaration.
        owner: StableDeclarationRef,
        /// Source-level requirement name.
        name: Box<str>,
    },
    /// A type-level member or projection.
    TypeMember(StableTypeMemberRef),
    /// A generic type parameter. Equality ignores `name` (Rule T2).
    TypeParameter {
        /// Enclosing declaration or callable.
        owner: PortableApiBinderOwnerV1,
        /// Index within owner's generic signature.
        index: u32,
        /// Human-readable binder name.
        name: Box<str>,
    },
    /// A foundational or intrinsic type.
    Foundation(PortableApiFoundationV1),
}

// Rule T2: TypeParameter equality and ordering ignores `name`.
impl PartialEq for PortableApiTargetV1 {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Declaration(a), Self::Declaration(b)) => a == b,
            (Self::Metaclass(a), Self::Metaclass(b)) => a == b,
            (Self::Callable(a), Self::Callable(b)) => a == b,
            (Self::Field(a), Self::Field(b)) => a == b,
            (Self::DataComponent(a), Self::DataComponent(b)) => a == b,
            (Self::Variant(a), Self::Variant(b)) => a == b,
            (Self::VariantField(a), Self::VariantField(b)) => a == b,
            (Self::AssociatedType { owner: o1, name: n1 }, Self::AssociatedType { owner: o2, name: n2 }) => o1 == o2 && n1 == n2,
            (Self::TypeMember(a), Self::TypeMember(b)) => a == b,
            (Self::TypeParameter { owner: o1, index: i1, .. }, Self::TypeParameter { owner: o2, index: i2, .. }) => o1 == o2 && i1 == i2,
            (Self::Foundation(a), Self::Foundation(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for PortableApiTargetV1 {}

impl PartialOrd for PortableApiTargetV1 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PortableApiTargetV1 {
    fn cmp(&self, other: &Self) -> Ordering {
        fn discriminant_val(t: &PortableApiTargetV1) -> u8 {
            match t {
                PortableApiTargetV1::Declaration(_) => 0,
                PortableApiTargetV1::Metaclass(_) => 1,
                PortableApiTargetV1::Callable(_) => 2,
                PortableApiTargetV1::Field(_) => 3,
                PortableApiTargetV1::DataComponent(_) => 4,
                PortableApiTargetV1::Variant(_) => 5,
                PortableApiTargetV1::VariantField(_) => 6,
                PortableApiTargetV1::AssociatedType { .. } => 7,
                PortableApiTargetV1::TypeMember(_) => 8,
                PortableApiTargetV1::TypeParameter { .. } => 9,
                PortableApiTargetV1::Foundation(_) => 10,
            }
        }

        let d1 = discriminant_val(self);
        let d2 = discriminant_val(other);
        if d1 != d2 {
            return d1.cmp(&d2);
        }

        match (self, other) {
            (Self::Declaration(a), Self::Declaration(b)) => a.cmp(b),
            (Self::Metaclass(a), Self::Metaclass(b)) => a.cmp(b),
            (Self::Callable(a), Self::Callable(b)) => a.cmp(b),
            (Self::Field(a), Self::Field(b)) => a.cmp(b),
            (Self::DataComponent(a), Self::DataComponent(b)) => a.cmp(b),
            (Self::Variant(a), Self::Variant(b)) => a.cmp(b),
            (Self::VariantField(a), Self::VariantField(b)) => a.cmp(b),
            (Self::AssociatedType { owner: o1, name: n1 }, Self::AssociatedType { owner: o2, name: n2 }) => o1.cmp(o2).then_with(|| n1.cmp(n2)),
            (Self::TypeMember(a), Self::TypeMember(b)) => a.cmp(b),
            (Self::TypeParameter { owner: o1, index: i1, .. }, Self::TypeParameter { owner: o2, index: i2, .. }) => o1.cmp(o2).then_with(|| i1.cmp(i2)),
            (Self::Foundation(a), Self::Foundation(b)) => a.cmp(b),
            _ => unreachable!(),
        }
    }
}

impl Hash for PortableApiTargetV1 {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Declaration(d) => d.hash(state),
            Self::Metaclass(d) => d.hash(state),
            Self::Callable(c) => c.hash(state),
            Self::Field(f) => f.hash(state),
            Self::DataComponent(dc) => dc.hash(state),
            Self::Variant(v) => v.hash(state),
            Self::VariantField(vf) => vf.hash(state),
            Self::AssociatedType { owner, name } => {
                owner.hash(state);
                name.hash(state);
            }
            Self::TypeMember(tm) => tm.hash(state),
            Self::TypeParameter { owner, index, .. } => {
                owner.hash(state);
                index.hash(state);
            }
            Self::Foundation(f) => f.hash(state),
        }
    }
}

impl Wire for PortableApiTargetV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Declaration(d) => {
                out.write_u8(0);
                d.write(out)?;
            }
            Self::Metaclass(d) => {
                out.write_u8(1);
                d.write(out)?;
            }
            Self::Callable(c) => {
                out.write_u8(2);
                c.write(out)?;
            }
            Self::Field(f) => {
                out.write_u8(3);
                f.write(out)?;
            }
            Self::DataComponent(dc) => {
                out.write_u8(4);
                dc.write(out)?;
            }
            Self::Variant(v) => {
                out.write_u8(5);
                v.write(out)?;
            }
            Self::VariantField(vf) => {
                out.write_u8(6);
                vf.write(out)?;
            }
            Self::AssociatedType { owner, name } => {
                out.write_u8(7);
                owner.write(out)?;
                name.write(out)?;
            }
            Self::TypeMember(tm) => {
                out.write_u8(8);
                tm.write(out)?;
            }
            Self::TypeParameter { owner, index, name } => {
                out.write_u8(9);
                owner.write(out)?;
                out.write_u32(*index);
                name.write(out)?;
            }
            Self::Foundation(f) => {
                out.write_u8(10);
                f.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Declaration(StableDeclarationRef::read(input)?)),
            1 => Ok(Self::Metaclass(StableDeclarationRef::read(input)?)),
            2 => Ok(Self::Callable(StableCallableRef::read(input)?)),
            3 => Ok(Self::Field(StableFieldRef::read(input)?)),
            4 => Ok(Self::DataComponent(StableDataComponentRef::read(input)?)),
            5 => Ok(Self::Variant(StableVariantRef::read(input)?)),
            6 => Ok(Self::VariantField(StableVariantFieldRef::read(input)?)),
            7 => Ok(Self::AssociatedType {
                owner: StableDeclarationRef::read(input)?,
                name: Box::<str>::read(input)?,
            }),
            8 => Ok(Self::TypeMember(StableTypeMemberRef::read(input)?)),
            9 => Ok(Self::TypeParameter {
                owner: PortableApiBinderOwnerV1::read(input)?,
                index: input.reader.read_u32()?,
                name: Box::<str>::read(input)?,
            }),
            10 => Ok(Self::Foundation(PortableApiFoundationV1::read(input)?)),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown portable API target tag {other}")).into()),
        })
    }
}

impl PortableApiTargetV1 {
    /// Adds every project this target refers to into `out`.
    pub fn collect_project_refs(&self, out: &mut BTreeSet<StableProjectRef>) {
        match self {
            Self::Declaration(d) | Self::Metaclass(d) => {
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
            Self::AssociatedType { owner, .. } => {
                out.insert(owner.module.project.clone());
            }
            Self::TypeMember(tm) => {
                out.insert(tm.owner.module.project.clone());
            }
            Self::TypeParameter { owner, .. } => {
                owner.collect_project_refs(out);
            }
            Self::Foundation(_) => {}
        }
    }
}

/// Kind of an exported reference entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiReferenceKindV1 {
    Module = 0,
    Class = 1,
    Metaclass = 2,
    Trait = 3,
    Data = 4,
    TypeAlias = 5,
    Function = 6,
    Constant = 7,
    Field = 8,
    DataComponent = 9,
    Variant = 10,
    Method = 11,
    AssociatedType = 12,
    TypeParameter = 13,
    Kind = 14,
    Foundation = 15,
}

impl Wire for PortableApiReferenceKindV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Module),
            1 => Ok(Self::Class),
            2 => Ok(Self::Metaclass),
            3 => Ok(Self::Trait),
            4 => Ok(Self::Data),
            5 => Ok(Self::TypeAlias),
            6 => Ok(Self::Function),
            7 => Ok(Self::Constant),
            8 => Ok(Self::Field),
            9 => Ok(Self::DataComponent),
            10 => Ok(Self::Variant),
            11 => Ok(Self::Method),
            12 => Ok(Self::AssociatedType),
            13 => Ok(Self::TypeParameter),
            14 => Ok(Self::Kind),
            15 => Ok(Self::Foundation),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown reference kind tag {tag}")).into()),
        }
    }
}

/// A reference entry in the section-level reference table.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiReferenceV1 {
    /// Stable target.
    pub target: PortableApiTargetV1,
    /// Short display spelling used in signatures.
    pub display_name: Box<str>,
    /// Fully qualified dotted spelling used in previews and tooling.
    pub qualified_name: Box<str>,
    /// Coarse kind for icon and styling.
    pub kind: PortableApiReferenceKindV1,
}

impl Wire for PortableApiReferenceV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.target.write(out)?;
        self.display_name.write(out)?;
        self.qualified_name.write(out)?;
        self.kind.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                target: PortableApiTargetV1::read(input)?,
                display_name: Box::<str>::read(input)?,
                qualified_name: Box::<str>::read(input)?,
                kind: PortableApiReferenceKindV1::read(input)?,
            })
        })
    }
}

/// Top-level declaration kind of an API symbol in presentation data.
/// Enum is removed per AT-PRES-1 and K1 (algebraic data is Data with DataSum shape).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiSymbolKind {
    Module = 0,
    Class = 1,
    Metaclass = 2,
    Trait = 3,
    Data = 4,
    TypeAlias = 5,
    Function = 6,
    Constant = 7,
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
            2 => Ok(Self::Metaclass),
            3 => Ok(Self::Trait),
            4 => Ok(Self::Data),
            5 => Ok(Self::TypeAlias),
            6 => Ok(Self::Function),
            7 => Ok(Self::Constant),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown API symbol kind tag {tag}")).into()),
        }
    }
}

/// Semantic kind of a member within an enclosing declaration.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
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

impl Wire for PortableApiMemberKindV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::InstanceField),
            1 => Ok(Self::ClassField),
            2 => Ok(Self::DataComponent),
            3 => Ok(Self::Variant),
            4 => Ok(Self::VariantField),
            5 => Ok(Self::Constructor),
            6 => Ok(Self::Method),
            7 => Ok(Self::Operator),
            8 => Ok(Self::Property),
            9 => Ok(Self::AssociatedType),
            10 => Ok(Self::TypeMember),
            11 => Ok(Self::StaticCase),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown member kind tag {tag}")).into()),
        }
    }
}

/// Mutability fact of a stored field or component.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiMutabilityV1 {
    Mutable = 0,
    Immutable = 1,
}

impl Wire for PortableApiMutabilityV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Mutable),
            1 => Ok(Self::Immutable),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown mutability tag {other}")).into()),
        }
    }
}

/// Origin of a class's effective superclass.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiSuperclassOriginV1 {
    /// Explicitly written in source (`class Foo is Bar`).
    Explicit = 0,
    /// Implicitly defaulted to Object (`class Foo` -> `Object`).
    ImplicitObject = 1,
    /// Root of the hierarchy (`Object` itself; has no superclass).
    Root = 2,
}

impl Wire for PortableApiSuperclassOriginV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Explicit),
            1 => Ok(Self::ImplicitObject),
            2 => Ok(Self::Root),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown superclass origin tag {other}")).into()),
        }
    }
}

/// Declaration shape defining structure and relation indices.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PortableApiDeclarationShapeV1 {
    /// Ordinary nominal class declaration.
    Class {
        /// Reference table index for effective superclass (`None` only for root Object).
        effective_superclass: Option<u32>,
        /// How the superclass link was established.
        superclass_origin: PortableApiSuperclassOriginV1,
        /// Reference table index for this class's metaclass entity.
        metaclass: u32,
    },
    /// Metaclass entity representing the class object of a class.
    Metaclass {
        /// Reference table index for the instance class.
        instance_class: u32,
        /// Reference table index for the superclass metaclass or Class.
        effective_superclass: u32,
    },
    /// Transparent immutable product data declaration.
    DataProduct,
    /// Sum data declaration with variants.
    DataSum,
    /// Trait interface declaration.
    Trait {
        /// Reference table indices for refined traits.
        refines: Box<[u32]>,
    },
    /// Type alias declaration.
    TypeAlias,
    /// Function declaration.
    Function,
    /// Constant declaration.
    Constant,
    /// Module declaration.
    Module,
}

impl Wire for PortableApiDeclarationShapeV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Class {
                effective_superclass,
                superclass_origin,
                metaclass,
            } => {
                out.write_u8(0);
                effective_superclass.write(out)?;
                superclass_origin.write(out)?;
                out.write_u32(*metaclass);
            }
            Self::Metaclass {
                instance_class,
                effective_superclass,
            } => {
                out.write_u8(1);
                out.write_u32(*instance_class);
                out.write_u32(*effective_superclass);
            }
            Self::DataProduct => {
                out.write_u8(2);
            }
            Self::DataSum => {
                out.write_u8(3);
            }
            Self::Trait { refines } => {
                out.write_u8(4);
                refines.write(out)?;
            }
            Self::TypeAlias => {
                out.write_u8(5);
            }
            Self::Function => {
                out.write_u8(6);
            }
            Self::Constant => {
                out.write_u8(7);
            }
            Self::Module => {
                out.write_u8(8);
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Class {
                effective_superclass: Option::<u32>::read(input)?,
                superclass_origin: PortableApiSuperclassOriginV1::read(input)?,
                metaclass: input.reader.read_u32()?,
            }),
            1 => Ok(Self::Metaclass {
                instance_class: input.reader.read_u32()?,
                effective_superclass: input.reader.read_u32()?,
            }),
            2 => Ok(Self::DataProduct),
            3 => Ok(Self::DataSum),
            4 => Ok(Self::Trait {
                refines: Box::<[u32]>::read(input)?,
            }),
            5 => Ok(Self::TypeAlias),
            6 => Ok(Self::Function),
            7 => Ok(Self::Constant),
            8 => Ok(Self::Module),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown declaration shape tag {other}")).into()),
        })
    }
}

/// Provenance of a member's displayed type.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiTypeProvenanceV1 {
    /// Authored source annotation.
    Declared = 0,
    /// Inferred by compiler typing.
    CompilerInferred = 1,
    /// Trusted native substrate signature.
    TrustedNative = 2,
    /// Generated by compiler synthesis.
    Generated = 3,
    /// Unspecified or unknown.
    Unknown = 4,
    /// Gradual dynamic type.
    Dynamic = 5,
}

impl Wire for PortableApiTypeProvenanceV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Declared),
            1 => Ok(Self::CompilerInferred),
            2 => Ok(Self::TrustedNative),
            3 => Ok(Self::Generated),
            4 => Ok(Self::Unknown),
            5 => Ok(Self::Dynamic),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown type provenance tag {other}")).into()),
        }
    }
}

/// Semantic flags on an exported member item.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiMemberFlagsV1 {
    /// Abstract requirement with no body.
    pub is_abstract: bool,
    /// Sealed or final item.
    pub is_final: bool,
    /// Backed by a native primitive implementation.
    pub is_native: bool,
    /// Core primitive item.
    pub is_primitive: bool,
}

impl Wire for PortableApiMemberFlagsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        let mut bits: u8 = 0;
        if self.is_abstract {
            bits |= 1 << 0;
        }
        if self.is_final {
            bits |= 1 << 1;
        }
        if self.is_native {
            bits |= 1 << 2;
        }
        if self.is_primitive {
            bits |= 1 << 3;
        }
        out.write_u8(bits);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        let bits = input.reader.read_u8()?;
        Ok(Self {
            is_abstract: (bits & (1 << 0)) != 0,
            is_final: (bits & (1 << 1)) != 0,
            is_native: (bits & (1 << 2)) != 0,
            is_primitive: (bits & (1 << 3)) != 0,
        })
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

/// Token role for semantic signature presentation (AT-PRES-8: old kinds removed).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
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
    Space = 12,
}

impl Wire for PortableApiTokenRoleV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Keyword),
            1 => Ok(Self::Declaration),
            2 => Ok(Self::NominalType),
            3 => Ok(Self::TypeParameter),
            4 => Ok(Self::Kind),
            5 => Ok(Self::Member),
            6 => Ok(Self::Receiver),
            7 => Ok(Self::Parameter),
            8 => Ok(Self::Mutability),
            9 => Ok(Self::Operator),
            10 => Ok(Self::Punctuation),
            11 => Ok(Self::Literal),
            12 => Ok(Self::Space),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown token role tag {tag}")).into()),
        }
    }
}

/// Structural role of an enclosed group in a semantic signature.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiGroupRoleV1 {
    Declaration = 0,
    GenericParameters = 1,
    GenericParameter = 2,
    Parameters = 3,
    Parameter = 4,
    Result = 5,
    WhereClause = 6,
    Constraint = 7,
    ProductComponents = 8,
    Component = 9,
    VariantList = 10,
    Variant = 11,
    Payload = 12,
    TypeArguments = 13,
    FunctionType = 14,
}

impl Wire for PortableApiGroupRoleV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Declaration),
            1 => Ok(Self::GenericParameters),
            2 => Ok(Self::GenericParameter),
            3 => Ok(Self::Parameters),
            4 => Ok(Self::Parameter),
            5 => Ok(Self::Result),
            6 => Ok(Self::WhereClause),
            7 => Ok(Self::Constraint),
            8 => Ok(Self::ProductComponents),
            9 => Ok(Self::Component),
            10 => Ok(Self::VariantList),
            11 => Ok(Self::Variant),
            12 => Ok(Self::Payload),
            13 => Ok(Self::TypeArguments),
            14 => Ok(Self::FunctionType),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown group role tag {tag}")).into()),
        }
    }
}

/// Element in a flat recursive semantic signature stream.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PortableApiSignatureElementV1 {
    /// A single styled text token with an optional reference table index.
    Token {
        role: PortableApiTokenRoleV1,
        text: Box<str>,
        reference: Option<u32>,
    },
    /// Opens a layout and semantic grouping.
    GroupStart { role: PortableApiGroupRoleV1 },
    /// Closes an active layout group.
    GroupEnd,
    /// A break opportunity rendered as `flat` when unbroken or newline+indent when broken.
    Break { flat: Box<str> },
}

impl Wire for PortableApiSignatureElementV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Token { role, text, reference } => {
                out.write_u8(0);
                role.write(out)?;
                text.write(out)?;
                reference.write(out)?;
            }
            Self::GroupStart { role } => {
                out.write_u8(1);
                role.write(out)?;
            }
            Self::GroupEnd => {
                out.write_u8(2);
            }
            Self::Break { flat } => {
                out.write_u8(3);
                flat.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Token {
                role: PortableApiTokenRoleV1::read(input)?,
                text: Box::<str>::read(input)?,
                reference: Option::<u32>::read(input)?,
            }),
            1 => Ok(Self::GroupStart {
                role: PortableApiGroupRoleV1::read(input)?,
            }),
            2 => Ok(Self::GroupEnd),
            3 => Ok(Self::Break {
                flat: Box::<str>::read(input)?,
            }),
            other => Err(ValidationError::ReferentialIntegrity(format!("unknown signature element tag {other}")).into()),
        })
    }
}

/// Shape of a signature indicating its semantic category.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum PortableApiSignatureShapeV1 {
    Declaration = 0,
    Callable = 1,
    Storage = 2,
    Component = 3,
    Variant = 4,
    Constraint = 5,
}

impl Wire for PortableApiSignatureShapeV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Declaration),
            1 => Ok(Self::Callable),
            2 => Ok(Self::Storage),
            3 => Ok(Self::Component),
            4 => Ok(Self::Variant),
            5 => Ok(Self::Constraint),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown signature shape tag {tag}")).into()),
        }
    }
}

/// Full rendered semantic signature of a declaration, callable, storage, or constraint.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiSignature {
    /// Page-unique or member-unique signature id.
    pub id: Box<str>,
    /// Structural category of the signature.
    pub shape: PortableApiSignatureShapeV1,
    /// Flat stream of tokens, groups, and break opportunities.
    pub elements: Box<[PortableApiSignatureElementV1]>,
}

impl Wire for PortableApiSignature {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.id.write(out)?;
        self.shape.write(out)?;
        self.elements.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                id: Box::<str>::read(input)?,
                shape: PortableApiSignatureShapeV1::read(input)?,
                elements: Box::<[PortableApiSignatureElementV1]>::read(input)?,
            })
        })
    }
}

/// Semantic relationship kind between API symbols and entities.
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
    MetaclassOf = 7,
    InstanceOf = 8,
    Subtypes = 9,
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
            7 => Ok(Self::MetaclassOf),
            8 => Ok(Self::InstanceOf),
            9 => Ok(Self::Subtypes),
            tag => Err(ValidationError::ReferentialIntegrity(format!("unknown relationship kind tag {tag}")).into()),
        }
    }
}

/// An explicit relationship edge between two typed entity targets.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiRelationship {
    /// Source target.
    pub source: PortableApiTargetV1,
    /// Destination target.
    pub target: PortableApiTargetV1,
    /// Semantic edge kind.
    pub kind: PortableApiRelationshipKind,
}

impl Wire for PortableApiRelationship {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.source.write(out)?;
        self.target.write(out)?;
        self.kind.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                source: PortableApiTargetV1::read(input)?,
                target: PortableApiTargetV1::read(input)?,
                kind: PortableApiRelationshipKind::read(input)?,
            })
        })
    }
}

/// A member item attached to an enclosing symbol.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiMember {
    /// Typed semantic identity.
    pub id: PortableApiTargetV1,
    /// Page-unique anchor string.
    pub anchor: Box<str>,
    /// Display name of the member.
    pub name: Box<str>,
    /// Member kind.
    pub kind: PortableApiMemberKindV1,
    /// Dispatch side for callables and stored fields.
    pub dispatch_side: Option<PortableDocMemberSideV1>,
    /// Mutability for stored fields and data components.
    pub mutability: Option<PortableApiMutabilityV1>,
    /// Parent target (e.g. Variant for VariantField).
    pub parent: Option<PortableApiTargetV1>,
    /// Reference to a signature in the section's signatures table.
    pub signature_id: Option<Box<str>>,
    /// Provenance basis of the displayed type.
    pub type_provenance: Option<PortableApiTypeProvenanceV1>,
    /// Deprecation note if deprecated.
    pub deprecated: Option<Box<str>>,
    /// Abstract, final, native, primitive flags.
    pub flags: PortableApiMemberFlagsV1,
    /// First paragraph summary.
    pub summary: Option<Box<str>>,
    /// Detailed markdown documentation body.
    pub body_markdown: Option<Box<str>>,
}

impl Wire for PortableApiMember {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.id.write(out)?;
        self.anchor.write(out)?;
        self.name.write(out)?;
        self.kind.write(out)?;
        self.dispatch_side.write(out)?;
        self.mutability.write(out)?;
        self.parent.write(out)?;
        self.signature_id.write(out)?;
        self.type_provenance.write(out)?;
        self.deprecated.write(out)?;
        self.flags.write(out)?;
        self.summary.write(out)?;
        self.body_markdown.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                id: PortableApiTargetV1::read(input)?,
                anchor: Box::<str>::read(input)?,
                name: Box::<str>::read(input)?,
                kind: PortableApiMemberKindV1::read(input)?,
                dispatch_side: Option::<PortableDocMemberSideV1>::read(input)?,
                mutability: Option::<PortableApiMutabilityV1>::read(input)?,
                parent: Option::<PortableApiTargetV1>::read(input)?,
                signature_id: Option::<Box<str>>::read(input)?,
                type_provenance: Option::<PortableApiTypeProvenanceV1>::read(input)?,
                deprecated: Option::<Box<str>>::read(input)?,
                flags: PortableApiMemberFlagsV1::read(input)?,
                summary: Option::<Box<str>>::read(input)?,
                body_markdown: Option::<Box<str>>::read(input)?,
            })
        })
    }
}

/// Complete compiler-derived API symbol.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortableApiSymbol {
    /// Dotted stable symbol ID.
    pub id: Box<str>,
    /// Dotted module path components.
    pub module: Box<[Box<str>]>,
    /// Local name of the declaration.
    pub name: Box<str>,
    /// Top-level declaration kind.
    pub kind: PortableApiSymbolKind,
    /// Structural declaration shape.
    pub shape: PortableApiDeclarationShapeV1,
    /// Visibility level.
    pub visibility: PortableApiVisibility,
    /// Whether user documentation is attached.
    pub documented: bool,
    /// Reference to a signature in the section's signatures table.
    pub signature_id: Option<Box<str>>,
    /// First paragraph summary.
    pub summary: Option<Box<str>>,
    /// Detailed markdown documentation body.
    pub body_markdown: Option<Box<str>>,
    /// Enclosed members.
    pub members: Box<[PortableApiMember]>,
}

impl Wire for PortableApiSymbol {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.id.write(out)?;
        self.module.write(out)?;
        self.name.write(out)?;
        self.kind.write(out)?;
        self.shape.write(out)?;
        self.visibility.write(out)?;
        out.write_u8(if self.documented { 1 } else { 0 });
        self.signature_id.write(out)?;
        self.summary.write(out)?;
        self.body_markdown.write(out)?;
        self.members.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let id = Box::<str>::read(input)?;
            let module = Box::<[Box<str>]>::read(input)?;
            let name = Box::<str>::read(input)?;
            let kind = PortableApiSymbolKind::read(input)?;
            let shape = PortableApiDeclarationShapeV1::read(input)?;
            let visibility = PortableApiVisibility::read(input)?;
            let documented = input.reader.read_u8()? != 0;
            let signature_id = Option::<Box<str>>::read(input)?;
            let summary = Option::<Box<str>>::read(input)?;
            let body_markdown = Option::<Box<str>>::read(input)?;
            let members = Box::<[PortableApiMember]>::read(input)?;
            Ok(Self {
                id,
                module,
                name,
                kind,
                shape,
                visibility,
                documented,
                signature_id,
                summary,
                body_markdown,
                members,
            })
        })
    }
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
    /// Deduplicated reference table sorted by target (DS-I10).
    pub references: Vec<PortableApiReferenceV1>,
    /// Complete API surface symbols.
    pub symbols: Vec<PortableApiSymbol>,
    /// Structured semantic signatures.
    pub signatures: Vec<PortableApiSignature>,
    /// Relationship edges between entities.
    pub relationships: Vec<PortableApiRelationship>,
    /// Records, canonically ordered by owner when encoded.
    pub records: Vec<PortableDocumentationRecordV1>,
}

impl PresentationSectionV1 {
    /// Creates a section with documentation records only.
    pub fn new(retention: DocumentationRetentionV1, coverage: DocumentationCoverageV1, records: Vec<PortableDocumentationRecordV1>) -> Self {
        Self {
            schema_version: PRESENTATION_SCHEMA_V1,
            retention,
            coverage,
            references: Vec::new(),
            symbols: Vec::new(),
            signatures: Vec::new(),
            relationships: Vec::new(),
            records,
        }
    }

    /// Creates a complete presentation section with API surface inventory, signatures, relationships, and references.
    pub fn with_api_surface(
        retention: DocumentationRetentionV1,
        coverage: DocumentationCoverageV1,
        references: Vec<PortableApiReferenceV1>,
        symbols: Vec<PortableApiSymbol>,
        signatures: Vec<PortableApiSignature>,
        relationships: Vec<PortableApiRelationship>,
        records: Vec<PortableDocumentationRecordV1>,
    ) -> Self {
        Self {
            schema_version: PRESENTATION_SCHEMA_V1,
            retention,
            coverage,
            references,
            symbols,
            signatures,
            relationships,
            records,
        }
    }

    /// Encodes the section with references, relationships, and records sorted canonically (`DS-I10`, `TLD-I1`).
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut out = BinaryWriter::new();
        out.write_u32(PRESENTATION_SCHEMA_V1);
        out.write_u8(self.retention as u8);
        out.write_u32(self.coverage.documented_symbols);
        out.write_u32(self.coverage.total_symbols);

        // Sort references canonically by target and deduplicate (DS-I10, AT-DET-3)
        let mut references = self.references.clone();
        references.sort_by(|a, b| a.target.cmp(&b.target));
        references.dedup_by(|a, b| a.target == b.target);

        out.write_u32(u32::try_from(references.len()).map_err(|_| ValidationError::ReferentialIntegrity("references count overflow".into()))?);
        for reference in &references {
            reference.write(&mut out)?;
        }

        // Symbols and signatures are keyed by id; member order inside a symbol is presentation
        // order and the reference table's order is fixed by the indices its users carry, so both
        // stay as the producer built them.
        let mut symbols: Vec<&PortableApiSymbol> = self.symbols.iter().collect();
        symbols.sort_by(|a, b| a.id.cmp(&b.id));
        out.write_u32(u32::try_from(symbols.len()).map_err(|_| ValidationError::ReferentialIntegrity("symbols count overflow".into()))?);
        for symbol in symbols {
            symbol.write(&mut out)?;
        }

        let mut signatures: Vec<&PortableApiSignature> = self.signatures.iter().collect();
        signatures.sort_by(|a, b| a.id.cmp(&b.id));
        out.write_u32(u32::try_from(signatures.len()).map_err(|_| ValidationError::ReferentialIntegrity("signatures count overflow".into()))?);
        for signature in signatures {
            signature.write(&mut out)?;
        }

        // Sort relationships canonically by (source, target, kind) and deduplicate
        let mut relationships = self.relationships.clone();
        relationships.sort_by(|a, b| a.source.cmp(&b.source).then_with(|| a.target.cmp(&b.target)).then_with(|| a.kind.cmp(&b.kind)));
        relationships.dedup();

        out.write_u32(u32::try_from(relationships.len()).map_err(|_| ValidationError::ReferentialIntegrity("relationships count overflow".into()))?);
        for rel in &relationships {
            rel.write(&mut out)?;
        }

        // Sort records canonically by owner for bitwise reproducible artifacts (TLD-I1).
        let mut records = self.records.clone();
        records.sort_by(|a, b| a.owner.cmp(&b.owner));

        out.write_u32(records.len() as u32);
        for record in &records {
            record.write(&mut out)?;
        }

        Ok(out.into_vec())
    }

    /// Decodes a section, enforcing referential validation (W4), budgets, and limits (W3).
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

        let reference_count = input.reader.read_u32()? as usize;
        if reference_count > limits.max_presentation_references {
            return Err(ValidationError::ReferentialIntegrity(format!(
                "reference count {reference_count} exceeds limit {}",
                limits.max_presentation_references
            ))
            .into());
        }
        let mut references = Vec::with_capacity(reference_count);
        for _ in 0..reference_count {
            references.push(PortableApiReferenceV1::read(&mut input)?);
        }

        let symbol_count = input.reader.read_u32()? as usize;
        let mut symbols = Vec::with_capacity(symbol_count);
        for _ in 0..symbol_count {
            symbols.push(PortableApiSymbol::read(&mut input)?);
        }

        let signature_count = input.reader.read_u32()? as usize;
        let mut signatures = Vec::with_capacity(signature_count);
        for _ in 0..signature_count {
            signatures.push(PortableApiSignature::read(&mut input)?);
        }

        let relationship_count = input.reader.read_u32()? as usize;
        if relationship_count > limits.max_presentation_relationships {
            return Err(ValidationError::ReferentialIntegrity(format!(
                "relationship count {relationship_count} exceeds limit {}",
                limits.max_presentation_relationships
            ))
            .into());
        }
        let mut relationships = Vec::with_capacity(relationship_count);
        for _ in 0..relationship_count {
            relationships.push(PortableApiRelationship::read(&mut input)?);
        }

        let record_count = input.reader.read_u32()? as usize;
        if record_count > limits.max_documentation_records {
            return Err(
                ValidationError::ReferentialIntegrity(format!("record count {record_count} exceeds limit {}", limits.max_documentation_records)).into(),
            );
        }

        let mut records = Vec::with_capacity(record_count);
        for _ in 0..record_count {
            records.push(PortableDocumentationRecordV1::read(&mut input)?);
        }

        if input.reader.remaining() != 0 {
            return Err(ValidationError::ReferentialIntegrity("trailing unread bytes in presentation section".into()).into());
        }

        // Referential validation rules (W4 / AT-PRES-4):

        // 1. Signature index set & group well-formedness
        let mut signature_id_set = HashSet::new();
        for sig in &signatures {
            if !signature_id_set.insert(&sig.id) {
                return Err(ValidationError::ReferentialIntegrity(format!("duplicate signature id {}", sig.id)).into());
            }

            if sig.elements.len() > limits.max_elements_per_signature {
                return Err(ValidationError::ReferentialIntegrity(format!(
                    "signature {} element count {} exceeds limit {}",
                    sig.id,
                    sig.elements.len(),
                    limits.max_elements_per_signature
                ))
                .into());
            }

            let mut group_depth = 0usize;
            for el in sig.elements.iter() {
                match el {
                    PortableApiSignatureElementV1::GroupStart { .. } => {
                        group_depth += 1;
                        if group_depth > limits.max_signature_group_depth {
                            return Err(ValidationError::ReferentialIntegrity(format!(
                                "signature {} exceeds max group depth {}",
                                sig.id, limits.max_signature_group_depth
                            ))
                            .into());
                        }
                    }
                    PortableApiSignatureElementV1::GroupEnd => {
                        if group_depth == 0 {
                            return Err(ValidationError::ReferentialIntegrity(format!("unbalanced GroupEnd in signature {}", sig.id)).into());
                        }
                        group_depth -= 1;
                    }
                    PortableApiSignatureElementV1::Break { .. } => {
                        if group_depth == 0 {
                            return Err(ValidationError::ReferentialIntegrity(format!("Break element outside active group in signature {}", sig.id)).into());
                        }
                    }
                    PortableApiSignatureElementV1::Token { reference, .. } => {
                        if let Some(ref_idx) = reference {
                            if *ref_idx as usize >= references.len() {
                                return Err(ValidationError::ReferentialIntegrity(format!(
                                    "signature {} reference index {} out of range (max {})",
                                    sig.id,
                                    ref_idx,
                                    references.len()
                                ))
                                .into());
                            }
                        }
                    }
                }
            }
            if group_depth != 0 {
                return Err(ValidationError::ReferentialIntegrity(format!("unbalanced GroupStart in signature {} (open depth: {group_depth})", sig.id)).into());
            }
        }

        // 2. Defined targets set & unique definitions
        let mut defined_targets = HashSet::new();
        let mut defined_symbol_ids = HashSet::new();

        // 3. Symbols & Members validation
        for sym in &symbols {
            if !defined_symbol_ids.insert(&sym.id) {
                return Err(ValidationError::ReferentialIntegrity(format!("duplicate target definition for symbol {}", sym.id)).into());
            }

            if let Some(sig_id) = &sym.signature_id {
                if !signature_id_set.contains(sig_id) {
                    return Err(ValidationError::ReferentialIntegrity(format!("symbol {} references nonexistent signature {}", sym.id, sig_id)).into());
                }
            }

            // Kind and Shape consistency (W4.7)
            match (sym.kind, &sym.shape) {
                (PortableApiSymbolKind::Class, PortableApiDeclarationShapeV1::Class { .. }) => {}
                (PortableApiSymbolKind::Metaclass, PortableApiDeclarationShapeV1::Metaclass { .. }) => {}
                (PortableApiSymbolKind::Trait, PortableApiDeclarationShapeV1::Trait { .. }) => {}
                (PortableApiSymbolKind::Data, PortableApiDeclarationShapeV1::DataProduct | PortableApiDeclarationShapeV1::DataSum) => {}
                (PortableApiSymbolKind::TypeAlias, PortableApiDeclarationShapeV1::TypeAlias) => {}
                (PortableApiSymbolKind::Function, PortableApiDeclarationShapeV1::Function) => {}
                (PortableApiSymbolKind::Constant, PortableApiDeclarationShapeV1::Constant) => {}
                (PortableApiSymbolKind::Module, PortableApiDeclarationShapeV1::Module) => {}
                (k, s) => {
                    return Err(ValidationError::ReferentialIntegrity(format!("symbol {} has conflicting kind {:?} and shape {:?}", sym.id, k, s)).into());
                }
            }

            // Shape reference bounds and root superclass origin (W4.1, W4.6)
            match &sym.shape {
                PortableApiDeclarationShapeV1::Class {
                    effective_superclass,
                    superclass_origin,
                    metaclass,
                } => {
                    if *superclass_origin == PortableApiSuperclassOriginV1::Root {
                        if effective_superclass.is_some() {
                            return Err(ValidationError::ReferentialIntegrity(format!("root class {} must not have an effective superclass", sym.id)).into());
                        }
                    } else if effective_superclass.is_none() {
                        return Err(ValidationError::ReferentialIntegrity(format!("non-root class {} must have an effective superclass", sym.id)).into());
                    }

                    if let Some(sc_idx) = effective_superclass {
                        if *sc_idx as usize >= references.len() {
                            return Err(
                                ValidationError::ReferentialIntegrity(format!("class {} superclass reference index {} out of range", sym.id, sc_idx)).into(),
                            );
                        }
                    }

                    if *metaclass as usize >= references.len() {
                        return Err(
                            ValidationError::ReferentialIntegrity(format!("class {} metaclass reference index {} out of range", sym.id, metaclass)).into(),
                        );
                    }
                }
                PortableApiDeclarationShapeV1::Metaclass {
                    instance_class,
                    effective_superclass,
                } => {
                    if *instance_class as usize >= references.len() {
                        return Err(ValidationError::ReferentialIntegrity(format!(
                            "metaclass {} instance_class reference index {} out of range",
                            sym.id, instance_class
                        ))
                        .into());
                    }
                    if *effective_superclass as usize >= references.len() {
                        return Err(ValidationError::ReferentialIntegrity(format!(
                            "metaclass {} effective_superclass reference index {} out of range",
                            sym.id, effective_superclass
                        ))
                        .into());
                    }
                }
                PortableApiDeclarationShapeV1::Trait { refines } => {
                    for r_idx in refines.iter() {
                        if *r_idx as usize >= references.len() {
                            return Err(ValidationError::ReferentialIntegrity(format!(
                                "trait {} refined trait reference index {} out of range",
                                sym.id, r_idx
                            ))
                            .into());
                        }
                    }
                }
                _ => {}
            }

            // Member anchors unique per symbol (W4.4) and member target unique (W4.2)
            let mut member_anchors = HashSet::new();
            for member in sym.members.iter() {
                if !member_anchors.insert(&member.anchor) {
                    return Err(ValidationError::ReferentialIntegrity(format!("symbol {} contains duplicate member anchor {}", sym.id, member.anchor)).into());
                }

                if !defined_targets.insert(&member.id) {
                    return Err(
                        ValidationError::ReferentialIntegrity(format!("duplicate target definition for member {:?} in symbol {}", member.id, sym.id)).into(),
                    );
                }

                if let Some(sig_id) = &member.signature_id {
                    if !signature_id_set.contains(sig_id) {
                        return Err(ValidationError::ReferentialIntegrity(format!(
                            "member {} in symbol {} references nonexistent signature {}",
                            member.name, sym.id, sig_id
                        ))
                        .into());
                    }
                }
            }
        }

        // 4. Target definitions in references table
        let mut reference_targets = HashSet::new();
        for r in &references {
            reference_targets.insert(&r.target);
        }

        // 5. Relationship endpoints: defined or in references table (W4.5)
        for rel in &relationships {
            let source_ok = defined_targets.contains(&rel.source) || reference_targets.contains(&rel.source);
            if !source_ok {
                return Err(ValidationError::ReferentialIntegrity(format!(
                    "relationship source target {:?} is neither defined nor in references table",
                    rel.source
                ))
                .into());
            }

            let target_ok = defined_targets.contains(&rel.target) || reference_targets.contains(&rel.target);
            if !target_ok {
                return Err(ValidationError::ReferentialIntegrity(format!(
                    "relationship destination target {:?} is neither defined nor in references table",
                    rel.target
                ))
                .into());
            }
        }

        Ok(Self {
            schema_version: schema,
            retention,
            coverage,
            references,
            symbols,
            signatures,
            relationships,
            records,
        })
    }

    /// Adds every project referenced by a record owner, reference target, or relationship endpoint into `out` (W5).
    pub fn collect_external_projects(&self, out: &mut BTreeSet<StableProjectRef>) {
        for reference in &self.references {
            reference.target.collect_project_refs(out);
        }
        for relationship in &self.relationships {
            relationship.source.collect_project_refs(out);
            relationship.target.collect_project_refs(out);
        }
        for record in &self.records {
            record.owner.collect_project_refs(out);
        }
    }
}
