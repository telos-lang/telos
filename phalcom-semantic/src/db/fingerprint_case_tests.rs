use super::*;
use crate::match_semantics::{BranchProofEnvironment, PatternResolution, ResolvedVariantCandidate, ResolvedVariantPattern, VariantSelectorConstraint};
use crate::types::proof::{FrozenPatternResolution, ProofScopeOrdinal};
use crate::types::rigid::LocalType;

fn declaration(name: &str) -> DeclarationId {
    DeclarationId::new(ModuleId::universe_root(), name.into())
}

fn case(store: &mut TypeStore, pad: bool, delta: bool) -> FrozenPatternResolution {
    if pad { store.nominal_type(declaration("Unrelated")); }
    let ty = store.nominal_type(declaration(if delta { "String" } else { "Int" }));
    let variant = crate::identity::VariantId::new(declaration("Choice"), phalcom_common::selector::Selector::getter("some").unwrap());
    PatternResolution::Variant(ResolvedVariantPattern {
        owner: Some(variant.owner.clone()), family: None, owner_candidates: Box::new([]),
        selector: VariantSelectorConstraint::WholeFamily, blocked: None,
        candidates: Box::new([ResolvedVariantCandidate {
            variant: variant.clone(), exact_case: store.unit(), fields: Box::new([]), proof: BranchProofEnvironment::default(),
            case_instantiation: Some(crate::types::CaseInstantiation {
                variant, scope: ProofScopeOrdinal(0), local_rigids: Default::default(),
                payload_types: Box::new([LocalType::Canonical(ty)]), result_type: LocalType::Canonical(ty), constraints: Box::new([]),
            }),
        }]),
    })
}

#[test]
fn case_instantiation_hash_uses_semantic_payload_and_selected_case() {
    let mut a = TypeStore::new(); let mut b = TypeStore::new();
    let left = case(&mut a, false, false); let right = case(&mut b, true, false);
    let digest = |pattern: &FrozenPatternResolution, store: &TypeStore| {
        let mut hasher = StableHasher::new();
        hash_pattern_resolution(pattern, &PortableIdentity::new(store), &mut hasher);
        hasher.finish()
    };
    assert_eq!(digest(&left, &a), digest(&right, &b));
    let changed = case(&mut b, false, true);
    assert_ne!(digest(&left, &a), digest(&changed, &b));
    let mut selected = left.clone();
    let PatternResolution::Variant(pattern) = &mut selected else { unreachable!() };
    pattern.candidates[0].case_instantiation.as_mut().unwrap().variant.selector = phalcom_common::selector::Selector::getter("other").unwrap();
    assert_ne!(digest(&left, &a), digest(&selected, &a));
}
