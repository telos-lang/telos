//! Explicit `Eq`/`Hash` source derivation (`deriving Eq`, `deriving (Eq, Hash)`).
//!
//! A trailing `deriving` clause is an explicit, independently authorized
//! derivation request (ATTR-DERIVING-AUTHORITY, ATTR-DERIVING-EXPLICIT;
//! `docs/spec/next/attributes/deriving.md` §2 and
//! `docs/spec/lang/traits/derivation.md`). This pass runs once per parse,
//! before any semantic phase, and elaborates each accepted `Eq`/`Hash`
//! request into one ordinary conformance declaration so every downstream
//! consumer (checker, coherence, compiler, tooling) sees the same evidence:
//!
//! ```text
//! data box<T> where T |= Clone (value: T, count: Int) deriving (Eq, Hash)
//!   ⇒ impl<T> Eq   for box<T> where T |= Clone, T |= Eq,   Int |= Eq   {}
//!   ⇒ impl<T> Hash for box<T> where T |= Clone, T |= Hash, Int |= Hash { hash -> Int = <fold> }
//! ```
//!
//! Evidence is required per logical component for the exact applied type
//! (DERIVE-EQ, DERIVE-HASH, ATTR-DERIVE-LOGICAL): every component type becomes
//! a `|=` predicate on the generated conformance, so `box<NotEq>` simply does
//! not conform, and a closed component without evidence makes the
//! conformance unsatisfiable, which the checker reports at the declaration.
//! `Hash` never requests `Eq` (HASH-NO-EQ-SUPER); the derived hash reads
//! exactly the components structural `==` compares, so key-equivalent values
//! hash equally (HASH-AGREE).
//!
//! Identity-bearing classes derive the root identity witnesses: `==` and the
//! identity `hash` already on `Object`. A class that declares its own `==`
//! (or, for `Hash`, its own `hash`) cannot use identity evidence and must write
//! its conformance explicitly.
//!
//! `Init` (class constructor derivation) and `Enum` (nullary-sum enumeration,
//! `docs/buildwork/ratified/sums-and-variants.md`) are not elaborated here;
//! their owners consume the request from the AST. This pass only checks their
//! declaration kind. Every other derivation name is rejected.

use crate::ast::{
    AlgebraicDef, AlgebraicShapeSyntax, BehaviorMember, BinaryExpr, BinaryOp, CasePayloadSyntax, ClassDef, ClassMember, DerivationSyntax, Expr,
    GenericArgumentSyntax, GenericConstraintSyntax, GenericParameterSyntax, GetPropertyExpr, GetterDef, ImplDef, ImplKind, ImplMember, ImplementationKind,
    InvocationAuthority, MemberBody, MemberSideSyntax, MethodCallExpr, MethodDef, PackItem, ParameterAnnotationSyntax, ParameterDef, Program, RestMode,
    Statement, StaticSymbolRef, TraitRequirementSyntax, TypeAnnotation, TypeAnnotationExpr, Visibility, WhereClauseSyntax,
};
use crate::error::{SyntaxError, SyntaxErrorKind};
use telos_common::range::SourceRange;

/// Modulus that keeps every intermediate of the derived hash fold far below
/// the `Int` range: `(h % M) * 31 + c % M < 32 · 2^31`.
const HASH_FOLD_MODULUS: &str = "2147483647";
/// Seed of the derived hash fold; also the hash of a component-free product.
const HASH_FOLD_SEED: &str = "17";

/// The built-in parser-phase derivations a `deriving` clause may request.
/// Non-builtin derivation targets (such as `cli.arguments::CliArguments`) are
/// preserved on the AST and resolved by canonical semantic `DeclarationId` in
/// `telos-semantic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Derivation {
    Init,
    Enum,
    Eq,
    Hash,
    Debug,
}

impl Derivation {
    fn classify(derivation: &DerivationSyntax) -> Option<Self> {
        if !derivation.target.members.is_empty() {
            return None;
        }
        match derivation.target.leaf_name() {
            "Init" => Some(Self::Init),
            "Enum" => Some(Self::Enum),
            "Eq" => Some(Self::Eq),
            "Hash" => Some(Self::Hash),
            "Debug" => Some(Self::Debug),
            _ => None,
        }
    }
}

/// Elaborates every top-level `deriving Eq`/`deriving Hash` request in
/// `program` into an ordinary conformance declaration appended to the
/// program, and reports rejected requests into `errors`.
///
/// Associated (class-nested) data carrying a derivation request is rejected:
/// a top-level conformance cannot name it by a plain path.
pub fn expand_trait_derivations(program: &mut Program, errors: &mut Vec<SyntaxError>) {
    let mut generated = Vec::new();
    for statement in &program.statements {
        match statement {
            Statement::Data(definition) => expand_data(definition, &mut generated, errors),
            Statement::Class(definition) => {
                expand_class(definition, &mut generated, errors);
                for nested in &definition.associated_type_data {
                    for derivation in &nested.derivations {
                        reject(errors, derivation, "associated data declarations cannot request derivations".to_string());
                    }
                }
            }
            _ => {}
        }
    }
    program.statements.extend(generated.into_iter().map(Statement::Impl));
}

fn reject(errors: &mut Vec<SyntaxError>, derivation: &DerivationSyntax, reason: String) {
    errors.push(SyntaxError {
        kind: SyntaxErrorKind::DerivationInapplicable {
            name: derivation.target.leaf_name().to_string(),
            reason,
        },
        range: derivation.range.start..derivation.range.end,
    });
}

fn expand_data(definition: &AlgebraicDef, generated: &mut Vec<ImplDef>, errors: &mut Vec<SyntaxError>) {
    for derivation in &definition.derivations {
        let Some(kind) = Derivation::classify(derivation) else {
            // Preserve unrecognized derivations for semantic resolution against
            // the closed compiler-authorized registry keyed by `DeclarationId`.
            continue;
        };
        match kind {
            Derivation::Init => {
                reject(errors, derivation, "data declarations already have a primary constructor".to_string());
                continue;
            }
            Derivation::Enum => {
                if !matches!(definition.shape, AlgebraicShapeSyntax::Sum(_)) {
                    reject(errors, derivation, "only sum data declarations can derive `Enum`".to_string());
                }
                continue;
            }
            Derivation::Eq | Derivation::Hash | Derivation::Debug => {}
        }
        if let Some(reason) = unsupported_generics(&definition.generic_parameters) {
            reject(errors, derivation, reason);
            continue;
        }
        let components = match logical_component_types(definition) {
            Ok(components) => components,
            Err(reason) => {
                reject(errors, derivation, reason);
                continue;
            }
        };
        let members = match kind {
            Derivation::Eq => Vec::new(),
            Derivation::Hash => match &definition.shape {
                AlgebraicShapeSyntax::Product(_) => {
                    let names = definition
                        .components()
                        .unwrap_or_default()
                        .into_iter()
                        .map(|component| component.local_name.clone())
                        .collect::<Vec<_>>();
                    vec![hash_getter(&names, derivation.range)]
                }
                _ => {
                    reject(
                        errors,
                        derivation,
                        "`Hash` derivation is implemented for product data only; write the sum's `Hash` conformance explicitly".to_string(),
                    );
                    continue;
                }
            },
            Derivation::Debug => match &definition.shape {
                AlgebraicShapeSyntax::Product(_) => {
                    let names = definition
                        .components()
                        .unwrap_or_default()
                        .into_iter()
                        .map(|component| component.local_name.clone())
                        .collect::<Vec<_>>();
                    vec![debug_format_method(&definition.name, &names, derivation.range)]
                }
                _ => {
                    reject(
                        errors,
                        derivation,
                        "`Debug` derivation is implemented for product data only; write the sum's `Debug` conformance explicitly".to_string(),
                    );
                    continue;
                }
            },
            Derivation::Init | Derivation::Enum => unreachable!("handled above"),
        };
        let mut constraints = definition.where_clause.as_ref().map(|clause| clause.constraints.clone()).unwrap_or_default();
        constraints.extend(components.into_iter().map(|subject| GenericConstraintSyntax::Conforms {
            bounds: vec![trait_requirement(&derivation.target, derivation.range)],
            subject,
            range: derivation.range,
        }));
        generated.push(conformance(&definition.name, &definition.generic_parameters, derivation, constraints, members));
    }
}

fn expand_class(definition: &ClassDef, generated: &mut Vec<ImplDef>, errors: &mut Vec<SyntaxError>) {
    let declares = |name: &str| {
        definition.members.iter().any(|member| match member {
            ClassMember::Method(method) => method.side == MemberSideSyntax::Instance && method.name == name,
            ClassMember::Getter(getter) => getter.side == MemberSideSyntax::Instance && getter.name == name,
            _ => false,
        })
    };
    for derivation in &definition.derivations {
        let Some(kind) = Derivation::classify(derivation) else {
            // Semantic phase resolves non-builtin derivation targets and
            // reports `attr.deriving.inapplicable` or `attr.deriving.unknown`.
            continue;
        };
        match kind {
            Derivation::Init => continue,
            Derivation::Enum => {
                reject(errors, derivation, "only sum data declarations can derive `Enum`".to_string());
                continue;
            }
            Derivation::Eq if declares("==") => {
                reject(
                    errors,
                    derivation,
                    "the class declares its own `==`; identity evidence does not apply, so write `impl Eq` explicitly".to_string(),
                );
                continue;
            }
            Derivation::Hash if declares("==") || declares("hash") => {
                reject(
                    errors,
                    derivation,
                    "the class declares its own `==` or `hash`; identity evidence does not apply, so write `impl Hash` explicitly".to_string(),
                );
                continue;
            }
            Derivation::Eq | Derivation::Hash | Derivation::Debug => {}
        }
        if let Some(reason) = unsupported_generics(&definition.generic_parameters) {
            reject(errors, derivation, reason);
            continue;
        }
        let constraints = definition.where_clause.as_ref().map(|clause| clause.constraints.clone()).unwrap_or_default();
        generated.push(conformance(
            &definition.name,
            &definition.generic_parameters,
            derivation,
            constraints,
            Vec::new(),
        ));
    }
}

fn unsupported_generics(parameters: &[GenericParameterSyntax]) -> Option<String> {
    parameters
        .iter()
        .any(|parameter| parameter.mode.is_some())
        .then(|| "declarations with generic packs cannot derive `Eq`/`Hash`".to_string())
}

/// Returns every logical component type of `definition`, in declaration order.
fn logical_component_types(definition: &AlgebraicDef) -> Result<Vec<TypeAnnotation>, String> {
    match &definition.shape {
        AlgebraicShapeSyntax::Product(product) => {
            if product.contributions().len() != product.components().len() {
                return Err("components contributed by `*`/`**`/`***` expansion have no declared derivation inputs".to_string());
            }
            Ok(product.components().into_iter().map(|component| component.annotation.clone()).collect())
        }
        AlgebraicShapeSyntax::Sum(sum) => {
            let mut types = Vec::new();
            for case in &sum.cases {
                if !case.generic_parameters.is_empty() || case.result_annotation.is_some() {
                    return Err(format!("case `{}` refines its result type; derive over an ordinary sum", case.name));
                }
                match &case.payload {
                    CasePayloadSyntax::Singleton => {}
                    CasePayloadSyntax::Tuple { parameters, .. } => {
                        for parameter in parameters {
                            let Some(annotation) = parameter.type_annotation() else {
                                return Err(format!("case `{}` has an unannotated component", case.name));
                            };
                            types.push(annotation.clone());
                        }
                    }
                    CasePayloadSyntax::Record { components, .. } => {
                        types.extend(components.iter().map(|component| component.annotation.clone()));
                    }
                }
            }
            Ok(types)
        }
        AlgebraicShapeSyntax::IntrinsicFacade(_) => Err("intrinsic domain facades have no logical components".to_string()),
    }
}

fn trait_requirement(target: &StaticSymbolRef, range: SourceRange) -> TraitRequirementSyntax {
    TraitRequirementSyntax {
        trait_type: TypeAnnotation {
            expr: TypeAnnotationExpr::Reference(target.clone()),
            range,
        },
        associated_specializations: Vec::new(),
        range,
    }
}

fn reference(name: &str, range: SourceRange) -> TypeAnnotation {
    TypeAnnotation {
        expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
            root: name.to_string(),
            root_range: range,
            members: Vec::new(),
            range,
        }),
        range,
    }
}

/// Builds `impl<G> Trait for Name<G> where constraints { members }`.
fn conformance(
    name: &str,
    generic_parameters: &[GenericParameterSyntax],
    derivation: &DerivationSyntax,
    constraints: Vec<GenericConstraintSyntax>,
    members: Vec<ImplMember>,
) -> ImplDef {
    let range = derivation.range;
    let origin = reference(name, range);
    let target = if generic_parameters.is_empty() {
        origin
    } else {
        TypeAnnotation {
            expr: TypeAnnotationExpr::Application {
                origin: Box::new(origin),
                arguments: generic_parameters
                    .iter()
                    .map(|parameter| GenericArgumentSyntax::Single(reference(&parameter.name, range)))
                    .collect(),
                range,
            },
            range,
        }
    };
    ImplDef {
        generic_parameters: generic_parameters.to_vec(),
        kind: ImplKind::Conformance {
            trait_refs: vec![TypeAnnotation {
                expr: TypeAnnotationExpr::Reference(derivation.target.clone()),
                range,
            }],
            for_range: range,
        },
        target,
        where_clause: (!constraints.is_empty()).then_some(WhereClauseSyntax { constraints, range }),
        associated_type_data: Vec::new(),
        members,
        range,
        target_range: range,
    }
}

fn int(digits: &str, range: SourceRange) -> Expr {
    Expr::Int {
        digits: digits.to_string(),
        radix: 10,
        range,
    }
}

fn binary(op: BinaryOp, left: Expr, right: Expr, range: SourceRange) -> Expr {
    Expr::Binary(Box::new(BinaryExpr {
        op,
        op_range: None,
        left,
        right,
        range,
    }))
}

/// Builds the derived `hash -> Int` witness: a bounded polynomial fold
/// `h' = (h % M) * 31 + c.hash % M` over every component, in declaration order.
fn hash_getter(components: &[String], range: SourceRange) -> ImplMember {
    let modulus = || int(HASH_FOLD_MODULUS, range);
    let mut acc = int(HASH_FOLD_SEED, range);
    for component in components {
        let component_hash = Expr::GetProperty(Box::new(GetPropertyExpr {
            object: Expr::Var {
                value: component.clone(),
                range,
            },
            property: "hash".into(),
            property_range: None,
            interpolation_site: None,
            format_spec: None,
            range,
        }));
        let scaled = binary(BinaryOp::Multiply, binary(BinaryOp::Modulo, acc, modulus(), range), int("31", range), range);
        acc = binary(BinaryOp::Add, scaled, binary(BinaryOp::Modulo, component_hash, modulus(), range), range);
    }
    ImplMember::Behavior(BehaviorMember::Getter(GetterDef {
        name: "hash".to_string(),
        generic_parameters: Vec::new(),
        visibility: Visibility::Public,
        visibility_range: None,
        implementation: ImplementationKind::Telos,
        implementation_range: None,
        is_const: false,
        const_range: None,
        is_primitive: false,
        is_final: false,
        final_range: None,
        is_intrinsic: false,
        intrinsic_range: None,
        return_annotation: Some(reference("Int", range)),
        where_clause: None,
        body: MemberBody::Expression(acc),
        side: MemberSideSyntax::Instance,
        class_side_range: None,
        attributes: Vec::new(),
        range,
        name_range: range,
    }))
}

/// Builds `debugFormat(_ formatter: DebugFormatter) -> Unit` for a product `data` type:
/// `formatter.struct("TypeName").field("a", a).field("b", b).finish()`.
fn debug_format_method(type_name: &str, components: &[String], range: SourceRange) -> ImplMember {
    let mut chain = Expr::MethodCall(Box::new(MethodCallExpr {
        object: Expr::Var {
            value: "formatter".to_string(),
            range,
        },
        method: "struct".to_string(),
        method_range: None,
        args: vec![PackItem::Positional {
            expr: Expr::String {
                value: type_name.to_string(),
                range,
            },
            range,
        }],
        type_arguments: None,
        invocation_authority: InvocationAuthority::Ordinary,
        range,
    }));
    for component in components {
        chain = Expr::MethodCall(Box::new(MethodCallExpr {
            object: chain,
            method: "field".to_string(),
            method_range: None,
            args: vec![
                PackItem::Positional {
                    expr: Expr::String {
                        value: component.clone(),
                        range,
                    },
                    range,
                },
                PackItem::Positional {
                    expr: Expr::Var {
                        value: component.clone(),
                        range,
                    },
                    range,
                },
            ],
            type_arguments: None,
            invocation_authority: InvocationAuthority::Ordinary,
            range,
        }));
    }
    let finish_call = Expr::MethodCall(Box::new(MethodCallExpr {
        object: chain,
        method: "finish".to_string(),
        method_range: None,
        args: Vec::new(),
        type_arguments: None,
        invocation_authority: InvocationAuthority::Ordinary,
        range,
    }));
    ImplMember::Behavior(BehaviorMember::Method(MethodDef {
        name: "debugFormat".to_string(),
        generic_parameters: Vec::new(),
        params: vec![ParameterDef {
            attributes: Vec::new(),
            name: "formatter".to_string(),
            name_range: Some(range),
            label: None,
            label_range: None,
            rest_mode: RestMode::None,
            annotation: Some(ParameterAnnotationSyntax::Type(reference("DebugFormatter", range))),
            range,
        }],
        visibility: Visibility::Public,
        visibility_range: None,
        implementation: ImplementationKind::Telos,
        implementation_range: None,
        is_const: false,
        const_range: None,
        is_primitive: false,
        is_final: false,
        final_range: None,
        is_intrinsic: false,
        intrinsic_range: None,
        return_annotation: Some(reference("Unit", range)),
        where_clause: None,
        body: MemberBody::Expression(finish_call),
        side: MemberSideSyntax::Instance,
        class_side_range: None,
        attributes: Vec::new(),
        range,
        name_range: range,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_debug_for_product_data_with_component_constraints() {
        let parsed = crate::parse("data Point(x: Int, y: Int) deriving Debug\n", 0);
        assert!(parsed.errors.is_empty(), "unexpected errors: {:?}", parsed.errors);
        let program = parsed.program;
        let impl_def = program
            .statements
            .iter()
            .find_map(|stmt| match stmt {
                Statement::Impl(def) => Some(def),
                _ => None,
            })
            .expect("generated Debug impl");
        assert!(matches!(
            &impl_def.kind,
            ImplKind::Conformance { trait_refs, .. }
                if trait_refs.len() == 1
        ));
        assert_eq!(impl_def.members.len(), 1);
        match &impl_def.members[0] {
            ImplMember::Behavior(BehaviorMember::Method(m)) => {
                assert_eq!(m.name, "debugFormat");
                assert_eq!(m.params.len(), 1);
            }
            other => panic!("expected debugFormat method, got {other:?}"),
        }
    }
}
