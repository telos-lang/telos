//! Declaration-contract propagation and placement for `const` callable members
//! (Static Evaluation §15.4; C00 contract C-01).

use std::hash::Hasher;

use telos_ast::{
    ast::{BehaviorMember, ClassMember, ImplMember, Statement},
    hash_member_signature_structure, parse,
};

/// Keeps every byte the structural hash feeds it, so two signatures compare exactly
/// without an unpinned hash algorithm.
#[derive(Default)]
struct RecordingHasher(Vec<u8>);

impl Hasher for RecordingHasher {
    fn finish(&self) -> u64 {
        0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}

fn errors_of(source: &str) -> Vec<String> {
    parse(source, 0).errors.iter().map(|error| error.to_string()).collect()
}

fn class_members(source: &str) -> Vec<ClassMember> {
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "{source:?} should parse cleanly: {:?}", parsed.errors);
    let [Statement::Class(class_def)] = parsed.program.statements.as_slice() else {
        panic!("expected one class declaration, got {:?}", parsed.program.statements);
    };
    class_def.members.clone()
}

#[test]
fn class_side_const_members_carry_the_declaration_contract() {
    let members = class_members(
        "class Grid {\n  const Self.make() -> Int { 0 }\n  const Self.size -> Int { 0 }\n  const Self.cell=(_ value: Int) -> Unit { }\n  const Self[_ index: Int] -> Int { 0 }\n}\n",
    );

    assert_eq!(members.len(), 4);
    assert!(matches!(&members[0], ClassMember::Method(method) if method.is_const && method.const_range.is_some()));
    assert!(matches!(&members[1], ClassMember::Getter(getter) if getter.is_const && getter.const_range.is_some()));
    assert!(matches!(&members[2], ClassMember::Setter(setter) if setter.is_const && setter.const_range.is_some()));
    assert!(matches!(&members[3], ClassMember::Index(index) if index.is_const && index.const_range.is_some()));
}

#[test]
fn instance_const_members_of_a_class_are_rejected() {
    let errors = errors_of(
        "class Grid {\n  const make() -> Int { 0 }\n  const size -> Int { 0 }\n  const cell=(_ value: Int) -> Unit { }\n  const [_ index: Int] -> Int { 0 }\n}\n",
    );
    let placement = errors.iter().filter(|error| error.contains("const.no-static-receiver")).count();

    assert_eq!(placement, 4, "every instance member of a class should be rejected: {errors:?}");
}

#[test]
fn const_native_instance_members_of_a_class_follow_the_native_row() {
    let errors = errors_of("class Grid {\n  const native size -> Int\n  const native ==(_ other: Object) -> Bool\n}\n");
    let placement = errors.iter().filter(|error| error.contains("const.no-static-receiver")).count();

    assert_eq!(placement, 0, "a `const native` member is checked by the native rule: {errors:?}");
}

#[test]
fn const_members_of_data_impl_blocks_are_legal() {
    let parsed = parse("impl Ratio {\n  const scale(_ n: Int) -> Int { n }\n  const size -> Int { 0 }\n}\n", 0);
    assert!(parsed.errors.is_empty(), "impl const members should parse: {:?}", parsed.errors);

    let [Statement::Impl(impl_def)] = parsed.program.statements.as_slice() else {
        panic!("expected one impl declaration, got {:?}", parsed.program.statements);
    };
    assert!(matches!(
        &impl_def.members[0],
        ImplMember::Behavior(BehaviorMember::Method(method)) if method.is_const && method.const_range.is_some()
    ));
    assert!(matches!(
        &impl_def.members[1],
        ImplMember::Behavior(BehaviorMember::Getter(getter)) if getter.is_const && getter.const_range.is_some()
    ));
}

#[test]
fn trait_requirements_cannot_be_const() {
    let errors = errors_of("trait Scalable {\n  const scale(_ n: Int) -> Int\n}\n");

    assert!(
        errors
            .iter()
            .any(|error| error.contains("const.illegal_target: trait requirements cannot be marked 'const'")),
        "{errors:?}"
    );
}

#[test]
fn const_fields_are_rejected_instead_of_dropped() {
    let errors = errors_of("class Grid {\n  private const _x: Int\n}\n");

    assert!(
        errors
            .iter()
            .any(|error| error.contains("const.illegal_target: fields cannot be marked 'const'")),
        "{errors:?}"
    );
}

#[test]
fn declared_const_contract_changes_the_member_signature_hash() {
    let signature = |source: &str| {
        let members = class_members(source);
        let mut hasher = RecordingHasher::default();
        hash_member_signature_structure(&members[0], &mut hasher);
        hasher.0
    };

    let plain = signature("class Grid {\n  Self.make() -> Int { 0 }\n}\n");
    let declared = signature("class Grid {\n  const Self.make() -> Int { 0 }\n}\n");
    let shifted = signature("class Grid {\n\n  const Self.make() -> Int { 0 }\n}\n");

    assert_ne!(plain, declared);
    assert_eq!(declared, shifted);
}
