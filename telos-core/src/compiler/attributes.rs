use crate::compiler::lib::{CompilerError, checked_send_arity};
use crate::method::{SignatureKind, encode_selector};
use std::collections::{BTreeMap, BTreeSet};
use telos_ast::ast::{
    AssignmentExpr, AttrKind, Attribute, BinaryExpr, BinaryOp, BuiltinAttr, ClassDef, ClassMember, Expr, FieldDef, FieldKind, GetPropertyExpr, GetterDef,
    ImplementationKind, IndexAccessor, MemberBody, MethodDef, ParameterDef, RestMode, ReturnStatement, SetterDef, Visibility,
};
use telos_common::range::SourceRange;
use telos_semantic::identity::{CallableId, DeclarationId};
use telos_semantic::signature::{ConstructorInitializationProduct, ConstructorOrigin};

/// The active contract-stripping mode (U-ANNOT-CONTRACTS plan §3.6,
/// `annotations-contract-semantics.md`'s stripping table).
///
/// Selected on the CLI (`--release`/`--unchecked`, default `Debug`) and
/// threaded through `Compiler` (`compiler::lib`) into every
/// [`ExpandCtx`] built for a class's attribute expansion. Guard weaving
/// (`@requires`/`@ensures`/`@invariant`'s runtime checks) and reflectable
/// metadata (`MethodObject::contracts`) are stripped independently along
/// two separate axes — see [`ExpandCtx::strip_metadata`] for the second
/// axis. The verbatim table:
///
/// | Mode | `@requires` guard | `@ensures` guard | `@invariant` guard | Metadata (default) |
/// |------|------|------|------|------|
/// | `Debug` (default) | woven | woven | woven | retained |
/// | `Release` | woven | stripped | stripped | retained (opt out `--strip-contract-metadata`) |
/// | `Unchecked` | stripped | stripped | stripped | stripped by default |
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompileMode {
    /// Every contract guard is woven; metadata is retained. The default.
    Debug,
    /// `@ensures`/`@invariant` guards are stripped (no-op weave); `@requires`
    /// stays woven. Metadata is retained by default (opt out with
    /// `--strip-contract-metadata`).
    Release,
    /// All three guards are stripped. Metadata is stripped by default.
    Unchecked,
}

/// Shared state threaded through one class's attribute expansion
/// ([`expand_class_attributes`]).
pub struct ExpandCtx<'a> {
    /// The compiler's symbol interner, needed to intern synthesized names
    /// (e.g. `__old_0`) and reflectable-metadata selector symbols.
    pub interner: &'a mut crate::interner::Interner,
    /// The active [`CompileMode`] — governs whether each expander's guard
    /// weave is a no-op (§3.6's first axis).
    pub compile_mode: CompileMode,
    /// Whether reflectable contract metadata
    /// (`MethodObject::contracts`, plan §3.5) should be skipped for this
    /// compile (§3.6's second, independent axis). Derived from
    /// [`Self::compile_mode`] plus the `--strip-contract-metadata` CLI
    /// override — see `Compiler::new`'s call site — never coupled to guard
    /// stripping directly.
    pub strip_metadata: bool,
    /// Source sites with canonical checked construction and marker conformance.
    pub runtime_attributes: &'a BTreeSet<SourceRange>,
    /// Whether the currently-compiling module is privileged bootstrap Universe.
    pub privileged_universe: bool,
    /// Semantic constructor paths owned by the declaring class currently
    /// being expanded. Missing analysis is an error for constructor lowering.
    pub constructor_initializations: Option<&'a telos_semantic::signature::ConstructorInitializationTable>,
    /// Canonical callable signatures paired with those constructor paths.
    pub callable_signatures: Option<&'a telos_semantic::signature::CallableSignatureTable>,
    /// Stable semantic identity of the class currently being expanded.
    pub constructor_owner: Option<DeclarationId>,
    /// Resolved parent initializer links from the same semantic snapshot.
    pub constructor_super_initializers: Option<&'a BTreeMap<SourceRange, CallableId>>,
    /// Canonical property/backing/accessor products for the active owner.
    pub stored_properties: Option<&'a [telos_semantic::signature::StoredPropertyProduct]>,
    /// Whether this expansion is an unlowered interactive REPL cell (`UnitKind::Repl`
    /// with no semantic lowering snapshot), permitting direct `init` lowering.
    pub allow_repl_unlowered_initializer: bool,
    /// Product ownership paired with exact source ranges while compiler-only
    /// constructor members are projected for the existing emitter.
    pub(crate) constructor_products_by_range: BTreeMap<SourceRange, ConstructorInitializationProduct>,
}

/// Canonical factory/initializer identities paired with their expanded class
/// member positions for compiler code generation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstructorMemberProjection {
    /// Source range used to remap member positions after native anchors drop.
    pub range: SourceRange,
    /// Class member index for the factory method.
    pub factory_member: usize,
    /// Class member index for the same-instance initializer method.
    pub initializer_member: usize,
    /// Semantic factory identity consumed by class code generation.
    pub factory: CallableId,
    /// Semantic initializer identity consumed by class code generation.
    pub initializer: CallableId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    Class,
    Method,
    Getter,
    Setter,
    Construct,
    /// A declared [`telos_ast::ast::ClassMember::Field`] (U-ANNOT-LAYOUT
    /// §3.1) — the legal target for the `@get`/`@set` derive tier (§3.2).
    Field,
    /// A declared [`telos_ast::ast::ClassMember::Index`] (U-INDEX,
    /// ADR-0060's bracket subscript method, `[idx] { ... }`). No expander
    /// currently lists this as a legal target — an attribute attached to a
    /// bracket subscript method is `attr.illegal_target` by construction
    /// (out of this unit's scope; contracts on `[]`/`[]=` are not specified
    /// by ADR-0060).
    Index,
    TypeMember,
}

pub trait AttributeExpander {
    fn legal_targets(&self) -> &'static [Target];
    fn expand(&self, ctx: &mut ExpandCtx, member: &mut ClassMember, args: &[Expr]) -> Result<(), CompilerError>;
}

use telos_ast::ast::{
    BindingKind, BlockExpr, BracketLiteralElement, LetBinding, MapLiteralEntry, MapLiteralKey, MethodCallExpr, PackItem, PackLabel, Pattern, SetLiteralEntry,
    Statement,
};

fn is_pure_expr(expr: &Expr) -> bool {
    match expr {
        Expr::Int { .. }
        | Expr::Float { .. }
        | Expr::Imaginary { .. }
        | Expr::String { .. }
        | Expr::Char { .. }
        | Expr::Boolean { .. }
        | Expr::Var { .. }
        | Expr::Field { .. }
        | Expr::SelfVar { .. }
        | Expr::SelfClass { .. }
        | Expr::SuperVar { .. } => true,
        Expr::Assignment(_) | Expr::SetProperty(_) | Expr::SetIndex(_) => false,
        Expr::Unary(u) => is_pure_expr(&u.expr),
        Expr::Binary(b) => is_pure_expr(&b.left) && is_pure_expr(&b.right),
        Expr::Membership(m) => is_pure_expr(&m.left) && is_pure_expr(&m.right),
        Expr::IsMembership(m) => is_pure_expr(&m.left) && is_pure_expr(&m.candidates),
        // Membership is compiler-owned and dispatches no user code.
        Expr::TypeTest(test) => is_pure_expr(&test.subject),
        Expr::MethodCall(m) => {
            // impure list: mutable sends like add, remove, put, or setter name=
            let impure_names = [
                "add",
                "remove",
                "put",
                "append",
                "prepend",
                "clear",
                "insert",
                "popFirst",
                "popLast",
                "removeAll",
                "swap",
            ];
            if impure_names.contains(&m.method.as_str()) || m.method.ends_with('=') {
                return false;
            }
            is_pure_expr(&m.object) && m.args.iter().all(is_pure_pack_item)
        }
        Expr::UnqualifiedCall(m) => m.args.iter().all(is_pure_pack_item),
        Expr::GetProperty(g) => is_pure_expr(&g.object),
        Expr::Index(i) => is_pure_expr(&i.object) && i.args.iter().all(is_pure_pack_item),
        Expr::MapLiteral(map) => map.entries.iter().all(|entry| match entry {
            MapLiteralEntry::Association { key, value, .. } => {
                let key_pure = match key {
                    MapLiteralKey::BareSymbol { .. } => true,
                    MapLiteralKey::Computed { expr, .. } => is_pure_expr(expr),
                };
                key_pure && is_pure_expr(value)
            }
            MapLiteralEntry::Expansion { .. } => false,
        }),
        Expr::SetLiteral(set) => set.entries.iter().all(|entry| match entry {
            SetLiteralEntry::Element { expr, .. } => is_pure_expr(expr),
            SetLiteralEntry::Expansion { .. } => false,
        }),
        Expr::BracketLiteral(list) => list.elements.iter().all(|element| match element {
            BracketLiteralElement::Element { expr, .. } => is_pure_expr(expr),
            BracketLiteralElement::Expansion { .. } => false,
        }),
        Expr::Block(b) => b.body.iter().all(|s| match s {
            Statement::Expr { expr, .. } => is_pure_expr(expr),
            Statement::Let(l) => l.value.as_ref().is_none_or(is_pure_expr),
            Statement::Return(r) => r.value.as_ref().is_none_or(is_pure_expr),
            _ => false,
        }),
        _ => true,
    }
}

fn is_pure_pack_item(item: &PackItem) -> bool {
    match item {
        PackItem::Positional { expr, .. } | PackItem::Expand { expr, .. } => is_pure_expr(expr),
        PackItem::Labeled { label, value, .. } => !matches!(label, PackLabel::Computed { expr, .. } if !is_pure_expr(expr)) && is_pure_expr(value),
    }
}

/// Recognizes the `old(sub)` pseudo-selector call shape. `old` is a reserved
/// name meaningful only inside `@ensures` (annotations-contracts.md); it is
/// not an ordinary method — the parser has no bare-call grammar (calls
/// always need an explicit receiver), so `old(sub)` parses as an *invocation
/// of the variable* `old` — `Expr::MethodCall{ object: Var("old"), method:
/// "call", args: [sub] }` (`parse_call`'s bare-`(args)` postfix, mirroring
/// how a `Function`/`Block` value stored in a var is called). Matching on
/// this exact shape, not a method literally named `old`, is what lets
/// `old(...)` compile at all — `old` is never a real binding.
fn as_old_call(m: &MethodCallExpr) -> bool {
    m.method == "call" && m.args.len() == 1 && matches!(&m.object, Expr::Var { value, .. } if value == "old")
}

fn contains_old_call(expr: &Expr) -> bool {
    match expr {
        Expr::UnqualifiedCall(m) => m.name == "old" && m.args.len() == 1 || m.args.iter().any(contains_old_call_in_pack_item),
        Expr::MethodCall(m) => {
            if as_old_call(m) {
                true
            } else {
                contains_old_call(&m.object) || m.args.iter().any(contains_old_call_in_pack_item)
            }
        }
        Expr::Unary(u) => contains_old_call(&u.expr),
        Expr::Binary(b) => contains_old_call(&b.left) || contains_old_call(&b.right),
        Expr::Membership(m) => contains_old_call(&m.left) || contains_old_call(&m.right),
        Expr::IsMembership(m) => contains_old_call(&m.left) || contains_old_call(&m.candidates),
        Expr::TypeTest(test) => contains_old_call(&test.subject),
        Expr::Index(i) => contains_old_call(&i.object) || i.args.iter().any(contains_old_call_in_pack_item),
        Expr::GetProperty(g) => contains_old_call(&g.object),
        Expr::MapLiteral(map) => map.entries.iter().any(|entry| match entry {
            MapLiteralEntry::Association { key, value, .. } => {
                matches!(key, MapLiteralKey::Computed { expr, .. } if contains_old_call(expr)) || contains_old_call(value)
            }
            MapLiteralEntry::Expansion { expr, .. } => contains_old_call(expr),
        }),
        Expr::SetLiteral(set) => set.entries.iter().any(|entry| match entry {
            SetLiteralEntry::Element { expr, .. } | SetLiteralEntry::Expansion { expr, .. } => contains_old_call(expr),
        }),
        Expr::BracketLiteral(list) => list.elements.iter().any(|element| match element {
            BracketLiteralElement::Element { expr, .. } | BracketLiteralElement::Expansion { expr, .. } => contains_old_call(expr),
        }),
        _ => false,
    }
}

fn contains_old_call_in_pack_item(item: &PackItem) -> bool {
    match item {
        PackItem::Positional { expr, .. } | PackItem::Expand { expr, .. } => contains_old_call(expr),
        PackItem::Labeled { label, value, .. } => matches!(label, PackLabel::Computed { expr, .. } if contains_old_call(expr)) || contains_old_call(value),
    }
}

fn validate_purity(args: &[Expr]) -> Result<(), CompilerError> {
    for arg in args {
        if !is_pure_expr(arg) {
            return Err(CompilerError::Message(
                "contract.impure_predicate: predicate contains mutating or side-effecting operations".to_string(),
            ));
        }
    }
    Ok(())
}

pub struct RequiresExpander;
impl AttributeExpander for RequiresExpander {
    fn legal_targets(&self) -> &'static [Target] {
        &[Target::Method, Target::Getter, Target::Setter]
    }

    fn expand(&self, ctx: &mut ExpandCtx, member: &mut ClassMember, args: &[Expr]) -> Result<(), CompilerError> {
        validate_purity(args)?;

        // §3.6 axis 1 (guard stripping): `@requires` is woven in `Debug`
        // and `Release` (row 1/2 of the table) — only `Unchecked` strips it.
        // Purity validation above still runs regardless of mode: it is a
        // compile-time soundness floor, not a runtime guard, so stripping
        // the *guard* must not also silently skip catching an impure
        // predicate (implementer judgment call, flagged in the return
        // contract — the plan does not state this explicitly).
        if ctx.compile_mode == CompileMode::Unchecked {
            for arg in args {
                if contains_old_call(arg) {
                    return Err(CompilerError::Message(
                        "contract.old_in_precondition: requires cannot contain old() expressions".to_string(),
                    ));
                }
            }
            return Ok(());
        }

        let method_name = match member {
            ClassMember::Method(m) => m.name.clone(),
            ClassMember::Getter(g) => g.name.clone(),
            ClassMember::Setter(s) => s.name.clone(),
            _ => return Ok(()),
        };

        // requires checks go directly into the prologue
        let Some(body) = (match member {
            ClassMember::Method(m) => statements_mut_for_weaving(&mut m.body),
            ClassMember::Getter(g) => statements_mut_for_weaving(&mut g.body),
            ClassMember::Setter(s) => statements_mut_for_weaving(&mut s.body),
            _ => None,
        }) else {
            return Ok(());
        };

        // Weave requires in declaration order
        let mut new_prologue = Vec::new();
        for arg in args {
            if contains_old_call(arg) {
                return Err(CompilerError::Message(
                    "contract.old_in_precondition: requires cannot contain old() expressions".to_string(),
                ));
            }

            let range = arg.range();
            let err_msg = format!("Precondition failed for method `{}`: {}", method_name, arg.range().start);
            new_prologue.push(build_check_stmt(arg.clone(), "PreconditionError", err_msg, range));
        }

        new_prologue.append(body);
        *body = new_prologue;

        Ok(())
    }
}

pub struct EnsuresExpander;
impl AttributeExpander for EnsuresExpander {
    fn legal_targets(&self) -> &'static [Target] {
        &[Target::Method, Target::Getter, Target::Setter]
    }

    fn expand(&self, ctx: &mut ExpandCtx, member: &mut ClassMember, args: &[Expr]) -> Result<(), CompilerError> {
        validate_purity(args)?;

        // §3.6 axis 1 (guard stripping): `@ensures` is woven only in
        // `Debug` (row 1) — both `Release` and `Unchecked` strip it
        // (rows 2/3). Purity validation still runs unconditionally, same
        // rationale as `RequiresExpander`.
        if ctx.compile_mode != CompileMode::Debug {
            return Ok(());
        }

        let method_name = match member {
            ClassMember::Method(m) => m.name.clone(),
            ClassMember::Getter(g) => g.name.clone(),
            ClassMember::Setter(s) => s.name.clone(),
            _ => return Ok(()),
        };

        let Some(body) = (match member {
            ClassMember::Method(m) => statements_mut_for_weaving(&mut m.body),
            ClassMember::Getter(g) => statements_mut_for_weaving(&mut g.body),
            ClassMember::Setter(s) => statements_mut_for_weaving(&mut s.body),
            _ => None,
        }) else {
            return Ok(());
        };

        // 1. Hoist old(...) calls to lets
        let mut old_lets = Vec::new();
        let mut new_args = Vec::new();

        for arg in args {
            let mut rewritten_arg = arg.clone();
            rewrite_old_calls(&mut rewritten_arg, &mut old_lets)?;
            new_args.push(rewritten_arg);
        }

        // Prepend old lets to the body
        let mut new_body = old_lets;

        // If body has early returns, we rewrite them or we can wrap the whole body in a block call
        // Wait, ensures must verify on *all* exit paths. Wrapping in a block or rewriting Statement::Return.
        // Let's rewrite returns recursively in the body.
        rewrite_returns(body, &new_args, &method_name);

        new_body.append(body);

        // Append ensures checks at the end if the body doesn't end with an explicit Return
        let last_is_return = body.last().is_some_and(|s| matches!(s, Statement::Return(_)));
        if !last_is_return {
            // Bind last expression to __result if it's Statement::Expr
            let mut result_stmt = None;
            if let Some(Statement::Expr { expr, range }) = new_body.last().cloned() {
                new_body.pop();
                let range = expr.range();
                new_body.push(Statement::Let(LetBinding {
                    kind: BindingKind::Let,
                    pattern: Pattern::Name {
                        name: "__result".to_string(),
                        range,
                    },
                    annotation: None,
                    value: Some(expr),
                    export_range: None,
                    range,
                }));
                result_stmt = Some(Statement::Expr {
                    expr: Expr::Var {
                        value: "__result".to_string(),
                        range,
                    },
                    range,
                });
            }

            for arg in &new_args {
                let range = arg.range();
                let err_msg = format!("Postcondition failed for method `{}`: {}", method_name, arg.range().start);
                new_body.push(build_check_stmt(arg.clone(), "PostconditionError", err_msg, range));
            }

            if let Some(stmt) = result_stmt {
                new_body.push(stmt);
            }
        }

        *body = new_body;
        Ok(())
    }
}

fn rewrite_old_calls(expr: &mut Expr, old_lets: &mut Vec<Statement>) -> Result<(), CompilerError> {
    match expr {
        Expr::UnqualifiedCall(m) if m.name == "old" && m.args.len() == 1 => {
            let mut inner = pack_item_value(&m.args[0]).clone();
            rewrite_old_calls(&mut inner, old_lets)?;
            if matches!(&inner, Expr::SelfVar { .. } | Expr::SelfClass { .. } | Expr::SuperVar { .. }) {
                return Err(CompilerError::Message(
                    "contract.old_on_mutable: old() operand must not be the whole receiver (aliases the live, mutable object)".to_string(),
                ));
            }
            let var_name = format!("__old_{}", old_lets.len());
            let range = m.range;
            old_lets.push(Statement::Let(LetBinding {
                kind: BindingKind::Let,
                pattern: Pattern::Name { name: var_name.clone(), range },
                annotation: None,
                value: Some(inner),
                export_range: None,
                range,
            }));
            *expr = Expr::Var { value: var_name, range };
        }
        Expr::UnqualifiedCall(m) => {
            for arg in &mut m.args {
                rewrite_old_calls_in_pack_item(arg, old_lets)?;
            }
        }
        Expr::MethodCall(m) if as_old_call(m) => {
            let mut inner = pack_item_value(&m.args[0]).clone();
            rewrite_old_calls(&mut inner, old_lets)?;

            // contract.old_on_mutable: capturing the whole receiver aliases
            // the live, mutable object — `old(self)`/`old(super)` can never
            // observe pre-mutation state, since the snapshot is the same
            // reference the method goes on to mutate (annotations-contracts.md
            // "old(...) ⊗ mutable aliasing"). Anything else (a field read, a
            // getter call, an arithmetic expression) is accepted: Telos is
            // dynamically typed with no flow analysis (the same floor-not-proof
            // limitation as the truthiness ban, ADR-0021), so whether a given
            // sub-expression's *runtime value* is itself a mutable heap
            // reference can't be checked here — only the unambiguous
            // whole-receiver case is.
            match &inner {
                Expr::SelfVar { .. } | Expr::SelfClass { .. } | Expr::SuperVar { .. } => {
                    return Err(CompilerError::Message(
                        "contract.old_on_mutable: old() operand must not be the whole receiver (aliases the live, mutable object)".to_string(),
                    ));
                }
                _ => {}
            }

            let var_name = format!("__old_{}", old_lets.len());
            let range = m.range;
            old_lets.push(Statement::Let(LetBinding {
                kind: BindingKind::Let,
                pattern: Pattern::Name { name: var_name.clone(), range },
                annotation: None,
                value: Some(inner),
                export_range: None,
                range,
            }));

            *expr = Expr::Var { value: var_name, range };
        }
        Expr::MethodCall(m) => {
            rewrite_old_calls(&mut m.object, old_lets)?;
            for arg in &mut m.args {
                rewrite_old_calls_in_pack_item(arg, old_lets)?;
            }
        }
        Expr::Unary(u) => rewrite_old_calls(&mut u.expr, old_lets)?,
        Expr::Binary(b) => {
            rewrite_old_calls(&mut b.left, old_lets)?;
            rewrite_old_calls(&mut b.right, old_lets)?;
        }
        Expr::Membership(m) => {
            rewrite_old_calls(&mut m.left, old_lets)?;
            rewrite_old_calls(&mut m.right, old_lets)?;
        }
        Expr::IsMembership(m) => {
            rewrite_old_calls(&mut m.left, old_lets)?;
            rewrite_old_calls(&mut m.candidates, old_lets)?;
        }
        Expr::TypeTest(test) => rewrite_old_calls(&mut test.subject, old_lets)?,
        Expr::Index(i) => {
            rewrite_old_calls(&mut i.object, old_lets)?;
            for arg in &mut i.args {
                rewrite_old_calls_in_pack_item(arg, old_lets)?;
            }
        }
        Expr::GetProperty(g) => rewrite_old_calls(&mut g.object, old_lets)?,
        Expr::MapLiteral(map) => {
            for entry in &mut map.entries {
                match entry {
                    MapLiteralEntry::Association { key, value, .. } => {
                        if let MapLiteralKey::Computed { expr, .. } = key {
                            rewrite_old_calls(expr, old_lets)?;
                        }
                        rewrite_old_calls(value, old_lets)?;
                    }
                    MapLiteralEntry::Expansion { expr, .. } => rewrite_old_calls(expr, old_lets)?,
                }
            }
        }
        Expr::SetLiteral(set) => {
            for entry in &mut set.entries {
                match entry {
                    SetLiteralEntry::Element { expr, .. } | SetLiteralEntry::Expansion { expr, .. } => rewrite_old_calls(expr, old_lets)?,
                }
            }
        }
        Expr::BracketLiteral(list) => {
            for element in &mut list.elements {
                match element {
                    BracketLiteralElement::Element { expr, .. } | BracketLiteralElement::Expansion { expr, .. } => rewrite_old_calls(expr, old_lets)?,
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn pack_item_value(item: &PackItem) -> &Expr {
    match item {
        PackItem::Positional { expr, .. } | PackItem::Expand { expr, .. } => expr,
        PackItem::Labeled { value, .. } => value,
    }
}

fn rewrite_old_calls_in_pack_item(item: &mut PackItem, old_lets: &mut Vec<Statement>) -> Result<(), CompilerError> {
    match item {
        PackItem::Positional { expr, .. } | PackItem::Expand { expr, .. } => rewrite_old_calls(expr, old_lets),
        PackItem::Labeled { label, value, .. } => {
            if let PackLabel::Computed { expr, .. } = label {
                rewrite_old_calls(expr, old_lets)?;
            }
            rewrite_old_calls(value, old_lets)
        }
    }
}

fn rewrite_returns(body: &mut Vec<Statement>, ensures_args: &[Expr], method_name: &str) {
    let mut rewritten = Vec::new();
    for stmt in std::mem::take(body) {
        match stmt {
            Statement::Return(ret) => {
                let range = ret.range;
                let value_expr = ret.value.unwrap_or(Expr::Var {
                    value: "None".to_string(),
                    range,
                });
                let mut local_block = Vec::new();

                // let __result = value_expr
                local_block.push(Statement::Let(LetBinding {
                    kind: BindingKind::Let,
                    pattern: Pattern::Name {
                        name: "__result".to_string(),
                        range,
                    },
                    annotation: None,
                    value: Some(value_expr),
                    export_range: None,
                    range,
                }));

                for arg in ensures_args {
                    let arg_range = arg.range();
                    let err_msg = format!("Postcondition failed for method `{}`: {}", method_name, arg.range().start);
                    local_block.push(build_check_stmt(arg.clone(), "PostconditionError", err_msg, arg_range));
                }

                // return __result
                local_block.push(Statement::Return(telos_ast::ast::ReturnStatement {
                    value: Some(Expr::Var {
                        value: "__result".to_string(),
                        range,
                    }),
                    range,
                }));

                rewritten.push(Statement::Expr {
                    expr: Expr::Block(Box::new(BlockExpr {
                        params: telos_ast::ast::ClosureParameters::default(),
                        body: local_block,
                        expr_body: false,
                        is_try_clause: false,
                        range,
                    })),
                    range,
                });
            }
            Statement::Expr {
                expr: Expr::Block(mut b),
                range,
            } => {
                rewrite_returns(&mut b.body, ensures_args, method_name);
                rewritten.push(Statement::Expr { expr: Expr::Block(b), range });
            }
            _ => rewritten.push(stmt),
        }
    }
    *body = rewritten;
}

/// Registry entry for `@invariant` as a class-target attribute.
///
/// This impl's own [`AttributeExpander::expand`] is a deliberate no-op: the
/// registry/legality-check machinery in [`expand_class_attributes`] requires
/// every registered name to have an `AttributeExpander` row so `attr.unknown`
/// fires correctly, but `@invariant`'s actual weave — folding
/// [`ClassDef::invariants`] into every public non-static, non-constructor
/// member's prologue/epilogue (ADR-0052 Fix 1) — needs the *whole class*
/// (every member, not just the one this attribute happened to be attached
/// to), so it runs once from [`expand_class_attributes`] itself via
/// `weave_invariant_checks`, not per-attribute through this trait method.
pub struct InvariantExpander;
impl AttributeExpander for InvariantExpander {
    fn legal_targets(&self) -> &'static [Target] {
        &[Target::Class] // Note: standalone invariant is parsed directly to class.invariants, but @invariant class-decorator target is legal too
    }

    fn expand(&self, _ctx: &mut ExpandCtx, _member: &mut ClassMember, _args: &[Expr]) -> Result<(), CompilerError> {
        Ok(())
    }
}

/// Registry entry for `@get` (U-ANNOT-LAYOUT §3.2, `annotations-construct.md`
/// §"@get/@set"). This deliberate-no-op shape means
/// derive appends a sibling [`ClassMember::Getter`] next to the `Field` this
/// attribute is attached to, which `AttributeExpander::expand`'s
/// mutate-in-place signature cannot do — the real derive runs once from
/// [`expand_class_attributes`] via `derive_accessors`. This row only exists
/// so `attr.unknown`/`attr.illegal_target` fire correctly for `@get`.
pub struct GetExpander;
impl AttributeExpander for GetExpander {
    fn legal_targets(&self) -> &'static [Target] {
        &[Target::Field]
    }

    fn expand(&self, _ctx: &mut ExpandCtx, _member: &mut ClassMember, _args: &[Expr]) -> Result<(), CompilerError> {
        Ok(())
    }
}

/// Registry entry for `@set` — see [`GetExpander`].
pub struct SetExpander;
impl AttributeExpander for SetExpander {
    fn legal_targets(&self) -> &'static [Target] {
        &[Target::Field]
    }

    fn expand(&self, _ctx: &mut ExpandCtx, _member: &mut ClassMember, _args: &[Expr]) -> Result<(), CompilerError> {
        Ok(())
    }
}

/// Registry entry for `@data` as a class-target attribute (U-ANNOT-LAYOUT
/// §3.4, `annotations-data.md` §"`@data`"). Same deliberate-no-op shape as
/// `@data`'s real derive (constructor reuse/generation
/// plus `==`/`hash`/`toString`/`with(...)`) needs the whole class's declared
/// fields and existing members, so it runs once from
/// [`expand_class_attributes`] via `derive_data`, not per-attribute through
/// this trait method. The registry row still exists so `attr.unknown`/
/// `attr.illegal_target` fire correctly for `@data`.
pub struct DataExpander;
impl AttributeExpander for DataExpander {
    fn legal_targets(&self) -> &'static [Target] {
        &[Target::Class]
    }

    fn expand(&self, _ctx: &mut ExpandCtx, _member: &mut ClassMember, _args: &[Expr]) -> Result<(), CompilerError> {
        Ok(())
    }
}

/// Registry entry for `@On` — the builtin attribute carrying legality + tier
/// for a user `Attribute` subclass's own header (M-ATTR-ROOT,
/// `attribute-classes.md` §"`@On`"). Like [`InvariantExpander`]/
/// `InvariantExpander`, this impl's own [`AttributeExpander::expand`] is a
/// deliberate no-op — `@On`'s actual work (tier-vs-hook validation, forced to
/// positional args by the parser's arg-list grammar, see
/// `docs/forge/DEFERRED.md`) needs the *whole class* (its declared members,
/// to check for a matching reserved hook selector), so it runs once from
/// [`expand_class_attributes`] itself via `validate_attribute_class`, not
/// per-attribute through this trait method. The registry row still exists so
/// `@On` on any non-`Class` target raises the ordinary `attr.illegal_target`.
pub struct OnExpander;
impl AttributeExpander for OnExpander {
    fn legal_targets(&self) -> &'static [Target] {
        &[Target::Class]
    }

    fn expand(&self, _ctx: &mut ExpandCtx, _member: &mut ClassMember, _args: &[Expr]) -> Result<(), CompilerError> {
        Ok(())
    }
}

/// Registry entry for `@ignore` (`docs/spec/v0.2/decorators/ignore.md`) — the
/// sanctioned drop. Its deliberate no-op expander is paired with a marked
/// member that is removed wholesale by [`expand_class_attributes`]'s ignore
/// drop pass, not through this trait method. This row exists so
/// `@ignore` is a legal name and its target is checked.
///
/// `@ignore` asserts nothing about a Rust binding — it is
/// the one attribute whose entire meaning is "the compiler does not compile
/// this member".
pub struct IgnoreExpander;
impl AttributeExpander for IgnoreExpander {
    fn legal_targets(&self) -> &'static [Target] {
        &[Target::Method, Target::Getter, Target::Setter]
    }

    fn expand(&self, _ctx: &mut ExpandCtx, _member: &mut ClassMember, _args: &[Expr]) -> Result<(), CompilerError> {
        Ok(())
    }
}

fn statements_mut_for_weaving(body: &mut MemberBody) -> Option<&mut Vec<Statement>> {
    let prior = std::mem::replace(body, MemberBody::Declaration);
    *body = match prior {
        MemberBody::Expression(expression) => {
            let range = expression.range();
            MemberBody::Block(vec![Statement::Return(ReturnStatement {
                value: Some(expression),
                range,
            })])
        }
        other => other,
    };
    if matches!(body, MemberBody::Declaration) {
        None
    } else {
        body.statements_mut()
    }
}

pub struct AttributeRegistry {
    expanders: [Option<Box<dyn AttributeExpander + Send + Sync>>; 16],
}

impl Default for AttributeRegistry {
    fn default() -> Self {
        let mut expanders: [Option<Box<dyn AttributeExpander + Send + Sync>>; 16] = Default::default();
        expanders[BuiltinAttr::Requires as usize] = Some(Box::new(RequiresExpander));
        expanders[BuiltinAttr::Ensures as usize] = Some(Box::new(EnsuresExpander));
        expanders[BuiltinAttr::Invariant as usize] = Some(Box::new(InvariantExpander));
        expanders[BuiltinAttr::Get as usize] = Some(Box::new(GetExpander));
        expanders[BuiltinAttr::Set as usize] = Some(Box::new(SetExpander));
        expanders[BuiltinAttr::Data as usize] = Some(Box::new(DataExpander));
        expanders[BuiltinAttr::On as usize] = Some(Box::new(OnExpander));
        expanders[BuiltinAttr::Ignore as usize] = Some(Box::new(IgnoreExpander));
        Self { expanders }
    }
}

impl AttributeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_builtin(&self, attr: BuiltinAttr) -> Option<&(dyn AttributeExpander + Send + Sync)> {
        self.expanders[attr as usize].as_deref()
    }

    pub fn get(&self, name: &str) -> Option<&(dyn AttributeExpander + Send + Sync)> {
        BuiltinAttr::parse(name).and_then(|b| self.get_builtin(b))
    }
}

/// Strips a single leading underscore from a declared field's name
/// (`"_x"` → `"x"`), the naming convention used for field-derived
/// initializer parameters and labels. A
/// field name with no leading underscore is returned unchanged.
fn strip_leading_underscore(name: &str) -> String {
    name.strip_prefix('_').unwrap_or(name).to_string()
}

/// Builds `_field = value` — an ordinary field assignment statement, the
/// shape every field-derived initializer body statement takes.
fn field_assign_stmt(field_name: &str, value: Expr, range: SourceRange) -> Statement {
    Statement::Expr {
        expr: Expr::Assignment(Box::new(AssignmentExpr {
            name: Box::new(Expr::Field {
                value: field_name.to_string(),
                kind: FieldKind::Source,
                range,
            }),
            value,
            range,
        })),
        range,
    }
}

fn constructor_product_for_origin(
    ctx: &ExpandCtx<'_>,
    origin: ConstructorOrigin,
    range: SourceRange,
) -> Result<ConstructorInitializationProduct, CompilerError> {
    let owner = ctx.constructor_owner.as_ref().ok_or_else(|| {
        CompilerError::Message(format!(
            "constructor.semantic_product_missing: no semantic owner for class construction at {range:?}"
        ))
    })?;
    let products = ctx.constructor_initializations.ok_or_else(|| {
        CompilerError::Message(format!(
            "constructor.semantic_product_missing: no analyzed constructor products for `{}`",
            owner.name
        ))
    })?;
    let mut matching = products
        .iter()
        .map(|(_, product)| product)
        .filter(|product| product.factory.try_declaration_owner() == Some(owner) && product.origin == origin);
    let product = matching.next().cloned().ok_or_else(|| {
        CompilerError::Message(format!(
            "constructor.semantic_product_missing: `{}` has no {origin:?} construction product",
            owner.name
        ))
    })?;
    if matching.next().is_some() {
        return Err(CompilerError::Message(format!(
            "constructor.semantic_product_ambiguous: `{}` has multiple {origin:?} construction products",
            owner.name
        )));
    }
    validate_constructor_signature_pair(ctx, &product, range)?;
    Ok(product)
}

fn validate_constructor_signature_pair(ctx: &ExpandCtx<'_>, product: &ConstructorInitializationProduct, range: SourceRange) -> Result<(), CompilerError> {
    let signatures = ctx
        .callable_signatures
        .ok_or_else(|| CompilerError::Message(format!("constructor.semantic_signature_missing: no canonical callable signatures at {range:?}")))?;
    let factory = signatures.get(&product.factory).ok_or_else(|| {
        CompilerError::Message(format!(
            "constructor.semantic_signature_missing: factory `{}`",
            product.factory.selector.encode()
        ))
    })?;
    let initializer = signatures.get(&product.initializer).ok_or_else(|| {
        CompilerError::Message(format!(
            "constructor.semantic_signature_missing: initializer `{}`",
            product.initializer.selector.encode()
        ))
    })?;
    if factory.callable != product.factory
        || factory.selector != product.factory.selector
        || initializer.callable != product.initializer
        || initializer.selector != product.initializer.selector
        || factory.parameters.len() != initializer.parameters.len()
        || factory
            .parameters
            .iter()
            .zip(initializer.parameters.iter())
            .enumerate()
            .any(|(index, (factory, initializer))| {
                factory.external_label != initializer.external_label
                    || factory.rest != initializer.rest
                    || factory.id.callable != product.factory
                    || factory.id.index != index as u32
                    || initializer.id.callable != product.initializer
                    || initializer.id.index != index as u32
            })
    {
        return Err(CompilerError::Message(format!(
            "constructor.semantic_signature_mismatch: factory `{}` and initializer `{}` do not form the published pair",
            product.factory.selector.encode(),
            product.initializer.selector.encode()
        )));
    }
    Ok(())
}

fn register_constructor_product(ctx: &mut ExpandCtx<'_>, range: SourceRange, product: ConstructorInitializationProduct) -> Result<(), CompilerError> {
    if let Some(previous) = ctx.constructor_products_by_range.insert(range, product.clone())
        && previous != product
    {
        return Err(CompilerError::Message(format!(
            "constructor.semantic_product_ambiguous: multiple construction paths claim {range:?}"
        )));
    }
    Ok(())
}

fn constructor_parameters(ctx: &ExpandCtx<'_>, product: &ConstructorInitializationProduct, range: SourceRange) -> Result<Vec<ParameterDef>, CompilerError> {
    validate_constructor_signature_pair(ctx, product, range)?;
    let signatures = ctx
        .callable_signatures
        .ok_or_else(|| CompilerError::Message(format!("constructor.semantic_signature_missing: no canonical callable signatures at {range:?}")))?;
    let signature = signatures.get(&product.factory).ok_or_else(|| {
        CompilerError::Message(format!(
            "constructor.semantic_signature_missing: factory `{}`",
            product.factory.selector.encode()
        ))
    })?;
    let has_generated_mapping = matches!(product.origin, ConstructorOrigin::DerivedFields | ConstructorOrigin::DataPrimary);
    if (has_generated_mapping
        && (product.parameter_fields.len() != signature.parameters.len()
            || product
                .parameter_fields
                .iter()
                .zip(signature.parameters.iter())
                .any(|(mapping, parameter)| mapping.parameter != parameter.id)))
        || (!has_generated_mapping && product.origin != ConstructorOrigin::PrimaryHeader && !product.parameter_fields.is_empty())
    {
        return Err(CompilerError::Message(format!(
            "constructor.semantic_mapping_mismatch: factory `{}` does not match its published parameter-to-field mapping",
            product.factory.selector.encode()
        )));
    }
    signature
        .parameters
        .iter()
        .map(|parameter| {
            if parameter.rest != RestMode::None {
                return Err(CompilerError::Message(format!(
                    "constructor.rest_unsupported: canonical constructor `{}` has a rest parameter",
                    product.factory.selector.encode()
                )));
            }
            let source_parameter_range = parameter.source.as_ref().map(|source| source.range);
            let parameter_range = source_parameter_range.unwrap_or(range);
            Ok(ParameterDef {
                attributes: Vec::new(),
                name: parameter.local_name.to_string(),
                name_range: source_parameter_range,
                label: parameter.external_label.as_ref().map(ToString::to_string),
                label_range: None,
                rest_mode: parameter.rest,
                annotation: None,
                range: parameter_range,
            })
        })
        .collect()
}

fn source_field_for_id<'a>(
    fields: &'a [FieldDef],
    ctx: &ExpandCtx<'_>,
    field: &telos_semantic::identity::FieldId,
    range: SourceRange,
) -> Result<&'a FieldDef, CompilerError> {
    if Some(&field.owner) != ctx.constructor_owner.as_ref() || field.side != telos_semantic::identity::DispatchSide::Instance {
        return Err(CompilerError::Message(format!(
            "constructor.semantic_field_mismatch: field `{}` is not owned by this instance class",
            field.name
        )));
    }
    let mut matching = fields.iter().filter(|declaration| declaration.name == field.name.as_ref());
    let declaration = matching.next().ok_or_else(|| {
        CompilerError::Message(format!(
            "constructor.semantic_field_missing: source has no declaration for `{}` at {range:?}",
            field.name
        ))
    })?;
    if matching.next().is_some() {
        return Err(CompilerError::Message(format!(
            "constructor.semantic_field_ambiguous: `{}` has duplicate source declarations",
            field.name
        )));
    }
    Ok(declaration)
}

fn default_field_assignments(
    fields: &[FieldDef],
    ctx: &ExpandCtx<'_>,
    product: &ConstructorInitializationProduct,
    fallback_range: SourceRange,
) -> Result<Vec<Statement>, CompilerError> {
    product
        .default_fields
        .iter()
        .map(|field_id| {
            let field = source_field_for_id(fields, ctx, field_id, fallback_range)?;
            let default = field
                .default
                .as_ref()
                .ok_or_else(|| CompilerError::Message(format!("constructor.semantic_default_missing: `{}` has no source default", field_id.name)))?;
            Ok(field_assign_stmt(&field.name, default.clone(), field.range))
        })
        .collect()
}

fn constructor_parameter_assignments(
    fields: &[FieldDef],
    ctx: &ExpandCtx<'_>,
    product: &ConstructorInitializationProduct,
    parameters: &[ParameterDef],
) -> Result<Vec<Statement>, CompilerError> {
    let signatures = ctx
        .callable_signatures
        .ok_or_else(|| CompilerError::Message("constructor.semantic_signature_missing: no canonical callable signatures".to_string()))?;
    let signature = signatures.get(&product.factory).ok_or_else(|| {
        CompilerError::Message(format!(
            "constructor.semantic_signature_missing: factory `{}`",
            product.factory.selector.encode()
        ))
    })?;
    if product.parameter_fields.len() != parameters.len() || signature.parameters.len() != parameters.len() {
        return Err(CompilerError::Message(format!(
            "constructor.semantic_mapping_mismatch: factory `{}` has inconsistent parameter and field counts",
            product.factory.selector.encode()
        )));
    }
    product
        .parameter_fields
        .iter()
        .zip(parameters)
        .zip(signature.parameters.iter())
        .map(|((mapping, parameter), signature_parameter)| {
            if mapping.parameter != signature_parameter.id || signature_parameter.id.callable != product.factory {
                return Err(CompilerError::Message(format!(
                    "constructor.semantic_mapping_mismatch: factory `{}` has a noncanonical parameter-to-field mapping",
                    product.factory.selector.encode()
                )));
            }
            let field = source_field_for_id(fields, ctx, &mapping.field, parameter.range)?;
            Ok(field_assign_stmt(
                &field.name,
                Expr::Var {
                    value: parameter.name.clone(),
                    range: parameter.range,
                },
                parameter.range,
            ))
        })
        .collect()
}

fn source_constructor_product_range(ctx: &ExpandCtx<'_>, product: &ConstructorInitializationProduct) -> Result<SourceRange, CompilerError> {
    let signatures = ctx
        .callable_signatures
        .ok_or_else(|| CompilerError::Message("constructor.semantic_signature_missing: no canonical callable signatures".to_string()))?;
    let signature = signatures.get(&product.factory).ok_or_else(|| {
        CompilerError::Message(format!(
            "constructor.semantic_signature_missing: factory `{}`",
            product.factory.selector.encode()
        ))
    })?;
    signature
        .source
        .as_ref()
        .filter(|source| Some(&source.module) == product.factory.try_declaration_owner().map(|owner| &owner.module))
        .map(|source| source.range)
        .ok_or_else(|| {
            CompilerError::Message(format!(
                "constructor.semantic_source_missing: source factory `{}` has no matching source span",
                product.factory.selector.encode()
            ))
        })
}

fn register_source_constructor_products(class: &ClassDef, ctx: &mut ExpandCtx<'_>) -> Result<(), CompilerError> {
    let (Some(owner), Some(products)) = (ctx.constructor_owner.as_ref(), ctx.constructor_initializations) else {
        return Ok(());
    };
    let source_products = products
        .iter()
        .map(|(_, product)| product)
        .filter(|product| {
            matches!(product.origin, ConstructorOrigin::SourceInitializer | ConstructorOrigin::PrimaryHeader)
                && product.factory.try_declaration_owner() == Some(owner)
        })
        .cloned()
        .collect::<Vec<_>>();
    for product in source_products {
        validate_constructor_signature_pair(ctx, &product, class.range)?;
        if product.origin == ConstructorOrigin::PrimaryHeader {
            let matching_ranges: Vec<_> = class
                .members
                .iter()
                .filter_map(|member| match member {
                    ClassMember::Initializer(initializer) if matches!(&initializer.factory, telos_ast::ast::InitializerFactorySyntax::Primary { .. }) => {
                        Some(initializer.range)
                    }
                    _ => None,
                })
                .collect();
            if matching_ranges.len() != 1 {
                return Err(CompilerError::Message(format!(
                    "constructor.semantic_source_mismatch: primary header factory `{}` matched {} initializer declarations",
                    product.factory.selector.encode(),
                    matching_ranges.len()
                )));
            }
            register_constructor_product(ctx, matching_ranges[0], product)?;
            continue;
        }
        let range = source_constructor_product_range(ctx, &product)?;
        let matching_initializers = class.members.iter().filter_map(|member| match member {
            ClassMember::Initializer(initializer) => (initializer.range == range).then_some(initializer),
            _ => None,
        });
        let count = matching_initializers.count();
        if count != 1 {
            return Err(CompilerError::Message(format!(
                "constructor.semantic_source_mismatch: source factory `{}` matched {count} initializer declarations at {range:?}",
                product.factory.selector.encode()
            )));
        }
        register_constructor_product(ctx, range, product)?;
    }
    Ok(())
}

fn constructor_super_statement_index(statements: &[Statement], ctx: &ExpandCtx<'_>) -> Option<usize> {
    statements.iter().position(|statement| {
        let Statement::Expr {
            expr: Expr::MethodCall(call), ..
        } = statement
        else {
            return false;
        };
        matches!(&call.object, Expr::SuperVar { .. })
            && ctx
                .constructor_super_initializers
                .is_some_and(|initializers| initializers.contains_key(&call.range))
    })
}

/// Projects a canonical constructor product into the emitter's existing
/// factory-plus-initializer member shape and appends it to `class.members`.
/// This serves `deriving Init` and `@data`'s primary constructor.
///
/// **Own-fields-only case**: this does not chain a superclass constructor
/// (the inheritance-aware F-fix, `annotations-construct-inheritance.md`, is a
/// separate follow-on build-order step, not implemented here) — a class using
/// `deriving Init` that `is` a superclass with its own constructor gets only its
/// own fields' assignments, never a `super(...)` call.
///
/// A field carrying a `default` expression is omitted from the generated
/// parameter list (`annotations-construct-inheritance.md`: "supply-and-
/// default is mutually exclusive per field"); every defaulted field's default
/// expression is assigned first, in declaration order, *before* the
/// labeled-parameter assignments — so a later field's default (if any) still
/// observes prior defaults already applied.
///
/// Emits the canonical factory and initializer syntax consumed by the existing
/// lowering and compilation path.
///
/// # Errors
///
/// Returns `constructor.selector_collision` if `class` already carries a
/// hand-written initializer of the exact same derived selector (ADR-0012:
/// selector is the sole dispatch key, no last-wins) — a differently-
/// selected hand-written initializer coexists unaffected, since the collision
/// check is selector-keyed.
fn derive_construct(class: &mut ClassDef, ctx: &mut ExpandCtx, attr_range: SourceRange, origin: ConstructorOrigin) -> Result<(), CompilerError> {
    let product = match constructor_product_for_origin(ctx, origin, attr_range) {
        Ok(product) => product,
        Err(error) => {
            let owner = ctx.constructor_owner.as_ref();
            let source_collision = ctx.constructor_initializations.is_some_and(|products| {
                products.iter().any(|(_, product)| {
                    product.origin == ConstructorOrigin::SourceInitializer && owner.is_some_and(|owner| product.factory.try_declaration_owner() == Some(owner))
                })
            });
            if source_collision && origin == ConstructorOrigin::DerivedFields {
                return Err(CompilerError::Message(format!(
                    "constructor.selector_collision: `deriving Init` on class `{}` collides with a hand-written initializer of the same canonical selector",
                    class.name
                )));
            }
            return Err(error);
        }
    };
    let params = constructor_parameters(ctx, &product, attr_range)?;
    let generated_selector = product.factory.selector.clone();
    if let Some(existing) = ctx.constructor_initializations.and_then(|products| {
        products.iter().find(|(_, existing)| {
            existing.origin == ConstructorOrigin::SourceInitializer
                && existing.factory.try_declaration_owner() == ctx.constructor_owner.as_ref()
                && existing.factory.selector == generated_selector
        })
    }) {
        return Err(CompilerError::Message(format!(
            "constructor.selector_collision: `deriving Init` on class `{}` collides with a hand-written initializer of the same canonical selector",
            class.name
        )));
    }
    register_constructor_product(ctx, attr_range, product)?;

    class.members.push(ClassMember::Initializer(telos_ast::ast::InitializerDef {
        init_range: attr_range,
        factory: telos_ast::ast::InitializerFactorySyntax::Primary { self_range: attr_range },
        generic_parameters: Vec::new(),
        params,
        where_clause: None,
        attributes: Vec::new(),
        visibility: Visibility::Public,
        visibility_range: None,
        implementation: ImplementationKind::Telos,
        implementation_range: None,
        body: MemberBody::Block(Vec::new()),
        range: attr_range,
    }));
    Ok(())
}

/// Returns the derived selector `m` would occupy if `m` is a
/// [`ClassMember::Method`]/[`ClassMember::Getter`]/[`ClassMember::Setter`],
/// or `None` for a member kind with no ordinary dispatch selector of its own
/// ([`ClassMember::Field`]).
/// Shared by [`check_selector_collision`]/[`class_has_selector`] — the one
/// place this module computes "what selector does this existing member
/// occupy" generically across member kinds.
fn member_selector(m: &ClassMember) -> Result<Option<String>, CompilerError> {
    Ok(match m {
        ClassMember::Method(md) => {
            let labels: Vec<Option<String>> = md.params.iter().map(|p| p.label.clone()).collect();
            let subject = "method declaration";
            Some(encode_selector(
                &md.name,
                &labels,
                SignatureKind::Method(checked_send_arity(subject, md.params.len(), md.range)?),
            ))
        }
        ClassMember::Initializer(initializer) => {
            let name = match &initializer.factory {
                telos_ast::ast::InitializerFactorySyntax::Primary { .. } => "call",
                telos_ast::ast::InitializerFactorySyntax::Named { name, .. } => name.as_str(),
            };
            let labels: Vec<Option<String>> = initializer.params.iter().map(|parameter| parameter.label.clone()).collect();
            Some(encode_selector(
                name,
                &labels,
                SignatureKind::Method(checked_send_arity("initializer declaration", initializer.params.len(), initializer.range)?),
            ))
        }
        ClassMember::Getter(g) => Some(encode_selector(&g.name, &[], SignatureKind::Getter)),
        ClassMember::Setter(s) => Some(encode_selector(&s.name, &[], SignatureKind::Setter)),
        ClassMember::Index(ix) => {
            let labels: Vec<Option<String>> = ix.params.iter().map(|p| p.label.clone()).collect();
            let kind = match &ix.accessor {
                IndexAccessor::Get => {
                    let arity = checked_send_arity("subscript declaration", ix.params.len(), ix.range)?;
                    SignatureKind::SubscriptGet(arity)
                }
                IndexAccessor::Set { .. } => {
                    checked_send_arity("subscript declaration", ix.params.len() + 1, ix.range)?;
                    SignatureKind::SubscriptSet(ix.params.len() as u8)
                }
            };
            Some(encode_selector("", &labels, kind))
        }
        ClassMember::Delegation(_) | ClassMember::Field(_) | ClassMember::StoredProperty(_) | ClassMember::TypeMember(_) => None,
    })
}

/// Returns source fields plus compiler storage declarations projected from
/// canonical property/backing products. Backing names come only from FieldId.
pub(crate) fn storage_fields_for_class(
    class: &ClassDef,
    products: &[telos_semantic::signature::StoredPropertyProduct],
) -> Result<Vec<FieldDef>, CompilerError> {
    storage_fields_for_members(&class.members, products)
}

fn storage_fields_for_members(members: &[ClassMember], products: &[telos_semantic::signature::StoredPropertyProduct]) -> Result<Vec<FieldDef>, CompilerError> {
    let mut fields = Vec::new();
    for member in members {
        match member {
            ClassMember::Field(field) => fields.push(field.clone()),
            ClassMember::StoredProperty(property) => {
                let product = products
                    .iter()
                    .find(|product| {
                        product.property_name.as_ref() == property.name
                            && (property.side == telos_ast::ast::MemberSideSyntax::Class) == (product.side == telos_semantic::identity::DispatchSide::Class)
                    })
                    .ok_or_else(|| CompilerError::Message(format!("stored_property.semantic_product_missing: `{}`", property.name)))?;
                if product.backing_origin == telos_semantic::signature::StoredPropertyBackingOrigin::Existing {
                    continue;
                }
                let mutable = property.writable || matches!(property.backing, telos_ast::ast::PropertyBackingSyntax::Fused { mutable: true, .. });
                fields.push(FieldDef {
                    name: product.backing_field.name.to_string(),
                    name_range: property.name_range,
                    mutable,
                    side: property.side,
                    class_side_range: property.class_side_range,
                    visibility: property.visibility,
                    visibility_range: property.visibility_range,
                    implementation: property.implementation,
                    implementation_range: property.implementation_range,
                    annotation: property.annotation.clone(),
                    default: property.default.clone(),
                    attributes: Vec::new(),
                    range: property.range,
                });
            }
            _ => {}
        }
    }
    Ok(fields)
}

/// Projects canonical property accessor identities into the existing method
/// compiler. The generated bodies read/write only the product's backing FieldId.
pub(crate) fn stored_property_accessors(
    class: &ClassDef,
    products: &[telos_semantic::signature::StoredPropertyProduct],
    signatures: &telos_semantic::signature::CallableSignatureTable,
) -> Result<Vec<ClassMember>, CompilerError> {
    let mut members = Vec::new();
    for product in products {
        let property = class
            .members
            .iter()
            .find_map(|member| match member {
                ClassMember::StoredProperty(property) if property.name == product.property_name.as_ref() => Some(property),
                _ => None,
            })
            .ok_or_else(|| CompilerError::Message(format!("stored_property.semantic_source_missing: `{}`", product.property_name)))?;
        let side = match product.side {
            telos_semantic::identity::DispatchSide::Instance => telos_ast::ast::MemberSideSyntax::Instance,
            telos_semantic::identity::DispatchSide::Class => telos_ast::ast::MemberSideSyntax::Class,
        };
        let getter_name = match &product.getter.selector.base {
            telos_common::selector::SelectorBase::Named(name) => name.clone(),
            telos_common::selector::SelectorBase::Subscript => {
                return Err(CompilerError::Message(
                    "stored_property.semantic_selector_mismatch: getter is a subscript".to_string(),
                ));
            }
        };
        members.push(ClassMember::Getter(GetterDef {
            name: getter_name,
            generic_parameters: Vec::new(),
            visibility: property.visibility,
            visibility_range: property.visibility_range,
            implementation: property.implementation,
            implementation_range: property.implementation_range,
            is_final: false,
            final_range: None,
            is_intrinsic: false,
            intrinsic_range: None,
            is_const: false,
            const_range: None,
            is_primitive: false,
            return_annotation: None,
            where_clause: None,
            body: MemberBody::Expression(Expr::Field {
                value: product.backing_field.name.to_string(),
                kind: FieldKind::Source,
                range: property.range,
            }),
            side,
            class_side_range: property.class_side_range,
            attributes: Vec::new(),
            range: property.range,
            name_range: property.name_range,
        }));
        if let Some(setter) = &product.setter {
            let signature = signatures
                .get(setter)
                .ok_or_else(|| CompilerError::Message(format!("stored_property.semantic_signature_missing: setter `{}`", setter.selector.encode())))?;
            let parameter = signature.parameters.first().ok_or_else(|| {
                CompilerError::Message(format!(
                    "stored_property.semantic_signature_mismatch: setter `{}` has no parameter",
                    setter.selector.encode()
                ))
            })?;
            let parameter_range = parameter.source.as_ref().map(|source| source.range);
            let param_name = parameter.local_name.to_string();
            let param = ParameterDef {
                attributes: Vec::new(),
                name: param_name.clone(),
                name_range: parameter_range,
                label: parameter.external_label.as_ref().map(ToString::to_string),
                label_range: None,
                rest_mode: parameter.rest,
                annotation: None,
                range: parameter_range.unwrap_or(property.range),
            };
            let target = Expr::Field {
                value: product.backing_field.name.to_string(),
                kind: FieldKind::Source,
                range: property.range,
            };
            members.push(ClassMember::Setter(SetterDef {
                name: match &setter.selector.base {
                    telos_common::selector::SelectorBase::Named(name) => name.clone(),
                    telos_common::selector::SelectorBase::Subscript => {
                        return Err(CompilerError::Message(
                            "stored_property.semantic_selector_mismatch: setter is a subscript".to_string(),
                        ));
                    }
                },
                generic_parameters: Vec::new(),
                param,
                visibility: property.visibility,
                visibility_range: property.visibility_range,
                implementation: property.implementation,
                implementation_range: property.implementation_range,
                is_final: false,
                final_range: None,
                is_intrinsic: false,
                intrinsic_range: None,
                is_const: false,
                const_range: None,
                is_primitive: false,
                return_annotation: None,
                where_clause: None,
                body: MemberBody::Expression(Expr::Assignment(Box::new(AssignmentExpr {
                    name: Box::new(target),
                    value: Expr::Var {
                        value: param_name,
                        range: parameter_range.unwrap_or(property.range),
                    },
                    range: property.range,
                }))),
                side,
                class_side_range: property.class_side_range,
                attributes: Vec::new(),
                range: property.range,
                name_range: property.name_range,
            }));
        }
    }
    Ok(members)
}

/// Returns `attr.accessor_collision` if `class` already carries a
/// hand-written [`ClassMember::Method`]/[`ClassMember::Getter`]/
/// [`ClassMember::Setter`] whose own derived selector
/// ([`member_selector`]) exactly matches `derived_selector` (ADR-0012:
/// selector is the sole dispatch key, no last-wins). Shared by every
/// layout-derive attribute that can collide with a hand-written member
/// (`@get`/`@set`, `@data`'s `==`/`hash`/`toString`/`with(...)`) — plan §3.2
/// asks for one helper here, not N inline copies (`derive_construct`'s own
/// initializer-vs-initializer check is a different member kind and stays as-is).
fn check_selector_collision(class: &ClassDef, ctx: &mut ExpandCtx, derived_selector: &str, attr_name: &str) -> Result<(), CompilerError> {
    if class_has_selector(class, ctx, derived_selector)? {
        return Err(CompilerError::Message(format!(
            "attr.accessor_collision: `@{}` on class `{}` collides with a hand-written member of the same selector",
            attr_name, class.name
        )));
    }
    Ok(())
}

/// Returns `attr.accessor_collision` if `class` already carries a
/// hand-written accessor of the given `base_name`/`kind`
/// ([`check_selector_collision`] specialized to `@get`/`@set`'s
/// getter/setter shape).
fn check_accessor_collision(class: &ClassDef, ctx: &mut ExpandCtx, base_name: &str, kind: SignatureKind, attr_name: &str) -> Result<(), CompilerError> {
    let derived_selector = encode_selector(base_name, &[], kind);
    check_selector_collision(class, ctx, &derived_selector, attr_name)
}

/// Returns whether `class` already carries a member (of any kind
/// [`member_selector`] recognizes) occupying `selector` exactly — a
/// non-erroring existence probe, used where a missing member should be
/// filled in silently rather than reported as a collision (`@data`'s
/// no-op-if-already-present derives).
fn class_has_selector(class: &ClassDef, ctx: &mut ExpandCtx, selector: &str) -> Result<bool, CompilerError> {
    let sym = ctx.interner.intern(selector);
    for m in &class.members {
        if let Some(existing) = member_selector(m)? {
            if ctx.interner.intern(&existing) == sym {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Derives `Getter`/`Setter` members for every declared [`FieldDef`]
/// carrying `@get`/`@set` and appends them to `class.members` (U-ANNOT-LAYOUT
/// §3.2, `annotations-construct.md` §"@get/@set").
///
/// Must run before [`expand_class_attributes`]'s member-level loop consumes
/// each `Field`'s attributes — same signature gap as [`derive_construct`]:
/// `AttributeExpander::expand` only mutates the one member it's attached to,
/// and this derive needs to append sibling members instead.
///
/// Field reads/writes in this AST always use [`Expr::Field`] (never
/// [`Expr::Var`]) — the getter body reads `_label` via `Expr::Field`, and the
/// setter body assigns it via [`field_assign_stmt`] reading its `value`
/// parameter via `Expr::Var` (an ordinary parameter binding, not a field).
///
/// `@get(priv)`'s bare argument is advisory naming only (§3.2) — parsed but
/// not inspected here; nothing gates on it.
fn derive_accessors(class: &mut ClassDef, ctx: &mut ExpandCtx) -> Result<(), CompilerError> {
    let fields: Vec<FieldDef> = class
        .members
        .iter()
        .filter_map(|m| match m {
            ClassMember::Field(f) => Some(f.clone()),
            _ => None,
        })
        .collect();

    for field in &fields {
        let base_name = strip_leading_underscore(&field.name);

        for attr in &field.attributes {
            if attr.name == "get" {
                check_accessor_collision(class, ctx, &base_name, SignatureKind::Getter, "get")?;
                class.members.push(ClassMember::Getter(GetterDef {
                    name: base_name.clone(),
                    generic_parameters: Vec::new(),
                    return_annotation: None,
                    where_clause: None,
                    body: MemberBody::Block(vec![Statement::Expr {
                        expr: Expr::Field {
                            value: field.name.clone(),
                            kind: FieldKind::Source,
                            range: attr.range,
                        },
                        range: attr.range,
                    }]),
                    side: field.side,
                    class_side_range: field.class_side_range,
                    attributes: Vec::new(),
                    visibility: field.visibility,
                    visibility_range: field.visibility_range,
                    implementation: ImplementationKind::Telos,
                    implementation_range: None,
                    is_final: false,
                    final_range: None,
                    is_intrinsic: false,
                    intrinsic_range: None,
                    is_const: false,
                    const_range: None,
                    is_primitive: false,
                    range: attr.range,
                    name_range: attr.range,
                }));
            } else if attr.name == "set" {
                check_accessor_collision(class, ctx, &base_name, SignatureKind::Setter, "set")?;
                class.members.push(ClassMember::Setter(SetterDef {
                    name: base_name.clone(),
                    generic_parameters: Vec::new(),
                    param: ParameterDef {
                        attributes: Vec::new(),
                        name: "value".to_string(),
                        name_range: None,
                        label: None,
                        label_range: None,
                        rest_mode: RestMode::None,
                        annotation: None,
                        range: attr.range,
                    },
                    return_annotation: None,
                    where_clause: None,
                    body: MemberBody::Block(vec![field_assign_stmt(
                        &field.name,
                        Expr::Var {
                            value: "value".to_string(),
                            range: attr.range,
                        },
                        attr.range,
                    )]),
                    side: field.side,
                    class_side_range: field.class_side_range,
                    attributes: Vec::new(),
                    visibility: field.visibility,
                    visibility_range: field.visibility_range,
                    implementation: ImplementationKind::Telos,
                    implementation_range: None,
                    is_final: false,
                    final_range: None,
                    is_intrinsic: false,
                    intrinsic_range: None,
                    is_const: false,
                    const_range: None,
                    is_primitive: false,
                    range: attr.range,
                    name_range: attr.range,
                }));
            }
        }
    }
    Ok(())
}

/// Builds the field-by-field `and`-folded structural equality expression for
/// `@data`'s derived `==(other)` ([`derive_data`]): `self._f1 == other.f1 and
/// self._f2 == other.f2 and ...`, using the AST's own [`BinaryOp::Equal`]/
/// [`BinaryOp::And`] (`annotations-data.md`'s pseudocode names `and(_)` as a
/// method send, but the compiler already lowers a native `BinaryOp::And` to
/// the identical short-circuit jump sequence — `compiler::lib::expr` — so
/// this reuses that node directly rather than hand-building a `MethodCall`).
/// `other.<name>` reads through an ordinary [`GetPropertyExpr`] getter send,
/// never a direct field peek — [`Expr::Field`] is always implicit-`self`, so
/// there is no other way to read a sibling instance's declared field
/// (`derive_data`'s own doc explains why every field gets an auto-derived
/// getter when `==`/`hash` are generated). A field-less class (`@data` with
/// no declared `FieldDef`s) returns a vacuous `true`.
fn build_data_eq(fields: &[FieldDef], range: SourceRange) -> Expr {
    let mut acc: Option<Expr> = None;
    for f in fields {
        let base_name = strip_leading_underscore(&f.name);
        let field_read = Expr::Field {
            value: f.name.clone(),
            kind: FieldKind::Source,
            range,
        };
        let other_read = Expr::GetProperty(Box::new(GetPropertyExpr {
            object: Expr::Var {
                value: "other".to_string(),
                range,
            },
            property: base_name.into(),
            property_range: None,
            interpolation_site: None,
            format_spec: None,
            range,
        }));
        let eq = Expr::Binary(Box::new(BinaryExpr {
            op: BinaryOp::Equal,
            op_range: None,
            left: field_read,
            right: other_read,
            range,
        }));
        acc = Some(match acc {
            None => eq,
            Some(left) => Expr::Binary(Box::new(BinaryExpr {
                op: BinaryOp::And,
                op_range: None,
                left,
                right: eq,
                range,
            })),
        });
    }
    acc.unwrap_or(Expr::Boolean { value: true, range })
}

/// Builds `@data`'s derived `hash` getter body ([`derive_data`]): a
/// left-folded polynomial hash-combine over every field's own `.hash`
/// (`acc = acc * 31 + field.hash`), matching the equality/hash contract's
/// consistency requirement (`a == b ⇒ a.hash == b.hash`,
/// `docs/spec/v0.2/experimental/equality-and-hash.md`) since it reads the
/// exact same fields `==` compares, in the exact same order.
///
/// `annotations-data.md`'s own pseudocode chains `.combine(...)` — no such
/// primitive or `core.telos` method exists on HEAD, so this builds the
/// equivalent arithmetic fold by hand instead (the Rubric's own fallback,
/// same rationale as [`build_data_to_string`]'s `+`-chain over `StringInterp`).
/// A field-less class returns a constant `0`.
fn build_data_hash(fields: &[FieldDef], range: SourceRange) -> Expr {
    let mut acc: Option<Expr> = None;
    for f in fields {
        let hash_read = Expr::GetProperty(Box::new(GetPropertyExpr {
            object: Expr::Field {
                value: f.name.clone(),
                kind: FieldKind::Source,
                range,
            },
            property: "hash".into(),
            property_range: None,
            interpolation_site: None,
            format_spec: None,
            range,
        }));
        acc = Some(match acc {
            None => hash_read,
            Some(left) => {
                let scaled = Expr::Binary(Box::new(BinaryExpr {
                    op: BinaryOp::Multiply,
                    op_range: None,
                    left,
                    right: Expr::Int {
                        digits: "31".to_string(),
                        radix: 10,
                        range,
                    },
                    range,
                }));
                Expr::Binary(Box::new(BinaryExpr {
                    op: BinaryOp::Add,
                    op_range: None,
                    left: scaled,
                    right: hash_read,
                    range,
                }))
            }
        });
    }
    acc.unwrap_or(Expr::Float { value: 0.0, range })
}

/// Builds `@data`'s derived `toString` getter body ([`derive_data`]):
/// `"ClassName(" + String(_f1) + ", " + String(_f2) + ... + ")"`.
///
/// Reuses the exact `String(expr)`-per-segment, `BinaryOp::Add`-joined
/// shape `crate::parser::Parser::desugar_string_interp` (telos-ast) already
/// produces for `\(expr)` string interpolation, hand-built rather than
/// constructed through the parser's interpolation desugar directly — there is
/// no `Expr::StringInterp` AST node to synthesize (interpolation desugars
/// entirely at *parse* time into this same `+`-chain, so by the time this
/// module ever sees an AST there is nothing left to reuse but the shape
/// itself). This is the Rubric's own flagged fallback ("build the equivalent
/// `+`-chain manually is safer/less coupled").
fn build_data_to_string(class_name: &str, fields: &[FieldDef], range: SourceRange) -> Expr {
    let mut acc = Expr::String {
        value: format!("{}(", class_name),
        range,
    };
    for (i, f) in fields.iter().enumerate() {
        if i > 0 {
            acc = Expr::Binary(Box::new(BinaryExpr {
                op: BinaryOp::Add,
                op_range: None,
                left: acc,
                right: Expr::String {
                    value: ", ".to_string(),
                    range,
                },
                range,
            }));
        }
        let stringified = Expr::GetProperty(Box::new(telos_ast::ast::GetPropertyExpr {
            object: Expr::Field {
                value: f.name.clone(),
                kind: FieldKind::Source,
                range,
            },
            property: telos_ast::ast::PropertyKey::Named("toString".to_string()),
            property_range: None,
            interpolation_site: None,
            format_spec: None,
            range,
        }));
        acc = Expr::Binary(Box::new(BinaryExpr {
            op: BinaryOp::Add,
            op_range: None,
            left: acc,
            right: stringified,
            range,
        }));
    }
    Expr::Binary(Box::new(BinaryExpr {
        op: BinaryOp::Add,
        op_range: None,
        left: acc,
        right: Expr::String { value: ")".to_string(), range },
        range,
    }))
}

/// Builds `@data`'s derived `with(...)` method body ([`derive_data`]): one
/// labeled parameter per non-defaulted field, each resolved via an
/// `(param == None).ifTrue({ self.<field> }, ifFalse: { param })` conditional
/// (see this function's body comment for why this diverges from
/// `annotations-data.md`'s literal `<param>.orElse { self.<field> }`
/// pseudocode) — a caller passes `None` for every field left unchanged, an
/// ordinary raw value for every field being replaced; every label is still
/// required at the call site, since keyword-argument omission is an ordinary
/// different-selector dispatch miss under this language's selector-identity
/// model, ADR-0012 — there is no partial-application sugar here. Allocates
/// one new instance via the same derived `new` selector produced by
/// `deriving Init` or `@data`. Shallow by construction: every field
/// value (`self.<field>`/`<param>`) is copied by reference, never cloned
/// (`annotations-data.md`'s explicit "standard functional-update semantics,
/// not a deep clone").
fn build_data_with(class_name: &str, param_fields: &[&FieldDef], range: SourceRange) -> Expr {
    let args: Vec<PackItem> = param_fields
        .iter()
        .map(|f| {
            let pname = strip_leading_underscore(&f.name);
            // `(param == None).ifTrue({ self.<field> }, ifFalse: { param })` —
            // *not* `param.orElse { self.<field> }`, which
            // `annotations-data.md`'s own pseudocode literally shows. That
            // shape only compiles/works when `param` is already an `Option`
            // (`Option#orElse` is defined nowhere else, `core.telos`) — but
            // `with(...)`'s whole point is to accept a *raw* replacement
            // value (`money.with(cents: 700, ...)`, not `Some(700)`), which
            // has no `orElse` to send. This is the Rubric's own
            // "build the equivalent manually" fallback (same rationale as
            // `hash`/`toString` above): a plain identity comparison against
            // immediate `None` value, dispatched through the sacred two-armed
            // `ifTrue(_, ifFalse:_)` conditional every other derived/hand-
            // written control-flow send in this codebase already uses.
            let is_none = Expr::Binary(Box::new(BinaryExpr {
                op: BinaryOp::Equal,
                op_range: None,
                left: Expr::Var { value: pname.clone(), range },
                right: Expr::Var {
                    value: "None".to_string(),
                    range,
                },
                range,
            }));
            let fallback_block = Expr::Block(Box::new(BlockExpr {
                params: telos_ast::ast::ClosureParameters::default(),
                body: vec![Statement::Expr {
                    expr: Expr::Field {
                        value: f.name.clone(),
                        kind: FieldKind::Source,
                        range,
                    },
                    range,
                }],
                expr_body: true,
                is_try_clause: false,
                range,
            }));
            let keep_block = Expr::Block(Box::new(BlockExpr {
                params: telos_ast::ast::ClosureParameters::default(),
                body: vec![Statement::Expr {
                    expr: Expr::Var { value: pname.clone(), range },
                    range,
                }],
                expr_body: true,
                is_try_clause: false,
                range,
            }));
            let resolved = Expr::MethodCall(Box::new(MethodCallExpr {
                object: is_none,
                method: "ifTrue".to_string(),
                method_range: None,
                args: vec![
                    PackItem::Positional { expr: fallback_block, range },
                    PackItem::Labeled {
                        label: PackLabel::Static {
                            text: "ifFalse".to_string(),
                            range,
                        },
                        value: keep_block,
                        range,
                    },
                ],
                type_arguments: None,
                invocation_authority: Default::default(),
                range,
            }));
            PackItem::Labeled {
                label: PackLabel::Static { text: pname, range },
                value: resolved,
                range,
            }
        })
        .collect();
    Expr::MethodCall(Box::new(MethodCallExpr {
        object: Expr::Var {
            value: class_name.to_string(),
            range,
        },
        method: "call".to_string(),
        method_range: None,
        args,
        type_arguments: None,
        invocation_authority: Default::default(),
        range,
    }))
}

/// Derives `@data`'s generate-phase additions to `class` (U-ANNOT-LAYOUT
/// §3.4, `annotations-data.md` §"`@data`"): the primary field-to-initializer
/// projection (reused from [`derive_construct`], own-fields-only shape — the
/// inheritance-aware F-fix, §3.3's separate build-order step, is
/// deliberately not layered on here), then `==(other)`, `hash`, `toString`,
/// and `with(...)`, in that order, appended to `class.members`.
///
/// # Constructor reuse
///
/// If `class.members` already carries an initializer with the primary `new`
/// selector — whether hand-written or already projected earlier in this same
/// expansion pass — this step is skipped entirely rather than
/// re-derived, avoiding a spurious self-collision (§3.4: "detect via 'an
/// initializer with selector `new` was already emitted earlier in this same
/// expansion pass'").
///
/// # `==`/`hash` togetherness
///
/// `==`/`hash` are derived **together or not at all**
/// (`docs/spec/v0.2/experimental/equality-and-hash.md`'s hash-consistency
/// invariant: `a == b ⇒ a.hash == b.hash`, which a lone hand-written `==`
/// paired with a derived `hash` — or vice versa — could silently violate). A
/// class hand-writing exactly one of the two is `attr.accessor_collision`; a
/// class hand-writing **both** is a silent no-op (hand-written wins, same
/// "opt-in derive, hand-written wins on collision" precedent); a class
/// hand-writing **neither** gets both derived.
/// Deriving `==` also backfills a plain getter accessor for any field that
/// doesn't already have one — `other.<name>` (`build_data_eq`) can only ever
/// read a sibling instance's field through a real getter send, since
/// [`Expr::Field`] is always implicit-`self` and there is no other
/// field-read mechanism in this AST; a hand-written accessor of the same
/// selector is reused as-is, never treated as a collision here (only
/// `==`/`hash` carry the strict togetherness rule — this backfill is an
/// implementation necessity, not a user-facing derived member of its own).
///
/// # `toString`/`with(...)`
///
/// Both are independently no-op-if-already-present (silently skipped, no
/// error) — `annotations-data.md` states no explicit collision rule for
/// these two, unlike `==`/`hash`, so the same "hand-written wins" precedent
/// applies without an error. `with(...)` is omitted entirely for a
/// field-less (or all-defaulted-fields) class, since a zero-parameter
/// `with()` would carry no useful functional-update surface.
///
/// # Errors
///
/// Propagates [`derive_construct`]'s own `constructor.selector_collision`, or returns
/// `attr.accessor_collision` directly if `class` hand-writes exactly one of
/// `==`/`hash`.
fn derive_data(class: &mut ClassDef, ctx: &mut ExpandCtx, attr_range: SourceRange) -> Result<(), CompilerError> {
    let fields: Vec<FieldDef> = class
        .members
        .iter()
        .filter_map(|m| match m {
            ClassMember::Field(f) => Some(f.clone()),
            _ => None,
        })
        .collect();

    let has_primary_initializer = class.members.iter().any(|member| matches!(member, ClassMember::Initializer(_)));
    if !has_primary_initializer {
        derive_construct(class, ctx, attr_range, ConstructorOrigin::DataPrimary)?;
    }

    let eq_selector = encode_selector("==", &[None], SignatureKind::Method(1));
    let hash_selector = make_signature_getter("hash");
    let has_eq = class_has_selector(class, ctx, &eq_selector)?;
    let has_hash = class_has_selector(class, ctx, &hash_selector)?;
    if has_eq != has_hash {
        return Err(CompilerError::Message(format!(
            "attr.accessor_collision: `@data` on class `{}` requires `==`/`hash` to be derived together — a hand-written `{}` without the other is a collision",
            class.name,
            if has_eq { "==" } else { "hash" }
        )));
    }
    if !has_eq {
        for f in &fields {
            let base_name = strip_leading_underscore(&f.name);
            let getter_selector = make_signature_getter(&base_name);
            if !class_has_selector(class, ctx, &getter_selector)? {
                class.members.push(ClassMember::Getter(GetterDef {
                    name: base_name,
                    generic_parameters: Vec::new(),
                    return_annotation: None,
                    where_clause: None,
                    body: MemberBody::Block(vec![Statement::Expr {
                        expr: Expr::Field {
                            value: f.name.clone(),
                            kind: FieldKind::Source,
                            range: attr_range,
                        },
                        range: attr_range,
                    }]),
                    side: telos_ast::ast::MemberSideSyntax::Instance,
                    class_side_range: None,
                    attributes: Vec::new(),
                    visibility: f.visibility,
                    visibility_range: f.visibility_range,
                    implementation: ImplementationKind::Telos,
                    implementation_range: None,
                    is_final: false,
                    final_range: None,
                    is_intrinsic: false,
                    intrinsic_range: None,
                    is_const: false,
                    const_range: None,
                    is_primitive: false,
                    range: attr_range,
                    name_range: attr_range,
                }));
            }
        }

        let eq_body = build_data_eq(&fields, attr_range);
        class.members.push(ClassMember::Method(MethodDef {
            name: "==".to_string(),
            generic_parameters: Vec::new(),
            params: vec![ParameterDef {
                attributes: Vec::new(),
                name: "other".to_string(),
                name_range: None,
                label: None,
                label_range: None,
                rest_mode: RestMode::None,
                annotation: None,
                range: attr_range,
            }],
            return_annotation: None,
            where_clause: None,
            body: MemberBody::Block(vec![Statement::Return(ReturnStatement {
                value: Some(eq_body),
                range: attr_range,
            })]),
            side: telos_ast::ast::MemberSideSyntax::Instance,
            class_side_range: None,
            attributes: Vec::new(),
            visibility: Visibility::Public,
            visibility_range: None,
            implementation: ImplementationKind::Telos,
            implementation_range: None,
            is_final: false,
            final_range: None,
            is_intrinsic: false,
            intrinsic_range: None,
            is_const: false,
            const_range: None,
            is_primitive: false,
            range: attr_range,
            name_range: attr_range,
        }));

        let hash_body = build_data_hash(&fields, attr_range);
        class.members.push(ClassMember::Getter(GetterDef {
            name: "hash".to_string(),
            generic_parameters: Vec::new(),
            return_annotation: None,
            where_clause: None,
            body: MemberBody::Block(vec![Statement::Return(ReturnStatement {
                value: Some(hash_body),
                range: attr_range,
            })]),
            side: telos_ast::ast::MemberSideSyntax::Instance,
            class_side_range: None,
            attributes: Vec::new(),
            visibility: Visibility::Public,
            visibility_range: None,
            implementation: ImplementationKind::Telos,
            implementation_range: None,
            is_final: false,
            final_range: None,
            is_intrinsic: false,
            intrinsic_range: None,
            is_const: false,
            const_range: None,
            is_primitive: false,
            range: attr_range,
            name_range: attr_range,
        }));
    }

    let to_string_selector = make_signature_getter("toString");
    if !class_has_selector(class, ctx, &to_string_selector)? {
        let ts_body = build_data_to_string(&class.name, &fields, attr_range);
        class.members.push(ClassMember::Getter(GetterDef {
            name: "toString".to_string(),
            generic_parameters: Vec::new(),
            return_annotation: None,
            where_clause: None,
            body: MemberBody::Block(vec![Statement::Return(ReturnStatement {
                value: Some(ts_body),
                range: attr_range,
            })]),
            side: telos_ast::ast::MemberSideSyntax::Instance,
            class_side_range: None,
            attributes: Vec::new(),
            visibility: Visibility::Public,
            visibility_range: None,
            implementation: ImplementationKind::Telos,
            implementation_range: None,
            is_final: false,
            final_range: None,
            is_intrinsic: false,
            intrinsic_range: None,
            is_const: false,
            const_range: None,
            is_primitive: false,
            range: attr_range,
            name_range: attr_range,
        }));
    }

    let param_fields: Vec<&FieldDef> = fields.iter().filter(|f| f.default.is_none()).collect();
    if !param_fields.is_empty() {
        let with_labels: Vec<Option<String>> = param_fields.iter().map(|f| Some(strip_leading_underscore(&f.name))).collect();
        let with_arity = checked_send_arity("method declaration", param_fields.len(), attr_range)?;
        let with_selector = encode_selector("with", &with_labels, SignatureKind::Method(with_arity));
        if !class_has_selector(class, ctx, &with_selector)? {
            let with_body = build_data_with(&class.name, &param_fields, attr_range);
            let with_params: Vec<ParameterDef> = param_fields
                .iter()
                .map(|f| {
                    let pname = strip_leading_underscore(&f.name);
                    ParameterDef {
                        attributes: Vec::new(),
                        name: pname.clone(),
                        name_range: None,
                        label: Some(pname),
                        label_range: None,
                        rest_mode: RestMode::None,
                        annotation: None,
                        range: f.range,
                    }
                })
                .collect();
            class.members.push(ClassMember::Method(MethodDef {
                name: "with".to_string(),
                generic_parameters: Vec::new(),
                params: with_params,
                return_annotation: None,
                where_clause: None,
                body: MemberBody::Block(vec![Statement::Return(ReturnStatement {
                    value: Some(with_body),
                    range: attr_range,
                })]),
                side: telos_ast::ast::MemberSideSyntax::Instance,
                class_side_range: None,
                attributes: Vec::new(),
                visibility: Visibility::Public,
                visibility_range: None,
                implementation: ImplementationKind::Telos,
                implementation_range: None,
                is_final: false,
                final_range: None,
                is_intrinsic: false,
                intrinsic_range: None,
                is_const: false,
                const_range: None,
                is_primitive: false,
                range: attr_range,
                name_range: attr_range,
            }));
        }
    }

    Ok(())
}

/// `encode_selector(base, &[], SignatureKind::Getter)` — a tiny naming
/// shorthand used repeatedly by [`derive_data`] (a bare getter selector is
/// just its own name; kept as a named helper purely for readability at each
/// call site, not because the encoding is nontrivial).
fn make_signature_getter(base: &str) -> String {
    encode_selector(base, &[], SignatureKind::Getter)
}

/// The hook selectors reserved for an `Attribute` subclass's tier
/// declaration ([`validate_attribute_class`]), each paired with the tier
/// name (as matched against a bare `@On(...)` argument `Var`) it belongs to.
const RESERVED_HOOKS: &[(&str, &str)] = &[
    ("expand", "Compile"),
    ("finalizeLayout", "Layout"),
    ("wrap", "Install"),
    ("resolveMissing", "Dispatch"),
    ("aroundSend", "Runtime"),
];

/// The five tier names recognized in a bare `@On(...)` argument position —
/// matched by `Var` name, not resolved to the runtime [`Tier`] singleton
/// object it names, since attribute-arg lists are positional-only (the
/// parser cannot express `tier: Install`, see `docs/forge/DEFERRED.md`) and
/// this check runs at compile time, before any singleton could be evaluated.
const TIER_NAMES: &[&str] = &["Compile", "Layout", "Install", "Dispatch", "Runtime"];

/// Validates a would-be `Attribute` subclass's own `@On(...)` tier
/// declaration against its declared members (M-ATTR-ROOT,
/// `attribute-classes.md` §"A-1"/§"The `Attribute` root and the hook
/// protocol"). Called from [`expand_class_attributes`] only when
/// `is_attribute_class` is set (the class directly `extends Attribute`).
///
/// # Errors
///
/// - `attr.compile_tier_reserved` — a declared tier of `Compile` or `Layout`
///   (compiler-native only, A-3); no non-builtin class may occupy these.
/// - `attr.missing_hook` — a declared `Install`/`Dispatch`/`Runtime` tier
///   with no matching hook selector (`wrap`/`resolveMissing`/`aroundSend`)
///   implemented among the class's members.
/// - `attr.undeclared_hook` — a reserved hook selector implemented without a
///   matching declared tier (no `@On` tier at all, or a tier declared but a
///   *different* reserved selector is also implemented) — these names are
///   reserved on `Attribute` subclasses specifically so an unrelated
///   same-named method can't silently be drafted into a tier.
fn validate_attribute_class(class: &ClassDef, class_attrs: &[telos_ast::ast::Attribute]) -> Result<(), CompilerError> {
    let on_attr = class_attrs.iter().find(|a| a.name == "On");
    let declared_tier: Option<&str> = on_attr.and_then(|attr| {
        attr.args.iter().find_map(|arg| match arg {
            Expr::Var { value, .. } if TIER_NAMES.contains(&value.as_str()) => Some(value.as_str()),
            _ => None,
        })
    });

    if let Some(tier) = declared_tier
        && (tier == "Compile" || tier == "Layout")
    {
        return Err(CompilerError::Message(format!(
            "attr.compile_tier_reserved: class `{}` declares `@On(..., {})` — Compile/Layout are compiler-native tiers, not available to user `Attribute` subclasses",
            class.name, tier
        )));
    }

    let expected_hook = declared_tier.map(|tier| RESERVED_HOOKS.iter().find(|(_, t)| *t == tier).map(|(h, _)| *h).unwrap());

    let implemented: Vec<&str> = class
        .members
        .iter()
        .filter_map(|m| match m {
            ClassMember::Method(md) if RESERVED_HOOKS.iter().any(|(h, _)| *h == md.name) => Some(md.name.as_str()),
            _ => None,
        })
        .collect();

    match expected_hook {
        Some(hook) => {
            if !implemented.contains(&hook) {
                return Err(CompilerError::Message(format!(
                    "attr.missing_hook: class `{}` declares `@On(..., {})` but implements no `{}(_)` hook method",
                    class.name,
                    declared_tier.unwrap(),
                    hook
                )));
            }
            if let Some(&extra) = implemented.iter().find(|h| **h != hook) {
                return Err(CompilerError::Message(format!(
                    "attr.undeclared_hook: class `{}` implements reserved hook method `{}(_)` without a matching declared `@On` tier",
                    class.name, extra
                )));
            }
        }
        None => {
            if let Some(&extra) = implemented.first() {
                return Err(CompilerError::Message(format!(
                    "attr.undeclared_hook: class `{}` implements reserved hook method `{}(_)` without a matching declared `@On` tier",
                    class.name, extra
                )));
            }
        }
    }

    Ok(())
}

/// Maps `member` to the [`Target`] variant that attribute legality checks
/// consult (`AttributeExpander::legal_targets`).
///
/// Called by [`expand_class_attributes`]'s `@ignore`
/// legality-check-then-drop pass and its member-attribute loop.
fn member_target(member: &ClassMember) -> Target {
    match member {
        ClassMember::Method(_) => Target::Method,
        ClassMember::Initializer(_) => Target::Construct,
        ClassMember::Getter(_) => Target::Getter,
        ClassMember::Setter(_) => Target::Setter,
        ClassMember::Delegation(delegation) => match delegation.kind {
            telos_ast::ast::DelegatedAccessorKind::Setter => Target::Setter,
            telos_ast::ast::DelegatedAccessorKind::Getter | telos_ast::ast::DelegatedAccessorKind::ReadWrite => Target::Getter,
        },
        ClassMember::Field(_) | ClassMember::StoredProperty(_) => Target::Field,
        ClassMember::Index(_) => Target::Index,
        ClassMember::TypeMember(_) => Target::TypeMember,
    }
}

/// Returns whether `member` carries an attribute named `name` in its own
/// `attributes` list.
///
/// Every attribute-bearing [`ClassMember`] variant stores an `attributes`
/// field (see `Parser::attach_attrs`'s doc), so there is no uniform accessor —
/// this is the small match that stands in for one. Used by
/// the `@ignore` legality-check-then-drop pass in
/// [`expand_class_attributes`].
fn member_has_attr(member: &ClassMember, name: &str) -> bool {
    let attrs: &[Attribute] = match member {
        ClassMember::Method(m) => &m.attributes,
        ClassMember::Initializer(initializer) => &initializer.attributes,
        ClassMember::Getter(g) => &g.attributes,
        ClassMember::Setter(s) => &s.attributes,
        ClassMember::Field(f) => &f.attributes,
        ClassMember::StoredProperty(property) => &property.attributes,
        ClassMember::Index(ix) => &ix.attributes,
        ClassMember::Delegation(delegation) => &delegation.attributes,
        ClassMember::TypeMember(tm) => &tm.attributes,
    };
    attrs.iter().any(|a| a.name == name)
}

/// Expands attributes attached to a class and its members into ordinary AST,
/// returning the rewritten class and canonical constructor projections.
///
/// # Errors
///
/// Returns `attr.unknown`/`attr.illegal_target` for a misplaced or
/// unrecognized attribute, `attr.accessor_collision` for a hand-written
/// member colliding with a derived one (`@get`/`@set`/`@data`),
/// `contract.impure_predicate` for an impure `@invariant` predicate, or any
/// error a specific expander/derive raises (`derive_construct`,
/// `derive_data`, `validate_attribute_class`).
pub fn expand_class_attributes(
    mut class: ClassDef,
    ctx: &mut ExpandCtx,
    registry: &AttributeRegistry,
    is_attribute_class: bool,
) -> Result<(ClassDef, Vec<ConstructorMemberProjection>), CompilerError> {
    register_source_constructor_products(&class, ctx)?;
    // 1. Expand class-level attributes
    let class_attrs = std::mem::take(&mut class.attributes);
    let mut class_invariants = std::mem::take(&mut class.invariants);
    for attr in &class_attrs {
        if let Some(expander) = registry.get(&attr.name) {
            let legal = expander.legal_targets().contains(&Target::Class);
            if !legal {
                return Err(CompilerError::Message(format!(
                    "attr.illegal_target: attribute `@{}` is not legal on class targets (method-only)",
                    attr.name
                )));
            }
            match &attr.kind {
                AttrKind::Builtin(b) => match b {
                    BuiltinAttr::Invariant => {
                        validate_purity(&attr.args)?;
                        for arg in &attr.args {
                            class_invariants.push((arg.clone(), attr.range));
                        }
                    }
                    BuiltinAttr::Data => {
                        derive_data(&mut class, ctx, attr.range)?;
                    }
                    BuiltinAttr::Get
                    | BuiltinAttr::Set
                    | BuiltinAttr::Requires
                    | BuiltinAttr::Ensures
                    | BuiltinAttr::On
                    | BuiltinAttr::Ignore
                    | BuiltinAttr::Total => {}
                },
                AttrKind::User(_) | AttrKind::UserMember { .. } => {}
            }
        } else if attr.name == "__synthetic" || attr.name == "deprecated" || ctx.runtime_attributes.contains(&attr.range) {
            // M-ATTR-ROOT: an unrecognized name that resolves to a user
            // `Attribute` subclass is retained silently — its runtime
            // instantiate+attach codegen is emitted separately by
            // `compiler::lib::class_decl::compile_class`, not here.
        } else {
            return Err(CompilerError::Message(format!("attr.unknown: unknown attribute `@{}`", attr.name)));
        }
    }

    let init_derivation_range = class
        .derivations
        .iter()
        .find(|derivation| derivation.target.leaf_name() == "Init")
        .map(|derivation| derivation.range);
    if let Some(range) = init_derivation_range {
        derive_construct(&mut class, ctx, range, ConstructorOrigin::DerivedFields)?;
    }

    if is_attribute_class {
        validate_attribute_class(&class, &class_attrs)?;
    }

    class.attributes = class_attrs;

    // Validate standalone invariants for purity too
    for (inv_expr, _) in &class_invariants {
        if !is_pure_expr(inv_expr) {
            return Err(CompilerError::Message(
                "contract.impure_predicate: predicate contains mutating or side-effecting operations".to_string(),
            ));
        }
    }

    // 1.4. `@ignore`: legality-check-then-drop, before any member-attribute
    // expansion or derive. The no-op expander's real effect — removing the
    // marked member wholesale — can only happen here, the only code that owns
    // `ClassDef` by value.
    //
    // Legality is checked *before* removal, not folded into a single
    // `retain`: a `retain` closure cannot return `Result`, so an illegal
    // target (e.g. `@ignore` on a `Field`) would be silently dropped instead
    // of raising `attr.illegal_target`. Each marked member's target is
    // checked against the attribute's own `legal_targets()` first; only once
    // every marked member has passed does the drop run.
    for member in &class.members {
        for attr_name in ["ignore"] {
            if !member_has_attr(member, attr_name) {
                continue;
            }
            // The name is always registered (`AttributeRegistry::new`), so
            // this `get` cannot miss.
            let expander = registry.get(attr_name).expect("ignore is always registered");
            let target = member_target(member);
            if !expander.legal_targets().contains(&target) {
                return Err(CompilerError::Message(format!(
                    "attr.illegal_target: attribute `@{}` is not legal on this target",
                    attr_name
                )));
            }
        }
    }
    // Drop *after* every marked member has cleared the legality check above.
    // Runs before `derive_accessors`/the member-attribute loop/the
    // `@invariant` weave, so no derive or contract weave ever sees a
    // member that is about to vanish.
    class.members.retain(|m| !member_has_attr(m, "ignore"));

    // 1.5. Derive @get/@set accessors from declared fields, before the
    // member-level loop below consumes each Field's attributes.
    derive_accessors(&mut class, ctx)?;

    // 2. Expand member-level attributes
    for member in &mut class.members {
        let member_target = member_target(member);

        let attrs = match member {
            ClassMember::Method(m) => std::mem::take(&mut m.attributes),
            ClassMember::Initializer(initializer) => std::mem::take(&mut initializer.attributes),
            ClassMember::Getter(g) => std::mem::take(&mut g.attributes),
            ClassMember::Setter(s) => std::mem::take(&mut s.attributes),
            ClassMember::Field(f) => std::mem::take(&mut f.attributes),
            ClassMember::StoredProperty(property) => std::mem::take(&mut property.attributes),
            ClassMember::Index(ix) => std::mem::take(&mut ix.attributes),
            ClassMember::Delegation(delegation) => std::mem::take(&mut delegation.attributes),
            ClassMember::TypeMember(tm) => std::mem::take(&mut tm.attributes),
        };

        for attr in &attrs {
            if let Some(expander) = registry.get(&attr.name) {
                if !expander.legal_targets().contains(&member_target) {
                    return Err(CompilerError::Message(format!(
                        "attr.illegal_target: attribute `@{}` is not legal on this target (class-only)",
                        attr.name
                    )));
                }
                expander.expand(ctx, member, &attr.args)?;
            } else if attr.name == "__synthetic" || attr.name == "deprecated" || ctx.runtime_attributes.contains(&attr.range) {
                // Retained silently — see the class-level branch above.
            } else {
                return Err(CompilerError::Message(format!("attr.unknown: unknown attribute `@{}`", attr.name)));
            }
        }

        match member {
            ClassMember::Method(m) => m.attributes = attrs,
            ClassMember::Initializer(initializer) => initializer.attributes = attrs,
            ClassMember::Getter(g) => g.attributes = attrs,
            ClassMember::Setter(s) => s.attributes = attrs,
            ClassMember::Field(f) => f.attributes = attrs,
            ClassMember::StoredProperty(property) => property.attributes = attrs,
            ClassMember::Index(ix) => ix.attributes = attrs,
            ClassMember::Delegation(delegation) => delegation.attributes = attrs,
            ClassMember::TypeMember(tm) => tm.attributes = attrs,
        }
    }

    // 3. Weave class invariants into methods, getters, setters, and
    // constructors. §3.6 axis 1: `@invariant`'s guard is woven only in
    // `Debug` (table row 1) — `Release`/`Unchecked` strip it (rows 2/3),
    // same no-op-weave rule as `EnsuresExpander`. Purity validation above
    // (`is_pure_expr` over `class_invariants`) still ran unconditionally.
    if !class_invariants.is_empty() && ctx.compile_mode == CompileMode::Debug {
        let class_name = class.name.clone();
        for member in &mut class.members {
            match member {
                ClassMember::Method(m) if m.side == telos_ast::ast::MemberSideSyntax::Instance => {
                    if let Some(body) = statements_mut_for_weaving(&mut m.body) {
                        weave_invariant_checks(body, &class_invariants, &class_name, false);
                    }
                }
                ClassMember::Initializer(initializer) => {
                    if let Some(body) = initializer.body.statements_mut() {
                        weave_invariant_checks(body, &class_invariants, &class_name, true);
                    }
                }
                ClassMember::Getter(g) if g.side == telos_ast::ast::MemberSideSyntax::Instance => {
                    if let Some(body) = statements_mut_for_weaving(&mut g.body) {
                        weave_invariant_checks(body, &class_invariants, &class_name, false);
                    }
                }
                ClassMember::Setter(s) if s.side == telos_ast::ast::MemberSideSyntax::Instance => {
                    if let Some(body) = statements_mut_for_weaving(&mut s.body) {
                        weave_invariant_checks(body, &class_invariants, &class_name, false);
                    }
                }
                _ => {}
            }
        }
    }

    // Validate a constructor before lowering duplicates its signature into a
    // factory and an initializer. Otherwise the generated factory would
    // report itself as an ordinary method declaration.
    for member in &class.members {
        if let ClassMember::Initializer(initializer) = member {
            checked_send_arity("initializer declaration", initializer.params.len(), initializer.range)?;
        }
    }

    let constructor_projections = lower_constructors(&mut class.members, ctx)?;

    class.invariants = class_invariants;
    Ok((class, constructor_projections))
}

/// Lowers each semantic constructor product into an ordinary class-side
/// factory plus its paired instance-side initializer. Source AST supplies
/// executable expressions; identity, field mapping, and default ordering
/// come from the semantic product.
fn lower_constructors(members: &mut Vec<ClassMember>, ctx: &mut ExpandCtx<'_>) -> Result<Vec<ConstructorMemberProjection>, CompilerError> {
    let source_fields = storage_fields_for_members(members, ctx.stored_properties.unwrap_or_default())?
        .into_iter()
        .filter(|field| field.side == telos_ast::ast::MemberSideSyntax::Instance)
        .collect::<Vec<_>>();
    let original = std::mem::take(members);
    let mut projections = Vec::new();
    for member in original {
        let ClassMember::Initializer(mut initializer) = member else {
            members.push(member);
            continue;
        };

        let range = initializer.range;
        let product = ctx.constructor_products_by_range.remove(&range);
        if product.is_none() && ctx.allow_repl_unlowered_initializer {
            let (factory_name, initializer_name) = match &initializer.factory {
                telos_ast::ast::InitializerFactorySyntax::Primary { .. } => ("call".to_string(), "call".to_string()),
                telos_ast::ast::InitializerFactorySyntax::Named { name, .. } => (name.clone(), name.clone()),
            };
            let parameters = initializer.params;
            let initializer_body = match std::mem::replace(&mut initializer.body, MemberBody::Block(Vec::new())) {
                MemberBody::Block(statements) => statements,
                MemberBody::Declaration => {
                    return Err(CompilerError::Message(format!(
                        "constructor.body_missing: initializer has no body at {range:?}"
                    )));
                }
                MemberBody::Expression(_) => {
                    return Err(CompilerError::Message(format!(
                        "constructor.expression_body_forbidden: initializer at {range:?}"
                    )));
                }
            };
            let args = parameters
                .iter()
                .map(|parameter| match &parameter.label {
                    Some(label) => PackItem::Labeled {
                        label: PackLabel::Static {
                            text: label.clone(),
                            range: parameter.range,
                        },
                        value: Expr::Var {
                            value: parameter.name.clone(),
                            range: parameter.range,
                        },
                        range: parameter.range,
                    },
                    None => PackItem::Positional {
                        expr: Expr::Var {
                            value: parameter.name.clone(),
                            range: parameter.range,
                        },
                        range: parameter.range,
                    },
                })
                .collect();
            let instance_name = "$constructor_instance".to_string();
            let instance = Expr::Var {
                value: instance_name.clone(),
                range,
            };
            let factory_body = vec![
                Statement::Let(LetBinding {
                    kind: BindingKind::Let,
                    pattern: Pattern::Name { name: instance_name, range },
                    annotation: None,
                    value: Some(Expr::MethodCall(Box::new(MethodCallExpr {
                        object: Expr::SelfVar { range },
                        method: "allocate".to_string(),
                        method_range: None,
                        args: Vec::new(),
                        type_arguments: None,
                        invocation_authority: telos_ast::ast::InvocationAuthority::CompilerInternal,
                        range,
                    }))),
                    export_range: None,
                    range,
                }),
                Statement::Expr {
                    expr: Expr::MethodCall(Box::new(MethodCallExpr {
                        object: instance.clone(),
                        method: initializer_name.clone(),
                        method_range: None,
                        args,
                        type_arguments: None,
                        invocation_authority: Default::default(),
                        range,
                    })),
                    range,
                },
                Statement::Return(ReturnStatement { value: Some(instance), range }),
            ];
            members.push(ClassMember::Method(MethodDef {
                name: factory_name,
                generic_parameters: Vec::new(),
                params: parameters.clone(),
                return_annotation: None,
                where_clause: None,
                body: MemberBody::Block(factory_body),
                side: telos_ast::ast::MemberSideSyntax::Class,
                class_side_range: Some(initializer.factory.class_side_range()),
                attributes: Vec::new(),
                visibility: initializer.visibility,
                visibility_range: initializer.visibility_range,
                implementation: ImplementationKind::Telos,
                implementation_range: None,
                is_final: false,
                final_range: None,
                is_intrinsic: false,
                intrinsic_range: None,
                is_const: false,
                const_range: None,
                is_primitive: false,
                range,
                name_range: initializer.factory.name_range(),
            }));
            members.push(ClassMember::Method(MethodDef {
                name: initializer_name,
                generic_parameters: Vec::new(),
                params: parameters,
                return_annotation: None,
                where_clause: None,
                body: MemberBody::Block(initializer_body),
                side: telos_ast::ast::MemberSideSyntax::Instance,
                class_side_range: None,
                attributes: initializer.attributes,
                visibility: initializer.visibility,
                visibility_range: initializer.visibility_range,
                implementation: ImplementationKind::Telos,
                implementation_range: None,
                is_final: false,
                final_range: None,
                is_intrinsic: false,
                intrinsic_range: None,
                is_const: false,
                const_range: None,
                is_primitive: false,
                range,
                name_range: initializer.factory.name_range(),
            }));
            continue;
        }
        let product =
            product.ok_or_else(|| CompilerError::Message(format!("constructor.semantic_product_missing: no canonical construction path at {range:?}")))?;
        validate_constructor_signature_pair(ctx, &product, range)?;
        let parameters = constructor_parameters(ctx, &product, range)?;
        let mut initializer_body = match std::mem::replace(&mut initializer.body, MemberBody::Block(Vec::new())) {
            MemberBody::Block(statements) => statements,
            MemberBody::Declaration => {
                return Err(CompilerError::Message(format!(
                    "constructor.body_missing: initializer has no body at {range:?}"
                )));
            }
            MemberBody::Expression(_) => {
                return Err(CompilerError::Message(format!(
                    "constructor.expression_body_forbidden: initializer at {range:?}"
                )));
            }
        };
        match product.origin {
            ConstructorOrigin::DerivedFields | ConstructorOrigin::DataPrimary => {
                initializer_body = default_field_assignments(&source_fields, ctx, &product, range)?;
                initializer_body.extend(constructor_parameter_assignments(&source_fields, ctx, &product, &parameters)?);
            }
            ConstructorOrigin::SourceInitializer => {
                let defaults = default_field_assignments(&source_fields, ctx, &product, range)?;
                if let Some(super_index) = constructor_super_statement_index(&initializer_body, ctx) {
                    initializer_body.splice(super_index + 1..super_index + 1, defaults);
                } else {
                    initializer_body.splice(0..0, defaults);
                }
            }
            ConstructorOrigin::PrimaryHeader => {
                // Rule B Phase 4: body field defaults run AFTER Phase 2
                // (`super(...)`) and Phase 3 (stored header field stores), with
                // `self`, initialized parent state, child header fields, and
                // non-stored `let` header params all in scope.
                let defaults = default_field_assignments(&source_fields, ctx, &product, range)?;
                initializer_body.extend(defaults);
            }
        }

        let factory_name = match &product.factory.selector.base {
            telos_common::selector::SelectorBase::Named(name) => name.clone(),
            telos_common::selector::SelectorBase::Subscript => {
                return Err(CompilerError::Message(
                    "constructor.semantic_selector_mismatch: factory selector cannot be a subscript".to_string(),
                ));
            }
        };
        let initializer_name = match &product.initializer.selector.base {
            telos_common::selector::SelectorBase::Named(name) => name.clone(),
            telos_common::selector::SelectorBase::Subscript => {
                return Err(CompilerError::Message(
                    "constructor.semantic_selector_mismatch: initializer selector cannot be a subscript".to_string(),
                ));
            }
        };
        if product.factory.selector.slots != product.initializer.selector.slots {
            return Err(CompilerError::Message(format!(
                "constructor.semantic_signature_mismatch: factory `{}` and initializer `{}` use different selector slots",
                product.factory.selector.encode(),
                product.initializer.selector.encode()
            )));
        }
        let args = parameters
            .iter()
            .map(|parameter| match &parameter.label {
                Some(label) => PackItem::Labeled {
                    label: PackLabel::Static {
                        text: label.clone(),
                        range: parameter.range,
                    },
                    value: Expr::Var {
                        value: parameter.name.clone(),
                        range: parameter.range,
                    },
                    range: parameter.range,
                },
                None => PackItem::Positional {
                    expr: Expr::Var {
                        value: parameter.name.clone(),
                        range: parameter.range,
                    },
                    range: parameter.range,
                },
            })
            .collect();
        // Each factory has one allocator temporary. A dollar-prefixed name
        // keeps it outside the source identifier namespace.
        let instance_name = "$constructor_instance".to_string();
        let instance = Expr::Var {
            value: instance_name.clone(),
            range,
        };
        let factory_body = vec![
            Statement::Let(LetBinding {
                kind: BindingKind::Let,
                pattern: Pattern::Name { name: instance_name, range },
                annotation: None,
                value: Some(Expr::MethodCall(Box::new(MethodCallExpr {
                    object: Expr::SelfVar { range },
                    method: "allocate".to_string(),
                    method_range: None,
                    args: Vec::new(),
                    type_arguments: None,
                    invocation_authority: telos_ast::ast::InvocationAuthority::CompilerInternal,
                    range,
                }))),
                export_range: None,
                range,
            }),
            Statement::Expr {
                expr: Expr::MethodCall(Box::new(MethodCallExpr {
                    object: instance.clone(),
                    method: initializer_name.clone(),
                    method_range: None,
                    args,
                    type_arguments: None,
                    invocation_authority: Default::default(),
                    range,
                })),
                range,
            },
            Statement::Return(ReturnStatement { value: Some(instance), range }),
        ];
        let factory_member = members.len();
        members.push(ClassMember::Method(MethodDef {
            name: factory_name,
            generic_parameters: Vec::new(),
            params: parameters.clone(),
            return_annotation: None,
            where_clause: None,
            body: MemberBody::Block(factory_body),
            side: telos_ast::ast::MemberSideSyntax::Class,
            class_side_range: Some(initializer.factory.class_side_range()),
            attributes: Vec::new(),
            visibility: initializer.visibility,
            visibility_range: initializer.visibility_range,
            implementation: ImplementationKind::Telos,
            implementation_range: None,
            is_final: false,
            final_range: None,
            is_intrinsic: false,
            intrinsic_range: None,
            is_const: false,
            const_range: None,
            is_primitive: false,
            range,
            name_range: initializer.factory.name_range(),
        }));
        let initializer_member = members.len();
        members.push(ClassMember::Method(MethodDef {
            name: initializer_name,
            generic_parameters: Vec::new(),
            params: parameters,
            return_annotation: None,
            where_clause: None,
            body: MemberBody::Block(initializer_body),
            side: telos_ast::ast::MemberSideSyntax::Instance,
            class_side_range: None,
            attributes: initializer.attributes,
            visibility: initializer.visibility,
            visibility_range: initializer.visibility_range,
            implementation: ImplementationKind::Telos,
            implementation_range: None,
            is_final: false,
            final_range: None,
            is_intrinsic: false,
            intrinsic_range: None,
            is_const: false,
            const_range: None,
            is_primitive: false,
            range,
            name_range: initializer.factory.name_range(),
        }));
        projections.push(ConstructorMemberProjection {
            range,
            factory_member,
            initializer_member,
            factory: product.factory,
            initializer: product.initializer,
        });
    }
    if !ctx.constructor_products_by_range.is_empty() {
        let unused = ctx.constructor_products_by_range.keys().next().copied().unwrap_or_default();
        return Err(CompilerError::Message(format!(
            "constructor.semantic_product_unconsumed: projected constructor product at {unused:?} has no source member"
        )));
    }
    Ok(projections)
}

/// Builds `predicate.ifFalse { <error_class>.raise("<msg>") }` — the shared
/// check-or-raise shape used by `@requires`/`@ensures`/`@invariant` alike.
fn build_check_stmt(predicate: Expr, error_class: &str, err_msg: String, range: SourceRange) -> Statement {
    // `<ErrorClass>(msg).raise()` — `Error#raise()` (floor-census.md
    // §2.15) unwinds with the *instance* `self`; it takes no message
    // argument, so the message must be baked into a constructed instance
    // first, not passed to `raise` itself.
    let new_instance = Expr::MethodCall(Box::new(MethodCallExpr {
        object: Expr::Var {
            value: error_class.to_string(),
            range,
        },
        method: "call".to_string(),
        method_range: None,
        args: vec![PackItem::Positional {
            expr: Expr::String { value: err_msg, range },
            range,
        }],
        type_arguments: None,
        invocation_authority: Default::default(),
        range,
    }));
    let error_expr = Expr::MethodCall(Box::new(MethodCallExpr {
        object: new_instance,
        method: "raise".to_string(),
        method_range: None,
        args: Vec::new(),
        type_arguments: None,
        invocation_authority: Default::default(),
        range,
    }));
    let block_expr = Expr::Block(Box::new(BlockExpr {
        params: telos_ast::ast::ClosureParameters::default(),
        body: vec![Statement::Expr { expr: error_expr, range }],
        expr_body: true,
        is_try_clause: false,
        range,
    }));
    let check_call = Expr::MethodCall(Box::new(MethodCallExpr {
        object: predicate,
        method: "ifFalse".to_string(),
        method_range: None,
        args: vec![PackItem::Positional { expr: block_expr, range }],
        type_arguments: None,
        invocation_authority: Default::default(),
        range,
    }));
    Statement::Expr { expr: check_call, range }
}

/// Builds `self.<method>()` — a zero-arg send on the implicit receiver, used
/// for the `invariantEnter`/`invariantExit` re-entrancy-guard primitives.
fn self_send0(method: &str, range: SourceRange) -> Expr {
    Expr::MethodCall(Box::new(MethodCallExpr {
        object: Expr::SelfVar { range },
        method: method.to_string(),
        method_range: None,
        args: Vec::new(),
        type_arguments: None,
        invocation_authority: telos_ast::ast::InvocationAuthority::CompilerInternal,
        range,
    }))
}

/// Returns `stmt`'s source span.
///
/// [`Statement`] has no inherent `range()` method (unlike [`Expr`]/[`Pattern`]),
/// so the invariant weave — the only place in this module that needs a
/// statement's span rather than an expression's — reads it out of whichever
/// variant carries one.
#[allow(deprecated)]
fn statement_range(stmt: &Statement) -> SourceRange {
    match stmt {
        Statement::Class(c) => c.range,
        Statement::Function(f) => f.fn_range,
        Statement::Let(l) => l.range,
        Statement::Return(r) => r.range,
        Statement::Expr { range, .. } => *range,
        Statement::For(f) => f.range,
        Statement::Break { range } | Statement::Continue { range } | Statement::Semicolon { range } => *range,
        Statement::Throw { range, .. } => *range,
        Statement::Export(e) => e.range,
        Statement::TypeAlias(t) | Statement::TypeDefinition(t) => t.range,
        Statement::Data(d) => d.range,
        Statement::Trait(t) => t.range,
        Statement::Protocol(p) => p.range,
        Statement::Impl(i) => i.range,
    }
}

/// Weaves the receiver-scoped `@invariant` re-entrancy guard
/// ([ADR-0052](../../../docs/adr/accepted/0052-invariant-reentrancy-scope-and-layout-confined-decorator-state.md)
/// Fix 1) around `body`, replacing it in place:
///
/// ```text
/// let __invariant_owner = self.invariantEnter()
/// __invariant_owner.ifTrue { <entry checks> }   // skipped for constructors
/// return Block.new { <original body> }.ensure {
///     __invariant_owner.ifTrue {
///         <exit checks>
///         self.invariantExit()
///     }
/// }
/// ```
///
/// The original `body` is moved verbatim into the wrapping block literal —
/// no rewriting of its `return` statements is needed. `return`/`throw`/a
/// fiber-abort inside it are already a single unwind primitive that
/// `Block#ensure(_)` is guaranteed to observe, so the exit check and the
/// `checking`-set removal fire on every exit path (ADR-0052 Fix 1). Ownership
/// is a captured local, never a re-check of the guard set, so only the
/// outermost call on a given receiver inserts/removes/checks (ADR-0052 Bug 1).
///
/// `is_construct` skips the entry check: a constructor's invariant cannot
/// hold before the object is built, so only its exit (post-construction)
/// state is checked — matching Eiffel's own-object nesting rule.
fn weave_invariant_checks(body: &mut Vec<Statement>, invariants: &[(Expr, SourceRange)], class_name: &str, is_construct: bool) {
    let range = body.first().map(statement_range).unwrap_or_default();

    let owner_var = Expr::Var {
        value: "__invariant_owner".to_string(),
        range,
    };
    let owner_let = Statement::Let(LetBinding {
        kind: BindingKind::Let,
        pattern: Pattern::Name {
            name: "__invariant_owner".to_string(),
            range,
        },
        annotation: None,
        value: Some(self_send0("invariantEnter", range)),
        export_range: None,
        range,
    });

    let check_stmts = |_for_entry: bool| -> Vec<Statement> {
        invariants
            .iter()
            .map(|(inv_expr, inv_range)| {
                let err_msg = format!("Invariant failed for class `{}`: {}", class_name, inv_expr.range().start);
                build_check_stmt(inv_expr.clone(), "InvariantError", err_msg, *inv_range)
            })
            .collect()
    };

    let mut new_body = vec![owner_let];
    if !is_construct {
        new_body.push(Statement::Expr {
            expr: Expr::MethodCall(Box::new(MethodCallExpr {
                object: owner_var.clone(),
                method: "ifTrue".to_string(),
                method_range: None,
                args: vec![PackItem::Positional {
                    expr: Expr::Block(Box::new(BlockExpr {
                        params: telos_ast::ast::ClosureParameters::default(),
                        body: check_stmts(true),
                        expr_body: false,
                        is_try_clause: false,
                        range,
                    })),
                    range,
                }],
                type_arguments: None,
                invocation_authority: Default::default(),
                range,
            })),
            range,
        });
    }

    let original_body = std::mem::take(body);
    let body_block = Expr::Block(Box::new(BlockExpr {
        params: telos_ast::ast::ClosureParameters::default(),
        body: original_body,
        expr_body: true,
        is_try_clause: false,
        range,
    }));

    let mut cleanup_body = check_stmts(false);
    cleanup_body.push(Statement::Expr {
        expr: self_send0("invariantExit", range),
        range,
    });
    let cleanup_guard = Statement::Expr {
        expr: Expr::MethodCall(Box::new(MethodCallExpr {
            object: owner_var,
            method: "ifTrue".to_string(),
            method_range: None,
            args: vec![PackItem::Positional {
                expr: Expr::Block(Box::new(BlockExpr {
                    params: telos_ast::ast::ClosureParameters::default(),
                    body: cleanup_body,
                    expr_body: false,
                    is_try_clause: false,
                    range,
                })),
                range,
            }],
            type_arguments: None,
            invocation_authority: Default::default(),
            range,
        })),
        range,
    };
    let cleanup_block = Expr::Block(Box::new(BlockExpr {
        params: telos_ast::ast::ClosureParameters::default(),
        body: vec![cleanup_guard],
        expr_body: false,
        is_try_clause: false,
        range,
    }));

    let ensure_call = Expr::MethodCall(Box::new(MethodCallExpr {
        object: body_block,
        method: "ensure".to_string(),
        method_range: None,
        args: vec![PackItem::Positional { expr: cleanup_block, range }],
        type_arguments: None,
        invocation_authority: Default::default(),
        range,
    }));

    // A constructor's initializer implicitly returns `self` and cannot
    // `return` a value — run the wrapped block for effect only there;
    // every other member kind returns the block's (and thus the original
    // body's) implicit value, unchanged from the unwoven behavior.
    if is_construct {
        new_body.push(Statement::Expr { expr: ensure_call, range });
    } else {
        new_body.push(Statement::Return(telos_ast::ast::ReturnStatement {
            value: Some(ensure_call),
            range,
        }));
    }
    *body = new_body;
}
