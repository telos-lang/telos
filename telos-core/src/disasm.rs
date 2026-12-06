//! Recursive bytecode disassembler for Telos (IS §12, catalog §3).
//!
//! `telos dev disasm` prints this listing; tests compare it in-process.

use crate::bytecode::Bytecode;
use crate::chunk::{Chunk, ExecutableConditionalInvocation};
use crate::error::PhError;
use crate::heap::{ObjRef, Object};
use crate::method::MethodKind;
use crate::vm::VM;
use std::collections::HashSet;
use std::fmt::Write as _;

/// Compiles `source` as a standalone `main` module and returns the listing of
/// its chunks, nested closures and method bodies included (IS §12).
pub fn disassemble_source(source: &str) -> Result<String, PhError> {
    let mut vm = VM::new();
    let module = vm.create_module("main", "<main>");
    let closure_ref = vm.compile_closure(module, source)?;

    // Track closures we have already disassembled to avoid duplicate disassembly.
    let mut visited = HashSet::new();
    visited.insert(closure_ref);

    let (name, chunk_to_disasm) = {
        let closure = vm.heap.closure(closure_ref);
        let name = vm.resolve_symbol(closure.callable.name_sym).to_string();
        let chunk = closure.callable.chunk.clone();
        (name, chunk)
    };

    let closure_info = {
        let closure = vm.heap.closure(closure_ref);
        (closure.callable.max_slots, closure.callable.num_upvalues)
    };
    let mut out = String::new();
    let _ = writeln!(out, "<main>   <main>   slots={} upvalues={}", closure_info.0, closure_info.1);
    disassemble_chunk(&mut vm, &chunk_to_disasm, 0, &mut visited, &name, source, &mut out);
    Ok(out)
}

fn disassemble_chunk(vm: &mut VM, chunk: &Chunk, indent: usize, visited: &mut HashSet<ObjRef>, parent_name: &str, source: &str, out: &mut String) {
    let indent_str = "  ".repeat(indent);

    let _ = writeln!(out, "{}constants:", indent_str);
    for (i, constant) in chunk.constants.iter().enumerate() {
        let val_str = if let Some(id) = constant.as_obj() {
            match vm.heap.get(id) {
                Object::Class(c) => format!("<class {}>", c.name),
                Object::Closure(cls) => {
                    let name = vm.resolve_symbol(cls.callable.name_sym).to_string();
                    format!("<closure {}>", name)
                }
                Object::Block(b) => {
                    let cls = vm.heap.closure(b.closure);
                    let name = vm.resolve_symbol(cls.callable.name_sym).to_string();
                    format!("<block in {}>", name)
                }
                Object::Method(m) => {
                    let sel = vm.resolve_symbol(m.signature.selector).to_string();
                    match m.kind {
                        MethodKind::Closure(_) => format!("<method {}>", sel),
                        MethodKind::Primitive(_) => format!("<primitive {}>", sel),
                        MethodKind::ModuleProjection(_) => format!("<projection {}>", sel),
                        MethodKind::RouteHead => format!("<route {}>", sel),
                        MethodKind::ProxyStub => format!("<proxy-stub {}>", sel),
                        MethodKind::AttributeProvided => format!("<attribute-provided {}>", sel),
                        MethodKind::InheritedAlias => format!("<inherited-alias {}>", sel),
                    }
                }
                _ => format!("{:?}", constant),
            }
        } else if let Ok(sym) = constant.as_symbol() {
            format!("Symbol({})", vm.resolve_symbol(sym))
        } else {
            format!("{:?}", constant)
        };
        let _ = writeln!(out, "{}  [{}] {}", indent_str, i, val_str);
    }

    // Resolve source for line number resolution
    let source_id = chunk.source_id;
    let main_sym = vm.get_or_intern("main");
    let main_module_ref = vm.find_module_by_symbol(main_sym);
    let source_text = main_module_ref
        .and_then(|m| vm.heap.module(m).source_at(source_id).map(|s| s.as_str()))
        .unwrap_or(source);

    let mut pending_nested = Vec::new();

    // Scan for nested closures:
    // (a) `Closure` bytecode instructions referencing a constant index.
    for instr in &chunk.code {
        if let Bytecode::Closure(idx) = *instr {
            let val = chunk.constants[idx as usize];
            if let Some(id) = val.as_obj() {
                if visited.insert(id) {
                    let cls = vm.heap.closure(id);
                    let name = vm.resolve_symbol(cls.callable.name_sym).to_string();
                    pending_nested.push((id, name, cls.callable.chunk.clone()));
                }
            }
        }
    }
    // (b) `Method` objects sitting directly in the constant pool (class method bodies).
    //     The compiler stores compiled methods as `Object::Method` constants and emits
    //     `Bytecode::Method` (not `Bytecode::Closure`) to attach them, so the loop above
    //     never sees them. Walk the constant pool explicitly here.
    for constant in &chunk.constants {
        if let Some(id) = constant.as_obj() {
            if let Object::Method(m) = vm.heap.get(id) {
                if let MethodKind::Closure(body_ref) = m.kind {
                    if visited.insert(body_ref) {
                        let cls = vm.heap.closure(body_ref);
                        let name = vm.resolve_symbol(cls.callable.name_sym).to_string();
                        pending_nested.push((body_ref, name, cls.callable.chunk.clone()));
                    }
                }
            }
        }
    }

    let candidates = chunk.intrinsic_transform_candidates();
    if !candidates.is_empty() {
        let _ = writeln!(out, "\n{}runtime intrinsic candidates (batching enabled: {}):",
            indent_str, crate::vm::runtime_intrinsic::intrinsic_batching_allowed());
        for candidate in candidates {
            let _ = writeln!(out, "{}  {:?}", indent_str, candidate);
        }
    }

    let _ = writeln!(out, "\n{}bytecode:", indent_str);
    let mut ip = 0;
    while ip < chunk.code.len() {
        let instr = chunk.code[ip];
        let line = chunk.line_at(ip, source_text);

        let instr_str = match instr {
            Bytecode::Invoke(arity, sel_idx) => {
                let sel_val = chunk.constants[sel_idx as usize];
                let sel_sym = sel_val.as_symbol().unwrap();
                format!("Invoke({}, {})", vm.resolve_symbol(sel_sym), arity)
            }
            Bytecode::InvokeConditional { arity, invocation } => match chunk.executable_semantics.conditional_invocation(invocation).copied() {
                None => format!("InvokeConditional(<invalid conditional invocation {invocation}>, arity={arity})"),
                Some(descriptor) => {
                    let ExecutableConditionalInvocation {
                        selector,
                        declaring_module,
                        declaring_name,
                        class_side,
                        fallback_method,
                        call_environment_recipe,
                    } = descriptor;
                    let sel_val = chunk.constants[selector as usize];
                    let sel_sym = sel_val.as_symbol().unwrap();
                    let decl_val = chunk.constants[declaring_name as usize];
                    let decl_sym = decl_val.as_symbol().unwrap();
                    format!(
                        "InvokeConditional({}, arity={}, declaring_module_const={}, declaring={}, class_side={}, fallback_const={}, environment_recipe={})",
                        vm.resolve_symbol(sel_sym),
                        arity,
                        declaring_module,
                        vm.resolve_symbol(decl_sym),
                        class_side,
                        fallback_method,
                        call_environment_recipe,
                    )
                }
            },
            Bytecode::InvokeLocal(slot, arity, sel_idx) => {
                let sel_val = chunk.constants[sel_idx as usize];
                let sel_sym = sel_val.as_symbol().unwrap();
                format!("InvokeLocal({}, {}, {})", slot, arity, vm.resolve_symbol(sel_sym))
            }
            Bytecode::InvokeConst(const_idx, arity, sel_idx) => {
                let sel_val = chunk.constants[sel_idx as usize];
                let sel_sym = sel_val.as_symbol().unwrap();
                format!("InvokeConst({}, {}, {})", const_idx, arity, vm.resolve_symbol(sel_sym))
            }
            Bytecode::Closure(idx) => {
                let val = chunk.constants[idx as usize];
                let mut capture_ann = String::new();
                if let Some(id) = val.as_obj() {
                    let cls = vm.heap.closure(id);
                    if !cls.callable.upvalues.is_empty() {
                        capture_ann = "        ← captures: ".to_string();
                        let names: Vec<String> = cls.callable.upvalues.iter().map(|desc| format!("{}", desc.index)).collect();
                        capture_ann.push_str(&names.join(", "));
                    }
                }
                format!("Closure(idx={}){}", idx, capture_ann)
            }
            Bytecode::Enum(spec_idx) => {
                let spec = chunk.executable_semantics.enum_spec(spec_idx);
                format!("Enum({} [variants={}])", spec.owner.name, spec.variants.len())
            }
            Bytecode::LoadVariantSingleton(var_idx) => {
                let var = chunk.executable_semantics.variant_target(var_idx);
                format!("LoadVariantSingleton({}::{})", var.owner.name, var.selector)
            }
            Bytecode::LoadStaticConstant(index) => {
                let value = chunk.constants[index as usize];
                let name = value.as_symbol().expect("static constant operand is a Symbol");
                format!("LoadStaticConstant({})", vm.resolve_symbol(name))
            }
            Bytecode::ConstructVariant { variant, arity } => {
                let var = chunk.executable_semantics.variant_target(variant);
                format!("ConstructVariant({}::{}, arity={})", var.owner.name, var.selector, arity)
            }
            Bytecode::MakeResolvedBoundMethod(target_idx) => {
                let target = chunk.executable_semantics.associated_target(target_idx);
                format!("MakeResolvedBoundMethod({:?})", target)
            }
            Bytecode::InvokeResolvedAssociated { target, arity } => {
                let target = chunk.executable_semantics.associated_target(target);
                format!("InvokeResolvedAssociated({:?}, arity={})", target, arity)
            }
            Bytecode::MakeAssociatedFamily(desc_idx) => {
                let desc = chunk.executable_semantics.family_descriptor(desc_idx);
                format!("MakeAssociatedFamily({} entries)", desc.entries.len())
            }
            Bytecode::IsVariant(var_idx) => {
                let var = chunk.executable_semantics.variant_target(var_idx);
                format!("IsVariant({}::{})", var.owner.name, var.selector)
            }
            Bytecode::GetVariantPayload(slot) => {
                format!("GetVariantPayload(slot={})", slot)
            }
            Bytecode::TryRuntimeIntrinsic {
                site,
                operands,
                miss_offset,
            } => {
                if let Some(proof) = chunk.executable_semantics.runtime_intrinsic_proof(site) {
                    format!(
                        "TryRuntimeIntrinsic(site={site}, op={:?}, representation={:?}, coverage={:?}, operands={operands}, miss={miss_offset:+})",
                        proof.operation, proof.representation, proof.coverage
                    )
                } else {
                    format!("TryRuntimeIntrinsic(site={site}, operands={operands}, miss={miss_offset:+})")
                }
            }
            Bytecode::RuntimeIntrinsic { site, operands } => {
                if let Some(proof) = chunk.executable_semantics.runtime_intrinsic_proof(site) {
                    format!(
                        "RuntimeIntrinsic(site={site}, op={:?}, representation={:?}, coverage={:?}, operands={operands})",
                        proof.operation, proof.representation, proof.coverage
                    )
                } else {
                    format!("RuntimeIntrinsic(site={site}, operands={operands})")
                }
            }
            _ => format!("{:?}", instr),
        };

        // Note: fused superinstructions leave a dead Invoke at ip + 1
        let is_fused = matches!(instr, Bytecode::InvokeLocal(..) | Bytecode::InvokeConst(..));

        let _ = writeln!(out, "{}  {:04}  line {}   {}", indent_str, ip, line, instr_str);

        if is_fused {
            // Print the shadowed dead Invoke slot at ip + 1
            ip += 1;
            let dead_instr = chunk.code[ip];
            let _ = writeln!(out, "{}  {:04}  line {}   [shadowed dead slot] {:?}", indent_str, ip, line, dead_instr);
        }

        ip += 1;
    }

    // Now recurse into nested closures
    for (id, name, nested_chunk) in pending_nested {
        let _ = writeln!(out);
        let prefix = "  ".repeat(indent);
        let closure = vm.heap.closure(id);

        let block_prefix = if name.contains("<block") || name.is_empty() || name == parent_name {
            format!("<block in {}>", parent_name)
        } else {
            format!("{}.{}", parent_name, name)
        };

        let _ = writeln!(
            out,
            "{}└─ {}   slots={} upvalues={}",
            prefix, block_prefix, closure.callable.max_slots, closure.callable.num_upvalues
        );
        disassemble_chunk(vm, &nested_chunk, indent + 3, visited, &block_prefix, source, out);
    }
}
