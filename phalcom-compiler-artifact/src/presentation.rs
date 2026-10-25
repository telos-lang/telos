//! Bounded `PRESENTATION` section definition and codec (`DOCS003.C4`).
//!
//! Presentation sections carry portable documentation images keyed by canonical
//! stable identities (`PortableDocumentationOwnerV1`). The section format is bitwise
//! deterministic: records are canonically ordered by owner on encode.

use std::collections::BTreeSet;

use crate::codec::{BinaryReader, BinaryWriter};
use crate::error::{ArtifactError, ValidationError};
use crate::limits::ValidationLimits;
use crate::module_world::{Decode, Wire};
use phalcom_type_meta::allocation::{AllocationBudget, AllocationError};
use phalcom_type_meta::generic::StableAssociatedTypeRequirementRef;
use phalcom_type_meta::identity::{
    StableCallableRef, StableDataComponentRef, StableDeclarationRef,
    StableFieldRef, StableModuleRef, StableProjectRef, StableStaticDomainDeclarationRef, StableTypeMemberRef,
    StableVariantFieldRef, StableVariantRef,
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
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

/// Canonical payload of the artifact's `PRESENTATION` section.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresentationSectionV1 {
    /// Schema version the section was decoded with.
    pub schema_version: u32,
    /// Retention level the artifact was built with.
    pub retention: DocumentationRetentionV1,
    /// Documentation coverage under that retention.
    pub coverage: DocumentationCoverageV1,
    /// Records, canonically ordered by owner when encoded.
    pub records: Vec<PortableDocumentationRecordV1>,
}

impl PresentationSectionV1 {
    /// Creates a section at the current schema version.
    pub fn new(retention: DocumentationRetentionV1, coverage: DocumentationCoverageV1, records: Vec<PortableDocumentationRecordV1>) -> Self {
        Self {
            schema_version: PRESENTATION_SCHEMA_V1,
            retention,
            coverage,
            records,
        }
    }

    /// Encodes the section with records sorted by owner (`TLD-I1`).
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut out = BinaryWriter::new();
        out.write_u32(PRESENTATION_SCHEMA_V1);
        out.write_u8(self.retention as u8);
        out.write_u32(self.coverage.documented_symbols);
        out.write_u32(self.coverage.total_symbols);

        // Sort records canonically by owner for bitwise reproducible artifacts (TLD-I1).
        let mut records = self.records.clone();
        records.sort_by(|a, b| a.owner.cmp(&b.owner));

        out.write_u32(records.len() as u32);
        for record in &records {
            record.write(&mut out)?;
        }

        Ok(out.into_vec())
    }

    /// Decodes a section, enforcing the byte, record-count, and allocation limits.
    pub fn decode_with_allocation_budget(
        bytes: &[u8],
        limits: &ValidationLimits,
        allocations: &mut AllocationBudget,
    ) -> Result<Self, ArtifactError> {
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
            return Err(ValidationError::ReferentialIntegrity(format!(
                "unsupported presentation section schema {schema}"
            ))
            .into());
        }

        let retention = DocumentationRetentionV1::from_u8(input.reader.read_u8()?)?;
        let documented_symbols = input.reader.read_u32()?;
        let total_symbols = input.reader.read_u32()?;
        let coverage = DocumentationCoverageV1 {
            documented_symbols,
            total_symbols,
        };

        let record_count = input.reader.read_u32()? as usize;
        if record_count > limits.max_documentation_records {
            return Err(ValidationError::ReferentialIntegrity(format!(
                "record count {record_count} exceeds limit {}",
                limits.max_documentation_records
            ))
            .into());
        }

        let mut records = Vec::with_capacity(record_count);
        for _ in 0..record_count {
            records.push(PortableDocumentationRecordV1::read(&mut input)?);
        }

        if input.reader.remaining() != 0 {
            return Err(ValidationError::ReferentialIntegrity("trailing unread bytes in presentation section".into()).into());
        }

        Ok(Self {
            schema_version: schema,
            retention,
            coverage,
            records,
        })
    }

    /// Adds every project referenced by a record owner into `out`.
    pub fn collect_external_projects(&self, out: &mut BTreeSet<StableProjectRef>) {
        for record in &self.records {
            record.owner.collect_project_refs(out);
        }
    }
}
