//! Abstract syntax tree produced by [`crate::parser`].
//!
//! These node types are the parser's output and the compiler's input. Every
//! node carries a [`SourceRange`] so later phases can attach precise
//! diagnostics. Surface absence is modelled as the `Option` type rather than a
//! `nil` literal (ADR-0007): there is deliberately no `Expr::Nil` variant, and
//! `??`/`?.` are desugared to ordinary `Option` message sends by the parser
//! (see [`crate::parser`]).

pub use crate::token::{ImaginaryAxis, ImaginaryCoefficient};
pub use telos_common::modifier::{ImplementationKind, Visibility};
pub use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorError, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorSlot};

#[derive(Debug, Default)]
pub struct Module {
    pub program: Program,
    pub range: SourceRange,
}

#[derive(Debug, Default, Clone)]
pub struct Program {
    pub preamble: ModulePreamble,
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum Statement {
    Class(ClassDef),
    Data(AlgebraicDef),
    Trait(TraitDef),
    Protocol(ProtocolDef),
    Impl(ImplDef),
    TypeDefinition(TypeDefinitionDef),
    #[deprecated(note = "use Statement::TypeDefinition")]
    TypeAlias(TypeDefinitionDef),
    /// A module-level receiverless callable declaration.
    Function(FunctionDef),
    Let(LetBinding),
    Return(ReturnStatement),
    Expr {
        expr: Expr,
        range: SourceRange,
    },
    /// `for pattern [at index] in iter { body }` — the cursor loop (ADR-0035 §2,
    /// iteration.md §2). Lowered by the compiler to an inlined cursor `while`
    /// over the two-selector protocol `iterate(_)` / `iteratorValue(_)` —
    /// **never** to `coll.each { … }` (ADR-0035 §2), so a `for` body inside a
    /// fiber can `yield` freely. `for` is a statement consumed for effect; its
    /// value is unspecified (see the U-ITER specification §1.2).
    For(ForStatement),
    /// `break` — leave the innermost enclosing `for` loop (ADR-0035 §3,
    /// iteration.md §3). Resolved lexically against the compiler's
    /// loop-context stack; a `break` outside any loop is a compile error. It
    /// carries no operand and no label (unlabelled form only).
    Break {
        /// The source span of the `break` keyword, for the out-of-loop
        /// compile-error diagnostic.
        range: SourceRange,
    },
    /// `continue` — jump to the innermost enclosing loop's cursor-step, so the
    /// next `iterate(_)` runs (ADR-0035 §3, iteration.md §3). Resolved
    /// lexically like [`Statement::Break`]; a `continue` outside any loop is a
    /// compile error. Carries no operand and no label.
    Continue {
        /// The source span of the `continue` keyword, for the out-of-loop
        /// compile-error diagnostic.
        range: SourceRange,
    },
    /// `throw expr` — unwind the stack raising `expr`
    /// ([error-handling.md §1](../../../docs/spec/v0.2/error-handling.md),
    /// [ADR-0031](../../../docs/adr/accepted/0031-error-handling-surface-syntax.md) §1).
    Throw {
        /// The raised expression, evaluated then sent `raise()`.
        expr: Expr,
        /// The source span of the whole `throw` statement.
        range: SourceRange,
    },
    /// A trailing `;` terminating a block's final expression, discarding its
    /// value and completing the block with `Unit`.
    Semicolon { range: SourceRange },
    /// Local export declaration in the module body: `export Name, Other as Alias`.
    Export(ExportDecl),
}

impl Statement {
    /// Returns the source span of this whole statement.
    #[allow(deprecated)]
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Class(class) => class.range,
            Self::Data(data) => data.range,
            Self::Trait(trait_def) => trait_def.range,
            Self::Protocol(protocol_def) => protocol_def.range,
            Self::Impl(impl_def) => impl_def.range,
            Self::TypeDefinition(definition) | Self::TypeAlias(definition) => definition.range,
            Self::Function(function) => function.range(),
            Self::Let(binding) => binding.range,
            Self::Return(statement) => statement.range,
            Self::Expr { range, .. }
            | Self::Break { range }
            | Self::Continue { range }
            | Self::Throw { range, .. }
            | Self::Semicolon { range } => *range,
            Self::For(statement) => statement.range,
            Self::Export(export) => export.range,
        }
    }
}

// ── Logical Import / Export / Preamble AST ────────────────────────────────

/// Logical import path (e.g. `geometry.point` or `.point` or `..units`).
#[derive(Clone, Debug, PartialEq)]
pub struct ImportPath {
    pub root: ImportRoot,
    pub segments: Vec<PathSegment>,
    pub range: SourceRange,
}

impl std::fmt::Display for ImportPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.root {
            ImportRoot::Absolute(seg) => {
                f.write_str(&seg.name)?;
            }
            ImportRoot::Relative { dots, .. } => {
                for _ in 0..*dots {
                    f.write_str(".")?;
                }
            }
        }
        for (i, seg) in self.segments.iter().enumerate() {
            if i > 0 || matches!(self.root, ImportRoot::Absolute(_)) {
                f.write_str(".")?;
            }
            f.write_str(&seg.name)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImportRoot {
    Absolute(PathSegment),
    Relative { dots: u16, range: SourceRange },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathSegment {
    pub name: String,
    pub range: SourceRange,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModulePreamble {
    pub metadata: Vec<ModuleMetadataAttribute>,
    pub dependencies: Vec<DependencyDecl>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DependencyDecl {
    Import(ImportDecl),
    ReExport(ReExportDecl),
    Expose(ExposeDecl),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImportDecl {
    Module(ModuleImportDecl),
    Selective(SelectiveImportDecl),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModuleImportDecl {
    pub path: ImportPath,
    pub alias: Option<ImportAlias>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelectiveImportDecl {
    pub path: ImportPath,
    pub items: Vec<ImportItem>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportAlias {
    pub name: String,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportItem {
    pub name: String,
    pub name_range: SourceRange,
    pub selector: SelectorSpecSyntax,
    pub alias: Option<ImportAlias>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReExportDecl {
    pub path: ImportPath,
    pub items: Vec<ExportItem>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportDecl {
    pub items: Vec<ExportItem>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportAlias {
    pub name: String,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportItem {
    pub local_or_remote_name: String,
    pub name_range: SourceRange,
    pub selector: SelectorSpecSyntax,
    pub alias: Option<ExportAlias>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExposeDecl {
    pub child: PathSegment,
    pub range: SourceRange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModuleMetadataAttribute {
    pub name: String,
    pub arguments: Vec<MetadataLiteral>,
    /// Source-only construction syntax. Inert metadata never carries this
    /// field; operational consumers must explicitly admit the construction.
    pub construction: Option<ModuleHeaderConstruction>,
    pub range: SourceRange,
}

/// A restricted, unevaluated header construction. No policy authority follows
/// from the spelling of the path. None arguments denote getter access; Some
/// denotes an explicit call, including an empty argument list.
#[derive(Clone, Debug, PartialEq)]
pub struct ModuleHeaderConstruction {
    pub root: PathSegment,
    pub members: Vec<PathSegment>,
    pub arguments: Option<Vec<ModuleHeaderArgument>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ModuleHeaderArgument {
    Literal {
        value: MetadataLiteral,
        range: SourceRange,
    },
    /// Preserve the radix for typed numeric arguments (legacy inert metadata
    /// intentionally retains its historical representation).
    Integer {
        digits: String,
        radix: u32,
        range: SourceRange,
    },
    NumericSuffix {
        coefficient: ImaginaryCoefficient,
        coefficient_range: SourceRange,
        suffix: PathSegment,
        range: SourceRange,
    },
    Call {
        construction: Box<ModuleHeaderConstruction>,
        range: SourceRange,
    },
}

/// Inert literal value in a module/package header attribute.
#[derive(Clone, Debug, PartialEq)]
pub enum MetadataLiteral {
    Unit,
    Bool(bool),
    Int(String),
    Float(f64),
    String(String),
    Symbol(String),
    Tuple(Vec<MetadataLiteral>),
    Record(Vec<(String, MetadataLiteral)>),
}

// Note: `try { P } (on T e { … })* (catch e { … })? (ensure { … })?`
// (error-handling.md §2, ADR-0031 §3) has **no** dedicated `Statement`
// variant. The parser desugars it directly to nested [`Expr::MethodCall`]/
// [`Expr::Block`] sends at parse time — the exact shape [`Statement::Expr`]
// would hold for a hand-written `{ P }.on(T){e=>…}.ensure{…}` chain — mirroring
// how `if`/`while` desugar to sends in [`crate::parser`] (U5) rather than
// carrying their own AST node. See `Parser::parse_try`'s doc for the nested
// re-wrapping desugar.

#[derive(Debug, Clone)]
pub struct ClassDef {
    pub name: String,
    /// Source range of an inline top-level `export` modifier, if present.
    pub export_range: Option<SourceRange>,
    /// Generic parameter binders for this class (Spec 04).
    pub generic_parameters: Vec<GenericParameterSyntax>,
    /// The explicit superclass template named by an `is` clause, if any (Spec 04).
    ///
    /// `None` means no `is` clause was written, so the class implicitly
    /// inherits from `Object` (object-model.md §5.1). `Some(_)` carries the
    /// superclass type template and its span for compile-time resolution and
    /// diagnostics.
    pub superclass: Option<TypeAnnotation>,
    /// Optional primary constructor header (`class C [vis](...)`, D10–D15).
    pub primary_header: Option<ClassPrimaryHeaderSyntax>,
    /// Optional superclass constructor delegation (`is Parent(...)` /
    /// `is Parent.named(...)`, D12–D14) attached to a primary-header class.
    pub superclass_delegation: Option<SuperclassDelegationSyntax>,
    /// Whether an explicit `{ ... }` body was written. Always `true` when
    /// `primary_header` is `None`.
    pub has_body: bool,
    /// Compiler derivations requested by this declaration's trailing
    /// `deriving` clause, in source order (an unordered duplicate-free
    /// request set, ATTR-DERIVATION-SET; order carries no meaning).
    pub derivations: Vec<DerivationSyntax>,
    /// Exact source range of the contextual `deriving` keyword, if present.
    pub deriving_range: Option<SourceRange>,
    /// Generic `where` constraints attached to this class (Spec 04).
    pub where_clause: Option<WhereClauseSyntax>,
    /// Associated type-data declarations owned by this class.
    pub associated_type_data: Vec<AlgebraicDef>,
    pub members: Vec<ClassMember>,
    /// `@name(args…)` attributes attached directly to the class header
    /// (e.g. a future class-level decorator), distinct from
    /// [`invariants`](Self::invariants) — `@invariant` is a parse-time
    /// carve-out that is *never* collected here (see
    /// [`Attribute`]/DEC-ANNOT-B in `annotations-legality-grammar.md`).
    pub attributes: Vec<Attribute>,
    /// Standalone `@invariant(pred)` class-body predicates, in declaration
    /// order, paired with each predicate's own source span.
    ///
    /// Per DEC-ANNOT-B (`docs/spec/v0.2/experimental/annotations-contracts.md`,
    /// `docs/forge/units/U-ANNOT-CONTRACTS/plan.md` §3.1), `@invariant` is a
    /// one-off parse-time exception to the normal "attribute binds to the
    /// following member" rule: it stands alone in the class body with no
    /// following member to attach to, so the parser routes it here directly
    /// instead of into a [`ClassMember`]'s [`Attribute`] list. The compiler
    /// conjoins these in order into one synthesized `__check_invariant()`
    /// method, woven receiver-scoped per
    /// [ADR-0052](../../../docs/adr/accepted/0052-invariant-reentrancy-scope-and-layout-confined-decorator-state.md).
    pub invariants: Vec<(Expr, SourceRange)>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    /// Marks this native declaration as an irreducible runtime foundation.
    /// This is source classification metadata and does not install a primitive.
    pub is_primitive: bool,
    /// Marks this class as non-instantiable even when it has no unresolved
    /// abstract members.
    pub is_abstract: bool,
    /// Exact range of the class-level `abstract` modifier, if present.
    pub abstract_range: Option<SourceRange>,
    /// Marks this class as explicitly eligible to be used as a superclass.
    pub is_base: bool,
    /// Exact range of the class-level `base` modifier, if present.
    pub base_range: Option<SourceRange>,
    /// Restricts direct subclasses to the declaring module.
    pub is_sealed: bool,
    /// Exact range of the class-level `sealed` modifier, if present.
    pub sealed_range: Option<SourceRange>,
    pub range: SourceRange,
    /// The source span of just the class name identifier (e.g. the `Foo` in
    /// `class Foo is Bar { … }`), distinct from [`Self::range`]'s
    /// whole-declaration span. Lets a downstream consumer (e.g.
    /// `telos-lsp`'s `semanticTokens/full` pass) highlight the declared
    /// name itself with a `class`-token type without heuristically
    /// re-scanning `range` for the first matching identifier — a prior
    /// attempt at that heuristic was rejected as unsound (nothing guarantees
    /// the first occurrence of `name` inside `range` is the declaration
    /// token rather than an incidental earlier one).
    pub name_range: SourceRange,
}

impl ClassDef {
    /// Returns the static symbol reference of the superclass origin, if any.
    pub fn superclass_ref(&self) -> Option<&StaticSymbolRef> {
        self.superclass.as_ref().and_then(|sc| sc.origin_symbol_ref())
    }
}

/// Primary constructor header syntax on a class declaration (`[ctor_vis](...)`).
#[derive(Debug, Clone)]
pub struct ClassPrimaryHeaderSyntax {
    pub constructor_visibility: Visibility,
    pub constructor_visibility_range: Option<SourceRange>,
    pub entries: Vec<ClassHeaderEntrySyntax>,
    pub range: SourceRange,
}

/// One entry inside a class primary constructor header.
#[derive(Debug, Clone)]
pub enum ClassHeaderEntrySyntax {
    /// Stored property parameter (`[vis] [mut] [_] name [via _backing]: T [= default]`).
    StoredProperty {
        visibility: Visibility,
        is_mut: bool,
        is_positional: bool,
        name: String,
        name_range: SourceRange,
        via_backing: Option<(String, SourceRange)>,
        ty: TypeAnnotation,
        default: Option<Expr>,
        attributes: Vec<Attribute>,
        range: SourceRange,
    },
    /// Raw field parameter (`[mut] [_] _field: T [= default]`).
    RawField {
        is_mut: bool,
        is_positional: bool,
        name: String,
        name_range: SourceRange,
        ty: TypeAnnotation,
        default: Option<Expr>,
        attributes: Vec<Attribute>,
        range: SourceRange,
    },
    /// Non-stored constructor-only parameter (`let [_] name: T [= default]`).
    LetParam {
        is_positional: bool,
        name: String,
        name_range: SourceRange,
        ty: TypeAnnotation,
        default: Option<Expr>,
        attributes: Vec<Attribute>,
        range: SourceRange,
    },
    /// Product shape expansion (`*T`, `**T`, `***T`).
    ShapeExpansion {
        mode: ExpansionMode,
        source: TypeAnnotation,
        range: SourceRange,
    },
    /// Symmetric superclass primary-constructor forwarding (`*super`, `**super`, `***super`).
    SuperForward { mode: ExpansionMode, range: SourceRange },
}

/// Superclass delegation arguments on a primary-header class (`is Parent(...)`
/// or `is Parent.named(...)`).
#[derive(Debug, Clone)]
pub struct SuperclassDelegationSyntax {
    pub named_initializer: Option<(String, SourceRange)>,
    pub arguments: Vec<SuperclassDelegationArg>,
    pub range: SourceRange,
}

/// One entry inside a superclass delegation argument list.
#[derive(Debug, Clone)]
pub enum SuperclassDelegationArg {
    /// Ordinary call argument (positional or labeled).
    Argument(PackItem),
    /// Explicit default selection (`_`).
    ExplicitDefault(SourceRange),
    /// Symmetric superclass forwarding splice (`*super`, `**super`, `***super`).
    SuperForward { mode: ExpansionMode, range: SourceRange },
}

/// The syntax shape of an algebraic declaration, or an intrinsic declaration
/// whose representation is supplied by compiler authority.
#[derive(Debug, Clone)]
pub enum AlgebraicShapeSyntax {
    Product(ProductShapeSyntax),
    Sum(SumShapeSyntax),
    IntrinsicFacade(SourceRange),
}

impl AlgebraicShapeSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Product(product) => product.range(),
            Self::Sum(sum) => sum.range,
            Self::IntrinsicFacade(range) => *range,
        }
    }
}

/// Contribution to a data product shape: either a fixed component or an expansion.
#[derive(Debug, Clone, PartialEq)]
pub enum DataProductContributionSyntax {
    Component(DataComponentSyntax),
    Expansion(DataProductExpansionSyntax),
}

impl DataProductContributionSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Component(c) => c.range,
            Self::Expansion(e) => e.range,
        }
    }
}

/// A product shape expansion contribution (e.g. `*Ts`, `**Ls`, `***Es`, `**Fs`).
#[derive(Debug, Clone, PartialEq)]
pub struct DataProductExpansionSyntax {
    pub mode: ExpansionMode,
    pub operand: TypeAnnotation,
    pub range: SourceRange,
}

/// Product shape syntax: positional tuple or named record.
#[derive(Debug, Clone, PartialEq)]
pub enum ProductShapeSyntax {
    Tuple {
        constructor_visibility: Visibility,
        constructor_visibility_range: Option<SourceRange>,
        contributions: Vec<DataProductContributionSyntax>,
        range: SourceRange,
    },
    Record {
        constructor_visibility: Visibility,
        constructor_visibility_range: Option<SourceRange>,
        contributions: Vec<DataProductContributionSyntax>,
        range: SourceRange,
    },
}

impl ProductShapeSyntax {
    pub fn contributions(&self) -> &[DataProductContributionSyntax] {
        match self {
            Self::Tuple { contributions, .. } | Self::Record { contributions, .. } => contributions,
        }
    }

    pub fn components(&self) -> Vec<&DataComponentSyntax> {
        self.contributions()
            .iter()
            .filter_map(|c| match c {
                DataProductContributionSyntax::Component(comp) => Some(comp),
                _ => None,
            })
            .collect()
    }

    pub fn constructor_visibility(&self) -> Visibility {
        match self {
            Self::Tuple { constructor_visibility, .. } | Self::Record { constructor_visibility, .. } => *constructor_visibility,
        }
    }

    pub fn constructor_visibility_range(&self) -> Option<SourceRange> {
        match self {
            Self::Tuple {
                constructor_visibility_range, ..
            }
            | Self::Record {
                constructor_visibility_range, ..
            } => *constructor_visibility_range,
        }
    }

    pub fn range(&self) -> SourceRange {
        match self {
            Self::Tuple { range, .. } | Self::Record { range, .. } => *range,
        }
    }
}

/// Sum shape syntax containing declared cases.
#[derive(Debug, Clone)]
pub struct SumShapeSyntax {
    pub cases: Vec<AlgebraicCaseSyntax>,
    pub range: SourceRange,
}

/// The payload shape of an algebraic sum case.
#[derive(Debug, Clone)]
pub enum CasePayloadSyntax {
    /// Getter-shaped singleton case (e.g. `None` or `Ready`).
    Singleton,
    /// Positional/tuple constructor case (e.g. `Some(_ value: T)` or `Constructed()`).
    Tuple {
        parameters: Vec<ParameterDef>,
        explicit_empty: bool,
        range: SourceRange,
    },
    /// Record-shaped payload case (e.g. `Request { method: Method, path: String }`).
    Record { components: Vec<DataComponentSyntax>, range: SourceRange },
}

/// A declared case inside an algebraic sum.
#[derive(Debug, Clone)]
pub struct AlgebraicCaseSyntax {
    pub name: String,
    pub name_range: SourceRange,
    /// Generic parameters owned by this case constructor.
    pub generic_parameters: Vec<GenericParameterSyntax>,
    /// Generic `where` constraints attached to this case constructor.
    pub where_clause: Option<WhereClauseSyntax>,
    /// Case payload shape.
    pub payload: CasePayloadSyntax,
    /// GADT result specialization, if written.
    pub result_annotation: Option<TypeAnnotation>,
    /// Non-marker attributes preserved for later visibility/metadata semantics.
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

impl AlgebraicCaseSyntax {
    pub fn is_singleton(&self) -> bool {
        matches!(self.payload, CasePayloadSyntax::Singleton)
    }

    pub fn is_explicit_empty(&self) -> bool {
        matches!(self.payload, CasePayloadSyntax::Tuple { explicit_empty: true, .. })
    }

    pub fn tuple_parameters(&self) -> Option<&[ParameterDef]> {
        match &self.payload {
            CasePayloadSyntax::Tuple { parameters, .. } => Some(parameters),
            _ => None,
        }
    }

    pub fn record_components(&self) -> Option<&[DataComponentSyntax]> {
        match &self.payload {
            CasePayloadSyntax::Record { components, .. } => Some(components),
            _ => None,
        }
    }
}

/// A unified first-class algebraic declaration (`data`).
#[derive(Debug, Clone)]
pub struct AlgebraicDef {
    pub name: String,
    /// Source range of an inline top-level `export` modifier, if present.
    pub export_range: Option<SourceRange>,
    pub name_range: SourceRange,
    /// Whether this declaration explicitly opts into compile-time construction
    /// and component projection through the `const data` contract.
    pub is_const: bool,
    /// Exact source range of the `const` modifier, when present.
    pub const_range: Option<SourceRange>,
    /// Whether this is a bodiless `intrinsic type data` pack or row domain facade awaiting deletion by the classifier plan.
    pub domain_facade: bool,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    pub generic_parameters: Vec<GenericParameterSyntax>,
    /// Compiler derivations requested by this declaration's trailing
    /// `deriving` clause, in source order (an unordered duplicate-free
    /// request set, ATTR-DERIVATION-SET; order carries no meaning).
    pub derivations: Vec<DerivationSyntax>,
    /// Exact source range of the contextual `deriving` keyword, if present.
    pub deriving_range: Option<SourceRange>,
    pub where_clause: Option<WhereClauseSyntax>,
    pub shape: AlgebraicShapeSyntax,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

/// A derivation target written in a trailing `deriving` clause.
#[derive(Debug, Clone, PartialEq)]
pub struct DerivationSyntax {
    pub target: StaticSymbolRef,
    pub range: SourceRange,
}

impl AlgebraicDef {
    pub fn is_product(&self) -> bool {
        matches!(self.shape, AlgebraicShapeSyntax::Product(_))
    }

    pub fn is_sum(&self) -> bool {
        matches!(self.shape, AlgebraicShapeSyntax::Sum(_))
    }

    pub fn is_intrinsic_facade(&self) -> bool {
        matches!(&self.shape, AlgebraicShapeSyntax::IntrinsicFacade(_))
    }

    pub fn product_shape(&self) -> Option<&ProductShapeSyntax> {
        match &self.shape {
            AlgebraicShapeSyntax::Product(p) => Some(p),
            AlgebraicShapeSyntax::Sum(_) | AlgebraicShapeSyntax::IntrinsicFacade(_) => None,
        }
    }

    pub fn sum_shape(&self) -> Option<&SumShapeSyntax> {
        match &self.shape {
            AlgebraicShapeSyntax::Sum(s) => Some(s),
            AlgebraicShapeSyntax::Product(_) | AlgebraicShapeSyntax::IntrinsicFacade(_) => None,
        }
    }

    pub fn cases(&self) -> Option<&[AlgebraicCaseSyntax]> {
        self.sum_shape().map(|s| s.cases.as_slice())
    }

    pub fn contributions(&self) -> Option<&[DataProductContributionSyntax]> {
        self.product_shape().map(|p| p.contributions())
    }

    pub fn components(&self) -> Option<Vec<&DataComponentSyntax>> {
        self.product_shape().map(|p| p.components())
    }

    pub fn constructor_visibility(&self) -> Visibility {
        self.product_shape().map_or(Visibility::Public, |p| p.constructor_visibility())
    }

    pub fn constructor_visibility_range(&self) -> Option<SourceRange> {
        self.product_shape().and_then(|p| p.constructor_visibility_range())
    }
}

pub type DataDef = AlgebraicDef;
pub type EnumDef = AlgebraicDef;
pub type VariantDecl = AlgebraicCaseSyntax;
pub type VariantPayloadSyntax = CasePayloadSyntax;
pub type DataShapeSyntax = ProductShapeSyntax;

/// A behavior-only member definition (methods, getters, setters, index operators) (PDR-0035).
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum BehaviorMember {
    Method(MethodDef),
    Getter(GetterDef),
    Setter(SetterDef),
    Index(IndexMethodDef),
}

/// A trait member, including behavior and the declaration-only contract
/// categories introduced by LANG005.C5.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum TraitMember {
    /// A method, getter, setter, or index requirement/default.
    Behavior(BehaviorMember),
    /// A property-shaped behavioral requirement.
    Property(TraitPropertyRequirement),
    /// A trait-owned associated type declaration.
    AssociatedType(AssociatedTypeDeclaration),
}

impl TraitMember {
    /// Returns the behavior member when this is an ordinary callable member.
    pub fn behavior(&self) -> Option<&BehaviorMember> {
        match self {
            Self::Behavior(member) => Some(member),
            Self::Property(_) | Self::AssociatedType(_) => None,
        }
    }

    /// Returns the source span of this member.
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Behavior(member) => member.range(),
            Self::Property(property) => property.range,
            Self::AssociatedType(declaration) => declaration.range,
        }
    }

    /// Returns the source span of the member's declared name.
    pub fn name_range(&self) -> SourceRange {
        match self {
            Self::Behavior(member) => member.name_range(),
            Self::Property(property) => property.name_range,
            Self::AssociatedType(declaration) => declaration.name_range,
        }
    }
}

/// A trait property requirement. It is elaborated semantically into ordinary
/// getter/setter requirements and does not describe storage.
#[derive(Debug, Clone)]
pub struct TraitPropertyRequirement {
    pub name: String,
    pub name_range: SourceRange,
    pub annotation: TypeAnnotation,
    pub side: MemberSideSyntax,
    pub mutable: bool,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

/// A trait-owned associated type declaration.
#[derive(Debug, Clone)]
pub struct AssociatedTypeDeclaration {
    pub name: String,
    pub name_range: SourceRange,
    pub result_domain: Option<ClassifierSyntax>,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

/// A conformance or inherent implementation's associated type binding.
#[derive(Debug, Clone)]
pub struct AssociatedTypeBinding {
    pub name: String,
    pub name_range: SourceRange,
    pub value: TypeAnnotation,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

/// The accessor surface represented by a direct-field delegation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DelegatedAccessorKind {
    /// Generate a getter only.
    Getter,
    /// Generate a setter only.
    Setter,
    /// Generate both getter and setter accessors.
    ReadWrite,
}

/// A direct-field accessor delegation preserved in source form.
#[derive(Debug, Clone)]
pub struct DelegatedAccessorDef {
    pub name: String,
    pub name_range: SourceRange,
    pub kind: DelegatedAccessorKind,
    pub target_field: String,
    pub target_range: SourceRange,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

/// An implementation member, including behavior and C5 declaration forms.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum ImplMember {
    /// A method, getter, setter, or index implementation.
    Behavior(BehaviorMember),
    /// A direct-field accessor delegation.
    Delegation(DelegatedAccessorDef),
    /// A stored-property accessor over existing implementation storage.
    StoredProperty(StoredPropertyDef),
    /// An associated type binding.
    AssociatedTypeBinding(AssociatedTypeBinding),
    /// An owner-qualified type member declaration. The declaration identity
    /// remains owner plus selector and is published through AssociatedSurface.
    TypeMember(TypeMemberDef),
}

impl ImplMember {
    /// Returns the behavior member when this is an ordinary implementation.
    pub fn behavior(&self) -> Option<&BehaviorMember> {
        match self {
            Self::Behavior(member) => Some(member),
            Self::Delegation(_) | Self::StoredProperty(_) | Self::AssociatedTypeBinding(_) | Self::TypeMember(_) => None,
        }
    }

    /// Returns the source span of this member.
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Behavior(member) => member.range(),
            Self::Delegation(delegation) => delegation.range,
            Self::StoredProperty(property) => property.range,
            Self::AssociatedTypeBinding(binding) => binding.range,
            Self::TypeMember(member) => member.range,
        }
    }

    /// Returns the source span of the member's declared name.
    pub fn name_range(&self) -> SourceRange {
        match self {
            Self::Behavior(member) => member.name_range(),
            Self::Delegation(delegation) => delegation.name_range,
            Self::StoredProperty(property) => property.name_range,
            Self::AssociatedTypeBinding(binding) => binding.name_range,
            Self::TypeMember(member) => member.selector.range(),
        }
    }
}

impl BehaviorMember {
    pub fn attributes(&self) -> &[Attribute] {
        match self {
            BehaviorMember::Method(m) => &m.attributes,
            BehaviorMember::Getter(g) => &g.attributes,
            BehaviorMember::Setter(s) => &s.attributes,
            BehaviorMember::Index(i) => &i.attributes,
        }
    }

    pub fn attributes_mut(&mut self) -> &mut Vec<Attribute> {
        match self {
            BehaviorMember::Method(m) => &mut m.attributes,
            BehaviorMember::Getter(g) => &mut g.attributes,
            BehaviorMember::Setter(s) => &mut s.attributes,
            BehaviorMember::Index(i) => &mut i.attributes,
        }
    }

    pub fn range(&self) -> SourceRange {
        match self {
            BehaviorMember::Method(m) => m.range,
            BehaviorMember::Getter(g) => g.range,
            BehaviorMember::Setter(s) => s.range,
            BehaviorMember::Index(i) => i.range,
        }
    }

    pub fn name_range(&self) -> SourceRange {
        match self {
            BehaviorMember::Method(m) => m.name_range,
            BehaviorMember::Getter(g) => g.name_range,
            BehaviorMember::Setter(s) => s.name_range,
            BehaviorMember::Index(i) => i.name_range,
        }
    }

    pub fn visibility(&self) -> Visibility {
        match self {
            BehaviorMember::Method(m) => m.visibility,
            BehaviorMember::Getter(g) => g.visibility,
            BehaviorMember::Setter(s) => s.visibility,
            BehaviorMember::Index(i) => i.visibility,
        }
    }

    pub fn visibility_range(&self) -> Option<SourceRange> {
        match self {
            BehaviorMember::Method(m) => m.visibility_range,
            BehaviorMember::Getter(g) => g.visibility_range,
            BehaviorMember::Setter(s) => s.visibility_range,
            BehaviorMember::Index(i) => i.visibility_range,
        }
    }

    pub fn implementation(&self) -> ImplementationKind {
        match self {
            BehaviorMember::Method(m) => m.implementation,
            BehaviorMember::Getter(g) => g.implementation,
            BehaviorMember::Setter(s) => s.implementation,
            BehaviorMember::Index(i) => i.implementation,
        }
    }

    pub fn implementation_range(&self) -> Option<SourceRange> {
        match self {
            BehaviorMember::Method(m) => m.implementation_range,
            BehaviorMember::Getter(g) => g.implementation_range,
            BehaviorMember::Setter(s) => s.implementation_range,
            BehaviorMember::Index(i) => i.implementation_range,
        }
    }

    pub fn is_final(&self) -> bool {
        match self {
            BehaviorMember::Method(m) => m.is_final,
            BehaviorMember::Getter(g) => g.is_final,
            BehaviorMember::Setter(s) => s.is_final,
            BehaviorMember::Index(i) => i.is_final,
        }
    }

    pub fn final_range(&self) -> Option<SourceRange> {
        match self {
            BehaviorMember::Method(m) => m.final_range,
            BehaviorMember::Getter(g) => g.final_range,
            BehaviorMember::Setter(s) => s.final_range,
            BehaviorMember::Index(i) => i.final_range,
        }
    }

    pub fn is_intrinsic(&self) -> bool {
        match self {
            BehaviorMember::Method(m) => m.is_intrinsic,
            BehaviorMember::Getter(g) => g.is_intrinsic,
            BehaviorMember::Setter(s) => s.is_intrinsic,
            BehaviorMember::Index(i) => i.is_intrinsic,
        }
    }

    pub fn intrinsic_range(&self) -> Option<SourceRange> {
        match self {
            BehaviorMember::Method(m) => m.intrinsic_range,
            BehaviorMember::Getter(g) => g.intrinsic_range,
            BehaviorMember::Setter(s) => s.intrinsic_range,
            BehaviorMember::Index(i) => i.intrinsic_range,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            BehaviorMember::Method(m) => &m.name,
            BehaviorMember::Getter(g) => &g.name,
            BehaviorMember::Setter(s) => &s.name,
            BehaviorMember::Index(_) => "[]",
        }
    }

    pub fn generic_parameters(&self) -> &[GenericParameterSyntax] {
        match self {
            BehaviorMember::Method(m) => &m.generic_parameters,
            BehaviorMember::Getter(g) => &g.generic_parameters,
            BehaviorMember::Setter(s) => &s.generic_parameters,
            BehaviorMember::Index(i) => &i.generic_parameters,
        }
    }

    pub fn where_clause(&self) -> Option<&WhereClauseSyntax> {
        match self {
            BehaviorMember::Method(m) => m.where_clause.as_ref(),
            BehaviorMember::Getter(g) => g.where_clause.as_ref(),
            BehaviorMember::Setter(s) => s.where_clause.as_ref(),
            BehaviorMember::Index(i) => i.where_clause.as_ref(),
        }
    }

    pub fn body(&self) -> &MemberBody {
        match self {
            BehaviorMember::Method(m) => &m.body,
            BehaviorMember::Getter(g) => &g.body,
            BehaviorMember::Setter(s) => &s.body,
            BehaviorMember::Index(i) => &i.body,
        }
    }

    pub fn return_annotation(&self) -> Option<&TypeAnnotation> {
        match self {
            BehaviorMember::Method(m) => m.return_annotation.as_ref(),
            BehaviorMember::Getter(g) => g.return_annotation.as_ref(),
            BehaviorMember::Setter(s) => s.return_annotation.as_ref(),
            BehaviorMember::Index(i) => i.return_annotation.as_ref(),
        }
    }

    pub fn is_const(&self) -> bool {
        match self {
            BehaviorMember::Method(m) => m.is_const,
            BehaviorMember::Getter(g) => g.is_const,
            BehaviorMember::Setter(s) => s.is_const,
            BehaviorMember::Index(i) => i.is_const,
        }
    }

    pub fn const_range(&self) -> Option<SourceRange> {
        match self {
            BehaviorMember::Method(m) => m.const_range,
            BehaviorMember::Getter(g) => g.const_range,
            BehaviorMember::Setter(s) => s.const_range,
            BehaviorMember::Index(i) => i.const_range,
        }
    }
}

/// The semantic shape selected by the shared `impl` declaration syntax.
///
/// The parser preserves both type-like heads independently. Whether the
/// conformance-side annotation resolves to a trait is a semantic concern.
#[derive(Debug, Clone, PartialEq)]
pub enum ImplKind {
    /// An inherent implementation fragment (`impl Type { ... }`).
    Inherent,
    /// Explicit conformance declarations (`impl TraitRef + TraitRef for Target { ... }`).
    Conformance {
        /// The trait references as written on the left of `for`, in source order.
        trait_refs: Vec<TypeAnnotation>,
        /// The source span of the `for` keyword.
        for_range: SourceRange,
    },
}

/// An implementation fragment sharing syntax between inherent behavior and
/// explicit trait conformance (PDR-0035, LANG005.C4).
#[derive(Debug, Clone)]
pub struct ImplDef {
    pub generic_parameters: Vec<GenericParameterSyntax>,
    pub kind: ImplKind,
    pub target: TypeAnnotation,
    pub where_clause: Option<WhereClauseSyntax>,
    /// Associated type-data declarations contributed to the nominal target.
    pub associated_type_data: Vec<AlgebraicDef>,
    pub members: Vec<ImplMember>,
    pub range: SourceRange,
    pub target_range: SourceRange,
}

/// A first-class behavioral contract declaration.
///
/// Traits own no storage, superclass, variants, or runtime class identity.
/// Their members reuse the shared behavior grammar; declaration-only bodies
/// are retained for abstract requirements and block bodies for later default
/// implementation analysis.
#[derive(Debug, Clone)]
pub struct TraitDef {
    pub name: String,
    /// Source range of an inline top-level `export` modifier, if present.
    pub export_range: Option<SourceRange>,
    pub name_range: SourceRange,
    pub generic_parameters: Vec<GenericParameterSyntax>,
    pub supertraits: Vec<TraitRequirementSyntax>,
    pub where_clause: Option<WhereClauseSyntax>,
    pub members: Vec<TraitMember>,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

/// Tail openness of a structural protocol declaration or anonymous protocol type.
#[derive(Debug, Clone, PartialEq)]
pub enum ProtocolTail {
    /// No tail marker: closed selector row (`protocol P { member -> T }`).
    Closed,
    /// Terminal `...`: anonymous open selector-row tail (`protocol P { member -> T; ... }`).
    Open(SourceRange),
    /// Terminal `**R`: captured/open selector-row tail (`protocol P { member -> T; **R }`).
    Variable { ty: Box<TypeAnnotation>, range: SourceRange },
}

impl ProtocolTail {
    /// Returns the captured/projected tail type annotation when this tail is [`ProtocolTail::Variable`].
    pub fn annotation(&self) -> Option<&TypeAnnotation> {
        match self {
            Self::Closed | Self::Open(_) => None,
            Self::Variable { ty, .. } => Some(ty),
        }
    }
}

/// Structural behavioral protocol declaration (`protocol Name { ... }`).
#[derive(Debug, Clone)]
pub struct ProtocolDef {
    pub name: String,
    /// Source range of an inline top-level `export` modifier, if present.
    pub export_range: Option<SourceRange>,
    pub name_range: SourceRange,
    pub generic_parameters: Vec<GenericParameterSyntax>,
    /// Extended protocols listed after `is` (flattened/intersected into the protocol row).
    pub super_protocols: Vec<TypeAnnotation>,
    pub where_clause: Option<WhereClauseSyntax>,
    pub members: Vec<ProtocolMember>,
    pub tail: ProtocolTail,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

impl ProtocolDef {
    /// Converts this named protocol declaration into an equivalent transparent
    /// structural type alias definition whose RHS is a [`TypeAnnotationExpr::Protocol`].
    pub fn to_type_alias_def(&self) -> TypeAliasDef {
        let parameters = self
            .generic_parameters
            .iter()
            .map(|param| StaticParameterSyntax {
                mode: param.mode,
                mode_range: param.mode_range,
                variance: param.variance,
                name: param.name.clone(),
                name_range: param.name_range,
                domain: param.kind.clone(),
                bounds: param.bounds.clone(),
                range: param.range,
            })
            .collect();
        let body_annotation = TypeAnnotation {
            expr: TypeAnnotationExpr::Protocol {
                super_protocols: self.super_protocols.clone(),
                members: self.members.clone(),
                tail: self.tail.clone(),
                range: self.range,
            },
            range: self.range,
        };
        TypeAliasDef {
            name: self.name.clone(),
            export_range: self.export_range,
            name_range: self.name_range,
            parameters,
            result_domain: None,
            where_clause: self.where_clause.clone(),
            body: StaticDefinitionBody::Expression(Box::new(Expr::TypeForm(Box::new(body_annotation)))),
            implementation: ImplementationKind::Telos,
            implementation_range: None,
            range: self.range,
        }
    }
}

/// One member signature inside a structural `protocol` declaration or type expression.
#[derive(Debug, Clone, PartialEq)]
pub struct ProtocolMember {
    pub optional: bool,
    pub optional_range: Option<SourceRange>,
    pub is_final: bool,
    pub final_range: Option<SourceRange>,
    pub kind: ProtocolMemberKind,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProtocolMemberKind {
    Getter {
        name: String,
        name_range: SourceRange,
        return_annotation: Option<TypeAnnotation>,
    },
    Setter {
        name: String,
        name_range: SourceRange,
        param: ParameterDef,
        return_annotation: Option<TypeAnnotation>,
    },
    Property {
        name: String,
        name_range: SourceRange,
        annotation: TypeAnnotation,
        mutable: bool,
    },
    Method {
        name: String,
        name_range: SourceRange,
        generic_parameters: Vec<GenericParameterSyntax>,
        params: Vec<ParameterDef>,
        return_annotation: Option<TypeAnnotation>,
        where_clause: Option<WhereClauseSyntax>,
    },
    IndexGet {
        name_range: SourceRange,
        generic_parameters: Vec<GenericParameterSyntax>,
        params: Vec<ParameterDef>,
        return_annotation: Option<TypeAnnotation>,
        where_clause: Option<WhereClauseSyntax>,
    },
    IndexSet {
        name_range: SourceRange,
        generic_parameters: Vec<GenericParameterSyntax>,
        params: Vec<ParameterDef>,
        value: ParameterDef,
        return_annotation: Option<TypeAnnotation>,
        where_clause: Option<WhereClauseSyntax>,
    },
}

/// One declared component of a data product or record case payload.
#[derive(Debug, Clone)]
pub struct DataComponentSyntax {
    /// The component's local binding name.
    pub local_name: String,
    /// The external constructor/pattern label, or `None` for a positional (`_`) component.
    pub external_label: Option<String>,
    /// The component's declared type.
    pub annotation: TypeAnnotation,
    /// Source span of the component's local name.
    pub name_range: SourceRange,
    /// Source span of the whole component, excluding its attribute prefix.
    pub range: SourceRange,
    /// The `attribute*` prefix written before this component, in source order.
    ///
    /// Both tuple-shaped (`data packet(@bits(3) flags: Int)`) and
    /// record-shaped (`data user { @jsonName("user_id") id: UserId }`) product
    /// components retain their attributes here
    /// (`docs/spec/next/attributes/syntax-and-migration.md` §2). Record case
    /// payload components carry no attribute grammar and are always empty.
    pub attributes: Vec<Attribute>,
}

impl PartialEq for DataComponentSyntax {
    /// Compares component shape and spans; attributes compare by name, kind,
    /// argument count and span, since attribute argument expressions carry no
    /// structural equality.
    fn eq(&self, other: &Self) -> bool {
        self.local_name == other.local_name
            && self.external_label == other.external_label
            && self.annotation == other.annotation
            && self.name_range == other.name_range
            && self.range == other.range
            && self.attributes.len() == other.attributes.len()
            && self.attributes.iter().zip(&other.attributes).all(|(left, right)| {
                left.kind == right.kind && left.name == right.name && left.arguments.len() == right.arguments.len() && left.range == right.range
            })
    }
}

/// A `@name(args…)` attribute attached to a class or class member.
///
/// Attributes bind to the *following* class member by default (the parser's
/// newline-tolerant attribute-collection loop, `crate::parser`'s
/// `parse_class_body`); the sole exception is a
/// standalone `@invariant(...)`, which is diverted at parse time into
/// [`ClassDef::invariants`] instead of ever becoming an `Attribute` here (see
/// that field's doc and DEC-ANNOT-B). The compiler resolves `name` against a
/// registry of [`AttributeExpander`](../../../telos-core/src/compiler/attributes.rs)
/// implementations (`docs/spec/v0.2/experimental/annotations-core.md`,
/// `annotations-legality-grammar.md`) that desugar it into ordinary AST before
/// the rest of compilation runs.
/// Builtin attribute variants recognized by the compiler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinAttr {
    Get,
    Set,
    Data,
    Invariant,
    Requires,
    Ensures,
    On,
    Ignore,
    Total,
}

impl BuiltinAttr {
    pub const ALL: &'static [BuiltinAttr] = &[
        BuiltinAttr::Get,
        BuiltinAttr::Set,
        BuiltinAttr::Data,
        BuiltinAttr::Invariant,
        BuiltinAttr::Requires,
        BuiltinAttr::Ensures,
        BuiltinAttr::On,
        BuiltinAttr::Ignore,
        BuiltinAttr::Total,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            BuiltinAttr::Get => "get",
            BuiltinAttr::Set => "set",
            BuiltinAttr::Data => "data",
            BuiltinAttr::Invariant => "invariant",
            BuiltinAttr::Requires => "requires",
            BuiltinAttr::Ensures => "ensures",
            BuiltinAttr::On => "On",
            BuiltinAttr::Ignore => "ignore",
            BuiltinAttr::Total => "total",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "get" => Some(BuiltinAttr::Get),
            "set" => Some(BuiltinAttr::Set),
            "data" => Some(BuiltinAttr::Data),
            "invariant" => Some(BuiltinAttr::Invariant),
            "requires" => Some(BuiltinAttr::Requires),
            "ensures" => Some(BuiltinAttr::Ensures),
            "On" => Some(BuiltinAttr::On),
            "ignore" => Some(BuiltinAttr::Ignore),
            "total" => Some(BuiltinAttr::Total),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttrKind {
    Builtin(BuiltinAttr),
    User(String),
    /// A user attribute constructed through ordinary member access or a
    /// terminal member call, not a dotted constructor name or variant.
    UserMember {
        name: String,
        root: PathSegment,
        members: Vec<PathSegment>,
        call: bool,
    },
}

impl AttrKind {
    pub fn name(&self) -> &str {
        match self {
            AttrKind::Builtin(b) => b.name(),
            AttrKind::User(s) => s.as_str(),
            AttrKind::UserMember { name, .. } => name.as_str(),
        }
    }

    pub fn is_user(&self) -> bool {
        !matches!(self, Self::Builtin(_))
    }

    /// Lexical root used by conservative import-dependency analysis.
    pub fn lexical_root(&self) -> &str {
        match self {
            Self::UserMember { root, .. } => &root.name,
            other => other.name(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Attribute {
    /// Builtin or user classification of [`name`](Self::name).
    pub kind: AttrKind,
    /// The attribute name as written after `@`.
    pub name: String,
    /// Positional projection of [`arguments`](Self::arguments): the
    /// expressions of its [`PackItem::Positional`] items, in order.
    ///
    /// Retained for consumers whose contract is positional-only (every
    /// compiler-builtin attribute; the parser rejects labeled or expanded
    /// arguments on those with `attr.builtin.positional-only`). Consumers of
    /// user attributes must read [`arguments`](Self::arguments) so labeled
    /// arguments are never silently dropped.
    pub args: Vec<Expr>,
    /// The full call-argument Pack written in `@name(...)`
    /// (ATTR-ARGS-CALL-PACK): positional, labeled (`every: 13s`) and
    /// expansion items with ordinary call line-breaking. Empty for a bare
    /// `@name` and for `@name()`.
    pub arguments: Vec<PackItem>,
    /// Written parentheses, including an empty call. Absent on a bare attribute.
    pub argument_list_range: Option<SourceRange>,
    /// Source span of the whole attribute, from `@` through the closing `)`.
    pub range: SourceRange,
}

/// Computes the documentation attachment anchor offset for a declaration.
///
/// If leading attributes precede the declaration (e.g. `@invariant` or `@requires`),
/// documentation attached above the attributes belongs to this declaration. The anchor offset
/// is the minimum starting offset among the attributes and the declaration itself.
pub fn declaration_documentation_anchor(declaration_start: usize, attributes: &[Attribute]) -> usize {
    attributes.iter().map(|a| a.range.start).min().unwrap_or(declaration_start)
}

/// A statically-resolved symbol reference used by declarations.
///
/// The parser accepts a bare root (`Shape`) or a qualified path
/// (`base.Shape`). Linkers decide whether the root is a valid module alias and
/// whether the final exported declaration exists; this node never denotes an
/// arbitrary runtime member send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticSymbolRef {
    /// Root identifier as written in source.
    pub root: String,
    /// Source span of the root identifier.
    pub root_range: SourceRange,
    /// Qualified member segments after the root.
    pub members: Vec<PathSegment>,
    /// Source span of the complete static reference.
    pub range: SourceRange,
}

/// Compatibility name for callers that still speak specifically about
/// superclass references.
pub type SuperclassRef = StaticSymbolRef;

impl StaticSymbolRef {
    /// Returns the final source name in this reference.
    pub fn leaf_name(&self) -> &str {
        self.members.last().map(|segment| segment.name.as_str()).unwrap_or(&self.root)
    }

    /// Returns whether this is an unqualified bare reference.
    pub fn is_bare(&self) -> bool {
        self.members.is_empty()
    }
}

/// Explicit source-level type annotation / type syntax.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeAnnotation {
    pub expr: TypeAnnotationExpr,
    pub range: SourceRange,
}

impl TypeAnnotation {
    /// Extracts the static symbol reference of the origin if this is a reference, applied reference, or exact enum case target.
    pub fn origin_symbol_ref(&self) -> Option<&StaticSymbolRef> {
        match &self.expr {
            TypeAnnotationExpr::Reference(sym) => Some(sym),
            TypeAnnotationExpr::Application { origin, .. } => origin.origin_symbol_ref(),
            TypeAnnotationExpr::ExactEnumCase { enum_target, .. } => enum_target.origin_symbol_ref(),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeAnnotationExpr {
    /// Nominal / static symbol reference (e.g. `Int` or `geometry.Point`).
    Reference(StaticSymbolRef),
    /// Generic type application (e.g. `List<Int>`).
    Application {
        origin: Box<TypeAnnotation>,
        arguments: Vec<GenericArgumentSyntax>,
        range: SourceRange,
    },
    /// Exact enum case target (e.g. `Option::None`, `Option<T>::Some(_)`, `Result::Error(reason: _)`).
    ExactEnumCase {
        enum_target: Box<TypeAnnotation>,
        variant_name: String,
        variant_name_range: SourceRange,
        generic_arguments: Vec<TypeAnnotation>,
        payload_shape: Option<ExactCasePayloadSyntax>,
        range: SourceRange,
    },
    /// Union type (e.g. `Int | String`).
    Union { members: Vec<TypeAnnotation>, range: SourceRange },
    /// Tuple type (e.g. `(Int, String)`).
    Tuple { elements: Vec<TypeTupleItem>, range: SourceRange },
    /// Callable / block signature (e.g. `(Int) -> String`).
    Callable {
        parameters: Vec<TypeCallableItem>,
        result: Box<TypeAnnotation>,
        range: SourceRange,
    },
    /// Unit type `()`.
    Unit { range: SourceRange },
    /// Dispatchable existential trait type (e.g. `any Error`, `any Iterator<Item = Int>`).
    Existential {
        /// The trait requirement the existential packs, with any associated bindings.
        trait_ref: Box<TraitRequirementSyntax>,
        /// Range covering the `any` keyword and the trait requirement.
        range: SourceRange,
    },
    /// Owner-relative type `Self`.
    SelfType { range: SourceRange },
    /// Contextual associated-type projection (e.g. `Self::Item`).
    AssociatedTypeProjection {
        subject: Box<TypeAnnotation>,
        name: String,
        name_range: SourceRange,
        range: SourceRange,
    },
    /// Qualified associated-type projection (e.g. `<T as Iterator>::Item` or `<T as Converts<A, B>>::Error`).
    QualifiedAssociatedTypeProjection {
        subject: Box<TypeAnnotation>,
        trait_ref: Box<TraitRequirementSyntax>,
        name: String,
        name_range: SourceRange,
        range: SourceRange,
    },
    /// Structural record type (e.g. `{ name: String, age: Int }` or `{ name: String, **R }`).
    Record {
        fields: Vec<RecordTypeField>,
        tail: Option<RecordRowTailSyntax>,
        range: SourceRange,
    },
    /// Anonymous structural behavioral protocol type (e.g. `protocol { foo -> Int }` or `protocol { foo -> Int; ... }`).
    Protocol {
        super_protocols: Vec<TypeAnnotation>,
        members: Vec<ProtocolMember>,
        tail: ProtocolTail,
        range: SourceRange,
    },
    /// Type lambda expression (e.g. `<T> =>> Result<T, Error>`).
    TypeLambda {
        parameters: Vec<TypeLambdaParameter>,
        body: Box<TypeAnnotation>,
        range: SourceRange,
    },
    /// Compiler-intrinsic / domain-native type member projection (e.g. `(Int, String)::Positionals`, `(Int, String)::Map<Option>`, `(Int, String)[1]`, `(Int, String)::At<1>`).
    TypeMemberProjection {
        subject: Box<TypeAnnotation>,
        selector: TypeMemberSelectorSyntax,
        arguments: Vec<TypeMemberArgumentSyntax>,
        range: SourceRange,
    },
    /// Recovered invalid type expression.
    Invalid { message: String, range: SourceRange },
}

/// The selector of a type member (e.g. `Positionals`, `Map`, `At`, or `[...]`).
#[derive(Debug, Clone, PartialEq)]
pub enum TypeMemberSelectorSyntax {
    Named { name: String, range: SourceRange },
    Subscript { range: SourceRange },
}

impl TypeMemberSelectorSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Named { range, .. } | Self::Subscript { range } => *range,
        }
    }
}

/// An argument to a type member application/projection.
#[derive(Debug, Clone, PartialEq)]
pub enum TypeMemberArgumentSyntax {
    TypeForm(TypeAnnotation),
    IntLiteral {
        value: i64,
        range: SourceRange,
    },
    Name {
        name: String,
        range: SourceRange,
    },
    /// An exact selector or selector pattern used as a static argument.
    Selector {
        selector: SelectorSpecSyntax,
        range: SourceRange,
    },
}

impl TypeMemberArgumentSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::TypeForm(ann) => ann.range,
            Self::IntLiteral { range, .. } | Self::Name { range, .. } | Self::Selector { range, .. } => *range,
        }
    }
}

/// The domain of a type member parameter (e.g. `Kind` or `ConstType`).
#[derive(Debug, Clone, PartialEq)]
pub enum TypeMemberParameterDomainSyntax {
    Kind(ClassifierSyntax),
    ConstType(TypeAnnotation),
}

impl TypeMemberParameterDomainSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Kind(k) => k.range(),
            Self::ConstType(t) => t.range,
        }
    }
}

/// A parameter to a domain-native type member declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeMemberParameterSyntax {
    pub name: String,
    pub name_range: SourceRange,
    pub domain: TypeMemberParameterDomainSyntax,
    pub range: SourceRange,
}

/// The result domain / return type annotation of a type member declaration.
#[derive(Debug, Clone, PartialEq)]
pub enum TypeMemberResultSyntax {
    Kind(ClassifierSyntax),
    Type(TypeAnnotation),
}

impl TypeMemberResultSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Kind(k) => k.range(),
            Self::Type(t) => t.range,
        }
    }
}

/// A domain-native type member declaration inside a nominal/native class body.
#[derive(Debug, Clone)]
pub struct TypeMemberDef {
    pub selector: TypeMemberSelectorSyntax,
    pub parameters: Vec<TypeMemberParameterSyntax>,
    pub result: TypeMemberResultSyntax,
    pub where_clause: Option<WhereClauseSyntax>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExactCasePayloadSyntax {
    pub parameters: Vec<ExactCaseParameterSyntax>,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExactCaseParameterSyntax {
    pub label: Option<String>,
    pub label_range: Option<SourceRange>,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeTupleElement {
    pub label: Option<String>,
    pub ty: TypeAnnotation,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypePackRemainderSyntax {
    pub mode: ExpansionMode,
    pub remainder: AnonymousRemainderSyntax,
    pub range: SourceRange,
}

/// A generic application contribution. Expansion remains explicit because one
/// source entry can assemble a pack argument rather than consume one binder.
#[derive(Debug, Clone)]
pub enum GenericArgumentSyntax {
    Single(TypeAnnotation),
    /// A labeled contribution `label: Type`, valid only as a structural `Pack` entry.
    Labeled {
        /// The label text.
        label: String,
        /// Range of the label token.
        label_range: SourceRange,
        /// The labeled entry's type.
        ty: TypeAnnotation,
    },
    Expansion(TypePackExpansionSyntax),
    Remainder(TypePackRemainderSyntax),
    /// Compile-time static value argument (e.g. `3`, `true`, `"foo"`, `#sym`).
    Value(Box<Expr>),
    /// A scoped inference hole `_` requesting canonical solver inference.
    InferenceHole {
        range: SourceRange,
    },
}

impl PartialEq for GenericArgumentSyntax {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Single(a), Self::Single(b)) => a == b,
            (Self::Labeled { label: la, ty: a, .. }, Self::Labeled { label: lb, ty: b, .. }) => la == lb && a == b,
            (Self::Expansion(a), Self::Expansion(b)) => a == b,
            (Self::Remainder(a), Self::Remainder(b)) => a == b,
            (Self::InferenceHole { range: a }, Self::InferenceHole { range: b }) => a == b,
            (Self::Value(a), Self::Value(b)) => match (&**a, &**b) {
                (Expr::Int { digits: d1, radix: r1, .. }, Expr::Int { digits: d2, radix: r2, .. }) => d1 == d2 && r1 == r2,
                (Expr::Float { value: v1, .. }, Expr::Float { value: v2, .. }) => v1.to_bits() == v2.to_bits(),
                (Expr::Char { value: c1, .. }, Expr::Char { value: c2, .. }) => c1 == c2,
                (Expr::String { value: s1, .. }, Expr::String { value: s2, .. }) => s1 == s2,
                (Expr::Boolean { value: b1, .. }, Expr::Boolean { value: b2, .. }) => b1 == b2,
                (Expr::Var { value: v1, .. }, Expr::Var { value: v2, .. }) => v1 == v2,
                (Expr::TypeForm(t1), Expr::TypeForm(t2)) => t1 == t2,
                _ => a.range() == b.range(),
            },
            _ => false,
        }
    }
}

impl GenericArgumentSyntax {
    pub fn as_single(&self) -> Option<&TypeAnnotation> {
        match self {
            Self::Single(ty) => Some(ty),
            Self::Labeled { .. } | Self::Expansion(_) | Self::Remainder(_) | Self::Value(_) | Self::InferenceHole { .. } => None,
        }
    }

    pub fn as_value(&self) -> Option<&Expr> {
        match self {
            Self::Value(expr) => Some(expr),
            _ => None,
        }
    }

    pub fn range(&self) -> SourceRange {
        match self {
            Self::Single(ty) => ty.range,
            Self::Labeled { label_range, ty, .. } => (label_range.start..ty.range.end).into(),
            Self::Expansion(expansion) => expansion.range,
            Self::Remainder(rem) => rem.range,
            Self::Value(expr) => expr.range(),
            Self::InferenceHole { range } => *range,
        }
    }
}

/// A lane-specific expansion at a type-formation site.
#[derive(Debug, Clone, PartialEq)]
pub struct TypePackExpansionSyntax {
    pub mode: ExpansionMode,
    pub operator_range: SourceRange,
    pub operand: TypeAnnotation,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeTupleItem {
    Element(TypeTupleElement),
    Expansion(TypePackExpansionSyntax),
    Remainder(TupleRemainderSyntax),
}

impl TypeTupleItem {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Element(element) => element.range,
            Self::Expansion(expansion) => expansion.range,
            Self::Remainder(remainder) => remainder.range,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeCallableParameter {
    pub label: Option<String>,
    pub ty: TypeAnnotation,
    pub optional: bool,
    pub rest: bool,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeCallableItem {
    Parameter(TypeCallableParameter),
    Expansion(TypePackExpansionSyntax),
    Remainder(TupleRemainderSyntax),
}

impl TypeCallableItem {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Parameter(parameter) => parameter.range,
            Self::Expansion(expansion) => expansion.range,
            Self::Remainder(remainder) => remainder.range,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VarianceSyntax {
    Invariant,
    Covariant,
    Contravariant,
}

/// A classifier expression in classifier position (Type-Level and Static Domains §6).
#[derive(Debug, Clone, PartialEq)]
pub enum ClassifierSyntax {
    /// `(P₁, …, Pₙ) -> R` or `P -> R`.
    Arrow {
        /// Arrow parameters in source order.
        parameters: Vec<ClassifierParameterSyntax>,
        /// Result classifier.
        result: Box<ClassifierSyntax>,
        /// Source range of the whole arrow.
        range: SourceRange,
    },
    /// `( … )`.
    Grouped {
        /// Classifier between the parentheses.
        inner: Box<ClassifierSyntax>,
        /// Source range including the parentheses.
        range: SourceRange,
    },
    /// Any other static expression in type-form syntax: `Type`, `Int`, `Kind`, `K`, `PositionalPack<Type>`.
    Form(Box<TypeAnnotation>),
    /// Parse recovery.
    Invalid {
        /// Parser message describing the failure.
        message: String,
        /// Source range of the rejected text.
        range: SourceRange,
    },
}

impl ClassifierSyntax {
    /// Source range of this classifier expression.
    pub fn range(&self) -> SourceRange {
        match self {
            ClassifierSyntax::Arrow { range, .. } | ClassifierSyntax::Grouped { range, .. } | ClassifierSyntax::Invalid { range, .. } => *range,
            ClassifierSyntax::Form(form) => form.range,
        }
    }

    /// Reads a type form as a classifier: a single-parameter callable form is an arrow, anything else stays a form.
    pub fn from_form(form: &TypeAnnotation) -> ClassifierSyntax {
        match &form.expr {
            TypeAnnotationExpr::Callable { parameters, result, .. } if parameters.len() == 1 => {
                if let TypeCallableItem::Parameter(param) = &parameters[0] {
                    let classifier = ClassifierSyntax::from_form(&param.ty);
                    ClassifierSyntax::Arrow {
                        parameters: vec![ClassifierParameterSyntax {
                            mode: None,
                            range: classifier.range(),
                            classifier,
                        }],
                        result: Box::new(ClassifierSyntax::from_form(result)),
                        range: form.range,
                    }
                } else {
                    ClassifierSyntax::Form(Box::new(form.clone()))
                }
            }
            _ => ClassifierSyntax::Form(Box::new(form.clone())),
        }
    }

    /// A bare, unqualified reference classifier such as `Type`, spanning `range`.
    pub fn named(name: &str, range: SourceRange) -> Self {
        ClassifierSyntax::Form(Box::new(TypeAnnotation {
            expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
                root: name.to_string(),
                root_range: range,
                members: Vec::new(),
                range,
            }),
            range,
        }))
    }

    /// The type-form reference name when this is a bare, unqualified `Form(Reference)`.
    pub fn bare_name(&self) -> Option<&str> {
        match self {
            ClassifierSyntax::Form(form) => match &form.expr {
                TypeAnnotationExpr::Reference(reference) if reference.members.is_empty() => Some(reference.root.as_str()),
                _ => None,
            },
            _ => None,
        }
    }
}

/// One parameter of a classifier arrow.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassifierParameterSyntax {
    /// `None`, `*`, `**`, or `***`.
    pub mode: Option<ExpansionMode>,
    /// Classifier of each element of this parameter.
    pub classifier: ClassifierSyntax,
    /// Source range of the parameter including its prefix.
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GenericParameterSyntax {
    pub mode: Option<ExpansionMode>,
    pub mode_range: Option<SourceRange>,
    pub variance: VarianceSyntax,
    pub name: String,
    pub name_range: SourceRange,
    pub kind: Option<ClassifierSyntax>,
    /// Inline bounds written in the generic binder. These are syntax sugar
    /// for the canonical generic constraints otherwise written in a `where` clause.
    pub bounds: Vec<GenericParameterBoundSyntax>,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GenericParameterBoundSyntax {
    /// `T <: Upper`.
    Subtype { upper: TypeAnnotation, range: SourceRange },
    /// `T |= Trait + OtherTrait`.
    Conforms { bounds: Vec<TraitRequirementSyntax>, range: SourceRange },
}

impl GenericParameterBoundSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Subtype { range, .. } | Self::Conforms { range, .. } => *range,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TraitRequirementSyntax {
    pub trait_type: TypeAnnotation,
    pub associated_specializations: Vec<AssociatedSpecializationSyntax>,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssociatedSpecializationSyntax {
    pub name: String,
    pub name_range: SourceRange,
    pub value: TypeAnnotation,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GenericConstraintSyntax {
    Subtype {
        lower: TypeAnnotation,
        upper: TypeAnnotation,
        range: SourceRange,
    },
    Equivalent {
        left: TypeAnnotation,
        right: TypeAnnotation,
        range: SourceRange,
    },
    Conforms {
        subject: TypeAnnotation,
        bounds: Vec<TraitRequirementSyntax>,
        range: SourceRange,
    },
    KindFact {
        subject: String,
        subject_range: SourceRange,
        kind: ClassifierSyntax,
        range: SourceRange,
    },
    Invalid {
        message: String,
        range: SourceRange,
    },
}

impl GenericConstraintSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            GenericConstraintSyntax::Subtype { range, .. } => *range,
            GenericConstraintSyntax::Equivalent { range, .. } => *range,
            GenericConstraintSyntax::Conforms { range, .. } => *range,
            GenericConstraintSyntax::KindFact { range, .. } => *range,
            GenericConstraintSyntax::Invalid { range, .. } => *range,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WhereClauseSyntax {
    pub constraints: Vec<GenericConstraintSyntax>,
    pub range: SourceRange,
}

/// Context-specific Record key syntax (TDR-0090, LANG007.C4.P4).
///
/// Record keys support Symbol, String, Int, and Bool via either bare identifiers
/// or computed bracket syntax `[expr]`.
#[derive(Debug, Clone)]
pub enum RecordKeySyntax {
    /// A statically-named symbol key, written as a bare identifier `name` or explicit `#name`.
    Symbol { name: String, range: SourceRange },
    /// A computed key expression written as `[expr]`.
    Computed { expr: Box<Expr>, range: SourceRange },
}

impl PartialEq for RecordKeySyntax {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Symbol { name: a, .. }, Self::Symbol { name: b, .. }) => a == b,
            (Self::Computed { range: a, .. }, Self::Computed { range: b, .. }) => a == b,
            _ => false,
        }
    }
}

impl RecordKeySyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Symbol { range, .. } | Self::Computed { range, .. } => *range,
        }
    }

    pub fn symbol_name(&self) -> Option<&str> {
        match self {
            Self::Symbol { name, .. } => Some(name.as_str()),
            Self::Computed { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordTypeField {
    pub key: RecordKeySyntax,
    pub ty: TypeAnnotation,
    pub optional: bool,
    pub range: SourceRange,
}

impl RecordTypeField {
    pub fn new(key: RecordKeySyntax, ty: TypeAnnotation, optional: bool, range: SourceRange) -> Self {
        Self { key, ty, optional, range }
    }

    pub fn symbol(name: impl Into<String>, ty: TypeAnnotation, optional: bool, range: SourceRange) -> Self {
        let name = name.into();
        Self {
            key: RecordKeySyntax::Symbol { name, range },
            ty,
            optional,
            range,
        }
    }

    pub fn name(&self) -> Option<&str> {
        self.key.symbol_name()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordRowTail {
    pub name: String,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnonymousRemainderSyntax {
    Unconstrained(SourceRange),
    Typed { constraint: Box<TypeAnnotation>, range: SourceRange },
}

impl AnonymousRemainderSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Unconstrained(r) => *r,
            Self::Typed { range, .. } => *range,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnonymousRecordRemainderSyntax {
    /// `...` -> default FieldKey, unconstrained value
    Unconstrained(SourceRange),
    /// `**: V` -> default FieldKey, value constrained by V
    TypedValue { value_type: Box<TypeAnnotation>, range: SourceRange },
    /// `**[K]: ...` -> key constrained by K, unconstrained value
    TypedKey { key_type: Box<TypeAnnotation>, range: SourceRange },
    /// `**[K]: V` -> key constrained by K, value constrained by V
    Typed {
        key_type: Box<TypeAnnotation>,
        value_type: Box<TypeAnnotation>,
        range: SourceRange,
    },
}

impl AnonymousRecordRemainderSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Unconstrained(r) => *r,
            Self::TypedValue { range, .. } | Self::TypedKey { range, .. } | Self::Typed { range, .. } => *range,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RecordRowTailSyntax {
    Captured(RecordRowTail),
    Anonymous(AnonymousRecordRemainderSyntax),
}

impl RecordRowTailSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Captured(tail) => tail.range,
            Self::Anonymous(rem) => rem.range(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TupleRemainderSyntax {
    pub mode: RemainderLaneMode,
    pub remainder: AnonymousRemainderSyntax,
    pub range: SourceRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemainderLaneMode {
    Positional,
    Labeled,
    Complete,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeLambdaParameter {
    pub name: String,
    pub name_range: SourceRange,
    pub kind: Option<ClassifierSyntax>,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StaticParameterSyntax {
    pub mode: Option<ExpansionMode>,
    pub mode_range: Option<SourceRange>,
    pub variance: VarianceSyntax,
    pub name: String,
    pub name_range: SourceRange,
    pub domain: Option<ClassifierSyntax>,
    /// Inline type bounds. For type-valued parameters these lower to the same
    /// canonical constraints as an equivalent `where` clause.
    pub bounds: Vec<GenericParameterBoundSyntax>,
    pub range: SourceRange,
}

impl StaticParameterSyntax {
    pub fn range(&self) -> SourceRange {
        self.range
    }

    pub fn to_generic_parameter(&self) -> GenericParameterSyntax {
        let kind = self.domain.clone();
        GenericParameterSyntax {
            mode: self.mode,
            mode_range: self.mode_range,
            variance: self.variance,
            name: self.name.clone(),
            name_range: self.name_range,
            kind,
            bounds: self.bounds.clone(),
            range: self.range,
        }
    }
}

#[derive(Debug, Clone)]
pub enum StaticDefinitionBody {
    Expression(Box<Expr>),
    Block(LexicalBlock),
    /// A top-level compiler-owned `intrinsic type` with no static body.
    Intrinsic {
        range: SourceRange,
    },
}

impl StaticDefinitionBody {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Expression(e) => e.range(),
            Self::Block(b) => b.range,
            Self::Intrinsic { range } => *range,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TypeDefinitionDef {
    pub name: String,
    /// Source range of an inline top-level `export` modifier, if present.
    pub export_range: Option<SourceRange>,
    pub name_range: SourceRange,
    pub parameters: Vec<StaticParameterSyntax>,
    pub result_domain: Option<ClassifierSyntax>,
    pub where_clause: Option<WhereClauseSyntax>,
    pub body: StaticDefinitionBody,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    pub range: SourceRange,
}

impl TypeDefinitionDef {
    pub fn generic_parameters(&self) -> Vec<GenericParameterSyntax> {
        self.parameters.iter().map(|p| p.to_generic_parameter()).collect()
    }

    pub fn type_form_body(&self) -> Option<&TypeAnnotation> {
        match &self.body {
            StaticDefinitionBody::Expression(e) => match &**e {
                Expr::TypeForm(ann) => Some(ann),
                _ => None,
            },
            StaticDefinitionBody::Block(_) | StaticDefinitionBody::Intrinsic { .. } => None,
        }
    }

    pub fn result_kind(&self) -> Option<ClassifierSyntax> {
        self.result_domain.clone()
    }
}

pub type TypeAliasDef = TypeDefinitionDef;

#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum ClassMember {
    Method(MethodDef),
    Initializer(InitializerDef),
    Getter(GetterDef),
    Setter(SetterDef),
    /// A direct-field accessor delegation.
    Delegation(DelegatedAccessorDef),
    /// A declared source/implementation field at class-body position. See
    /// [`FieldDef`].
    Field(FieldDef),
    /// A source stored property, including its backing-storage declaration.
    StoredProperty(StoredPropertyDef),
    /// A bracket-delimited subscript method — `[_ idx] { ... }` (read) or
    /// `[_ idx]=(_ value) { ... }` (write), U-INDEX,
    /// [ADR-0060](../../../docs/adr/accepted/0060-index-operator-as-real-selector.md).
    /// See [`IndexMethodDef`].
    Index(IndexMethodDef),
    /// A domain-native type member declaration (`type Positionals: TypePack`, `type [I: Int]: Type`, `type Map<F: Type -> Type>: Type`).
    TypeMember(TypeMemberDef),
}

impl ClassMember {
    pub fn is_static(&self) -> bool {
        match self {
            ClassMember::Method(m) => m.side == MemberSideSyntax::Class,
            ClassMember::Initializer(_) => false,
            ClassMember::Getter(g) => g.side == MemberSideSyntax::Class,
            ClassMember::Setter(s) => s.side == MemberSideSyntax::Class,
            ClassMember::Delegation(_) => false,
            ClassMember::Index(index) => index.side == MemberSideSyntax::Class,
            ClassMember::Field(f) => f.side == MemberSideSyntax::Class,
            ClassMember::StoredProperty(p) => p.side == MemberSideSyntax::Class,
            ClassMember::TypeMember(_) => false,
        }
    }

    pub fn is_constructor(&self) -> bool {
        match self {
            ClassMember::Initializer(_) => true,
            ClassMember::Method(_) => false,
            _ => false,
        }
    }

    pub fn attributes(&self) -> &[Attribute] {
        match self {
            ClassMember::Method(m) => &m.attributes,
            ClassMember::Initializer(i) => &i.attributes,
            ClassMember::Getter(g) => &g.attributes,
            ClassMember::Setter(s) => &s.attributes,
            ClassMember::Delegation(d) => &d.attributes,
            ClassMember::Index(i) => &i.attributes,
            ClassMember::Field(f) => &f.attributes,
            ClassMember::StoredProperty(p) => &p.attributes,
            ClassMember::TypeMember(t) => &t.attributes,
        }
    }

    pub fn attributes_mut(&mut self) -> &mut Vec<Attribute> {
        match self {
            ClassMember::Method(m) => &mut m.attributes,
            ClassMember::Initializer(i) => &mut i.attributes,
            ClassMember::Getter(g) => &mut g.attributes,
            ClassMember::Setter(s) => &mut s.attributes,
            ClassMember::Delegation(d) => &mut d.attributes,
            ClassMember::Index(i) => &mut i.attributes,
            ClassMember::Field(f) => &mut f.attributes,
            ClassMember::StoredProperty(p) => &mut p.attributes,
            ClassMember::TypeMember(t) => &mut t.attributes,
        }
    }

    pub fn range(&self) -> SourceRange {
        match self {
            ClassMember::Method(m) => m.range,
            ClassMember::Initializer(i) => i.range,
            ClassMember::Getter(g) => g.range,
            ClassMember::Setter(s) => s.range,
            ClassMember::Delegation(d) => d.range,
            ClassMember::Index(i) => i.range,
            ClassMember::Field(f) => f.range,
            ClassMember::StoredProperty(p) => p.range,
            ClassMember::TypeMember(t) => t.range,
        }
    }

    pub fn name_range(&self) -> SourceRange {
        match self {
            ClassMember::Method(m) => m.name_range,
            ClassMember::Initializer(i) => i.factory.name_range(),
            ClassMember::Getter(g) => g.name_range,
            ClassMember::Setter(s) => s.name_range,
            ClassMember::Delegation(d) => d.name_range,
            ClassMember::Index(i) => i.name_range,
            ClassMember::Field(f) => f.name_range,
            ClassMember::StoredProperty(p) => p.name_range,
            ClassMember::TypeMember(t) => t.selector.range(),
        }
    }

    pub fn visibility(&self) -> Visibility {
        match self {
            ClassMember::Method(m) => m.visibility,
            ClassMember::Initializer(i) => i.visibility,
            ClassMember::Getter(g) => g.visibility,
            ClassMember::Setter(s) => s.visibility,
            ClassMember::Delegation(_) => Visibility::Public,
            ClassMember::Index(i) => i.visibility,
            ClassMember::Field(f) => f.visibility,
            ClassMember::StoredProperty(p) => p.visibility,
            ClassMember::TypeMember(_) => Visibility::Public,
        }
    }

    pub fn visibility_range(&self) -> Option<SourceRange> {
        match self {
            ClassMember::Method(m) => m.visibility_range,
            ClassMember::Initializer(i) => i.visibility_range,
            ClassMember::Getter(g) => g.visibility_range,
            ClassMember::Setter(s) => s.visibility_range,
            ClassMember::Delegation(_) => None,
            ClassMember::Index(i) => i.visibility_range,
            ClassMember::Field(f) => f.visibility_range,
            ClassMember::StoredProperty(p) => p.visibility_range,
            ClassMember::TypeMember(_) => None,
        }
    }

    pub fn implementation(&self) -> ImplementationKind {
        match self {
            ClassMember::Method(m) => m.implementation,
            ClassMember::Initializer(i) => i.implementation,
            ClassMember::Getter(g) => g.implementation,
            ClassMember::Setter(s) => s.implementation,
            ClassMember::Delegation(_) => ImplementationKind::Telos,
            ClassMember::Index(i) => i.implementation,
            ClassMember::Field(f) => f.implementation,
            ClassMember::StoredProperty(p) => p.implementation,
            ClassMember::TypeMember(t) => t.implementation,
        }
    }

    pub fn implementation_range(&self) -> Option<SourceRange> {
        match self {
            ClassMember::Method(m) => m.implementation_range,
            ClassMember::Initializer(i) => i.implementation_range,
            ClassMember::Getter(g) => g.implementation_range,
            ClassMember::Setter(s) => s.implementation_range,
            ClassMember::Delegation(_) => None,
            ClassMember::Index(i) => i.implementation_range,
            ClassMember::Field(f) => f.implementation_range,
            ClassMember::StoredProperty(p) => p.implementation_range,
            ClassMember::TypeMember(t) => t.implementation_range,
        }
    }

    pub fn is_final(&self) -> bool {
        match self {
            ClassMember::Method(m) => m.is_final,
            ClassMember::Getter(g) => g.is_final,
            ClassMember::Setter(s) => s.is_final,
            ClassMember::Index(i) => i.is_final,
            _ => false,
        }
    }

    pub fn final_range(&self) -> Option<SourceRange> {
        match self {
            ClassMember::Method(m) => m.final_range,
            ClassMember::Getter(g) => g.final_range,
            ClassMember::Setter(s) => s.final_range,
            ClassMember::Index(i) => i.final_range,
            _ => None,
        }
    }

    pub fn is_intrinsic(&self) -> bool {
        match self {
            ClassMember::Method(m) => m.is_intrinsic,
            ClassMember::Getter(g) => g.is_intrinsic,
            ClassMember::Setter(s) => s.is_intrinsic,
            ClassMember::Index(i) => i.is_intrinsic,
            _ => false,
        }
    }

    pub fn intrinsic_range(&self) -> Option<SourceRange> {
        match self {
            ClassMember::Method(m) => m.intrinsic_range,
            ClassMember::Getter(g) => g.intrinsic_range,
            ClassMember::Setter(s) => s.intrinsic_range,
            ClassMember::Index(i) => i.intrinsic_range,
            _ => None,
        }
    }
}

/// A bracket-delimited subscript method definition — `[_ idx] { ... }` /
/// `[_ idx]=(_ value) { ... }` / `[] { ... }` / `[]=(_ value) { ... }` (U-INDEX,
/// [ADR-0060](../../../docs/adr/accepted/0060-index-operator-as-real-selector.md)).
///
/// Unlike every other [`ClassMember`], this selector carries no separate name
/// token at all — the brackets themselves are the whole of the member's
/// grammar, and `params` (parsed by the ordinary `Parser::parse_param_list`,
/// substituting `[`/`]` for `(`/`)`) live *inside* them rather than in a
/// following `(...)` slot.
/// Getter identity is bracket arity + labels; setter identity appends the
/// fixed assignment role. Thus `[_ idx, default fallback]=(_ value)` is
/// `[_,default]=(_)`.
#[derive(Debug, Clone)]
pub enum IndexAccessor {
    Get,
    Set { value: Box<ParameterDef> },
}

/// Source-level dispatch placement for a member declaration.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum MemberSideSyntax {
    Instance,
    Class,
}

#[derive(Debug, Clone)]
pub struct IndexMethodDef {
    /// Indexing arguments only. The assignment value is not included here.
    pub params: Vec<ParameterDef>,
    /// Generic parameter binders for this index member.
    pub generic_parameters: Vec<GenericParameterSyntax>,
    pub accessor: IndexAccessor,
    pub side: MemberSideSyntax,
    pub visibility: Visibility,
    pub visibility_range: Option<SourceRange>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    /// Whether the declaration carries the `const` contract (Static Evaluation §15.4).
    pub is_const: bool,
    /// The source span of the `const` modifier, when present.
    pub const_range: Option<SourceRange>,
    pub is_primitive: bool,
    pub is_final: bool,
    pub final_range: Option<SourceRange>,
    pub is_intrinsic: bool,
    pub intrinsic_range: Option<SourceRange>,
    pub return_annotation: Option<TypeAnnotation>,
    /// Generic `where` constraints attached to this index member.
    pub where_clause: Option<WhereClauseSyntax>,
    /// The method body, preserving declaration-only members for abstract
    /// contract contexts.
    pub body: MemberBody,
    /// `@name(args…)` attributes attached to this member, in declaration
    /// order. See [`MethodDef::attributes`].
    pub attributes: Vec<Attribute>,
    /// The source span of the whole declaration.
    pub range: SourceRange,
    /// The source span of just the `[...]` bracket-and-params portion,
    /// distinct from [`Self::range`]'s whole-declaration span. See
    /// [`ClassDef::name_range`]'s doc for why this exists as its own field.
    pub name_range: SourceRange,
}

/// A declared class field: `_name [= expr]` for immutable storage or
/// `mut _name [= expr]` for mutable storage, at class-body position.
///
/// Distinct from [`LetBinding`] (the statement-position form of `let`/`const`,
/// ADR-0064) purely by parse *position* — the parser
/// disambiguates in [`crate::parser`]'s `parse_class_member`, which only ever
/// runs inside a class body, so no lookahead ambiguity exists.
///
/// **Field order is API**: `FieldDef`s appear in [`ClassMember`] order exactly
/// as written, and this order determines generated constructor parameter
/// order. Declared fields are the sole authority for instance-field layout;
/// assignments never infer additional storage.
#[derive(Debug, Clone)]
pub struct FieldDef {
    /// The field's name, as written (conventionally leading-underscore,
    /// e.g. `"_x"`, though the grammar does not enforce this).
    pub name: String,
    /// The source span of just the field name token.
    pub name_range: SourceRange,
    /// Whether the field used the contextual `mut` prefix. Bare field
    /// declarations are immutable; `mut _x` declares mutable storage.
    pub mutable: bool,
    /// Whether field storage belongs to the instance or declaring class object.
    pub side: MemberSideSyntax,
    /// Exact range of the `Self` class-side declaration head, if present.
    pub class_side_range: Option<SourceRange>,
    pub visibility: Visibility,
    pub visibility_range: Option<SourceRange>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    /// Explicit type annotation, if provided.
    pub annotation: Option<TypeAnnotation>,
    /// The field's default-value expression (`= expr`), or `None` if the
    /// field was declared with no initializer. Deriving `Init` can omit a
    /// defaulted field from its generated
    /// parameter list evaluates this expression per instance, at
    /// construct time, before the derived body's own labeled-parameter
    /// assignments (`annotations-construct-inheritance.md`'s "supply-and-
    /// default is mutually exclusive per field").
    pub default: Option<Expr>,
    /// `@name(args…)` attributes attached to this field, in declaration
    /// order (e.g. `@get`/`@set` — U-ANNOT-LAYOUT §3.2). See
    /// [`MethodDef::attributes`].
    pub attributes: Vec<Attribute>,
    /// The source span of the whole field declaration.
    pub range: SourceRange,
}

/// Parameter annotation syntax distinguishing ordinary element types from rest lane contracts.
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterAnnotationSyntax {
    Type(TypeAnnotation),
    RestLane(TypePackExpansionSyntax),
}

impl ParameterAnnotationSyntax {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Type(ty) => ty.range,
            Self::RestLane(lane) => lane.range,
        }
    }

    pub fn as_type(&self) -> Option<&TypeAnnotation> {
        match self {
            Self::Type(ty) => Some(ty),
            Self::RestLane(_) => None,
        }
    }

    pub fn as_rest_lane(&self) -> Option<&TypePackExpansionSyntax> {
        match self {
            Self::Type(_) => None,
            Self::RestLane(lane) => Some(lane),
        }
    }
}

/// A single parameter in a method/constructor parameter list.
///
/// An ordinary positional parameter is a bare identifier; a declaration label
/// uses `external local` (or `external` when both names match). F.1 parses
/// all [`RestMode`] values. F.3 normalizes rest modes into lane-aware method
/// signatures; constructor/factory and subscript rest remain outside that
/// method-body scope.
#[derive(Debug, Clone)]
pub struct ParameterDef {
    /// Attributes attached to this parameter (for example `@strategy(...)`).
    pub attributes: Vec<Attribute>,
    /// The parameter's local binding name.
    pub name: String,
    /// The source span of the local binding name, excluding labels and rest markers.
    /// Authored binding-name range. `None` for compiler-origin bindings such
    /// as the implicit setter local `value` introduced by `(_)`.
    pub name_range: Option<SourceRange>,
    /// The keyword label this parameter is called under, if any. `None` for
    /// an ordinary positional parameter.
    pub label: Option<String>,
    /// The source span of the external label when it is written separately.
    pub label_range: Option<SourceRange>,
    /// Parsed rest lane. The compiler normalizes this into runtime rest
    /// metadata without adding a second parser-side representation.
    pub rest_mode: RestMode,
    /// Explicit type annotation, if provided.
    pub annotation: Option<ParameterAnnotationSyntax>,
    /// The parameter's source span.
    pub range: SourceRange,
}

impl PartialEq for ParameterDef {
    fn eq(&self, other: &Self) -> bool {
        self.attributes
            .iter()
            .map(|a| (&a.name, a.range))
            .eq(other.attributes.iter().map(|a| (&a.name, a.range)))
            && self.name == other.name
            && self.name_range == other.name_range
            && self.label == other.label
            && self.label_range == other.label_range
            && self.rest_mode == other.rest_mode
            && self.annotation == other.annotation
            && self.range == other.range
    }
}

impl ParameterDef {
    pub fn is_rest(&self) -> bool {
        self.rest_mode != RestMode::None
    }

    pub fn type_annotation(&self) -> Option<&TypeAnnotation> {
        self.annotation.as_ref().and_then(|a| a.as_type())
    }

    pub fn rest_lane_annotation(&self) -> Option<&TypePackExpansionSyntax> {
        self.annotation.as_ref().and_then(|a| a.as_rest_lane())
    }
}

/// The expansion lane of a pack contribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExpansionMode {
    Positional,
    Labeled,
    Complete,
}

/// A parameter's rest-binding lane. Binding semantics remain deferred to F.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RestMode {
    None,
    Positional,
    Labeled,
    Complete,
}

/// Callable body representation preserving the difference between declaration-only
/// and executable body forms.
#[derive(Clone, Debug)]
pub enum MemberBody {
    Declaration,
    Expression(Expr),
    Block(Vec<Statement>),
}

impl MemberBody {
    pub fn is_declaration(&self) -> bool {
        matches!(self, Self::Declaration)
    }

    pub fn statements(&self) -> Option<&[Statement]> {
        match self {
            Self::Block(statements) => Some(statements),
            Self::Expression(_) | Self::Declaration => None,
        }
    }

    pub fn statements_mut(&mut self) -> Option<&mut Vec<Statement>> {
        match self {
            Self::Block(statements) => Some(statements),
            Self::Expression(_) | Self::Declaration => None,
        }
    }

    pub fn is_executable(&self) -> bool {
        !self.is_declaration()
    }
}

#[derive(Debug, Clone)]
pub struct MethodDef {
    pub name: String,
    /// Generic parameter binders for this method (Spec 04).
    pub generic_parameters: Vec<GenericParameterSyntax>,
    pub params: Vec<ParameterDef>,
    pub visibility: Visibility,
    pub visibility_range: Option<SourceRange>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    /// Whether the declaration carries the `const` contract (Static Evaluation §15.4).
    pub is_const: bool,
    /// The source span of the `const` modifier, when present.
    pub const_range: Option<SourceRange>,
    pub is_primitive: bool,
    pub is_final: bool,
    pub final_range: Option<SourceRange>,
    pub is_intrinsic: bool,
    pub intrinsic_range: Option<SourceRange>,
    pub return_annotation: Option<TypeAnnotation>,
    /// Generic `where` constraints attached to this method (Spec 04).
    pub where_clause: Option<WhereClauseSyntax>,
    pub body: MemberBody,
    pub side: MemberSideSyntax,
    /// Exact range of the `Self` class-side declaration head, if present.
    pub class_side_range: Option<SourceRange>,
    /// `@name(args…)` attributes attached to this method, in declaration
    /// order (e.g. `@requires`/`@ensures` — U-ANNOT-CONTRACTS). Consumed and
    /// cleared by [`AttributeExpander::expand`](../../../telos-core/src/compiler/attributes.rs)
    /// during class expansion.
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
    /// The source span of just the method's name/selector token, distinct
    /// from [`Self::range`]'s whole-declaration span. See
    /// [`ClassDef::name_range`]'s doc for why this exists as its own field
    /// rather than being re-derived from `range`.
    pub name_range: SourceRange,
}

/// A top-level module behavior declaration introduced by `fn`.
///
/// `behavior` uses the exact same structural member categories as class/impl
/// behavior. `fn_range` and `export_range` remain function-declaration syntax
/// metadata rather than behavior semantics.
#[derive(Debug, Clone)]
pub struct FunctionDef {
    pub behavior: BehaviorMember,
    pub fn_range: SourceRange,
    pub export_range: Option<SourceRange>,
}

impl FunctionDef {
    pub fn behavior(&self) -> &BehaviorMember {
        &self.behavior
    }

    pub fn range(&self) -> SourceRange {
        self.behavior.range()
    }

    pub fn name_range(&self) -> SourceRange {
        self.behavior.name_range()
    }

    pub fn selector(&self) -> Option<Selector> {
        selector_for_behavior_member(&self.behavior)
    }
}

pub fn selector_for_behavior_member(member: &BehaviorMember) -> Option<Selector> {
    match member {
        BehaviorMember::Method(method) => {
            let slots = method
                .params
                .iter()
                .filter(|parameter| parameter.rest_mode == RestMode::None)
                .map(|parameter| {
                    parameter.label.as_deref().map_or(SelectorSlot::Positional, |label| {
                        if label == "_" {
                            SelectorSlot::Positional
                        } else {
                            SelectorSlot::Label(label.to_owned())
                        }
                    })
                })
                .collect::<Vec<_>>();
            Selector::method(&method.name, slots).ok()
        }
        BehaviorMember::Getter(getter) => Selector::getter(&getter.name).ok(),
        BehaviorMember::Setter(setter) => Selector::setter(&setter.name).ok(),
        BehaviorMember::Index(index) => {
            let slots = index
                .params
                .iter()
                .map(|parameter| {
                    parameter.label.as_deref().map_or(SelectorSlot::Positional, |label| {
                        if label == "_" {
                            SelectorSlot::Positional
                        } else {
                            SelectorSlot::Label(label.to_owned())
                        }
                    })
                })
                .collect::<Vec<_>>();
            match index.accessor {
                IndexAccessor::Get => Selector::subscript_get(slots).ok(),
                IndexAccessor::Set { .. } => Selector::subscript_set(slots).ok(),
            }
        }
    }
}

pub fn selector_for_function(function: &FunctionDef) -> Option<Selector> {
    selector_for_behavior_member(&function.behavior)
}

#[derive(Debug, Clone)]
pub struct GetterDef {
    pub name: String,
    /// Generic parameter binders for this getter (Spec 04).
    pub generic_parameters: Vec<GenericParameterSyntax>,
    pub visibility: Visibility,
    pub visibility_range: Option<SourceRange>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    /// Whether the declaration carries the `const` contract (Static Evaluation §15.4).
    pub is_const: bool,
    /// The source span of the `const` modifier, when present.
    pub const_range: Option<SourceRange>,
    pub is_primitive: bool,
    pub is_final: bool,
    pub final_range: Option<SourceRange>,
    pub is_intrinsic: bool,
    pub intrinsic_range: Option<SourceRange>,
    pub return_annotation: Option<TypeAnnotation>,
    /// Generic `where` constraints attached to this getter (Spec 04).
    pub where_clause: Option<WhereClauseSyntax>,
    pub body: MemberBody,
    pub side: MemberSideSyntax,
    /// Exact range of the `Self` class-side declaration head, if present.
    pub class_side_range: Option<SourceRange>,
    /// `@name(args…)` attributes attached to this getter, in declaration
    /// order. See [`MethodDef::attributes`].
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
    /// The source span of just the getter's name token, distinct from
    /// [`Self::range`]'s whole-declaration span. See
    /// [`ClassDef::name_range`]'s doc for why this exists as its own field
    /// rather than being re-derived from `range`.
    pub name_range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct SetterDef {
    pub name: String,
    /// Generic parameter binders for this setter.
    pub generic_parameters: Vec<GenericParameterSyntax>,
    pub param: ParameterDef,
    pub visibility: Visibility,
    pub visibility_range: Option<SourceRange>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    /// Whether the declaration carries the `const` contract (Static Evaluation §15.4).
    pub is_const: bool,
    /// The source span of the `const` modifier, when present.
    pub const_range: Option<SourceRange>,
    pub is_primitive: bool,
    pub is_final: bool,
    pub final_range: Option<SourceRange>,
    pub is_intrinsic: bool,
    pub intrinsic_range: Option<SourceRange>,
    pub return_annotation: Option<TypeAnnotation>,
    /// Generic `where` constraints attached to this setter.
    pub where_clause: Option<WhereClauseSyntax>,
    pub body: MemberBody,
    pub side: MemberSideSyntax,
    /// Exact range of the `Self` class-side declaration head, if present.
    pub class_side_range: Option<SourceRange>,
    /// `@name(args…)` attributes attached to this setter, in declaration
    /// order. See [`MethodDef::attributes`].
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
    /// The source span of just the setter's name token (excluding the
    /// trailing `=`), distinct from [`Self::range`]'s whole-declaration span.
    /// See [`ClassDef::name_range`]'s doc for why this exists as its own
    /// field rather than being re-derived from `range`.
    pub name_range: SourceRange,
}

/// The factory selector named by an initializer declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitializerFactorySyntax {
    Primary {
        self_range: SourceRange,
    },
    Named {
        name: String,
        name_range: SourceRange,
        self_range: SourceRange,
    },
}

impl InitializerFactorySyntax {
    /// Returns the exact source range of the `Self` class-side initializer head.
    pub fn class_side_range(&self) -> SourceRange {
        match self {
            Self::Primary { self_range } | Self::Named { self_range, .. } => *self_range,
        }
    }

    pub fn name_range(&self) -> SourceRange {
        match self {
            Self::Primary { self_range } => *self_range,
            Self::Named { name_range, .. } => *name_range,
        }
    }
}

/// A source initializer. Its syntax remains distinct from ordinary methods.
#[derive(Debug, Clone)]
pub struct InitializerDef {
    /// Exact source range of the contextual `init` keyword.
    pub init_range: SourceRange,
    pub factory: InitializerFactorySyntax,
    /// Callable-local generic binders on this initializer. These are separate
    /// from the enclosing class's generic parameters.
    pub generic_parameters: Vec<GenericParameterSyntax>,
    pub params: Vec<ParameterDef>,
    /// Generic `where` constraints attached to this initializer.
    pub where_clause: Option<WhereClauseSyntax>,
    pub visibility: Visibility,
    pub visibility_range: Option<SourceRange>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    pub body: MemberBody,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

/// Storage relationship carried by one stored-property declaration.
#[derive(Debug, Clone, PartialEq)]
pub enum PropertyBackingSyntax {
    /// Generate backing storage named from the property.
    Implicit,
    /// Reuse an independently declared raw field.
    Existing {
        field: String,
        field_range: SourceRange,
        require_mutable: bool,
    },
    /// Declare backing storage as part of the property declaration.
    Fused { field: String, field_range: SourceRange, mutable: bool },
}

/// A first-class stored property declaration.
#[derive(Debug, Clone)]
pub struct StoredPropertyDef {
    pub side: MemberSideSyntax,
    /// Exact range of the `Self` class-side declaration head, if present.
    pub class_side_range: Option<SourceRange>,
    pub name: String,
    pub name_range: SourceRange,
    pub writable: bool,
    pub annotation: Option<TypeAnnotation>,
    pub default: Option<Expr>,
    pub backing: PropertyBackingSyntax,
    pub visibility: Visibility,
    pub visibility_range: Option<SourceRange>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    pub attributes: Vec<Attribute>,
    pub range: SourceRange,
}

/// The semantic phase and runtime mutability of a binding declaration.
///
/// Per LANG007.C4 and [ADR-0064](../../../docs/adr/accepted/0064-let-const-bindings-and-field-mutability.md),
/// `let` is an immutable runtime binding, `let mut` is mutable runtime
/// storage, and `const` is a static-phase binding. Only a simple `let mut`
/// binding may omit its initializer. An uninitialized binding read is a
/// runtime initialization error, never the guest-visible `None` value.
/// Same-scope redeclaration is rejected for each binding kind; nested
/// shadowing remains legal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BindingPhase {
    /// Runtime storage binding (`let` or `let mut`).
    Runtime,
    /// Static/compile-time binding (`const`).
    Static,
}

/// Runtime mutability of a binding declaration (LANG007.C4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuntimeMutability {
    /// Immutable runtime binding (`let`).
    Immutable,
    /// Mutable runtime binding (`let mut`).
    Mutable,
}

/// Distinguishes the surface binding declaration kinds:
/// - `let`: runtime immutable binding (requires initializer)
/// - `let mut`: runtime mutable binding (may omit initializer if simple name)
/// - `const`: static compile-time declaration (requires initializer)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BindingKind {
    /// A runtime immutable `let` binding.
    Let,
    /// A runtime mutable `let mut` binding.
    LetMut,
    /// A static `const` binding.
    Const,
}

impl BindingKind {
    /// Returns the semantic phase of this binding declaration.
    #[inline]
    pub fn phase(self) -> BindingPhase {
        match self {
            Self::Let | Self::LetMut => BindingPhase::Runtime,
            Self::Const => BindingPhase::Static,
        }
    }

    /// Returns the runtime mutability, or `None` if this is a static binding.
    #[inline]
    pub fn runtime_mutability(self) -> Option<RuntimeMutability> {
        match self {
            Self::Let => Some(RuntimeMutability::Immutable),
            Self::LetMut => Some(RuntimeMutability::Mutable),
            Self::Const => None,
        }
    }

    /// Returns whether this binding declaration is runtime mutable (`let mut`).
    #[inline]
    pub fn is_mutable(self) -> bool {
        matches!(self, Self::LetMut)
    }

    /// Returns whether this binding declaration is a static `const`.
    #[inline]
    pub fn is_static(self) -> bool {
        matches!(self, Self::Const)
    }

    /// Returns whether this binding kind requires an initializer expression.
    /// Under C4 semantics, `let` and `const` require initializers; `let mut`
    /// may omit an initializer for simple name patterns.
    #[inline]
    pub fn requires_initializer(self) -> bool {
        matches!(self, Self::Let | Self::Const)
    }

    /// Returns the canonical surface keyword string.
    #[inline]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Let => "let",
            Self::LetMut => "let mut",
            Self::Const => "const",
        }
    }
}

/// A `let`/`const` binding, optionally with an initializer.
///
/// The [`kind`](LetBinding::kind) distinguishes immutable runtime `let`,
/// mutable runtime `let mut`, and static-phase `const`. A missing
/// [`value`](LetBinding::value) means no initializer was written; it is
/// permitted only for a simple mutable binding. The
/// [`pattern`](LetBinding::pattern) is either a
/// bare name (the pre-U14 case) or a destructuring [`Pattern`] — a tuple or
/// list pattern that positionally unpacks the initializer (open-questions.md
/// Q7, [ADR-0046](../../../docs/adr/accepted/0046-destructuring-bindings.md)). A
/// destructuring `pattern` always requires an initializer, regardless of
/// `kind` — there is nothing to unpack from an absent value.
#[derive(Debug, Clone)]
pub struct LetBinding {
    /// Whether this is an immutable runtime `let`, mutable runtime `let mut`,
    /// or static-phase `const` binding.
    pub kind: BindingKind,
    /// The bound name or destructuring pattern.
    pub pattern: Pattern,
    /// Explicit type annotation attached to the binding pattern.
    pub annotation: Option<TypeAnnotation>,
    /// The initializer expression, or `None` if the binding has no `= expr`.
    pub value: Option<Expr>,
    /// Source range of an inline top-level `export` modifier, if present.
    pub export_range: Option<SourceRange>,
    /// The source span covering the whole binding statement.
    pub range: SourceRange,
}

/// A `let`/`var` binding's left-hand side — a bare name or a destructuring
/// pattern (open-questions.md Q7, U14,
/// [ADR-0046](../../../docs/adr/accepted/0046-destructuring-bindings.md)).
///
/// Patterns nest recursively (`let ((a, b), c) = …`), reusing the collection
/// literal's `(…)`/`[…]` delimiters in binding-target position — a grammar
/// path distinct from an RHS tuple/list *literal* (`Self::parse_paren_or_tuple`
/// vs the pattern parser in `crate::parser`), so `(a, b)` never parses
/// ambiguously between the two positions.
///
/// Positional entries identify positional coordinates; labeled entries keep
/// their exact structural label. Every destructuring binding compiles to a
/// single evaluation of the initializer. The bind is **irrefutable**: a shape
/// mismatch (wrong arity) raises a runtime error rather than failing silently
/// or falling back — see ADR-0046 §2. This node is intentionally reused by a
/// future refutable `match`/`if let` (ADR-0046 §4): the "raise on mismatch"
/// behavior lives in the compiler's lowering, not in this node's shape.
#[derive(Debug, Clone)]
pub enum Pattern {
    /// A first-class recursive wildcard `_` matching any value and binding nothing.
    Wildcard { range: SourceRange },
    /// Exact `Bool` literal (`true` / `false`).
    Bool { value: bool, range: SourceRange },
    /// An exact Unicode scalar literal pattern.
    Char { value: char, range: SourceRange },
    /// Exact arbitrary-precision `Int` literal (`0`, `-7`, `0xFF`, `1_000`).
    /// Canonical `BigInt` normalization (`-0 == 0 == 0x0`) occurs in semantic analysis.
    Int {
        digits: String,
        radix: u32,
        negative: bool,
        range: SourceRange,
    },
    /// Exact non-interpolated UTF-8 `String` literal (escapes normalized by lexer).
    String { value: String, range: SourceRange },
    /// Quoted symbol literal `#"..."` — strictly a `Symbol` pattern (never a `Selector`).
    Symbol { value: String, range: SourceRange },
    /// `#`-prefixed exact selector, bare `#name` (disambiguated semantically between
    /// `Symbol` and getter `Selector`), or selector pattern (`#render(...)`, `#_=(_)`, `#...`).
    Selector { spec: SelectorSpecSyntax, range: SourceRange },
    /// Discrete `Int` or `Char` range pattern (`a..b`, `a..=b`, `..b`, `..=b`, `a..`).
    Range {
        lower: Option<PatternRangeEndpoint>,
        upper: Option<PatternRangeEndpoint>,
        inclusive: bool,
        op_range: SourceRange,
        range: SourceRange,
    },
    /// A single bound name — or a contextual nullary variant.
    Name {
        /// The bound name.
        name: String,
        /// The source span of the name.
        range: SourceRange,
    },
    /// A positive semantic type pattern `P is Target` or prefix shorthand `is Target` (`_ is Target`).
    ///
    /// The target is parsed via `CallableTypeNoUnion`; semantic analysis owns
    /// membership and refinement.
    TypeTest {
        /// The inner pattern matched after membership succeeds (`Wildcard` for `is T`).
        inner: Box<Pattern>,
        /// `true` for prefix shorthand `is T`, `false` for explicit `P is T` (including `_ is T`).
        implicit_wildcard: bool,
        /// Static type form tested against (or `TestOf<B>` carrier).
        target: TypeAnnotation,
        /// Source span of the `is` token.
        op_range: SourceRange,
        /// Source span of the complete pattern.
        range: SourceRange,
    },
    /// Anonymous two-lane ordered `Tuple` pattern (also Unit `()` when empty/no rests,
    /// and open `(...)` when `complete_rest = Some(Discard)`). Zero `Pack` (`TDR-0111`).
    Tuple {
        positionals: Vec<Pattern>,
        positional_rest: Option<TuplePatternRest>,
        labeled: Vec<TupleLabeledPatternEntry>,
        labeled_rest: Option<TuplePatternRest>,
        complete_rest: Option<TuplePatternRest>,
        /// The source span of the whole `(…)` pattern.
        range: SourceRange,
    },
    /// Recognized sequence pattern (`List`/`Array`/`Vector`): `[p1, ..., pn]`, `[p1, *rest]`, `[p1, ...]`.
    List {
        /// The fixed leading sub-patterns, in order.
        elements: Vec<Pattern>,
        /// Optional trailing `...` discard or `*rest` capture.
        rest: Option<SequencePatternRest>,
        /// The source span of the whole `[…]` pattern.
        range: SourceRange,
    },
    /// A rich variant pattern (singleton, exact call, selector gap, or whole family).
    Variant(VariantPattern),
    /// Explicitly named structural observation. The target is type syntax,
    /// never a constructor invocation. Plain Name(...) remains ambiguous
    /// until semantic resolution.
    QualifiedProduct {
        target: TypeAnnotation,
        shape: Box<Pattern>,
        range: SourceRange,
    },
    /// An or-pattern `p1 | p2 | ...` matching any alternative.
    Or { alternatives: Vec<Pattern>, range: SourceRange },
    /// An anonymous unordered `Record` pattern `{ a, b: p, [k]: p, ... | **rest }`.
    Record {
        /// Required field patterns.
        entries: Vec<RecordPatternEntry>,
        /// Optional remainder (`...` discard or `**rest` capture).
        rest: Option<RecordPatternRest>,
        /// Source span of the complete record pattern.
        range: SourceRange,
    },
    /// Explicit `Map` pattern: `Map {}` (`rest_range == None && entries.is_empty()` -> empty map),
    /// `Map { ... }` (`rest_range.is_some() && entries.is_empty()` -> any map), or required-key subset.
    Map {
        /// Required key/value patterns.
        entries: Vec<MapPatternEntry>,
        /// Present when `...` is written inside `Map { ... }`.
        rest_range: Option<SourceRange>,
        /// Source span of the complete map pattern.
        range: SourceRange,
    },
}

/// Discrete endpoint of a [`Pattern::Range`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternRangeEndpoint {
    Int {
        digits: String,
        radix: u32,
        negative: bool,
        range: SourceRange,
    },
    Char {
        value: char,
        range: SourceRange,
    },
}

impl PatternRangeEndpoint {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Int { range, .. } | Self::Char { range, .. } => *range,
        }
    }
}

/// One labeled entry in a two-lane [`Pattern::Tuple`].
#[derive(Debug, Clone)]
pub struct TupleLabeledPatternEntry {
    pub label: String,
    pub label_range: SourceRange,
    pub pattern: Pattern,
    /// `true` for restricted pun `_: ident` (always binds; never a contextual nullary variant).
    pub punned: bool,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub enum TuplePatternRest {
    Discard {
        range: SourceRange,
    },
    Capture {
        pattern: Box<Pattern>,
        op_range: SourceRange,
        range: SourceRange,
    },
}

impl TuplePatternRest {
    pub fn is_capture(&self) -> bool {
        matches!(self, Self::Capture { .. })
    }

    pub fn range(&self) -> SourceRange {
        match self {
            Self::Discard { range } | Self::Capture { range, .. } => *range,
        }
    }
}

#[derive(Debug, Clone)]
pub enum SequencePatternRest {
    Discard {
        range: SourceRange,
    },
    Capture {
        pattern: Box<Pattern>,
        op_range: SourceRange,
        range: SourceRange,
    },
}

impl SequencePatternRest {
    pub fn is_capture(&self) -> bool {
        matches!(self, Self::Capture { .. })
    }

    pub fn range(&self) -> SourceRange {
        match self {
            Self::Discard { range } | Self::Capture { range, .. } => *range,
        }
    }
}

#[derive(Debug, Clone)]
pub enum RecordPatternRest {
    Discard {
        range: SourceRange,
    },
    Capture {
        pattern: Box<Pattern>,
        op_range: SourceRange,
        range: SourceRange,
    },
}

impl RecordPatternRest {
    pub fn is_capture(&self) -> bool {
        matches!(self, Self::Capture { .. })
    }

    pub fn range(&self) -> SourceRange {
        match self {
            Self::Discard { range } | Self::Capture { range, .. } => *range,
        }
    }
}

impl Pattern {
    /// Returns `true` when this pattern is the empty unit tuple `()`.
    pub fn is_unit_tuple(&self) -> bool {
        matches!(
            self,
            Self::Tuple {
                positionals,
                positional_rest: None,
                labeled,
                labeled_rest: None,
                complete_rest: None,
                ..
            } if positionals.is_empty() && labeled.is_empty()
        )
    }

    /// Returns this pattern's source span.
    pub fn range(&self) -> SourceRange {
        match self {
            Pattern::Wildcard { range }
            | Pattern::Bool { range, .. }
            | Pattern::Char { range, .. }
            | Pattern::Int { range, .. }
            | Pattern::String { range, .. }
            | Pattern::Symbol { range, .. }
            | Pattern::Selector { range, .. }
            | Pattern::Range { range, .. }
            | Pattern::Name { range, .. }
            | Pattern::TypeTest { range, .. }
            | Pattern::Tuple { range, .. }
            | Pattern::List { range, .. }
            | Pattern::Or { range, .. }
            | Pattern::Record { range, .. }
            | Pattern::Map { range, .. }
            | Pattern::QualifiedProduct { range, .. } => *range,
            Pattern::Variant(v) => v.range,
        }
    }
}

/// A qualified or contextual variant pattern matching a singleton, exact constructor/selector,
/// selector pattern with gap, or whole family.
#[derive(Debug, Clone)]
pub struct VariantPattern {
    /// Supports both `Option::Some(x)` (`Reference`) and `Option<Int>::Some(x)` (`Application`).
    pub owner: Option<TypeAnnotation>,
    pub base: String,
    pub base_range: SourceRange,
    pub mode: VariantPatternMode,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub enum VariantPatternMode {
    Singleton,
    ExactCall {
        arguments: Vec<VariantPatternArgument>,
    },
    CallablePattern {
        prefix: Vec<VariantPatternArgument>,
        gap_range: SourceRange,
        suffix: Vec<VariantPatternArgument>,
    },
    WholeFamily {
        star_range: SourceRange,
    },
}

#[derive(Debug, Clone)]
pub struct VariantPatternArgument {
    pub label: Option<String>,
    pub label_range: Option<SourceRange>,
    pub pattern: Pattern,
    /// `true` for restricted pun `_: ident`.
    pub punned: bool,
    pub range: SourceRange,
}

/// A required or computed record field in a pattern.
#[derive(Debug, Clone)]
pub struct RecordPatternEntry {
    pub key: RecordKeySyntax,
    pub pattern: Pattern,
    /// `true` for `{ name }` shorthand (always binds; never a contextual nullary variant).
    pub shorthand: bool,
    pub range: SourceRange,
}

impl RecordPatternEntry {
    pub fn new(key: RecordKeySyntax, pattern: Pattern, range: SourceRange) -> Self {
        Self {
            key,
            pattern,
            shorthand: false,
            range,
        }
    }

    pub fn symbol(name: impl Into<String>, pattern: Pattern, range: SourceRange) -> Self {
        let name = name.into();
        Self {
            key: RecordKeySyntax::Symbol { name, range },
            pattern,
            shorthand: false,
            range,
        }
    }

    pub fn label(&self) -> Option<&str> {
        self.key.symbol_name()
    }
}

/// A stable literal key and required value pattern in a map pattern.
#[derive(Debug, Clone)]
pub struct MapPatternEntry {
    pub key: MapPatternKey,
    pub pattern: Pattern,
    pub range: SourceRange,
}

/// Keys accepted by map patterns. Arbitrary key expressions remain outside
/// pattern syntax.
#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum MapPatternKey {
    Symbol(String),
    String(String),
    Int { digits: String, radix: u32, negative: bool },
    Bool(bool),
}

#[derive(Debug, Clone)]
pub struct ReturnStatement {
    pub value: Option<Expr>,
    pub range: SourceRange,
}

/// A `for (binding in iter) { body }` cursor loop (ADR-0035 §2,
/// iteration.md §2).
///
/// The parser produces this node directly; plain `while` and `while let` also
/// retain explicit control-flow identities. The compiler lowers this to an
/// inlined cursor loop driving the `iterate(_)` / `iteratorValue(_)` protocol
/// sends, evaluating [`iter`](ForStatement::iter) exactly once. See the
/// U-ITER specification §3 for the exact lowering.
#[derive(Debug, Clone)]
pub struct ForStatement {
    /// Non-empty lockstep lanes, each evaluated once from left to right.
    pub lanes: Vec<ForLane>,
    /// The loop body, run once per element under jump-based control flow (no
    /// `block_call` on the taken path, ADR-0035 §2). It is an
    /// [`Expr::LexicalBlock`] for the braced form, or any expression for the
    /// brace-less `for ... then body` form.
    pub body: Expr,
    /// The source span covering the whole `for` statement.
    pub range: SourceRange,
}

/// One `for` lane: `pattern [at ordinal] in iterable`.
#[derive(Debug, Clone)]
pub struct ForLane {
    pub pattern: Pattern,
    pub index: Option<ForIndexBinding>,
    pub iter: Expr,
    pub range: SourceRange,
}

/// A source binding for the zero-based ordinal of one `for` lane.
#[derive(Debug, Clone)]
pub struct ForIndexBinding {
    pub name: String,
    pub range: SourceRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldKind {
    Source,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Char {
        value: char,
        range: SourceRange,
    },
    Int {
        digits: String,
        radix: u32,
        range: SourceRange,
    },
    Float {
        value: f64,
        range: SourceRange,
    },
    /// Native numeric suffix syntax; never an identifier reference.
    Imaginary {
        coefficient: ImaginaryCoefficient,
        axis: ImaginaryAxis,
        range: SourceRange,
    },
    String {
        value: String,
        range: SourceRange,
    },
    Boolean {
        value: bool,
        range: SourceRange,
    },
    Var {
        value: String,
        range: SourceRange,
    },
    Field {
        value: String,
        kind: FieldKind,
        range: SourceRange,
    },
    SelfVar {
        range: SourceRange,
    },
    /// The class object associated with the lexical class context.
    SelfClass {
        range: SourceRange,
    },
    /// The value of the module in which the current expression is defined.
    CurrentModule {
        range: SourceRange,
    },
    /// The implicit target of a catch-all. It cannot be shadowed by a lexical binding.
    CatchAllTarget {
        range: SourceRange,
    },
    SuperVar {
        range: SourceRange,
    },
    Assignment(Box<AssignmentExpr>),
    /// A native range bound descriptor. It stays explicit until direct bytecode
    /// construction and never desugars through overridable class creation.
    Range(Box<RangeExpr>),
    Unary(Box<UnaryExpr>),
    Binary(Box<BinaryExpr>),
    /// A relational chain whose middle operands are evaluated once.
    ComparisonChain(Box<ComparisonChainExpr>),
    /// A refutable pattern conditional.
    IfLet(Box<IfLetExpr>),
    /// A refutable pattern loop.
    WhileLet(Box<WhileLetExpr>),
    /// A lexical conditional expression. Its branch bodies execute inline;
    /// they are not Closure values.
    If(Box<IfExpr>),
    /// A lexical condition loop. Its body executes inline and is not a Closure.
    While(Box<WhileExpr>),
    /// A brace-delimited lexical block in expression position, e.g. the
    /// consequent of `if c then { ... } else ...` or the body of
    /// `let P = E then { ... }`. Its value is the value of its tail
    /// statement; it executes inline and is not a Closure (contrast
    /// [`Expr::Block`]).
    LexicalBlock(Box<LexicalBlock>),
    /// A local-binding expression `let P [: T] = E1 then E2`. See [`LetExpr`].
    Let(Box<LetExpr>),
    /// The ordinary expression value represented by `...`.
    Ellipsis {
        range: SourceRange,
    },
    /// A call written without an explicit receiver, e.g. `foo(value)`.
    ///
    /// This remains distinct from a call to a value's `call` protocol until
    /// compilation, where lexical bindings take precedence over an implicit
    /// receiver send.
    UnqualifiedCall(Box<UnqualifiedCallExpr>),
    MethodCall(Box<MethodCallExpr>),
    GetProperty(Box<GetPropertyExpr>),
    SetProperty(Box<SetPropertyExpr>),
    /// A postfix subscript read `object[index]` (U-INDEX). See [`IndexExpr`].
    Index(Box<IndexExpr>),
    /// A postfix subscript write `object[index] = value` (U-INDEX). See [`SetIndexExpr`].
    SetIndex(Box<SetIndexExpr>),
    Block(Box<BlockExpr>),
    AssociatedLookup(Box<AssociatedLookupExpr>),
    AssociatedInvoke(Box<AssociatedInvokeExpr>),
    /// A callable or callable-family capture introduced by `&`.
    CallableReference(Box<CallableReferenceExpr>),
    /// A `#`-prefixed symbol literal (selectors.md §2, U-LEX-HASH). See
    /// [`SymbolExpr`].
    Symbol(Box<SymbolExpr>),
    /// A tuple literal written with `(` `)` product syntax.
    TupleLiteral(Box<TupleLiteralExpr>),
    /// A record literal written with bare `{` `}` product syntax.
    RecordLiteral(Box<RecordLiteralExpr>),
    /// A nominal record construction expression `Name { label: value, ... }`.
    RecordConstruction(Box<RecordConstructionExpr>),
    /// An association Map literal written with `Map { key: value }` syntax.
    MapLiteral(Box<MapLiteralExpr>),
    /// A Set literal written with `#{ value, ... }` syntax.
    SetLiteral(Box<SetLiteralExpr>),
    /// A bracket literal written with `[ value, ... ]` or `<...>[ value, ... ]` syntax.
    BracketLiteral(Box<BracketLiteralExpr>),
    /// A membership test `left in right` or `left not in right`.
    Membership(Box<MembershipExpr>),
    /// A type membership test `left is in candidates` / `left is! in candidates` / `left is not in candidates` / `left is! not in candidates`.
    IsMembership(Box<IsMembershipExpr>),
    /// A semantic type test `subject is T` / `subject is not T`
    /// (`docs/spec/lang/typing/type-tests.md`). Never an ordinary message send.
    TypeTest(Box<TypeTestExpr>),
    /// Compiler-owned `subject matches P` / `subject not matches P` predicate.
    MatchTest(Box<MatchTestExpr>),
    /// A value-space type form expression (e.g. `List<Int>` or `<T> =>> Result<T, Error>`) (Spec 04).
    TypeForm(Box<TypeAnnotation>),
    /// A pattern elimination match expression (Part 05.1).
    Match(MatchExpr),
}

impl Expr {
    /// Returns this expression's source span.
    ///
    /// Returns the source span uniformly across explicit control-flow nodes
    /// and ordinary expressions.
    pub fn range(&self) -> SourceRange {
        match self {
            Expr::Char { range, .. }
            | Expr::Int { range, .. }
            | Expr::Float { range, .. }
            | Expr::Imaginary { range, .. }
            | Expr::String { range, .. }
            | Expr::Boolean { range, .. }
            | Expr::Var { range, .. }
            | Expr::Field { range, .. }
            | Expr::SelfVar { range }
            | Expr::SelfClass { range }
            | Expr::CurrentModule { range }
            | Expr::CatchAllTarget { range }
            | Expr::SuperVar { range } => *range,
            Expr::Assignment(e) => e.range,
            Expr::Range(e) => e.range,
            Expr::Unary(e) => e.range,
            Expr::Binary(e) => e.range,
            Expr::ComparisonChain(e) => e.range,
            Expr::IfLet(e) => e.range,
            Expr::WhileLet(e) => e.range,
            Expr::If(e) => e.range,
            Expr::While(e) => e.range,
            Expr::LexicalBlock(e) => e.range,
            Expr::Let(e) => e.range,
            Expr::Ellipsis { range } => *range,
            Expr::UnqualifiedCall(e) => e.range,
            Expr::MethodCall(e) => e.range,
            Expr::GetProperty(e) => e.range,
            Expr::SetProperty(e) => e.range,
            Expr::Index(e) => e.range,
            Expr::SetIndex(e) => e.range,
            Expr::Block(e) => e.range,
            Expr::AssociatedLookup(e) => e.range,
            Expr::AssociatedInvoke(e) => e.range,
            Expr::CallableReference(e) => e.range,
            Expr::Symbol(e) => e.range,
            Expr::TupleLiteral(e) => e.range,
            Expr::RecordLiteral(e) => e.range,
            Expr::RecordConstruction(e) => e.range,
            Expr::MapLiteral(e) => e.range,
            Expr::SetLiteral(e) => e.range,
            Expr::BracketLiteral(e) => e.range,
            Expr::Membership(e) => e.range,
            Expr::IsMembership(e) => e.range,
            Expr::TypeTest(e) => e.range,
            Expr::MatchTest(e) => e.range,
            Expr::TypeForm(t) => t.range,
            Expr::Match(m) => m.range,
        }
    }
}

impl Expr {
    /// Returns the statements that execute inline for this body expression.
    ///
    /// A [`Expr::LexicalBlock`] contributes its statements unchanged. Any
    /// other expression becomes one tail expression statement spanning the
    /// same range, so braced and brace-less bodies lower through the same
    /// statement path.
    pub fn into_inline_statements(self) -> Vec<Statement> {
        match self {
            Expr::LexicalBlock(block) => block.body,
            other => {
                let range = other.range();
                vec![Statement::Expr { expr: other, range }]
            }
        }
    }
}

/// A pattern elimination match expression.
#[derive(Debug, Clone)]
pub struct MatchExpr {
    pub value: Box<Expr>,
    pub arms: Vec<MatchArm>,
    pub range: SourceRange,
}

/// A single arm `pattern [if cond] => branch` in a match expression.
#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<MatchGuard>,
    pub branch: MatchArmBody,
    pub arrow_range: SourceRange,
    pub range: SourceRange,
}

/// Optional boolean guard attached to a [`MatchArm`].
#[derive(Debug, Clone)]
pub struct MatchGuard {
    pub if_range: SourceRange,
    pub condition: Box<Expr>,
    pub range: SourceRange,
}

/// Compiler-owned `subject matches P` / `subject not matches P` predicate.
#[derive(Debug, Clone)]
pub struct MatchTestExpr {
    pub subject: Expr,
    pub negated: bool,
    pub pattern: Pattern,
    pub op_range: SourceRange,
    pub range: SourceRange,
}

/// A match branch is either an ordinary expression or an inline lexical
/// block. Braced match branches deliberately do not use `Expr::Block`, which
/// represents a first-class Closure value.
#[derive(Debug, Clone)]
pub enum MatchArmBody {
    Expression(Box<Expr>),
    Block(LexicalBlock),
}

impl MatchArmBody {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Expression(expr) => expr.range(),
            Self::Block(block) => block.range,
        }
    }
}

/// A brace-delimited executable region that introduces lexical scope but
/// does not construct a Closure.
#[derive(Debug, Clone)]
pub struct LexicalBlock {
    pub body: Vec<Statement>,
    pub range: SourceRange,
}

/// `if condition then_branch else else_branch`.
///
/// Both branches are ordinary expressions. A braced branch (`if c { ... }`,
/// `else { ... }`) is an [`Expr::LexicalBlock`]; a brace-less branch (`then E`,
/// `else E`, `else if ...`) is any expression. There is no separate
/// mixed-form production: block and expression branches share one
/// conditional semantics.
#[derive(Debug, Clone)]
pub struct IfExpr {
    pub condition: Expr,
    /// The consequent branch, evaluated when the condition holds.
    pub then_branch: Expr,
    /// The alternative branch, if an `else` was written. `else if` is an
    /// [`Expr::If`] here.
    pub else_branch: Option<Expr>,
    pub range: SourceRange,
}

/// `while condition body` as an explicit lexical control-flow expression.
///
/// The body is an [`Expr::LexicalBlock`] for the braced form or any
/// expression for the brace-less `while condition then body` form.
#[derive(Debug, Clone)]
pub struct WhileExpr {
    pub condition: Expr,
    pub body: Expr,
    pub range: SourceRange,
}

/// `let pattern [: T] = initializer then body`: a local-binding expression.
///
/// The initializer is evaluated exactly once. Bindings introduced by
/// `pattern` are visible only in `body`, never in `initializer`. The
/// expression's value is the value of `body`. The pattern follows ordinary
/// `let` binding validity.
#[derive(Debug, Clone)]
pub struct LetExpr {
    /// The binding pattern, validated with ordinary `let` rules.
    pub pattern: Pattern,
    /// Optional type annotation attached to the binding pattern.
    pub annotation: Option<TypeAnnotation>,
    /// The expression evaluated once before the bindings are introduced.
    pub initializer: Expr,
    /// The expression evaluated inside the bindings' scope; its value is the
    /// value of the `let` expression.
    pub body: Expr,
    pub range: SourceRange,
}

/// Range bounds as written in source. Omitted bounds are structurally absent,
/// never a surface `None` expression.
#[derive(Debug, Clone)]
pub struct RangeExpr {
    pub lower: Option<Expr>,
    pub upper: Option<Expr>,
    pub upper_inclusive: bool,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct BinaryExpr {
    pub op: BinaryOp,
    /// The written operator token. `None` for parser/compiler-generated sends.
    pub op_range: Option<SourceRange>,
    pub left: Expr,
    pub right: Expr,
    pub range: SourceRange,
}

/// A Python-style chained relation, e.g. `a < b <= c`.
#[derive(Debug, Clone)]
pub struct ComparisonChainExpr {
    pub operands: Vec<Expr>,
    pub operators: Vec<RelationOp>,
    pub range: SourceRange,
}

/// Boolean-producing relation operators allowed in comparison chains.
#[derive(Debug, Clone)]
pub enum RelationOp {
    Binary(BinaryOp),
    Understands,
}

/// `if let pattern = value then_branch else else_branch`.
///
/// Branches follow the same rules as [`IfExpr`]. The pattern's bindings are
/// visible only in `then_branch`.
#[derive(Debug, Clone)]
pub struct IfLetExpr {
    pub pattern: Pattern,
    pub annotation: Option<TypeAnnotation>,
    pub value: Expr,
    pub then_branch: Expr,
    pub else_branch: Option<Expr>,
    pub range: SourceRange,
}

/// `while let pattern = value body`.
///
/// The body is an [`Expr::LexicalBlock`] for the braced form or any
/// expression for the brace-less `while let P = V then body` form.
#[derive(Debug, Clone)]
pub struct WhileLetExpr {
    pub pattern: Pattern,
    pub annotation: Option<TypeAnnotation>,
    pub value: Expr,
    pub body: Expr,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct SetPropertyExpr {
    pub object: Expr,
    pub property: String,
    /// The written property token, if this setter came from source syntax.
    pub property_range: Option<SourceRange>,
    pub value: Expr,
    pub range: SourceRange,
}

/// A postfix subscript read — `object[args...]` (U-INDEX,
/// [ADR-0060](../../../docs/adr/accepted/0060-index-operator-as-real-selector.md)).
///
/// `args` is a full call-shaped argument list (positional + `label:`,
/// identical grammar to a call's `(...)` — produced by the same
/// `Parser::parse_arg_list` call-arg parses use), not a single expression:
/// `xs[i, j]` sends the distinct selector `[_,_]`,
/// `cache[key, default: fallback]` sends `[_,default]`, and empty `xs[]`
/// sends the zero-arity `[]`. Compiles to a direct send against the bracket
/// selector the args' arity/labels encode (`telos-core`'s
/// `SignatureKind::Subscript`) — **no** `at`/`at(_,value:)` lowering (ADR-0060
/// supersedes ADR-0055's sugar-over-`at` draft).
///
/// Kept as a distinct node (rather than an immediate `MethodCall` desugar) so
/// `parse_assignment` can distinguish the read form from the write form —
/// the same reason `GetProperty`/`SetProperty` are distinct from
/// `MethodCall`.
#[derive(Debug, Clone)]
pub struct IndexExpr {
    /// The collection being indexed.
    pub object: Expr,
    /// The bracketed argument list — positional and/or `label:` arguments,
    /// in source order.
    pub args: Vec<PackItem>,
    /// The written bracket selector span, excluding the receiver.
    pub selector_range: Option<SourceRange>,
    /// Source span from `object` start through `]`.
    pub range: SourceRange,
}

/// A postfix subscript write — `object[args...] = value` (U-INDEX,
/// [ADR-0060](../../../docs/adr/accepted/0060-index-operator-as-real-selector.md)).
///
/// Sends the bracket-write selector `args`' arity/labels encode with the
/// dedicated setter value appended in the fixed setter role (e.g. `xs[i] = v`
/// sends `[_]=(_)`) — **no** `at(_,value:)` lowering (ADR-0060 supersedes
/// ADR-0055).
/// Produced by `parse_assignment` when it sees an `Expr::Index` on the left
/// of `=`, parallel to `SetProperty`'s production from `GetProperty`.
#[derive(Debug, Clone)]
pub struct SetIndexExpr {
    /// The collection being mutated.
    pub object: Expr,
    /// The bracketed argument list — positional and/or `label:` arguments,
    /// in source order (the index/key side only; `value` is appended as the
    /// selector's dedicated setter value lane by the compiler, not stored here).
    pub args: Vec<PackItem>,
    /// The written bracket selector span, excluding the receiver and RHS.
    pub selector_range: Option<SourceRange>,
    /// The new value.
    pub value: Expr,
    /// Source span from `object` start through the RHS.
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct AssignmentExpr {
    pub name: Box<Expr>,
    pub value: Expr,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct CallExpr {
    pub callee: Expr,
    pub args: Vec<Expr>,
    pub range: SourceRange,
}

/// An unqualified call whose receiver resolution is deferred to the compiler.
#[derive(Debug, Clone)]
pub struct UnqualifiedCallExpr {
    pub name: String,
    /// The written callee name, if this call came from source syntax.
    pub name_range: Option<SourceRange>,
    /// Explicit callable generic arguments, including an explicitly empty list.
    pub type_arguments: Option<Vec<GenericArgumentSyntax>>,
    pub args: Vec<PackItem>,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub enum PackItem {
    Positional { expr: Expr, range: SourceRange },
    Labeled { label: PackLabel, value: Expr, range: SourceRange },
    Expand { mode: ExpansionMode, expr: Expr, range: SourceRange },
}

impl PackItem {
    /// Returns the source span of this whole argument item, label included.
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Positional { range, .. } | Self::Labeled { range, .. } | Self::Expand { range, .. } => *range,
        }
    }
}

/// A label contributed by a call/subscript argument pack.
#[derive(Debug, Clone)]
pub enum PackLabel {
    Static { text: String, range: SourceRange },
    Computed { expr: Box<Expr>, range: SourceRange },
}

/// Authority attached to a compiler-lowered method call.
///
/// Parsed source calls always use [`InvocationAuthority::Ordinary`]. Compiler
/// synthesis may mark one exact call site as [`InvocationAuthority::CompilerInternal`]
/// when the VM must authorize a compiler-owned runtime helper for that dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InvocationAuthority {
    /// A source-authored or ordinary compiler-generated dispatch.
    #[default]
    Ordinary,
    /// A trusted compiler-generated dispatch with transient VM authority.
    CompilerInternal,
}

#[derive(Debug, Clone)]
pub struct MethodCallExpr {
    pub object: Expr,
    pub method: String,
    /// The written selector/property token, if this call came from source syntax.
    pub method_range: Option<SourceRange>,
    pub args: Vec<PackItem>,
    /// Explicit method-level generic application written between the selector
    /// name and the argument list (`value.method<T>(...)`).
    ///
    /// `None` means no generic application was written; `Some([])` preserves
    /// an explicit `<>` and therefore must not trigger ordinary omission-based
    /// inference.
    pub type_arguments: Option<Vec<GenericArgumentSyntax>>,
    /// Exact call-site authority; never inferred from selector spelling or the
    /// containing method.
    pub invocation_authority: InvocationAuthority,
    pub range: SourceRange,
}

/// Ordinals retain their source magnitude until the checker proves a coordinate.
#[derive(Clone, PartialEq, Eq)]
pub enum PropertyKey {
    Named(String),
    Ordinal(String),
}

impl PropertyKey {
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Named(name) => Some(name),
            Self::Ordinal(_) => None,
        }
    }
}

impl From<String> for PropertyKey {
    fn from(name: String) -> Self {
        Self::Named(name)
    }
}

impl From<&str> for PropertyKey {
    fn from(name: &str) -> Self {
        Self::Named(name.to_owned())
    }
}

impl PartialEq<&str> for PropertyKey {
    fn eq(&self, other: &&str) -> bool {
        self.name() == Some(*other)
    }
}

impl std::fmt::Debug for PropertyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Named(name) => std::fmt::Debug::fmt(name, f),
            Self::Ordinal(digits) => f.debug_tuple("Ordinal").field(digits).finish(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GetPropertyExpr {
    pub object: Expr,
    pub property: PropertyKey,
    /// The written property token, if this access came from source syntax.
    pub property_range: Option<SourceRange>,
    /// Snapshot-local syntax identity for a getter synthesized from one
    /// interpolation hole. This distinguishes sibling synthetic sends while
    /// keeping their diagnostic/source range equal to the whole string.
    pub interpolation_site: Option<InterpolationSiteId>,
    /// Raw format specifier suffix (`spec` in `\(expr:spec)`) for interpolation holes.
    pub format_spec: Option<Box<str>>,
    pub range: SourceRange,
}

/// Parser-local identity for one synthetic getter created from an
/// interpolated-string hole.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InterpolationSiteId(pub std::num::NonZeroU64);

impl InterpolationSiteId {
    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

/// An associated lookup expression, `owner::name` or `owner::name(args)`.
#[derive(Debug, Clone)]
pub struct AssociatedLookupExpr {
    pub receiver: Expr,
    pub first_separator_range: SourceRange,
    pub member: AssociatedMemberSyntax,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub enum AssociatedMemberSyntax {
    Named(AssociatedNamedMemberSyntax),
    Operator(SelectorSpecSyntax),
    Subscript(ExactSelectorSyntax),
}

#[derive(Debug, Clone)]
pub struct AssociatedNamedMemberSyntax {
    pub base: String,
    pub base_range: SourceRange,
    pub mode: AssociatedNamedMode,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub enum AssociatedNamedMode {
    /// A bare associated value lookup, `owner::name`.
    Getter,
}

/// The syntactic target of a callable reference.
#[derive(Debug, Clone)]
pub enum CallableReferenceTarget {
    /// A family or selected member bound to an ordinary receiver.
    Bound {
        /// The expression evaluated to obtain the captured receiver.
        receiver: Box<Expr>,
        /// The rightmost callable selector component.
        member: CallableReferenceMemberSyntax,
        /// The source range of the `.` separator.
        separator_range: SourceRange,
    },
    /// A live instance family acquired for a receiver type without binding it.
    Unbound {
        /// The written receiver type or surface.
        receiver: Box<Expr>,
        /// The selected instance behavior.
        member: CallableReferenceMemberSyntax,
        /// The source range of the `#` separator.
        separator_range: SourceRange,
    },
    /// A family or selected member in a declaration-associated namespace.
    Associated {
        /// The type-form expression owning the associated namespace.
        receiver: Box<Expr>,
        /// The source range of the associated `::` separator.
        separator_range: SourceRange,
        /// The rightmost associated selector component.
        member: CallableReferenceMemberSyntax,
    },
    /// A primary data-constructor reference written without its associated
    /// `Construct` family name, such as `&Tagged<Int>(_)`.
    ///
    /// This keeps the actual source shape: the receiver is the written type
    /// form, and `slots` are the written selector placeholders. Semantic
    /// analysis resolves it to the canonical data-constructor capability.
    PrimaryDataConstructor {
        /// The written declaration-backed type form.
        receiver: Box<Expr>,
        /// The written constructor selector slots, including source ranges.
        slots: Vec<SelectorSlotSyntax>,
        /// The source range covering the parenthesized selector slots.
        selector_range: SourceRange,
    },
}

/// Selector component targeted by a prefix-`&` reference.
#[derive(Debug, Clone)]
pub enum CallableReferenceMemberSyntax {
    /// Named getter, setter, method, or named-family syntax.
    Named {
        name: String,
        name_range: SourceRange,
        selector: SelectorSpecSyntax,
    },
    /// Operator-family syntax such as `+(_)` or `+...`.
    Operator(SelectorSpecSyntax),
    /// Bracket-family syntax such as `[_, debug]` or `[...] =`.
    Subscript(SelectorSpecSyntax),
}

/// A callable or callable-family reference introduced by `&`.
#[derive(Debug, Clone)]
pub struct CallableReferenceExpr {
    /// The source range of the prefix `&` token.
    pub ampersand_range: SourceRange,
    /// The bound or associated reference target.
    pub target: CallableReferenceTarget,
    /// The complete source range, including `&` and any selector pattern.
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct AssociatedInvokeExpr {
    pub receiver: Expr,
    pub first_separator_range: SourceRange,
    pub base: String,
    pub base_range: SourceRange,
    pub args: Vec<PackItem>,
    pub range: SourceRange,
}

/// Source-oriented selector specification. Unlike the runtime selector model,
/// this keeps component ranges so diagnostics and editor features can point at
/// the base, slots, labels, and gap independently.
#[derive(Debug, Clone, PartialEq)]
pub enum SelectorSpecSyntax {
    Exact(ExactSelectorSyntax),
    Pattern(SelectorPatternSyntax),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExactSelectorSyntax {
    pub base: String,
    pub kind: SelectorKind,
    pub slots: Vec<SelectorSlotSyntax>,
    /// `true` for bracket/index selectors such as `#[_]`.
    pub is_subscript: bool,
    pub base_range: SourceRange,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorPatternBaseSyntax {
    Named(String),
    Subscript,
    Wildcard,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectorPatternSyntax {
    pub base: SelectorPatternBaseSyntax,
    pub kind: SelectorKindPattern,
    pub prefix: Vec<SelectorSlotSyntax>,
    pub suffix: Vec<SelectorSlotSyntax>,
    pub gap_range: Option<SourceRange>,
    pub base_range: SourceRange,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectorSlotSyntax {
    pub slot: SelectorSlot,
    pub range: SourceRange,
}

#[derive(Debug, Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NormalizedSelectorSpec {
    Exact(Selector),
    Pattern(SelectorPattern),
}

impl NormalizedSelectorSpec {
    pub fn try_decode(text: &str) -> Result<Self, SelectorError> {
        if telos_common::selector::is_selector_pattern_syntax(text) {
            SelectorPattern::try_decode_pattern(text).map(Self::Pattern)
        } else {
            Selector::try_decode_exact(text).map(Self::Exact)
        }
    }
}

impl ExactSelectorSyntax {
    pub fn normalize(&self) -> Result<Selector, SelectorError> {
        Selector::new(
            if self.is_subscript {
                telos_common::selector::SelectorBase::Subscript
            } else {
                telos_common::selector::SelectorBase::Named(self.base.clone())
            },
            self.kind,
            self.slots.iter().map(|slot| slot.slot.clone()).collect::<Vec<_>>().into_boxed_slice(),
        )
    }
}

impl SelectorPatternSyntax {
    pub fn normalize(&self) -> Result<SelectorPattern, SelectorError> {
        let base = match &self.base {
            SelectorPatternBaseSyntax::Named(name) => telos_common::selector::SelectorBasePattern::Named(name.clone()),
            SelectorPatternBaseSyntax::Subscript => telos_common::selector::SelectorBasePattern::Subscript,
            SelectorPatternBaseSyntax::Wildcard => telos_common::selector::SelectorBasePattern::Any,
        };
        let has_gap = self.gap_range.is_some();
        SelectorPattern::new(
            base,
            self.kind.clone(),
            self.prefix.iter().map(|slot| slot.slot.clone()).collect::<Vec<_>>().into_boxed_slice(),
            self.suffix.iter().map(|slot| slot.slot.clone()).collect::<Vec<_>>().into_boxed_slice(),
            has_gap,
        )
    }
}

impl SelectorSpecSyntax {
    /// Returns `true` for bare `#name`, which semantic analysis disambiguates
    /// between a `Symbol` value and a getter `Selector` pattern.
    pub fn is_ambiguous_symbol_or_getter(&self) -> bool {
        matches!(self, Self::Exact(e) if e.kind == SelectorKind::Getter && !e.is_subscript)
    }

    pub fn range(&self) -> SourceRange {
        match self {
            Self::Exact(spec) => spec.range,
            Self::Pattern(spec) => spec.range,
        }
    }

    pub fn base(&self) -> &str {
        match self {
            Self::Exact(spec) => &spec.base,
            Self::Pattern(spec) => match &spec.base {
                SelectorPatternBaseSyntax::Named(name) => name.as_str(),
                SelectorPatternBaseSyntax::Subscript => "[]",
                SelectorPatternBaseSyntax::Wildcard => "_",
            },
        }
    }

    pub fn normalize(&self) -> Result<NormalizedSelectorSpec, SelectorError> {
        match self {
            Self::Exact(spec) => spec.normalize().map(NormalizedSelectorSpec::Exact),
            Self::Pattern(spec) => spec.normalize().map(NormalizedSelectorSpec::Pattern),
        }
    }
}

/// A `#`-prefixed symbol literal (selectors.md §2, U-LEX-HASH): a name symbol
/// (`#move`) or a selector symbol (`#move(_,to,duration)`, `#+`, `#==`).
///
/// Both shapes lower to a `Value::Symbol` constant (`telos-core::compiler`)
/// — only the interned string differs.
#[derive(Debug, Clone)]
pub struct SymbolExpr {
    /// Which of the two symbol shapes this literal is.
    pub kind: SymbolLiteralKind,
    /// The source span of the whole `#...` literal.
    pub range: SourceRange,
}

/// The two symbol-literal shapes (selectors.md §2), carried by [`SymbolExpr`].
#[derive(Debug, Clone)]
pub enum SymbolLiteralKind {
    /// `#move` — a bare name symbol. Identifies a method-name *family*, not
    /// a complete method identity; used for map keys, `respondsTo`, and
    /// other reflection queries that key on a base name alone.
    Name(String),
    /// `#move(_,to,duration)` / `#+` / `#==` — a complete selector symbol.
    /// Lowered by the compiler through the same `encode_selector` routine a
    /// matching method definition uses, so the two intern to the same
    /// `Symbol` identity (ADR-0012).
    Selector {
        /// The selector's base name (`"move"`, `"size"`, `"+"`, `"=="`, ...).
        name: String,
        /// Per-argument labels in declared order; `None` is the positional
        /// placeholder `_`.
        labels: Vec<Option<String>>,
    },
    /// An exact bracket selector such as `#[_]` or `#[_]=(_)`.
    Subscript {
        /// Index slots, with `None` representing `_`.
        labels: Vec<Option<String>>,
        /// Whether this is the bracket setter spelling `]=(_)`.
        setter: bool,
    },
    /// A structural selector pattern such as `#name(...)` or
    /// `#name(_, ..., tail)`. It remains an AST value until the compiler
    /// materializes its immutable runtime pattern object.
    Pattern(SelectorPatternSyntax),
}

/// A product-label syntax family for tuple entries and record fields.
#[derive(Debug, Clone)]
pub enum ProductLabel {
    /// A statically-known label symbol.
    Static {
        /// The symbol literal shape recorded for the label spelling.
        symbol: SymbolLiteralKind,
        /// The syntax family that produced the label.
        syntax: ProductLabelSyntax,
        /// The source span covering the label head and trailing `:`.
        range: SourceRange,
    },
    /// A computed label expression written as `[expr]:`.
    Computed {
        /// The expression inside the brackets.
        expr: Box<Expr>,
        /// The source span covering the full computed label.
        range: SourceRange,
    },
}

impl ProductLabel {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Static { range, .. } | Self::Computed { range, .. } => *range,
        }
    }
}

/// Describes how a static product label was written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductLabelSyntax {
    /// A bare label head such as `name:` or `+(other):`.
    Bare,
    /// An explicit symbol label such as `#name:` or `#":":`.
    ExplicitSymbol,
    /// Inferred from the bare identifier in `_: name` source syntax.
    Inferred,
}

/// A tuple literal written with product syntax.
#[derive(Debug, Clone)]
pub struct TupleLiteralExpr {
    /// The tuple entries in source order.
    pub entries: Vec<TupleLiteralEntry>,
    /// The source span covering the full tuple literal.
    pub range: SourceRange,
}

/// A tuple entry, either positional or labeled.
#[derive(Debug, Clone)]
pub enum TupleLiteralEntry {
    /// A positional tuple element.
    Positional {
        /// The entry expression.
        expr: Expr,
        /// The source span of the entry expression.
        range: SourceRange,
    },
    /// A labeled tuple element.
    Labeled {
        /// The entry label.
        label: ProductLabel,
        /// The entry value.
        value: Expr,
        /// The source span covering the labeled entry.
        range: SourceRange,
    },
    /// An expansion contribution. Runtime assembly is deferred to F.2.
    Expand { mode: ExpansionMode, expr: Expr, range: SourceRange },
}

/// A record literal written with `{...}` product syntax.
#[derive(Debug, Clone)]
pub struct RecordLiteralExpr {
    /// The record entries in source order.
    pub entries: Vec<RecordLiteralEntry>,
    /// The source span covering the full record literal.
    pub range: SourceRange,
}

/// A Record literal entry: an explicit field or a labeled-lane expansion.
#[derive(Debug, Clone)]
pub enum RecordLiteralEntry {
    /// An explicit Record field.
    Field(RecordLiteralField),
    /// A `**source` labeled-lane expansion.
    Expansion { expr: Expr, range: SourceRange },
}

/// A record field entry.
#[derive(Debug, Clone)]
pub struct RecordLiteralField {
    /// The field label.
    pub label: ProductLabel,
    /// The field value.
    pub value: Expr,
    /// The source span covering the field.
    pub range: SourceRange,
}

/// A nominal record construction expression `Name { label: value, ... }` or `Path.Name { ... }`.
#[derive(Debug, Clone)]
pub struct RecordConstructionExpr {
    /// The target name or path of the constructed type.
    pub target: StaticSymbolRef,
    /// Generic arguments exactly as written on the constructor head.
    ///
    /// `None` means no generic application was written, while `Some([])`
    /// preserves an explicit empty application `Name<> { ... }`. Keeping the
    /// full generic syntax is required for inference holes, variadic
    /// expansions, and static-value arguments.
    pub generic_arguments: Option<Vec<GenericArgumentSyntax>>,
    /// The record entries in source order.
    pub entries: Vec<RecordConstructionEntry>,
    /// The source span covering the whole nominal record construction.
    pub range: SourceRange,
}

/// A nominal record construction entry `label: value`.
#[derive(Debug, Clone)]
pub struct RecordConstructionEntry {
    pub label: String,
    pub label_range: SourceRange,
    pub value: Expr,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct MapLiteralExpr {
    /// The explicit source head whose semantic target must be the canonical
    /// Universe Map declaration.
    pub head: StaticSymbolRef,
    pub type_arguments: Option<Vec<TypeAnnotation>>,
    pub entries: Vec<MapLiteralEntry>,
    pub range: SourceRange,
}

/// `Expansion` reserves a structural seam for Spec F without implementing it.
#[derive(Debug, Clone)]
pub enum MapLiteralEntry {
    Association { key: MapLiteralKey, value: Expr, range: SourceRange },
    Expansion { expr: Expr, range: SourceRange },
}

#[derive(Debug, Clone)]
pub enum MapLiteralKey {
    BareSymbol { name: String, range: SourceRange },
    Computed { expr: Expr, range: SourceRange },
}

#[derive(Debug, Clone)]
pub struct SetLiteralExpr {
    pub entries: Vec<SetLiteralEntry>,
    pub range: SourceRange,
}

/// `Expansion` is reserved for Spec F, parallel to Map literal entries.
#[derive(Debug, Clone)]
pub enum SetLiteralEntry {
    Element { expr: Expr, range: SourceRange },
    Expansion { expr: Expr, range: SourceRange },
}

#[derive(Debug, Clone, PartialEq)]
pub struct BracketLiteralHeadSyntax {
    pub arguments: Vec<GenericArgumentSyntax>,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct BracketLiteralExpr {
    pub head: Option<BracketLiteralHeadSyntax>,
    pub elements: Vec<BracketLiteralElement>,
    pub range: SourceRange,
}

/// A bracket literal element: an evaluated expression or a spread expansion `*expr`.
#[derive(Debug, Clone)]
pub enum BracketLiteralElement {
    Element { expr: Expr, range: SourceRange },
    Expansion { expr: Expr, range: SourceRange },
}

#[derive(Debug, Clone)]
pub struct UnaryExpr {
    pub op: UnaryOp,
    /// The written unary operator token. `None` for generated negation.
    pub op_range: Option<SourceRange>,
    pub expr: Expr,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    IntegerDivide,
    Power,
    Modulo,
    ShiftLeft,
    ShiftRight,
    BitAnd,
    BitXor,
    BitOr,
    Equal,
    Same,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    Compare,
    And,
    Or,
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    /// Unary `+x` — lowers to the `+` getter send.
    Plus,
    /// Unary `-x` — lowers to the `-` getter send.
    Minus,
    /// Prefix `not x` — lowers to the `not` getter send.
    Not,
    /// Prefix `~x` — lowers to the `~` getter send.
    BitNot,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClosureParameter {
    /// The parameter's local binding name.
    pub name: String,
    /// The source span of the parameter name, excluding `*`/`_` markers.
    pub range: SourceRange,
    /// Explicit parameter type annotation, when written in a closure literal.
    pub annotation: Option<TypeAnnotation>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClosureParameters {
    /// Fixed positional parameters, in source order.
    pub fixed: Vec<ClosureParameter>,
    /// Optional terminal positional-rest parameter.
    pub positional_rest: Option<ClosureParameter>,
}

impl ClosureParameters {
    pub fn fixed(names: Vec<String>) -> Self {
        Self {
            fixed: names
                .into_iter()
                .map(|name| ClosureParameter {
                    name,
                    range: SourceRange::default(),
                    annotation: None,
                })
                .collect(),
            positional_rest: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BlockExpr {
    pub params: ClosureParameters,
    pub body: Vec<Statement>,
    pub expr_body: bool,
    /// A compiler-generated block implementing a source `try` clause. Its
    /// explicit returns belong to the enclosing source callable.
    pub is_try_clause: bool,
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct MembershipExpr {
    pub left: Expr,
    pub right: Expr,
    pub negated: bool,
    pub op_range: Option<SourceRange>,
    pub range: SourceRange,
}

/// A semantic type test `subject is T` or `subject is not T`
/// (`docs/spec/lang/typing/type-tests.md` §3).
///
/// The target is a static type form, never a runtime expression. The
/// semantic checker owns its meaning; lowering never dispatches `is`.
#[derive(Debug, Clone)]
pub struct TypeTestExpr {
    /// The tested value expression, evaluated exactly once.
    pub subject: Expr,
    /// The static type form tested against.
    pub target: TypeAnnotation,
    /// `true` for the `is not` spelling.
    pub negated: bool,
    /// Source span of the `is` / `is not` operator tokens.
    pub op_range: SourceRange,
    /// Source span of the whole test.
    pub range: SourceRange,
}

#[derive(Debug, Clone)]
pub struct IsMembershipExpr {
    pub left: Expr,
    pub candidates: Expr,
    pub strict: bool,
    pub negated: bool,
    pub op_range: Option<SourceRange>,
    pub range: SourceRange,
}
