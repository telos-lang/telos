// Standalone Record witness. Only closed Record roots cross the process boundary.
use std::{env, fs, path::Path};
use telos_compiler_artifact::semantic::type_store::{ArtifactTypeId, CanonicalRootFamilyTag, CanonicalTypeRootKey, StableOwnerRef};
use telos_modules::{ProjectUniverse, identity::ModuleId};
use telos_semantic::{
    DeclarationId, FieldKey, StaticInt,
    metadata::stable_identity::{StableIdentityContext, to_stable_module_with_context},
    static_value::{
        StaticValueRef, StaticValueStore,
        membership::{StaticMembershipTables, static_value_in_type},
    },
    types::{
        relation::{UnorderedFieldLookup, lookup_unordered_field},
        row::AnonymousRecordRemainder,
        store::artifact::TypeExportContext,
        *,
    },
};

type KeyCase = (FieldKey, StaticValueRef, StaticValueRef);

fn keys(v: &mut StaticValueStore) -> [KeyCase; 4] {
    [
        (FieldKey::bool(true), v.intern_bool(true), v.intern_bool(false)),
        (FieldKey::int(StaticInt::Small(7)), v.intern_int(7), v.intern_int(8)),
        (FieldKey::string("x"), v.intern_string("x"), v.intern_string("y")),
        (FieldKey::symbol("x"), v.intern_symbol("x"), v.intern_symbol("y")),
    ]
}

fn tail(key_type: TypeId, value_type: TypeId) -> RecordRowTail {
    RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type })
}

fn build(s: &mut TypeStore) -> Vec<TypeId> {
    let owner = TypeParameterOwner::Declaration(DeclarationId::new(ModuleId::universe_root(), "AuditRow".into()));
    let p = s.intern_type_parameter(TypeParameterData::new(owner, 0, "K", KindId::TYPE));
    let param = s.parameter_form(p);
    let generic = s.record_row_type_checked(vec![], tail(param, s.unit())).unwrap();
    let mut roots = vec![];
    let mut v = StaticValueStore::new();
    for (key, hit, miss) in keys(&mut v) {
        let yes = s.exact(&v, hit).unwrap();
        let no = s.exact(&v, miss).unwrap();
        let TypeData::Exact(value) = *s.get(yes) else { unreachable!() };
        let classifier = s.value_classifier(value).unwrap();
        let literal = s
            .record_row_type_checked(vec![RecordRowField::required(key.clone(), s.unit())], RecordRowTail::Closed)
            .unwrap();
        let target = s
            .record_row_type_checked(vec![RecordRowField::optional(key, classifier)], tail(classifier, s.any()))
            .unwrap();
        roots.extend([literal, target]);
        for domain in [classifier, yes, no] {
            let mut sub = TypeSubstitution::new();
            sub.bind(p, domain);
            let formed = sub.try_apply(s, generic).unwrap();
            let direct = s.record_row_type_checked(vec![], tail(domain, s.unit())).unwrap();
            assert_eq!(formed, direct);
            assert!(!s.contains_any_type_parameter(formed));
            roots.push(formed);
        }
    }
    roots
}

fn check(s: &mut TypeStore, roots: &[TypeId]) {
    let h = MapTypeHierarchy::new();
    let token = CancellationToken::new();
    let mut v = StaticValueStore::new();
    let tables = StaticMembershipTables {
        data: &Default::default(),
        enums: &Default::default(),
    };
    let relation = |s: &mut TypeStore, a, b| {
        let r = check_subtype_bounded(s, &h, a, b, &mut QueryBudget::default(), &token);
        if r.is_proven() {
            "proven"
        } else if r.is_definitively_refuted() {
            "refuted"
        } else {
            "open"
        }
    };
    assert_eq!(roots.len(), 20);
    println!("kind domain value-membership lookup literal-to-source source-to-target literal-to-target");
    for ((key, hit, _), rows) in keys(&mut v).into_iter().zip(roots.chunks_exact(5)) {
        let (literal, target) = (rows[0], rows[1]);
        for (name, &source) in ["broad", "hit", "miss"].into_iter().zip(&rows[2..]) {
            let TypeData::Record(row) = *s.get(source) else { unreachable!() };
            let RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) = s.record_row(row).tail else {
                unreachable!()
            };
            assert_eq!(value_type, s.unit());
            assert_eq!(matches!(s.get(key_type), TypeData::Exact(_)), name != "broad");
            let value = static_value_in_type(&mut v, s, &h, tables, hit, key_type);
            let lookup = match lookup_unordered_field(s, &h, row, &key, &mut QueryBudget::default(), &token) {
                UnorderedFieldLookup::Optional(t) if t == s.unit() => "optional-unit",
                UnorderedFieldLookup::Absent => "absent",
                _ => "other",
            };
            println!(
                "{:?} {name} {value:?} {lookup} {} {} {}",
                key.kind(),
                relation(s, literal, source),
                relation(s, source, target),
                relation(s, literal, target)
            );
        }
    }
}

fn main() {
    let args: Vec<_> = env::args_os().collect();
    let dir = Path::new(&args[2]);
    let graph = dir.join("records.bin");
    let index = dir.join("records.ids");
    let limits = Default::default();
    match args[1].to_str().unwrap() {
        "export" => {
            let mut s = TypeStore::new();
            let roots = build(&mut s);
            check(&mut s, &roots);
            let projects = ProjectUniverse::new();
            let identity = StableIdentityContext::new(&projects);
            let module = to_stable_module_with_context(&ModuleId::universe_root(), &identity);
            let mut e = TypeExportContext::new(&s, identity);
            for (i, &ty) in roots.iter().enumerate() {
                e.register_type_root(
                    e.expected_lineage(),
                    CanonicalTypeRootKey {
                        family_tag: CanonicalRootFamilyTag::SelectedQueryRoot,
                        owner: StableOwnerRef::Module(module.clone()),
                        product_subkey: i as u32,
                    },
                    ty,
                )
                .unwrap();
            }
            e.close_graph(&s, &limits).unwrap();
            let bytes = e.project_graph(&s, &limits).unwrap().encode().unwrap();
            let ids: Vec<_> = roots.iter().map(|ty| e.ty(*ty).unwrap().0.to_string()).collect();
            fs::write(graph, bytes).unwrap();
            fs::write(index, ids.join("\n")).unwrap();
        }
        "import" => {
            let bytes = fs::read(graph).unwrap();
            let (mut s, relocation) = TypeStore::decode_artifact(&bytes, &limits).unwrap();
            relocation.verify_store(&s).unwrap();
            let roots: Vec<_> = fs::read_to_string(index)
                .unwrap()
                .lines()
                .map(|line| relocation.ty(ArtifactTypeId(line.parse().unwrap())).unwrap())
                .collect();
            check(&mut s, &roots);
        }
        _ => panic!("expected export or import"),
    }
}
