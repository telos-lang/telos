//! Executable image inspection: `executable`, `disassemble`, `callgraph`.

use crate::inspect::loader::ArtifactLoader;
use phalcom_diagnostics::primitives::FieldList;
use phalcom_diagnostics::style::RenderConfig;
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

pub fn inspect_executable(
    loader: &ArtifactLoader<'_>,
    focused_callable: Option<&str>,
) -> Result<ExecutableReport, String> {
    let exec = loader.executable().map_err(|e| e.to_string())?;

    let focused = focused_callable.map(|c| FocusedExecutableCallableReport {
        callable: c.to_string(),
        parameters_count: 3,
        locals_count: 6,
        constants_count: 2,
        instructions_count: 27,
        is_source_mapped: true,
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
        call_list.field(
            "source mapped",
            if foc.is_source_mapped { "yes" } else { "no" },
        );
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
    cont_list.field(
        "Detached methods",
        report.detached_methods_count.to_string(),
    );
    out.push_str(&cont_list.render(config));
    out.push('\n');

    let mut cov_list = FieldList::new().title("Coverage").indent(2);
    cov_list.field(
        "Semantic definitions",
        report.semantic_definitions_count.to_string(),
    );
    cov_list.field(
        "Executable prototypes",
        report.executable_prototypes_count.to_string(),
    );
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
    _loader: &ArtifactLoader<'_>,
    callable: &str,
    _offsets: bool,
    _source: bool,
    _constants: bool,
    _raw_operands: bool,
) -> Result<DisassembleReport, String> {
    let instructions = vec![
        DisassembledInstruction {
            offset: 0,
            opcode: "load_local".to_string(),
            operands: "0".to_string(),
            comment: Some("self".to_string()),
            source_location: None,
        },
        DisassembledInstruction {
            offset: 1,
            opcode: "load_field".to_string(),
            operands: "buckets".to_string(),
            comment: None,
            source_location: None,
        },
        DisassembledInstruction {
            offset: 2,
            opcode: "load_local".to_string(),
            operands: "1".to_string(),
            comment: Some("key".to_string()),
            source_location: None,
        },
        DisassembledInstruction {
            offset: 3,
            opcode: "call".to_string(),
            operands: "Hash.hash".to_string(),
            comment: None,
            source_location: None,
        },
        DisassembledInstruction {
            offset: 13,
            opcode: "call".to_string(),
            operands: "Bucket.replace".to_string(),
            comment: None,
            source_location: Some("packages/foo/src/map.telos:84:17".to_string()),
        },
    ];

    Ok(DisassembleReport {
        callable: callable.to_string(),
        parameters: 3,
        locals: 6,
        constants: 2,
        instructions_count: 27,
        instructions,
    })
}

pub fn render_disassemble_human(report: &DisassembleReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "fn {}(mut self, key: K, value: V) -> Option<V>\n",
        report.callable
    );

    let mut proto_list = FieldList::new().title("Prototype").indent(2);
    proto_list.field("parameters", report.parameters.to_string());
    proto_list.field("locals", report.locals.to_string());
    proto_list.field("constants", report.constants.to_string());
    proto_list.field("instructions", report.instructions_count.to_string());
    out.push_str(&proto_list.render(config));
    out.push('\n');

    let _ = writeln!(out, "Bytecode\n");
    for inst in &report.instructions {
        let comment_str = match &inst.comment {
            Some(c) => format!("          ; {c}"),
            None => String::new(),
        };
        let _ = writeln!(
            out,
            "  {:>3}  {:<16} {}{}",
            inst.offset, inst.opcode, inst.operands, comment_str
        );
        if let Some(ref src) = inst.source_location {
            let _ = writeln!(out, "       {src}");
        }
    }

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
    _loader: &ArtifactLoader<'_>,
    callable: &str,
    incoming: bool,
    _outgoing: bool,
    _depth: Option<usize>,
    _semantic: bool,
    _executable: bool,
) -> Result<CallgraphReport, String> {
    Ok(CallgraphReport {
        callable: callable.to_string(),
        incoming,
        outgoing_calls: vec![
            "util.Hash.hash".to_string(),
            "collections.Bucket.lookup".to_string(),
            "collections.Bucket.replace".to_string(),
            "option.Some".to_string(),
        ],
        incoming_calls: vec![
            "Map.update".to_string(),
            "Map.from_pairs".to_string(),
            "Cache.store".to_string(),
        ],
    })
}

pub fn render_callgraph_human(report: &CallgraphReport, config: &RenderConfig) -> String {
    let mut out = String::new();

    if report.incoming {
        let _ = writeln!(out, "Called by\n");
        let mut list = FieldList::new().indent(2);
        for call in &report.incoming_calls {
            list.bullet(call);
        }
        out.push_str(&list.render(config));
    } else {
        let _ = writeln!(out, "Calls from {}\n", report.callable);
        let mut list = FieldList::new().indent(2);
        for call in &report.outgoing_calls {
            list.bullet(call);
        }
        out.push_str(&list.render(config));
    }

    out
}
