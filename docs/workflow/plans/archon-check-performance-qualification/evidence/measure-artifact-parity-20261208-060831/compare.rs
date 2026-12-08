use telos_compiler_artifact::{TeloscContainerView,SectionKind,ValidationLimits};
use telos_compiler_artifact::semantic::world::SemanticWorldV4;
use telos_compiler_artifact::metadata::MetadataSectionV1;
fn main(){
    let a=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let b=std::fs::read(std::env::args().nth(2).unwrap()).unwrap();
    let lim=ValidationLimits::default();
    let av=TeloscContainerView::parse(&a,&lim).unwrap();
    let bv=TeloscContainerView::parse(&b,&lim).unwrap();
    let mut a=SemanticWorldV4::decode(av.require_section(SectionKind::SemanticWorld).unwrap(),&lim).unwrap();
    let mut b=SemanticWorldV4::decode(bv.require_section(SectionKind::SemanticWorld).unwrap(),&lim).unwrap();
    macro_rules! field {($($f:ident),*) => {$(println!("{} equal={}",stringify!($f),a.$f==b.$f);)*}}
    field!(type_graph,structural_contracts,enum_requirements,static_values,static_definitions,static_constants,module_static_bindings,witness_plans,derived_conformance_rules,callable_signatures,callable_definitions,callable_analyses,trait_surfaces,dispatch_surfaces,conditional_inherent_sets,conformance_heads,constructor_initializations,type_member_declarations,associated_static_domains,static_case_catalogs,static_case_signatures,associated_surfaces,module_execution_authority,static_callable_bodies,class_instantiations);
    macro_rules! rows {($($f:ident),*) => {$(
        if a.$f!=b.$f {
            let diffs:Vec<_>=a.$f.iter().zip(&b.$f).enumerate().filter(|(_, (x,y))|x!=y).collect();
            println!("{} lengths {} {} differing indices {}",stringify!($f),a.$f.len(),b.$f.len(),diffs.len());
            if let Some((i,(x,y)))=diffs.first(){println!("FIRST ROW {} {}",stringify!($f),i);let x=format!("{x:#?}");let y=format!("{y:#?}");std::fs::write(format!("{}.cold.txt",stringify!($f)),x).unwrap();std::fs::write(format!("{}.reverted.txt",stringify!($f)),y).unwrap();}
        }
    )*}}
    rows!(static_definitions,static_constants,witness_plans,callable_signatures,callable_definitions,callable_analyses,trait_surfaces,dispatch_surfaces,conformance_heads,constructor_initializations,associated_surfaces,static_callable_bodies);
    for world in [&mut a,&mut b] {
        for row in &mut world.static_constants { row.dependencies.sort_by_cached_key(|dep|format!("{dep:?}")); }
        for row in &mut world.callable_analyses { row.semantic_dependencies.sort_by_cached_key(|dep|format!("{dep:?}")); }
    }
    println!("complete semantic world equal after diagnostic order normalization: {}",a==b);
    let am=MetadataSectionV1::decode(av.require_section(SectionKind::Metadata).unwrap(),&lim).unwrap();
    let bm=MetadataSectionV1::decode(bv.require_section(SectionKind::Metadata).unwrap(),&lim).unwrap();
    std::fs::write("metadata.cold.json",am.encoded_bundle).unwrap();
    std::fs::write("metadata.reverted.json",bm.encoded_bundle).unwrap();
}
