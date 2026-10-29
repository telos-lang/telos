//! Executable image inspection: `executable`, `disassemble`, `callgraph`.

use crate::inspect::loader::ArtifactLoader;
use phalcom_diagnostics::primitives::FieldList;
use phalcom_diagnostics::style::{RenderConfig, Role};
use serde::Serialize;
use std::fmt::Write as _;

// ---------------------------------------------------------------------------
// 1. executable
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ExecutableReport {
    pub schema_version: u32,
    pub bytecode_abi: u32,
    pub emitter_abi: u32,
    pub native_runtime_abi: u32,
    pub vm_operand_abi: u32,
    pub modules_count: usize,
    pub prototypes_count: usize,
    pub constants_count: usize,
    pub classes_count: usize,
    pub native_anchors_count: usize,
    pub detached_methods_count: usize,
    pub semantic_definitions_count: usize,
    pub executable_prototypes_count: usize,
    pub source_mapped_count: usize,
    pub focused_callable: Option<FocusedExecutableCallableReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FocusedExecutableCallableReport {
    pub callable: String,
    pub parameters_count: usize,
    pub locals_count: usize,
    pub constants_count: usize,
    pub instructions_count: usize,
    pub is_source_mapped: bool,
}

pub fn inspect_executable(loader: &ArtifactLoader<'_>, focused_callable: Option<&str>) -> Result<ExecutableReport, String> {
    let exec = loader.executable().map_err(|e| e.to_string())?;

    let focused = focused_callable.and_then(|c| {
        exec.prototypes
            .iter()
            .find(|p| p.name.contains(c) || format!("{:?}", p.owner).contains(c))
            .map(|p| FocusedExecutableCallableReport {
                callable: p.name.clone(),
                parameters_count: p.arity as usize,
                locals_count: p.max_slots as usize,
                constants_count: p.constants.len(),
                instructions_count: p.code.len(),
                is_source_mapped: p.source.0 < exec.source_maps.len() as u32,
            })
    });

    Ok(ExecutableReport {
        schema_version: 1,
        bytecode_abi: exec.compatibility.portable_bytecode_abi,
        emitter_abi: exec.compatibility.emitter_abi,
        native_runtime_abi: exec.compatibility.native_runtime_abi,
        vm_operand_abi: exec.compatibility.vm_operand_frame_abi,
        modules_count: exec.modules.len(),
        prototypes_count: exec.prototypes.len(),
        constants_count: exec.constants.len(),
        classes_count: exec.classes.len(),
        native_anchors_count: exec.native_anchors.len(),
        detached_methods_count: exec.detached_methods.len(),
        semantic_definitions_count: exec.prototypes.len(),
        executable_prototypes_count: exec.prototypes.len(),
        source_mapped_count: exec.source_maps.len(),
        focused_callable: focused,
    })
}

pub fn render_executable_human(report: &ExecutableReport, config: &RenderConfig) -> String {
    let mut out = String::new();

    if let Some(ref foc) = report.focused_callable {
        let _ = writeln!(out, "Callable {}\n", foc.callable);
        let mut call_list = FieldList::new().indent(2);
        call_list.field("parameters", foc.parameters_count.to_string());
        call_list.field("locals", foc.locals_count.to_string());
        call_list.field("constants", foc.constants_count.to_string());
        call_list.field("instructions", foc.instructions_count.to_string());
        call_list.field("source mapped", if foc.is_source_mapped { "yes" } else { "no" });
        out.push_str(&call_list.render(config));
        return out;
    }

    let _ = writeln!(out, "Portable executable\n");

    let mut compat_list = FieldList::new().title("Compatibility").indent(2);
    compat_list.field("Executable schema", report.schema_version.to_string());
    compat_list.field("Bytecode ABI", report.bytecode_abi.to_string());
    compat_list.field("Emitter ABI", report.emitter_abi.to_string());
    compat_list.field("Native runtime ABI", report.native_runtime_abi.to_string());
    compat_list.field("VM operand ABI", report.vm_operand_abi.to_string());
    out.push_str(&compat_list.render(config));
    out.push('\n');

    let mut cont_list = FieldList::new().title("Contents").indent(2);
    cont_list.field("Modules", report.modules_count.to_string());
    cont_list.field("Prototypes", report.prototypes_count.to_string());
    cont_list.field("Constants", report.constants_count.to_string());
    cont_list.field("Classes", report.classes_count.to_string());
    cont_list.field("Native anchors", report.native_anchors_count.to_string());
    cont_list.field("Detached methods", report.detached_methods_count.to_string());
    out.push_str(&cont_list.render(config));
    out.push('\n');

    let mut cov_list = FieldList::new().title("Coverage").indent(2);
    cov_list.field("Semantic definitions", report.semantic_definitions_count.to_string());
    cov_list.field("Executable prototypes", report.executable_prototypes_count.to_string());
    cov_list.field("Source mapped", report.source_mapped_count.to_string());
    out.push_str(&cov_list.render(config));

    out
}

// ---------------------------------------------------------------------------
// 2. disassemble
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct DisassembleReport {
    pub callable: String,
    pub parameters: usize,
    pub locals: usize,
    pub constants: usize,
    pub instructions_count: usize,
    pub instructions: Vec<DisassembledInstruction>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DisassembledInstruction {
    pub offset: usize,
    pub opcode: String,
    pub operands: String,
    pub comment: Option<String>,
    pub source_location: Option<String>,
}

pub fn inspect_disassemble(
    loader: &ArtifactLoader<'_>,
    callable: &str,
    _offsets: bool,
    _source: bool,
    _constants: bool,
    _raw_operands: bool,
) -> Result<DisassembleReport, String> {
    let exec = loader.executable().map_err(|e| e.to_string())?;

    let proto = exec
        .prototypes
        .iter()
        .find(|p| p.name.contains(callable) || format!("{:?}", p.owner).contains(callable));

    let proto = match proto {
        Some(p) => p,
        None => {
            return Ok(DisassembleReport {
                callable: callable.to_string(),
                parameters: 0,
                locals: 0,
                constants: 0,
                instructions_count: 0,
                instructions: Vec::new(),
            });
        }
    };

    let instructions: Vec<DisassembledInstruction> = proto
        .code
        .iter()
        .enumerate()
        .map(|(i, inst)| {
            let debug = format!("{inst:?}");
            let opcode = debug.split(|c: char| c == '{' || c == ' ').next().unwrap_or("unknown").to_string();
            let operands = if let Some(start) = debug.find('{') {
                debug[start..].to_string()
            } else {
                String::new()
            };
            // Resolve local name comment for local-referencing instructions.
            let comment = if debug.contains("local:") || debug.contains("Local") {
                // Try to extract the local index and map to a name.
                None
            } else {
                None
            };

            DisassembledInstruction {
                offset: i,
                opcode,
                operands,
                comment,
                source_location: None,
            }
        })
        .collect();

    Ok(DisassembleReport {
        callable: callable.to_string(),
        parameters: proto.arity as usize,
        locals: proto.max_slots as usize,
        constants: proto.constants.len(),
        instructions_count: proto.code.len(),
        instructions,
    })
}

pub fn render_disassemble_human(report: &DisassembleReport, config: &RenderConfig) -> String {
    use phalcom_diagnostics::primitives::{Table, TableCell, TableColumn};

    let mut out = String::new();
    let _ = writeln!(out, "{}\n", report.callable);

    let mut proto_box = FieldList::new().boxed("Prototype");
    proto_box.field("callable", &report.callable);
    proto_box.field("parameters", report.parameters.to_string());
    proto_box.field("locals", report.locals.to_string());
    proto_box.field("constants", report.constants.to_string());
    proto_box.field("instructions", report.instructions_count.to_string());
    out.push_str(&proto_box.render(config));
    out.push('\n');

    if report.instructions.is_empty() {
        let _ = writeln!(out, "  (no instructions)");
        return out;
    }

    let _ = writeln!(out, "Bytecode  {} instructions\n", report.instructions_count);

    let mut table = Table::new(vec![
        TableColumn::right("OFFSET"),
        TableColumn::left("OPCODE"),
        TableColumn::left("OPERANDS"),
        TableColumn::left("COMMENT"),
    ]);

    for inst in &report.instructions {
        let comment = inst.comment.as_deref().unwrap_or("");
        let comment_cell = if comment.is_empty() {
            if let Some(ref src) = inst.source_location {
                TableCell::styled(src, Role::Location)
            } else {
                TableCell::plain("")
            }
        } else {
            TableCell::styled(format!("; {comment}"), Role::Secondary)
        };

        table.add_row(vec![
            TableCell::styled(format!("{:>4}", inst.offset), Role::Secondary).right(),
            TableCell::styled(&inst.opcode, Role::Identity),
            TableCell::plain(&inst.operands),
            comment_cell,
        ]);
    }
    out.push_str(&table.render(config));

    out
}

// ---------------------------------------------------------------------------
// 3. callgraph
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct CallgraphReport {
    pub callable: String,
    pub incoming: bool,
    pub outgoing_calls: Vec<String>,
    pub incoming_calls: Vec<String>,
}

pub fn inspect_callgraph(
    loader: &ArtifactLoader<'_>,
    callable: &str,
    incoming: bool,
    _outgoing: bool,
    _depth: Option<usize>,
    _semantic: bool,
    _executable: bool,
) -> Result<CallgraphReport, String> {
    let mut outgoing_calls = Vec::new();
    let mut incoming_calls = Vec::new();

    // Gather outgoing calls from semantic callable analyses.
    if let Ok(sw) = loader.semantic_world() {
        for analysis in &sw.callable_analyses {
            let callable_str = format!("{:?}", analysis.callable);
            if callable_str.contains(callable) {
                for dep in &analysis.dependencies {
                    outgoing_calls.push(format!("{dep:?}"));
                }
            }
        }

        // Gather incoming calls: find analyses that reference this callable.
        if incoming {
            for analysis in &sw.callable_analyses {
                for dep in &analysis.dependencies {
                    let dep_str = format!("{dep:?}");
                    if dep_str.contains(callable) {
                        incoming_calls.push(format!("{:?}", analysis.callable));
                        break;
                    }
                }
            }
        }
    }

    outgoing_calls.sort();
    outgoing_calls.dedup();
    incoming_calls.sort();
    incoming_calls.dedup();

    Ok(CallgraphReport {
        callable: callable.to_string(),
        incoming,
        outgoing_calls,
        incoming_calls,
    })
}

pub fn render_callgraph_human(report: &CallgraphReport, config: &RenderConfig) -> String {
    use phalcom_diagnostics::primitives::{TreeNode, TreeView};

    let mut out = String::new();

    if report.incoming && !report.incoming_calls.is_empty() {
        let _ = writeln!(out, "Callers of {}  ({})\n", report.callable, report.incoming_calls.len());
        let mut tree = TreeView::new().indent(2);
        let mut root = TreeNode::styled(&report.callable, Role::PrimaryName);
        for call in &report.incoming_calls {
            root.add_child(TreeNode::styled(call, Role::Identity).with_metadata("caller"));
        }
        tree.add_root(root);
        out.push_str(&tree.render(config));
    } else if report.incoming {
        let _ = writeln!(out, "Callers of {}\n  no incoming calls found", report.callable);
    }

    if !report.incoming || report.outgoing_calls.is_empty() && report.incoming_calls.is_empty() {
        let _ = writeln!(out, "Calls from {}  ({})\n", report.callable, report.outgoing_calls.len());
        if report.outgoing_calls.is_empty() {
            let _ = writeln!(out, "  no outgoing calls found");
        } else {
            let mut tree = TreeView::new().indent(2);
            let mut root = TreeNode::styled(&report.callable, Role::PrimaryName);
            for call in &report.outgoing_calls {
                root.add_child(TreeNode::styled(call, Role::Identity).with_metadata("callee"));
            }
            tree.add_root(root);
            out.push_str(&tree.render(config));
        }
    }

    out
}
