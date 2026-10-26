//! Semantic type and signature presenter for compiler presentation surfaces.
//!
//! Produces structured element streams ([`PortableApiSignatureElementV1`]) and canonical
//! reference tables ([`PortableApiReferenceV1`]) from semantic types and signatures.
//!
//! Implements the requirements of `03-signature-presentation.md` and closes D3, D5, D6, D7, D8:
//! - Exhaustive matching on [`TypeData`] without a wildcard arm.
//! - Canonical reference interning and sorting via [`ReferenceTableBuilder`].
//! - Associated type requirement name lookup via trait surfaces (<I as Iterator>::Item).
//! - Fallback and corrupt snapshot tracking via [`SignaturePresentationReport`].

use std::collections::HashMap;

use phalcom_ast::ast::RestMode;
use phalcom_common::selector::SelectorKind;
use phalcom_compiler_artifact::presentation::{
    PortableApiBinderOwnerV1, PortableApiDeclarationShapeV1, PortableApiFoundationV1, PortableApiGroupRoleV1,
    PortableApiReferenceKindV1, PortableApiReferenceV1, PortableApiSignature, PortableApiSignatureElementV1,
    PortableApiSymbol, PortableApiTargetV1, PortableApiTokenRoleV1,
};
use phalcom_type_meta::identity::{StableDeclarationRef, StableTypeMemberRef, StableVariantRef};

use crate::identity::DeclarationId;
use crate::metadata::stable_identity::to_stable_declaration;
use crate::snapshot::SemanticSnapshot;
use crate::types::id::{KindId, TypeId, TypeParameterId};
use crate::types::kind::KindData;
use crate::types::parameter::{GenericConstraint, GenericSignature, TypeTerm};
use crate::types::store::{
    AnonymousRecordRemainder, AnonymousTupleRemainder, RecordRowTail, StaticArgument, StaticDomainData, TypeData,
    TypeStore,
};

/// Sink for building flat semantic signature element streams.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ElementSink {
    elements: Vec<PortableApiSignatureElementV1>,
}

impl ElementSink {
    /// Creates an empty element sink.
    pub fn new() -> Self {
        Self {
            elements: Vec::new(),
        }
    }

    /// Pushes a styled token into the stream.
    pub fn push_token(
        &mut self,
        role: PortableApiTokenRoleV1,
        text: impl Into<Box<str>>,
        reference: Option<u32>,
    ) {
        self.elements.push(PortableApiSignatureElementV1::Token {
            role,
            text: text.into(),
            reference,
        });
    }

    /// Pushes a language keyword token without references.
    pub fn push_keyword(&mut self, text: impl Into<Box<str>>) {
        self.push_token(PortableApiTokenRoleV1::Keyword, text, None);
    }

    /// Pushes punctuation token without references.
    pub fn push_punctuation(&mut self, text: impl Into<Box<str>>) {
        self.push_token(PortableApiTokenRoleV1::Punctuation, text, None);
    }

    /// Pushes operator token without references.
    pub fn push_operator(&mut self, text: impl Into<Box<str>>) {
        self.push_token(PortableApiTokenRoleV1::Operator, text, None);
    }

    /// Pushes a single space token without references.
    pub fn push_space(&mut self) {
        self.push_token(PortableApiTokenRoleV1::Space, " ", None);
    }

    /// Pushes a line break opportunity rendered as `flat` when unbroken.
    pub fn break_flat(&mut self, flat: impl Into<Box<str>>) {
        self.elements.push(PortableApiSignatureElementV1::Break {
            flat: flat.into(),
        });
    }

    /// Encloses the elements produced by `f` in a layout group.
    pub fn group<F, R>(&mut self, role: PortableApiGroupRoleV1, f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        self.elements.push(PortableApiSignatureElementV1::GroupStart { role });
        let result = f(self);
        self.elements.push(PortableApiSignatureElementV1::GroupEnd);
        result
    }

    /// Appends all elements of `other` to this sink.
    pub fn extend(&mut self, other: ElementSink) {
        self.elements.extend(other.elements);
    }

    /// Returns `true` if the sink contains no elements.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Returns the number of elements in the sink.
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Returns a slice of elements currently in the sink.
    pub fn elements(&self) -> &[PortableApiSignatureElementV1] {
        &self.elements
    }

    /// Returns a mutable slice of elements currently in the sink.
    pub fn elements_mut(&mut self) -> &mut [PortableApiSignatureElementV1] {
        &mut self.elements
    }

    /// Consumes the sink and returns the underlying element vector.
    pub fn into_vec(self) -> Vec<PortableApiSignatureElementV1> {
        self.elements
    }

    /// Consumes the sink and returns a boxed slice of signature elements.
    pub fn into_boxed_slice(self) -> Box<[PortableApiSignatureElementV1]> {
        self.elements.into_boxed_slice()
    }
}

/// Scope mapping generic parameter IDs to presentation target metadata.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BinderScope {
    bindings: HashMap<TypeParameterId, (PortableApiBinderOwnerV1, u32, Box<str>)>,
}

impl BinderScope {
    /// Creates an empty binder scope.
    pub fn empty() -> Self {
        Self {
            bindings: HashMap::new(),
        }
    }

    /// Adds a binding from a [`TypeParameterId`] to its presentation target.
    pub fn insert(
        &mut self,
        param: TypeParameterId,
        owner: PortableApiBinderOwnerV1,
        index: u32,
        name: impl Into<Box<str>>,
    ) {
        self.bindings.insert(param, (owner, index, name.into()));
    }

    /// Looks up a binder's metadata by its ID.
    pub fn get(&self, param: &TypeParameterId) -> Option<&(PortableApiBinderOwnerV1, u32, Box<str>)> {
        self.bindings.get(param)
    }

    /// Constructs a binder scope from a generic signature and owner.
    pub fn from_generic_signature(
        owner: PortableApiBinderOwnerV1,
        generics: &GenericSignature,
        store: &TypeStore,
    ) -> Self {
        let mut scope = Self::empty();
        scope.extend_from_generic_signature(owner, generics, store);
        scope
    }

    /// Extends this binder scope with parameters from a generic signature.
    pub fn extend_from_generic_signature(
        &mut self,
        owner: PortableApiBinderOwnerV1,
        generics: &GenericSignature,
        store: &TypeStore,
    ) {
        for (index, &param_id) in generics.parameters.iter().enumerate() {
            let name = store.type_parameter(param_id).name.clone();
            self.insert(param_id, owner.clone(), index as u32, name);
        }
    }
}

/// Builder and interner for section-level presentation references.
#[derive(Clone, Debug, Default)]
pub struct ReferenceTableBuilder {
    references: Vec<PortableApiReferenceV1>,
    target_to_index: HashMap<PortableApiTargetV1, u32>,
}

impl ReferenceTableBuilder {
    /// Creates a new reference table builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Interns a reference and returns its index in the current builder.
    pub fn intern(&mut self, reference: PortableApiReferenceV1) -> u32 {
        if let Some(&index) = self.target_to_index.get(&reference.target) {
            index
        } else {
            let index = self.references.len() as u32;
            self.target_to_index.insert(reference.target.clone(), index);
            self.references.push(reference);
            index
        }
    }

    /// Returns the number of references interned so far.
    pub fn len(&self) -> usize {
        self.references.len()
    }

    /// Returns `true` if no references have been interned.
    pub fn is_empty(&self) -> bool {
        self.references.is_empty()
    }

    /// Returns a slice of references currently interned.
    pub fn references(&self) -> &[PortableApiReferenceV1] {
        &self.references
    }

    /// Canonicalizes references (sorted by target, deduplicated) and returns
    /// the sorted table along with an index remapping table (`remap[old_index] = new_index`).
    pub fn finish_raw(self) -> (Vec<PortableApiReferenceV1>, Vec<u32>) {
        let old_len = self.references.len();
        let mut indexed_refs: Vec<(usize, PortableApiReferenceV1)> = self.references.into_iter().enumerate().collect();
        indexed_refs.sort_by(|a, b| a.1.target.cmp(&b.1.target));

        let mut canonical_refs = Vec::with_capacity(indexed_refs.len());
        let mut remap = vec![0u32; old_len];

        for (old_idx, reference) in indexed_refs {
            if let Some(last) = canonical_refs.last() {
                if reference.target == (last as &PortableApiReferenceV1).target {
                    remap[old_idx] = (canonical_refs.len() - 1) as u32;
                    continue;
                }
            }
            let new_idx = canonical_refs.len() as u32;
            canonical_refs.push(reference);
            remap[old_idx] = new_idx;
        }

        (canonical_refs, remap)
    }

    /// Remaps reference indices in signature elements using the provided remap table.
    pub fn remap_elements(elements: &mut [PortableApiSignatureElementV1], remap: &[u32]) {
        for elem in elements {
            if let PortableApiSignatureElementV1::Token { reference, .. } = elem {
                if let Some(ref_idx) = reference {
                    if let Some(&new_idx) = remap.get(*ref_idx as usize) {
                        *ref_idx = new_idx;
                    }
                }
            }
        }
    }

    /// Remaps reference indices across all signatures.
    pub fn remap_signatures(signatures: &mut [PortableApiSignature], remap: &[u32]) {
        for sig in signatures {
            Self::remap_elements(&mut sig.elements, remap);
        }
    }

    /// Remaps reference indices across declaration shapes in all symbols.
    pub fn remap_symbols(symbols: &mut [PortableApiSymbol], remap: &[u32]) {
        for sym in symbols {
            match &mut sym.shape {
                PortableApiDeclarationShapeV1::Class {
                    effective_superclass,
                    metaclass,
                    ..
                } => {
                    if let Some(sc) = effective_superclass {
                        if let Some(&new_idx) = remap.get(*sc as usize) {
                            *sc = new_idx;
                        }
                    }
                    if let Some(&new_idx) = remap.get(*metaclass as usize) {
                        *metaclass = new_idx;
                    }
                }
                PortableApiDeclarationShapeV1::Metaclass {
                    instance_class,
                    effective_superclass,
                } => {
                    if let Some(&new_idx) = remap.get(*instance_class as usize) {
                        *instance_class = new_idx;
                    }
                    if let Some(&new_idx) = remap.get(*effective_superclass as usize) {
                        *effective_superclass = new_idx;
                    }
                }
                PortableApiDeclarationShapeV1::Trait { refines } => {
                    for r in refines.iter_mut() {
                        if let Some(&new_idx) = remap.get(*r as usize) {
                            *r = new_idx;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Finalizes the builder by sorting and deduplicating references and updating
    /// references in elements in-place.
    pub fn finish_elements(self, elements: &mut [PortableApiSignatureElementV1]) -> Vec<PortableApiReferenceV1> {
        let (refs, remap) = self.finish_raw();
        Self::remap_elements(elements, &remap);
        refs
    }

    /// Finalizes the builder by sorting and deduplicating references and updating
    /// references in signatures and symbols in-place.
    pub fn finish(
        self,
        signatures: &mut [PortableApiSignature],
        symbols: &mut [PortableApiSymbol],
    ) -> Vec<PortableApiReferenceV1> {
        let (refs, remap) = self.finish_raw();
        Self::remap_signatures(signatures, &remap);
        Self::remap_symbols(symbols, &remap);
        refs
    }
}

/// Diagnostic report accounting for unresolved names or fallback placeholders.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SignaturePresentationReport {
    /// Number of associated type projections whose declared name could not be resolved.
    pub unresolved_associated_names: u32,
    /// Number of generic type parameters not bound in the active scope.
    pub unbound_type_parameters: u32,
    /// Number of unrepresented intrinsic or lambda forms replaced by defined placeholders.
    pub fallback_placeholders: u32,
}

impl SignaturePresentationReport {
    /// Creates a report with all counters initialized to zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if no fallbacks, unbound parameters, or unresolved names occurred.
    pub fn is_clean(&self) -> bool {
        self.unresolved_associated_names == 0
            && self.unbound_type_parameters == 0
            && self.fallback_placeholders == 0
    }

    /// Total count of all fallback occurrences.
    pub fn total_fallbacks(&self) -> u32 {
        self.unresolved_associated_names + self.unbound_type_parameters + self.fallback_placeholders
    }
}

/// Canonical semantic type and signature presenter.
pub struct SemanticTypePresenter<'s> {
    /// Underlying type store.
    pub store: &'s TypeStore,
    /// Snapshot providing trait surface lookup and declaration metadata.
    pub snapshot: &'s SemanticSnapshot,
    /// Current generic parameter scope.
    pub scope: BinderScope,
    /// Reference table interner.
    pub references: &'s mut ReferenceTableBuilder,
    /// Diagnostic fallback report.
    pub report: &'s mut SignaturePresentationReport,
}

impl<'s> SemanticTypePresenter<'s> {
    /// Creates a new presenter borrowing required compiler context.
    pub fn new(
        store: &'s TypeStore,
        snapshot: &'s SemanticSnapshot,
        scope: BinderScope,
        references: &'s mut ReferenceTableBuilder,
        report: &'s mut SignaturePresentationReport,
    ) -> Self {
        Self {
            store,
            snapshot,
            scope,
            references,
            report,
        }
    }

    /// Emits a generic [`TypeTerm`] into the element sink.
    pub fn type_term(&mut self, term: &TypeTerm, out: &mut ElementSink) {
        match term {
            TypeTerm::Canonical(ty) => self.type_id(*ty, out),
            TypeTerm::SelfType(_) => {
                out.push_token(PortableApiTokenRoleV1::Receiver, "Self", None);
            }
            TypeTerm::Infer(_) => {
                out.push_token(PortableApiTokenRoleV1::NominalType, "_", None);
            }
        }
    }

    /// Emits a canonical type into the element sink.
    ///
    /// Matches all 28 variants of [`TypeData`] exhaustively without a wildcard arm (Rule 03 §2.2).
    pub fn type_id(&mut self, ty: TypeId, out: &mut ElementSink) {
        match self.store.get(ty) {
            TypeData::Never => {
                let target = PortableApiTargetV1::Foundation(PortableApiFoundationV1::Never);
                let ref_idx = self.references.intern(PortableApiReferenceV1 {
                    target,
                    display_name: "Never".into(),
                    qualified_name: "Never".into(),
                    kind: PortableApiReferenceKindV1::Foundation,
                });
                out.push_token(PortableApiTokenRoleV1::NominalType, "Never", Some(ref_idx));
            }
            TypeData::Unit => {
                let target = PortableApiTargetV1::Foundation(PortableApiFoundationV1::Unit);
                let ref_idx = self.references.intern(PortableApiReferenceV1 {
                    target,
                    display_name: "Unit".into(),
                    qualified_name: "Unit".into(),
                    kind: PortableApiReferenceKindV1::Foundation,
                });
                out.push_token(PortableApiTokenRoleV1::NominalType, "Unit", Some(ref_idx));
            }
            TypeData::ClassObject { declaration } => {
                let stable_decl = to_stable_declaration(declaration);
                let display_name = format!("{} class", declaration.name).into_boxed_str();
                let qual_decl = format_qualified_declaration(&stable_decl);
                let qualified_name = format!("{qual_decl} class").into_boxed_str();
                let target = PortableApiTargetV1::Metaclass(stable_decl);
                let ref_idx = self.references.intern(PortableApiReferenceV1 {
                    target,
                    display_name: display_name.clone(),
                    qualified_name,
                    kind: PortableApiReferenceKindV1::Metaclass,
                });
                out.push_token(PortableApiTokenRoleV1::NominalType, display_name, Some(ref_idx));
            }
            TypeData::Nominal { declaration } => {
                if declaration.name.as_ref() == "Any" && declaration.module.path.components().is_empty() {
                    let target = PortableApiTargetV1::Foundation(PortableApiFoundationV1::Any);
                    let ref_idx = self.references.intern(PortableApiReferenceV1 {
                        target,
                        display_name: "Any".into(),
                        qualified_name: "Any".into(),
                        kind: PortableApiReferenceKindV1::Foundation,
                    });
                    out.push_token(PortableApiTokenRoleV1::NominalType, "Any", Some(ref_idx));
                } else {
                    let stable_decl = to_stable_declaration(declaration);
                    let display_name = declaration.name.to_string().into_boxed_str();
                    let qualified_name = format_qualified_declaration(&stable_decl);
                    let kind = declaration_reference_kind(self.snapshot, declaration);
                    let target = PortableApiTargetV1::Declaration(stable_decl);
                    let ref_idx = self.references.intern(PortableApiReferenceV1 {
                        target,
                        display_name: display_name.clone(),
                        qualified_name,
                        kind,
                    });
                    out.push_token(PortableApiTokenRoleV1::NominalType, display_name, Some(ref_idx));
                }
            }
            TypeData::StaticDomainForm { domain } => match self.store.static_domain(*domain) {
                Some(StaticDomainData::ConstInt) => {
                    out.push_token(PortableApiTokenRoleV1::NominalType, "ConstInt", None);
                }
                Some(StaticDomainData::Nominal { declaration }) => {
                    let stable_decl = to_stable_declaration(declaration);
                    let display_name = declaration.name.to_string().into_boxed_str();
                    let qualified_name = format_qualified_declaration(&stable_decl);
                    let target = PortableApiTargetV1::Declaration(stable_decl);
                    let ref_idx = self.references.intern(PortableApiReferenceV1 {
                        target,
                        display_name: display_name.clone(),
                        qualified_name,
                        kind: PortableApiReferenceKindV1::Data,
                    });
                    out.push_token(PortableApiTokenRoleV1::NominalType, display_name, Some(ref_idx));
                }
                Some(StaticDomainData::Associated { declaration, .. }) => {
                    let display_name = declaration.name.to_string().into_boxed_str();
                    out.push_token(PortableApiTokenRoleV1::NominalType, display_name, None);
                    self.report.fallback_placeholders += 1;
                }
                None => {
                    self.report.fallback_placeholders += 1;
                    out.push_token(
                        PortableApiTokenRoleV1::NominalType,
                        format!("StaticDomain({domain:?})"),
                        None,
                    );
                }
            },
            TypeData::Applied { origin, arguments } => {
                self.type_id(*origin, out);
                if !arguments.is_empty() {
                    out.group(PortableApiGroupRoleV1::TypeArguments, |out| {
                        out.push_punctuation("<");
                        for (i, argument) in arguments.iter().enumerate() {
                            if i > 0 {
                                out.push_punctuation(",");
                                out.push_space();
                            }
                            match argument {
                                StaticArgument::Term(term) => self.type_id(*term, out),
                                StaticArgument::RecordRow(row) => {
                                    out.push_token(PortableApiTokenRoleV1::NominalType, format!("{row:?}"), None);
                                    self.report.fallback_placeholders += 1;
                                }
                                StaticArgument::DynamicType => {
                                    let target = PortableApiTargetV1::Foundation(PortableApiFoundationV1::Dynamic);
                                    let ref_idx = self.references.intern(PortableApiReferenceV1 {
                                        target,
                                        display_name: "Dynamic".into(),
                                        qualified_name: "Dynamic".into(),
                                        kind: PortableApiReferenceKindV1::Foundation,
                                    });
                                    out.push_token(PortableApiTokenRoleV1::NominalType, "Dynamic", Some(ref_idx));
                                }
                            }
                        }
                        out.push_punctuation(">");
                    });
                }
            }
            TypeData::ExactCase { variant, enum_type } => {
                let variant_id = self.store.variant_identity(*variant);
                let owner_decl = to_stable_declaration(&variant_id.owner);
                let selector_str = variant_id.selector.encode().into_boxed_str();
                let target = PortableApiTargetV1::Variant(StableVariantRef {
                    owner: owner_decl.clone(),
                    selector: selector_str.clone(),
                });
                let display_name = format!("{}::{}", variant_id.owner.name, selector_str).into_boxed_str();
                let qual_owner = format_qualified_declaration(&owner_decl);
                let qualified_name = format!("{qual_owner}.{selector_str}").into_boxed_str();
                let ref_idx = self.references.intern(PortableApiReferenceV1 {
                    target,
                    display_name: display_name.clone(),
                    qualified_name,
                    kind: PortableApiReferenceKindV1::Variant,
                });
                out.push_token(PortableApiTokenRoleV1::NominalType, "ExactCase", None);
                out.push_punctuation("<");
                out.push_token(PortableApiTokenRoleV1::Member, display_name, Some(ref_idx));
                out.push_punctuation(",");
                out.push_space();
                self.type_id(*enum_type, out);
                out.push_punctuation(">");
            }
            TypeData::Union(types) => {
                for (i, &t) in types.iter().enumerate() {
                    if i > 0 {
                        out.push_space();
                        out.push_operator("|");
                        out.push_space();
                    }
                    self.type_id(t, out);
                }
            }
            TypeData::Tuple(tuple) => {
                out.push_punctuation("(");
                for (i, elem) in tuple.elements.iter().enumerate() {
                    if i > 0 {
                        out.push_punctuation(",");
                        out.push_space();
                    }
                    if let Some(ref l) = elem.label {
                        out.push_token(PortableApiTokenRoleV1::Member, l.clone(), None);
                        out.push_punctuation(":");
                        out.push_space();
                    }
                    self.type_id(elem.ty, out);
                }
                match tuple.positional_remainder {
                    AnonymousTupleRemainder::None => {}
                    AnonymousTupleRemainder::Unconstrained => {
                        if !tuple.elements.is_empty() {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        out.push_punctuation("*:");
                    }
                    AnonymousTupleRemainder::Typed(t) => {
                        if !tuple.elements.is_empty() {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        out.push_punctuation("*:");
                        out.push_space();
                        self.type_id(t, out);
                    }
                }
                match tuple.labeled_remainder {
                    AnonymousTupleRemainder::None => {}
                    AnonymousTupleRemainder::Unconstrained => {
                        if !tuple.elements.is_empty()
                            || !matches!(tuple.positional_remainder, AnonymousTupleRemainder::None)
                        {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        out.push_punctuation("**:");
                    }
                    AnonymousTupleRemainder::Typed(t) => {
                        if !tuple.elements.is_empty()
                            || !matches!(tuple.positional_remainder, AnonymousTupleRemainder::None)
                        {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        out.push_punctuation("**:");
                        out.push_space();
                        self.type_id(t, out);
                    }
                }
                out.push_punctuation(")");
            }
            TypeData::Record(row_id) => {
                let row = self.store.record_row(*row_id);
                out.push_punctuation("{");
                let mut first = true;
                for f in row.fields.iter() {
                    if !first {
                        out.push_punctuation(",");
                        out.push_space();
                    }
                    first = false;
                    let opt = if f.presence.is_optional() { "?" } else { "" };
                    match &f.key {
                        crate::field_key::FieldKey::Symbol(name) => {
                            out.push_token(PortableApiTokenRoleV1::Member, format!("{name}{opt}"), None);
                        }
                        other => {
                            out.push_token(PortableApiTokenRoleV1::Member, format!("[{other}]{opt}"), None);
                        }
                    }
                    out.push_punctuation(":");
                    out.push_space();
                    self.type_id(f.ty, out);
                }
                match row.tail {
                    RecordRowTail::Closed => {}
                    RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => {
                        if !first {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        let k_str = self.store.format_type(key_type);
                        if k_str == "FieldKey" || k_str == "Symbol | String | Int | Bool" {
                            out.push_punctuation("...");
                        } else {
                            out.push_punctuation("**[");
                            self.type_id(key_type, out);
                            out.push_punctuation("]:");
                            out.push_space();
                            out.push_punctuation("...");
                        }
                    }
                    RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                        if !first {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        let k_str = self.store.format_type(key_type);
                        if k_str == "FieldKey" || k_str == "Symbol | String | Int | Bool" {
                            out.push_punctuation("**:");
                            out.push_space();
                            self.type_id(value_type, out);
                        } else {
                            out.push_punctuation("**[");
                            self.type_id(key_type, out);
                            out.push_punctuation("]:");
                            out.push_space();
                            self.type_id(value_type, out);
                        }
                    }
                    RecordRowTail::Parameter(p) => {
                        if !first {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        out.push_punctuation("**");
                        let param_name = self.store.type_parameter(p).name.clone();
                        out.push_token(PortableApiTokenRoleV1::TypeParameter, param_name, None);
                    }
                    RecordRowTail::Projection(proj) => {
                        if !first {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        out.push_punctuation("**");
                        self.type_id(proj, out);
                    }
                }
                out.push_punctuation("}");
            }
            TypeData::TypePack(elements) => {
                out.push_punctuation("[");
                for (i, &t) in elements.iter().enumerate() {
                    if i > 0 {
                        out.push_punctuation(",");
                        out.push_space();
                    }
                    self.type_id(t, out);
                }
                out.push_punctuation("]");
            }
            TypeData::LabeledTypePack(elements) => {
                out.push_punctuation("[");
                for (i, elem) in elements.iter().enumerate() {
                    if i > 0 {
                        out.push_punctuation(",");
                        out.push_space();
                    }
                    out.push_token(PortableApiTokenRoleV1::Member, elem.label.clone(), None);
                    out.push_punctuation(":");
                    out.push_space();
                    self.type_id(elem.element, out);
                }
                out.push_punctuation("]");
            }
            TypeData::CompleteTypePack { positionals, labeled } => {
                out.push_token(PortableApiTokenRoleV1::NominalType, "CompleteTypePack", None);
                out.push_punctuation("(");
                self.type_id(*positionals, out);
                out.push_punctuation(",");
                out.push_space();
                self.type_id(*labeled, out);
                out.push_punctuation(")");
            }
            TypeData::TypePackConcat(segments) => {
                out.push_token(PortableApiTokenRoleV1::NominalType, "TypePackConcat", None);
                out.push_punctuation("(");
                for (i, &segment) in segments.iter().enumerate() {
                    if i > 0 {
                        out.push_space();
                        out.push_operator("++");
                        out.push_space();
                    }
                    self.type_id(segment, out);
                }
                out.push_punctuation(")");
            }
            TypeData::LabeledTypePackConcat(segments) => {
                out.push_token(PortableApiTokenRoleV1::NominalType, "LabeledTypePackConcat", None);
                out.push_punctuation("(");
                for (i, &segment) in segments.iter().enumerate() {
                    if i > 0 {
                        out.push_space();
                        out.push_operator("++");
                        out.push_space();
                    }
                    self.type_id(segment, out);
                }
                out.push_punctuation(")");
            }
            TypeData::TupleFromPacks { positionals, labeled } => {
                out.push_token(PortableApiTokenRoleV1::NominalType, "TupleFromPacks", None);
                out.push_punctuation("(");
                self.type_id(*positionals, out);
                out.push_punctuation(",");
                out.push_space();
                self.type_id(*labeled, out);
                out.push_punctuation(")");
            }
            TypeData::Pack(pack) => {
                out.push_token(PortableApiTokenRoleV1::NominalType, "Pack", None);
                out.push_punctuation("<");
                for (i, elem) in pack.elements.iter().enumerate() {
                    if i > 0 {
                        out.push_punctuation(",");
                        out.push_space();
                    }
                    if let Some(ref l) = elem.label {
                        out.push_token(PortableApiTokenRoleV1::Member, l.clone(), None);
                        out.push_punctuation(":");
                        out.push_space();
                    }
                    self.type_id(elem.ty, out);
                }
                out.push_punctuation(">");
            }
            TypeData::PackFromPacks { positionals, labeled } => {
                out.push_token(PortableApiTokenRoleV1::NominalType, "PackFromPacks", None);
                out.push_punctuation("(");
                self.type_id(*positionals, out);
                out.push_punctuation(",");
                out.push_space();
                self.type_id(*labeled, out);
                out.push_punctuation(")");
            }
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                out.push_token(PortableApiTokenRoleV1::NominalType, "CallableFromPacks", None);
                out.push_punctuation("(");
                self.type_id(*positionals, out);
                out.push_punctuation(",");
                out.push_space();
                self.type_id(*labeled, out);
                out.push_punctuation(",");
                out.push_space();
                self.type_id(*return_type, out);
                out.push_punctuation(")");
            }
            TypeData::Callable(callable) => {
                out.group(PortableApiGroupRoleV1::FunctionType, |out| {
                    out.push_punctuation("(");
                    for (i, p) in callable.parameters.iter().enumerate() {
                        if i > 0 {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        match p.rest {
                            RestMode::None => {}
                            RestMode::Positional => out.push_punctuation("..."),
                            RestMode::Labeled => out.push_punctuation("...#"),
                            RestMode::Complete => out.push_punctuation("...*"),
                        }
                        if let Some(ref l) = p.label {
                            out.push_token(PortableApiTokenRoleV1::Parameter, l.clone(), None);
                            out.push_punctuation(":");
                            out.push_space();
                        }
                        self.type_id(p.ty, out);
                    }
                    out.push_punctuation(")");
                    out.push_space();
                    out.push_operator("->");
                    out.push_space();
                    self.type_id(callable.return_type, out);
                });
            }
            TypeData::Family(fid) => {
                let family = self.store.get_family(*fid);
                out.push_keyword("family");
                out.push_space();
                out.push_punctuation("{");
                for (i, m) in family.members.iter().enumerate() {
                    if i > 0 {
                        out.push_punctuation(";");
                        out.push_space();
                    }
                    let kind_str = match m.operation.kind {
                        SelectorKind::Method => "method",
                        SelectorKind::Getter => "getter",
                        SelectorKind::Setter => "setter",
                        SelectorKind::SubscriptGet => "subscript_get",
                        SelectorKind::SubscriptSet => "subscript_set",
                    };
                    out.push_token(PortableApiTokenRoleV1::Member, kind_str, None);
                    if m.operation.kind == SelectorKind::Method {
                        let slots = m
                            .operation
                            .slots
                            .iter()
                            .map(|s| match s {
                                phalcom_common::selector::SelectorSlot::Positional => "_",
                                phalcom_common::selector::SelectorSlot::Label(l) => l.as_str(),
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        out.push_punctuation("(");
                        out.push_token(PortableApiTokenRoleV1::Parameter, slots, None);
                        out.push_punctuation(")");
                    }
                    out.push_punctuation(":");
                    out.push_space();
                    self.type_id(m.ty, out);
                }
                out.push_punctuation("}");
            }
            TypeData::Parameter(param_id) => {
                if let Some((owner, index, name)) = self.scope.get(param_id) {
                    let target = PortableApiTargetV1::TypeParameter {
                        owner: owner.clone(),
                        index: *index,
                        name: name.clone(),
                    };
                    let owner_qual = match owner {
                        PortableApiBinderOwnerV1::Declaration(decl) => format_qualified_declaration(decl),
                        PortableApiBinderOwnerV1::Callable(call) => match &call.owner {
                            phalcom_type_meta::identity::StableCallableOwnerRef::Declaration(d) => {
                                format!("{}.{}", format_qualified_declaration(d), call.selector).into_boxed_str()
                            }
                            phalcom_type_meta::identity::StableCallableOwnerRef::Variant(v) => format!(
                                "{}.{}.{}",
                                format_qualified_declaration(&v.owner),
                                v.selector,
                                call.selector
                            )
                            .into_boxed_str(),
                            phalcom_type_meta::identity::StableCallableOwnerRef::Conformance(c) => {
                                format!("{}.impl#{}.{}", c.module.path.join("."), c.local_id, call.selector)
                                    .into_boxed_str()
                            }
                        },
                    };
                    let qualified_name = format!("{owner_qual}.{name}").into_boxed_str();
                    let ref_idx = self.references.intern(PortableApiReferenceV1 {
                        target,
                        display_name: name.clone(),
                        qualified_name,
                        kind: PortableApiReferenceKindV1::TypeParameter,
                    });
                    out.push_token(PortableApiTokenRoleV1::TypeParameter, name.clone(), Some(ref_idx));
                } else {
                    self.report.unbound_type_parameters += 1;
                    let name = self.store.type_parameter(*param_id).name.clone();
                    out.push_token(PortableApiTokenRoleV1::TypeParameter, name, None);
                }
            }
            TypeData::Lambda(_) => {
                self.report.fallback_placeholders += 1;
                out.push_token(PortableApiTokenRoleV1::NominalType, "[TypeLambda]", None);
            }
            TypeData::SelfType(_) => {
                out.push_token(PortableApiTokenRoleV1::Receiver, "Self", None);
            }
            TypeData::AssociatedProjection(projection) => {
                out.push_punctuation("<");
                self.type_id(projection.subject, out);
                out.push_space();
                out.push_keyword("as");
                out.push_space();
                let trait_decl = &projection.trait_ref.declaration;
                let stable_owner = to_stable_declaration(trait_decl);
                let trait_display = trait_decl.name.to_string().into_boxed_str();
                let trait_qual = format_qualified_declaration(&stable_owner);
                let trait_target = PortableApiTargetV1::Declaration(stable_owner.clone());
                let trait_ref_idx = self.references.intern(PortableApiReferenceV1 {
                    target: trait_target,
                    display_name: trait_display.clone(),
                    qualified_name: trait_qual.clone(),
                    kind: PortableApiReferenceKindV1::Trait,
                });
                out.push_token(PortableApiTokenRoleV1::NominalType, trait_display, Some(trait_ref_idx));
                if !projection.trait_ref.arguments.is_empty() {
                    out.group(PortableApiGroupRoleV1::TypeArguments, |out| {
                        out.push_punctuation("<");
                        for (i, arg) in projection.trait_ref.arguments.iter().enumerate() {
                            if i > 0 {
                                out.push_punctuation(",");
                                out.push_space();
                            }
                            self.type_id(*arg, out);
                        }
                        out.push_punctuation(">");
                    });
                }
                out.push_punctuation(">::");
                let member_name = self
                    .snapshot
                    .trait_surfaces
                    .get(&projection.trait_ref.declaration)
                    .and_then(|s| s.associated_type(&projection.requirement))
                    .map(|r| r.name.clone());

                if let Some(name) = member_name {
                    let target = PortableApiTargetV1::AssociatedType {
                        owner: stable_owner,
                        name: name.clone(),
                    };
                    let qual = format!("{trait_qual}.{name}").into_boxed_str();
                    let ref_idx = self.references.intern(PortableApiReferenceV1 {
                        target,
                        display_name: name.clone(),
                        qualified_name: qual,
                        kind: PortableApiReferenceKindV1::AssociatedType,
                    });
                    out.push_token(PortableApiTokenRoleV1::Member, name, Some(ref_idx));
                } else {
                    self.report.unresolved_associated_names += 1;
                    let fallback = format!("Item#{}", projection.requirement.index).into_boxed_str();
                    out.push_token(PortableApiTokenRoleV1::Member, fallback, None);
                }
            }
            TypeData::TypeMemberProjection(projection) => {
                let subject_decl = match &projection.subject {
                    crate::types::type_member::ProjectionSubject::Type(ty) => {
                        self.type_id(*ty, out);
                        if let TypeData::Nominal { declaration } = self.store.get(*ty) {
                            Some(declaration.clone())
                        } else {
                            None
                        }
                    }
                    crate::types::type_member::ProjectionSubject::RecordRow(r) => {
                        out.push_token(PortableApiTokenRoleV1::NominalType, format!("{r:?}"), None);
                        self.report.fallback_placeholders += 1;
                        None
                    }
                };
                out.push_punctuation("::");
                let member_name = projection.selector.name().to_string().into_boxed_str();
                let owner_decl = projection.source_declaration.as_ref().map(|d| d.owner.clone()).or(subject_decl);
                if let Some(owner) = owner_decl {
                    let stable_owner = to_stable_declaration(&owner);
                    let target = PortableApiTargetV1::TypeMember(StableTypeMemberRef {
                        owner: stable_owner.clone(),
                        selector: member_name.clone(),
                    });
                    let owner_qual = format_qualified_declaration(&stable_owner);
                    let qual = format!("{owner_qual}.{member_name}").into_boxed_str();
                    let ref_idx = self.references.intern(PortableApiReferenceV1 {
                        target,
                        display_name: member_name.clone(),
                        qualified_name: qual,
                        kind: PortableApiReferenceKindV1::AssociatedType,
                    });
                    out.push_token(PortableApiTokenRoleV1::Member, member_name, Some(ref_idx));
                } else {
                    out.push_token(PortableApiTokenRoleV1::Member, member_name, None);
                }
                if !projection.arguments.is_empty() {
                    out.group(PortableApiGroupRoleV1::TypeArguments, |out| {
                        out.push_punctuation("<");
                        for (i, arg) in projection.arguments.iter().enumerate() {
                            if i > 0 {
                                out.push_punctuation(",");
                                out.push_space();
                            }
                            match arg {
                                crate::types::type_member::TypeMemberArgument::Type(ty) => self.type_id(*ty, out),
                                crate::types::type_member::TypeMemberArgument::Const(
                                    crate::types::type_member::ConstTerm::Int(i),
                                ) => {
                                    out.push_token(PortableApiTokenRoleV1::Literal, i.to_string(), None);
                                }
                                crate::types::type_member::TypeMemberArgument::RecordRow(r) => {
                                    out.push_token(PortableApiTokenRoleV1::NominalType, format!("{r:?}"), None);
                                    self.report.fallback_placeholders += 1;
                                }
                            }
                        }
                        out.push_punctuation(">");
                    });
                }
            }
            TypeData::ConstInt(value) => {
                out.push_token(PortableApiTokenRoleV1::Literal, value.to_string(), None);
            }
            TypeData::StaticData(term) => {
                let display_name = if let Some(ctor_data) = self.store.static_constructor(term.constructor) {
                    format!("{}::{}", ctor_data.declaration.name, ctor_data.case_name).into_boxed_str()
                } else {
                    self.report.fallback_placeholders += 1;
                    format!("StaticData({:?}, {:?})", term.domain, term.constructor).into_boxed_str()
                };
                out.push_token(PortableApiTokenRoleV1::Literal, display_name, None);
                if !term.arguments.is_empty() {
                    out.push_punctuation("(");
                    for (i, arg) in term.arguments.iter().enumerate() {
                        if i > 0 {
                            out.push_punctuation(",");
                            out.push_space();
                        }
                        match arg {
                            StaticArgument::Term(t) => self.type_id(*t, out),
                            StaticArgument::RecordRow(r) => {
                                out.push_token(PortableApiTokenRoleV1::NominalType, format!("{r:?}"), None);
                                self.report.fallback_placeholders += 1;
                            }
                            StaticArgument::DynamicType => {
                                out.push_token(PortableApiTokenRoleV1::NominalType, "Dynamic", None);
                            }
                        }
                    }
                    out.push_punctuation(")");
                }
            }
        }
    }

    /// Emits a kind term into the element sink.
    pub fn kind(&mut self, kind: KindId, out: &mut ElementSink) {
        match self.store.get_kind(kind) {
            KindData::Type => {
                let target = PortableApiTargetV1::Foundation(PortableApiFoundationV1::Type);
                let ref_idx = self.references.intern(PortableApiReferenceV1 {
                    target,
                    display_name: "Type".into(),
                    qualified_name: "Type".into(),
                    kind: PortableApiReferenceKindV1::Kind,
                });
                out.push_token(PortableApiTokenRoleV1::Kind, "Type", Some(ref_idx));
            }
            KindData::RecordRow => {
                out.push_token(PortableApiTokenRoleV1::Kind, "RecordRow", None);
            }
            KindData::TypePack => {
                out.push_token(PortableApiTokenRoleV1::Kind, "TypePack", None);
            }
            KindData::LabeledTypePack => {
                out.push_token(PortableApiTokenRoleV1::Kind, "LabeledTypePack", None);
            }
            KindData::CompleteTypePack => {
                out.push_token(PortableApiTokenRoleV1::Kind, "CompleteTypePack", None);
            }
            KindData::Arrow { parameters, result } => {
                let result_kind = *result;
                match parameters.as_ref() {
                    [single] if !matches!(self.store.get_kind(*single), KindData::Arrow { .. }) => {
                        self.kind(*single, out);
                        out.push_space();
                        out.push_operator("->");
                        out.push_space();
                        self.kind(result_kind, out);
                    }
                    params => {
                        out.push_punctuation("(");
                        for (i, &p) in params.iter().enumerate() {
                            if i > 0 {
                                out.push_punctuation(",");
                                out.push_space();
                            }
                            self.kind(p, out);
                        }
                        out.push_punctuation(")");
                        out.push_space();
                        out.push_operator("->");
                        out.push_space();
                        self.kind(result_kind, out);
                    }
                }
            }
            KindData::StaticDomain(domain_id) => match self.store.static_domain(*domain_id) {
                Some(StaticDomainData::ConstInt) => {
                    out.push_token(PortableApiTokenRoleV1::Kind, "StaticDomain(ConstInt)", None);
                }
                Some(StaticDomainData::Nominal { declaration }) => {
                    out.push_token(
                        PortableApiTokenRoleV1::Kind,
                        format!("StaticDomain({})", declaration.name),
                        None,
                    );
                }
                Some(StaticDomainData::Associated { declaration, .. }) => {
                    out.push_token(
                        PortableApiTokenRoleV1::Kind,
                        format!("StaticDomain({})", declaration.name),
                        None,
                    );
                }
                None => {
                    out.push_token(
                        PortableApiTokenRoleV1::Kind,
                        format!("StaticDomain({domain_id:?})"),
                        None,
                    );
                }
            },
        }
    }

    /// Emits a single [`GenericConstraint`] inside a [`PortableApiGroupRoleV1::Constraint`] group.
    pub fn constraint(&mut self, c: &GenericConstraint, out: &mut ElementSink) {
        out.group(PortableApiGroupRoleV1::Constraint, |out| match c {
            GenericConstraint::Conforms { subject, trait_ref } => {
                self.type_term(subject, out);
                out.push_space();
                out.push_operator("|=");
                out.push_space();

                let trait_decl = &trait_ref.declaration;
                let stable_owner = to_stable_declaration(trait_decl);
                let trait_display = trait_decl.name.to_string().into_boxed_str();
                let trait_qual = format_qualified_declaration(&stable_owner);
                let trait_target = PortableApiTargetV1::Declaration(stable_owner);
                let ref_idx = self.references.intern(PortableApiReferenceV1 {
                    target: trait_target,
                    display_name: trait_display.clone(),
                    qualified_name: trait_qual,
                    kind: PortableApiReferenceKindV1::Trait,
                });
                out.push_token(PortableApiTokenRoleV1::NominalType, trait_display, Some(ref_idx));

                if !trait_ref.arguments.is_empty() {
                    out.group(PortableApiGroupRoleV1::TypeArguments, |out| {
                        out.push_punctuation("<");
                        for (i, arg) in trait_ref.arguments.iter().enumerate() {
                            if i > 0 {
                                out.push_punctuation(",");
                                out.push_space();
                            }
                            self.type_id(*arg, out);
                        }
                        out.push_punctuation(">");
                    });
                }
            }
            GenericConstraint::Subtype { lower, upper } => {
                self.type_term(lower, out);
                out.push_space();
                out.push_operator("<:");
                out.push_space();
                self.type_term(upper, out);
            }
            GenericConstraint::Equivalent { left, right } => {
                self.type_term(left, out);
                out.push_space();
                out.push_operator("==");
                out.push_space();
                self.type_term(right, out);
            }
        });
    }

    /// Emits generic parameters `<T: Type, ...>` inside a [`PortableApiGroupRoleV1::GenericParameters`] group.
    pub fn generic_parameters(&mut self, g: &GenericSignature, out: &mut ElementSink) {
        if g.parameters.is_empty() {
            return;
        }
        out.group(PortableApiGroupRoleV1::GenericParameters, |out| {
            out.push_punctuation("<");
            for (index, &param_id) in g.parameters.iter().enumerate() {
                if index > 0 {
                    out.push_punctuation(",");
                    out.break_flat(" ");
                }
                out.group(PortableApiGroupRoleV1::GenericParameter, |out| {
                    if let Some((owner, idx, name)) = self.scope.get(&param_id) {
                        let target = PortableApiTargetV1::TypeParameter {
                            owner: owner.clone(),
                            index: *idx,
                            name: name.clone(),
                        };
                        let owner_qual = match owner {
                            PortableApiBinderOwnerV1::Declaration(decl) => format_qualified_declaration(decl),
                            PortableApiBinderOwnerV1::Callable(call) => match &call.owner {
                                phalcom_type_meta::identity::StableCallableOwnerRef::Declaration(d) => {
                                    format!("{}.{}", format_qualified_declaration(d), call.selector).into_boxed_str()
                                }
                                phalcom_type_meta::identity::StableCallableOwnerRef::Variant(v) => format!(
                                    "{}.{}.{}",
                                    format_qualified_declaration(&v.owner),
                                    v.selector,
                                    call.selector
                                )
                                .into_boxed_str(),
                                phalcom_type_meta::identity::StableCallableOwnerRef::Conformance(c) => {
                                    format!("{}.impl#{}.{}", c.module.path.join("."), c.local_id, call.selector)
                                        .into_boxed_str()
                                }
                            },
                        };
                        let qualified_name = format!("{owner_qual}.{name}").into_boxed_str();
                        let ref_idx = self.references.intern(PortableApiReferenceV1 {
                            target,
                            display_name: name.clone(),
                            qualified_name,
                            kind: PortableApiReferenceKindV1::TypeParameter,
                        });
                        out.push_token(PortableApiTokenRoleV1::TypeParameter, name.clone(), Some(ref_idx));
                    } else {
                        self.report.unbound_type_parameters += 1;
                        let name = self.store.type_parameter(param_id).name.clone();
                        out.push_token(PortableApiTokenRoleV1::TypeParameter, name, None);
                    }

                    if let Some(&param_kind) = g.parameter_kinds.get(index) {
                        out.push_punctuation(":");
                        out.push_space();
                        self.kind(param_kind, out);
                    }
                });
            }
            out.push_punctuation(">");
        });
    }

    /// Emits an optional `where` clause inside a [`PortableApiGroupRoleV1::WhereClause`] group.
    pub fn where_clause(&mut self, g: Option<&GenericSignature>, out: &mut ElementSink) {
        let Some(generics) = g.filter(|g| !g.constraints.is_empty()) else {
            return;
        };
        out.group(PortableApiGroupRoleV1::WhereClause, |out| {
            out.push_keyword("where");
            out.push_space();
            for (i, constraint) in generics.constraints.iter().enumerate() {
                if i > 0 {
                    out.push_punctuation(",");
                    out.break_flat(" ");
                }
                self.constraint(constraint, out);
            }
        });
    }
}

/// Helper formatting a fully qualified module and declaration dotted path.
pub(crate) fn format_qualified_declaration(decl: &StableDeclarationRef) -> Box<str> {
    let module_str = decl.module.path.join(".");
    let path_str = decl.path.join(".");
    if module_str.is_empty() {
        path_str.into_boxed_str()
    } else if path_str.is_empty() {
        module_str.into_boxed_str()
    } else {
        format!("{module_str}.{path_str}").into_boxed_str()
    }
}

/// Helper resolving coarse reference kind from snapshot declaration tables.
pub(crate) fn declaration_reference_kind(snapshot: &SemanticSnapshot, decl_id: &DeclarationId) -> PortableApiReferenceKindV1 {
    if snapshot.trait_headers.contains(decl_id) || snapshot.trait_surfaces.contains(decl_id) {
        PortableApiReferenceKindV1::Trait
    } else if snapshot.data_semantics.data_decls.contains_key(decl_id) || snapshot.enum_semantics.enum_info(decl_id).is_some() {
        PortableApiReferenceKindV1::Data
    } else if snapshot.type_aliases.contains_key(decl_id) {
        PortableApiReferenceKindV1::TypeAlias
    } else {
        PortableApiReferenceKindV1::Class
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use phalcom_compiler_artifact::presentation::PortableApiTokenRoleV1;

    use crate::diagnostic::SemanticSourceSpan;
    use crate::identity::{DispatchSide, ModuleComponent, ModuleId, ModulePath};
    use crate::TypeParameterOwner;
    use crate::traits::{AssociatedTypeRequirementId, TraitAssociatedTypeRequirement, TraitRef, TraitSurface};
    use crate::types::parameter::{SelfRole, SelfTypeTerm, TypeParameterData};
    use crate::types::store::{CallableParameterType, CallableType, TupleTypeElement};

    fn make_test_snapshot(store: &TypeStore) -> SemanticSnapshot {
        SemanticSnapshot {
            id: crate::identity::SnapshotId::new(crate::identity::WorkspaceId(1), crate::identity::SemanticRevision(1), store.id()),
            generation: 1,
            store: Arc::new(store.clone()),
            presentation_sources: Arc::default(),
            documentation: Arc::default(),
            surfaces: Arc::default(),
            dispatch: Arc::default(),
            callable_signatures: Arc::default(),
            constructor_initializations: Arc::default(),
            callable_definitions: Arc::default(),
            conformance_index: Arc::default(),
            conformance_witness_plans: Arc::default(),
            derived_conformance_rules: Arc::default(),
            trait_dispatch_index: Arc::default(),
            field_signatures: Arc::default(),
            declarations: Arc::default(),
            type_aliases: Arc::default(),
            trait_headers: Arc::default(),
            trait_surfaces: Arc::default(),
            hierarchy: Arc::default(),
            diagnostics: Arc::default(),
            semantic_graph: Arc::default(),
            callable_analyses: Arc::default(),
            internal_incidents: Arc::default(),
            formal_projection: Arc::default(),
            source_index: Arc::default(),
            advisory: Arc::default(),
            module_products: Arc::default(),
            data_semantics: Arc::default(),
            enum_semantics: Arc::default(),
            enum_requirements: Arc::default(),
            associated_surfaces: Arc::default(),
            type_member_declarations: Arc::default(),
            associated_static_domains: Arc::default(),
            static_case_catalogs: Arc::default(),
            static_case_signatures: Arc::default(),
            static_definitions: Arc::default(),
            static_constants: Arc::default(),
            static_values: Arc::default(),
            module_static_bindings: Arc::default(),
            semantic_structure_shards: Arc::default(),
            import_phase_products: Arc::default(),
            generated_runtime_requirements: Arc::default(),
            sources: Arc::default(),
            status: crate::snapshot::SnapshotStatus::Complete,
        }
    }

    fn test_module() -> ModuleId {
        ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("collections").expect("valid component"),
            ModuleComponent::from_identifier("iteration").expect("valid component"),
        ]))
    }

    fn decl(name: &str) -> DeclarationId {
        DeclarationId::new(test_module(), name.into())
    }

    fn render_to_flat_text(elements: &[PortableApiSignatureElementV1]) -> String {
        let mut s = String::new();
        for elem in elements {
            match elem {
                PortableApiSignatureElementV1::Token { text, .. } => s.push_str(text),
                PortableApiSignatureElementV1::Break { flat } => s.push_str(flat),
                PortableApiSignatureElementV1::GroupStart { .. } | PortableApiSignatureElementV1::GroupEnd => {}
            }
        }
        s
    }

    #[test]
    fn primitives_and_self() {
        let store = TypeStore::new();
        let snapshot = make_test_snapshot(&store);
        let mut refs = ReferenceTableBuilder::new();
        let mut report = SignaturePresentationReport::new();
        let mut presenter = SemanticTypePresenter::new(&store, &snapshot, BinderScope::empty(), &mut refs, &mut report);

        let mut sink = ElementSink::new();
        presenter.type_id(store.never(), &mut sink);
        assert_eq!(render_to_flat_text(sink.elements()), "Never");

        let mut sink = ElementSink::new();
        presenter.type_id(store.unit(), &mut sink);
        assert_eq!(render_to_flat_text(sink.elements()), "Unit");

        let self_term = TypeTerm::SelfType(SelfTypeTerm {
            owner: decl("MyClass"),
            side: DispatchSide::Instance,
            role: SelfRole::InstanceType,
        });
        let mut sink = ElementSink::new();
        presenter.type_term(&self_term, &mut sink);
        assert_eq!(render_to_flat_text(sink.elements()), "Self");
        assert!(report.is_clean());
    }

    #[test]
    fn union_callable_tuple_pack() {
        let mut store = TypeStore::new();
        let int_id = store.nominal(decl("Int"));
        let bool_id = store.nominal(decl("Bool"));
        let union_id = store.union(&[int_id, bool_id]);
        let callable_id = store.callable(CallableType {
            parameters: Box::new([CallableParameterType::new(int_id), CallableParameterType::new(bool_id).with_label("flag")]),
            return_type: bool_id,
        });
        let tuple_id = store.tuple(Box::new([TupleTypeElement::unlabeled(int_id), TupleTypeElement::labeled("first".into(), int_id)]));
        let pack_id = store.type_pack(Box::new([int_id, int_id])).unwrap();
        let const_id = store.const_int(42);

        let snapshot = make_test_snapshot(&store);
        let mut refs = ReferenceTableBuilder::new();
        let mut report = SignaturePresentationReport::new();
        let mut presenter = SemanticTypePresenter::new(&store, &snapshot, BinderScope::empty(), &mut refs, &mut report);

        for (id, expected) in [
            (union_id, "Int | Bool"),
            (callable_id, "(Int, flag: Bool) -> Bool"),
            (tuple_id, "(Int, first: Int)"),
            (pack_id, "[Int, Int]"),
            (const_id, "42"),
        ] {
            let mut sink = ElementSink::new();
            presenter.type_id(id, &mut sink);
            assert_eq!(render_to_flat_text(sink.elements()), expected);
        }
        assert!(report.is_clean());
    }

    #[test]
    fn gate_at_assoc_5_associated_projection() {
        let mut store = TypeStore::new();
        let iter_decl = decl("Iterator");
        let owner_decl = decl("MappedIterator");
        let type_kind = store.intern_kind(KindData::Type);
        let param_id = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(owner_decl.clone()), 0, "I", type_kind));
        let subject_id = store.parameter_form(param_id);
        let req_id = AssociatedTypeRequirementId::new(iter_decl.clone(), 0);
        let proj = store.associated_projection(
            subject_id,
            TraitRef {
                declaration: iter_decl.clone(),
                arguments: Box::new([]),
            },
            req_id.clone(),
        );

        let mut surface = TraitSurface::new(iter_decl.clone(), None);
        surface.associated_types.insert(
            req_id.clone(),
            TraitAssociatedTypeRequirement {
                requirement: req_id,
                name: "Item".into(),
                domain: crate::types::type_member::TypeMemberDomain::Kind(type_kind),
                source: SemanticSourceSpan::new(test_module(), phalcom_common::range::SourceRange::default()),
            },
        );
        let mut snapshot = make_test_snapshot(&store);
        let mut table = crate::traits::TraitSurfaceTable::default();
        table.insert(Arc::new(surface));
        snapshot.trait_surfaces = Arc::new(table);

        let mut refs = ReferenceTableBuilder::new();
        let mut report = SignaturePresentationReport::new();
        let mut scope = BinderScope::empty();
        scope.insert(param_id, PortableApiBinderOwnerV1::Declaration(to_stable_declaration(&owner_decl)), 0, "I");
        let mut sink = ElementSink::new();
        SemanticTypePresenter::new(&store, &snapshot, scope, &mut refs, &mut report).type_id(proj, &mut sink);

        assert_eq!(render_to_flat_text(sink.elements()), "<I as Iterator>::Item");
        assert!(report.is_clean(), "expected zero fallback counters");
        let item = sink
            .elements()
            .iter()
            .find(|e| matches!(e, PortableApiSignatureElementV1::Token { text, .. } if text.as_ref() == "Item"))
            .expect("Item token present");
        assert!(matches!(item, PortableApiSignatureElementV1::Token { role: PortableApiTokenRoleV1::Member, reference: Some(_), .. }));

        // Corrupt snapshot: requirement unresolvable.
        snapshot.trait_surfaces = Arc::new(crate::traits::TraitSurfaceTable::default());
        let mut bad_report = SignaturePresentationReport::new();
        let mut bad_sink = ElementSink::new();
        SemanticTypePresenter::new(&store, &snapshot, BinderScope::empty(), &mut refs, &mut bad_report).type_id(proj, &mut bad_sink);
        assert_eq!(bad_report.unresolved_associated_names, 1);
        assert!(!bad_report.is_clean());
    }
}
