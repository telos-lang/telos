use phalcom_compiler_artifact::presentation::PortableApiTypeProvenanceV1;

use crate::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact, DeclaredTypeState};

pub(super) fn portable_type_provenance(fact: &DeclaredTypeFact) -> PortableApiTypeProvenanceV1 {
    match &fact.state {
        DeclaredTypeState::Dynamic(_) => PortableApiTypeProvenanceV1::Dynamic,
        DeclaredTypeState::Unknown(_) => PortableApiTypeProvenanceV1::Unknown,
        DeclaredTypeState::Known(_) => match fact.basis {
            DeclaredTypeBasis::SourceAnnotation => PortableApiTypeProvenanceV1::Declared,
            DeclaredTypeBasis::NativeSignature => PortableApiTypeProvenanceV1::TrustedNative,
            DeclaredTypeBasis::DeclarationSemantics | DeclaredTypeBasis::ConstructorSemantics => PortableApiTypeProvenanceV1::Generated,
            DeclaredTypeBasis::Unspecified
            | DeclaredTypeBasis::InitializerInference
            | DeclaredTypeBasis::BodyInference
            | DeclaredTypeBasis::ContextualTyping
            | DeclaredTypeBasis::PatternDecomposition => PortableApiTypeProvenanceV1::CompilerInferred,
        },
    }
}
