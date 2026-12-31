//! Versioned, bounded, source-free `CLI_SCHEMA` artifact section (C8).
//!
//! Stores strictly descriptive CLI metadata produced from compiler-proven
//! `CliArguments` schemas. Never serializes closures, decoders, `ValueParser`
//! functions, heap handles, or VM-local `Symbol` numeric IDs.

use crate::error::{ArtifactError, CodecError, ValidationError};
use crate::{BinaryReader, BinaryWriter};
use std::collections::BTreeSet;
use telos_type_meta::allocation::AllocationBudget;

pub const CLI_SCHEMA_SCHEMA_V1: u32 = 1;
pub const CLI_SCHEMA_SCHEMA_V2: u32 = 2;

/// Schema-local binding identifier referenced by options, positionals, and constraints.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct CliBindingId(pub u32);

/// Schema-local command node identifier in the flat command table.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct CliCommandId(pub u32);

/// Section-local structural and allocation limits for `CLI_SCHEMA` v1.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CliSchemaLimitsV1 {
    pub max_targets: usize,
    pub max_commands: usize,
    pub max_depth: usize,
    pub max_options: usize,
    pub max_positionals: usize,
    pub max_constraints: usize,
    pub max_aliases: usize,
    pub max_binding_refs: usize,
    pub max_text_bytes: usize,
}

impl Default for CliSchemaLimitsV1 {
    fn default() -> Self {
        Self {
            max_targets: 256,
            max_commands: 2048,
            max_depth: 16,
            max_options: 4096,
            max_positionals: 1024,
            max_constraints: 2048,
            max_aliases: 4096,
            max_binding_refs: 8192,
            max_text_bytes: 2 * 1024 * 1024,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CliOptionKindV1 {
    Flag = 0,
    CountFlag = 1,
    Single = 2,
    Repeated = 3,
}

impl CliOptionKindV1 {
    fn from_u8(v: u8) -> Result<Self, ArtifactError> {
        match v {
            0 => Ok(Self::Flag),
            1 => Ok(Self::CountFlag),
            2 => Ok(Self::Single),
            3 => Ok(Self::Repeated),
            _ => Err(CodecError::InvalidTag {
                type_name: "CliOptionKindV1",
                tag: u32::from(v),
            }
            .into()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliOptionSpecV2 {
    pub section: Option<String>,
    pub env_delimiter: Option<String>,
    pub possible_values: Vec<String>,
    pub value_hint: CliValueHintV2,
    pub deprecation: Option<CliDeprecationV2>,
    pub global: bool,

    pub binding: CliBindingId,
    pub canonical_name: String,
    pub kind: CliOptionKindV1,
    pub long: Option<String>,
    pub short: Option<u8>,
    pub value_name: Option<String>,
    pub value_type: String,
    pub required: bool,
    pub hidden: bool,
    pub default_display: Option<String>,
    pub env_var: Option<String>,
    pub help: Option<String>,
    pub aliases: Vec<CliAliasV2>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliPositionalSpecV2 {
    pub default_display: Option<String>,
    pub possible_values: Vec<String>,
    pub value_hint: CliValueHintV2,
    pub deprecation: Option<CliDeprecationV2>,

    pub binding: CliBindingId,
    pub canonical_name: String,
    pub value_name: String,
    pub value_type: String,
    pub required: bool,
    pub rest: bool,
    pub hidden: bool,
    pub help: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CliConstraintKindV2 {
    Conflicts = 0,
    Requires = 1,
    // Tag 2 was RequiresOneOf in V1.
    AtLeastOne = 3,
    AtMostOne = 4,
    ExactlyOne = 5,
    AllOrNone = 6,
}

impl CliConstraintKindV2 {
    fn from_u8(v: u8) -> Result<Self, ArtifactError> {
        match v {
            0 => Ok(Self::Conflicts),
            1 => Ok(Self::Requires),

            3 => Ok(Self::AtLeastOne),
            4 => Ok(Self::AtMostOne),
            5 => Ok(Self::ExactlyOne),
            6 => Ok(Self::AllOrNone),
            _ => Err(CodecError::InvalidTag {
                type_name: "CliConstraintKindV2",
                tag: u32::from(v),
            }
            .into()),
        }
    }
}

#[derive(serde::Serialize, Clone, Copy, Debug, Eq, PartialEq, Default)]
pub enum CliValueHintV2 {
    #[default]
    None = 0,
    File = 1,
    Dir = 2,
    Path = 3,
    Command = 4,
}

impl CliValueHintV2 {
    fn from_u8(v: u8) -> Result<Self, ArtifactError> {
        match v {
            0 => Ok(Self::None),
            1 => Ok(Self::File),
            2 => Ok(Self::Dir),
            3 => Ok(Self::Path),
            4 => Ok(Self::Command),
            _ => Err(CodecError::InvalidTag {
                type_name: "CliValueHintV2",
                tag: u32::from(v),
            }
            .into()),
        }
    }
}

#[derive(serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct CliDeprecationV2 {
    pub message: String,
    pub replacement: Option<String>,
}

#[derive(serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct CliAliasV2 {
    pub spelling: String,
    pub hidden: bool,
    pub deprecation: Option<CliDeprecationV2>,
}

#[derive(serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct CliSourceRefV2 {
    pub module: String,
    pub declaration: String,
    pub member: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliConstraintV2 {
    pub kind: CliConstraintKindV2,
    pub bindings: Vec<CliBindingId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliCommandNodeV2 {
    pub long_description: Option<String>,
    pub examples: Vec<String>,
    pub hidden: bool,
    pub deprecation: Option<CliDeprecationV2>,
    pub source_ref: Option<CliSourceRefV2>,

    pub id: CliCommandId,
    pub parent: Option<CliCommandId>,
    pub name: String,
    pub summary: Option<String>,
    pub version: Option<String>,
    pub aliases: Vec<CliAliasV2>,
    pub options: Vec<CliOptionSpecV2>,
    pub positionals: Vec<CliPositionalSpecV2>,
    pub constraints: Vec<CliConstraintV2>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliTargetSchemaV2 {
    pub target_name: String,
    pub root_command: CliCommandId,
    pub commands: Vec<CliCommandNodeV2>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliSchemaSectionV2 {
    pub targets: Vec<CliTargetSchemaV2>,
}

fn referential(message: impl Into<String>) -> ArtifactError {
    ValidationError::ReferentialIntegrity(message.into()).into()
}

fn charge_str(text: &str, text_used: &mut usize, limits: &CliSchemaLimitsV1, budget: &mut AllocationBudget) -> Result<(), ArtifactError> {
    *text_used = text_used.saturating_add(text.len());
    if *text_used > limits.max_text_bytes {
        return Err(referential("CLI_SCHEMA text exceeds max_text_bytes limit"));
    }
    budget
        .reserve_bytes(text.len())
        .map_err(|_| referential("CLI_SCHEMA exceeded allocation budget"))
}

impl CliSchemaSectionV2 {
    pub fn validate(&self, limits: &CliSchemaLimitsV1, budget: &mut AllocationBudget) -> Result<(), ArtifactError> {
        if self.targets.len() > limits.max_targets {
            return Err(referential("CLI_SCHEMA target count exceeds limit"));
        }
        let mut total_commands = 0usize;
        let mut total_options = 0usize;
        let mut total_positionals = 0usize;
        let mut total_constraints = 0usize;
        let mut total_aliases = 0usize;
        let mut total_binding_refs = 0usize;
        let mut text_used = 0usize;
        let mut target_names = BTreeSet::new();

        for target in &self.targets {
            if target.target_name.is_empty() {
                return Err(referential("CLI_SCHEMA target_name must be non-empty"));
            }
            if !target_names.insert(target.target_name.as_str()) {
                return Err(referential(format!("CLI_SCHEMA duplicate target `{}`", target.target_name)));
            }
            charge_str(&target.target_name, &mut text_used, limits, budget)?;

            total_commands = total_commands.saturating_add(target.commands.len());
            if total_commands > limits.max_commands {
                return Err(referential("CLI_SCHEMA command count exceeds limit"));
            }

            let mut cmd_ids = BTreeSet::new();
            for cmd in &target.commands {
                if !cmd_ids.insert(cmd.id) {
                    return Err(referential(format!("CLI_SCHEMA duplicate command id {:?}", cmd.id)));
                }
            }
            if !cmd_ids.contains(&target.root_command) {
                return Err(referential("CLI_SCHEMA root_command does not reference a command node"));
            }

            // Validate parent pointers, acyclicity, and max depth.
            let mut subcommand_names_by_parent: std::collections::BTreeMap<Option<CliCommandId>, BTreeSet<&str>> = Default::default();
            for cmd in &target.commands {
                if let Some(text) = &cmd.long_description {
                    charge_str(text, &mut text_used, limits, budget)?;
                }
                if cmd.examples.len() > limits.max_aliases {
                    return Err(referential("CLI_SCHEMA too many strings"));
                }
                for text in &cmd.examples {
                    charge_str(text, &mut text_used, limits, budget)?;
                }
                for d in cmd.deprecation.iter().chain(cmd.aliases.iter().filter_map(|a| a.deprecation.as_ref())) {
                    charge_str(&d.message, &mut text_used, limits, budget)?;
                    if let Some(r) = &d.replacement {
                        charge_str(r, &mut text_used, limits, budget)?;
                    }
                }
                if let Some(src) = &cmd.source_ref {
                    charge_str(&src.module, &mut text_used, limits, budget)?;
                    charge_str(&src.declaration, &mut text_used, limits, budget)?;
                    if let Some(m) = &src.member {
                        charge_str(m, &mut text_used, limits, budget)?;
                    }
                }
                if let Some(parent) = cmd.parent {
                    if !cmd_ids.contains(&parent) {
                        return Err(referential("CLI_SCHEMA command parent does not exist"));
                    }
                } else if cmd.id != target.root_command {
                    return Err(referential("CLI_SCHEMA non-root command missing parent"));
                }
                let mut depth = 0usize;
                let mut cursor = cmd.parent;
                let mut seen = BTreeSet::new();
                seen.insert(cmd.id);
                while let Some(p) = cursor {
                    depth += 1;
                    if depth > limits.max_depth {
                        return Err(referential("CLI_SCHEMA command tree exceeds max_depth"));
                    }
                    if !seen.insert(p) {
                        return Err(referential("CLI_SCHEMA command parent cycle detected"));
                    }
                    cursor = target.commands.iter().find(|c| c.id == p).and_then(|c| c.parent);
                }

                if cmd.name.is_empty() {
                    return Err(referential("CLI_SCHEMA command name must be non-empty"));
                }
                charge_str(&cmd.name, &mut text_used, limits, budget)?;
                if let Some(s) = &cmd.summary {
                    charge_str(s, &mut text_used, limits, budget)?;
                }
                if let Some(v) = &cmd.version {
                    charge_str(v, &mut text_used, limits, budget)?;
                }

                let sibling_names = subcommand_names_by_parent.entry(cmd.parent).or_default();
                if !sibling_names.insert(cmd.name.as_str()) {
                    return Err(referential(format!("CLI_SCHEMA duplicate sibling command `{}`", cmd.name)));
                }
                total_aliases = total_aliases.saturating_add(cmd.aliases.len());
                if total_aliases > limits.max_aliases {
                    return Err(referential("CLI_SCHEMA alias count exceeds limit"));
                }
                for a in &cmd.aliases {
                    let alias = &a.spelling;
                    if alias.is_empty() || !sibling_names.insert(alias.as_str()) {
                        return Err(referential(format!("CLI_SCHEMA invalid or colliding command alias `{alias}`")));
                    }
                    charge_str(alias, &mut text_used, limits, budget)?;
                }

                total_options = total_options.saturating_add(cmd.options.len());
                if total_options > limits.max_options {
                    return Err(referential("CLI_SCHEMA option count exceeds limit"));
                }
                total_positionals = total_positionals.saturating_add(cmd.positionals.len());
                if total_positionals > limits.max_positionals {
                    return Err(referential("CLI_SCHEMA positional count exceeds limit"));
                }
                total_constraints = total_constraints.saturating_add(cmd.constraints.len());
                if total_constraints > limits.max_constraints {
                    return Err(referential("CLI_SCHEMA constraint count exceeds limit"));
                }

                let mut bindings = BTreeSet::new();
                let mut longs = BTreeSet::new();
                let mut shorts = BTreeSet::new();
                for opt in &cmd.options {
                    if let Some(text) = &opt.section {
                        charge_str(text, &mut text_used, limits, budget)?;
                    }
                    if let Some(text) = &opt.env_delimiter {
                        charge_str(text, &mut text_used, limits, budget)?;
                    }
                    if opt.possible_values.len() > limits.max_aliases {
                        return Err(referential("CLI_SCHEMA too many strings"));
                    }
                    for text in &opt.possible_values {
                        charge_str(text, &mut text_used, limits, budget)?;
                    }
                    for d in opt.deprecation.iter().chain(opt.aliases.iter().filter_map(|a| a.deprecation.as_ref())) {
                        charge_str(&d.message, &mut text_used, limits, budget)?;
                        if let Some(r) = &d.replacement {
                            charge_str(r, &mut text_used, limits, budget)?;
                        }
                    }
                    if opt
                        .env_delimiter
                        .as_ref()
                        .is_some_and(|d| d.is_empty() || opt.env_var.is_none() || opt.kind != CliOptionKindV1::Repeated)
                    {
                        return Err(referential("CLI_SCHEMA invalid environment delimiter"));
                    }
                    if !bindings.insert(opt.binding) {
                        return Err(referential("CLI_SCHEMA duplicate binding id in command"));
                    }
                    if opt.canonical_name.is_empty() {
                        return Err(referential("CLI_SCHEMA option canonical_name must be non-empty"));
                    }
                    charge_str(&opt.canonical_name, &mut text_used, limits, budget)?;
                    charge_str(&opt.value_type, &mut text_used, limits, budget)?;
                    if let Some(long) = &opt.long {
                        if long.is_empty() || !longs.insert(long.as_str()) {
                            return Err(referential(format!("CLI_SCHEMA invalid or duplicate long option `{long}`")));
                        }
                        charge_str(long, &mut text_used, limits, budget)?;
                    }
                    if let Some(short) = opt.short {
                        if !short.is_ascii_alphanumeric() || !shorts.insert(short) {
                            return Err(referential(format!("CLI_SCHEMA invalid or duplicate short option `{short}`")));
                        }
                    }
                    if opt.long.is_none() && opt.short.is_none() {
                        return Err(referential("CLI_SCHEMA option must declare long or short spelling"));
                    }
                    total_aliases = total_aliases.saturating_add(opt.aliases.len());
                    if total_aliases > limits.max_aliases {
                        return Err(referential("CLI_SCHEMA alias count exceeds limit"));
                    }
                    for a in &opt.aliases {
                        let alias = &a.spelling;
                        if alias.is_empty() || !longs.insert(alias.as_str()) {
                            return Err(referential(format!("CLI_SCHEMA invalid or colliding option alias `{alias}`")));
                        }
                        charge_str(alias, &mut text_used, limits, budget)?;
                    }
                    for opt_str in [&opt.value_name, &opt.default_display, &opt.env_var, &opt.help].into_iter().flatten() {
                        charge_str(opt_str, &mut text_used, limits, budget)?;
                    }
                }

                let mut saw_rest = false;
                for pos in &cmd.positionals {
                    if let Some(text) = &pos.default_display {
                        charge_str(text, &mut text_used, limits, budget)?;
                    }
                    if pos.possible_values.len() > limits.max_aliases {
                        return Err(referential("CLI_SCHEMA too many strings"));
                    }
                    for text in &pos.possible_values {
                        charge_str(text, &mut text_used, limits, budget)?;
                    }
                    for d in pos.deprecation.iter() {
                        charge_str(&d.message, &mut text_used, limits, budget)?;
                        if let Some(r) = &d.replacement {
                            charge_str(r, &mut text_used, limits, budget)?;
                        }
                    }
                    if !bindings.insert(pos.binding) {
                        return Err(referential("CLI_SCHEMA duplicate binding id in command"));
                    }
                    if saw_rest {
                        return Err(referential("CLI_SCHEMA positional declared after rest positional"));
                    }
                    if pos.rest {
                        saw_rest = true;
                    }
                    if pos.canonical_name.is_empty() || pos.value_name.is_empty() {
                        return Err(referential("CLI_SCHEMA positional names must be non-empty"));
                    }
                    charge_str(&pos.canonical_name, &mut text_used, limits, budget)?;
                    charge_str(&pos.value_name, &mut text_used, limits, budget)?;
                    charge_str(&pos.value_type, &mut text_used, limits, budget)?;
                    if let Some(h) = &pos.help {
                        charge_str(h, &mut text_used, limits, budget)?;
                    }
                }

                for constraint in &cmd.constraints {
                    total_binding_refs = total_binding_refs.saturating_add(constraint.bindings.len());
                    if total_binding_refs > limits.max_binding_refs {
                        return Err(referential("CLI_SCHEMA binding references exceed limit"));
                    }
                    for b in &constraint.bindings {
                        if !bindings.contains(b) {
                            return Err(referential(format!("CLI_SCHEMA constraint references unknown binding {:?}", b)));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn encode(&self, limits: &CliSchemaLimitsV1) -> Result<Vec<u8>, ArtifactError> {
        let mut budget = AllocationBudget::new(limits.max_text_bytes.saturating_mul(2).max(64 * 1024));
        self.validate(limits, &mut budget)?;
        let mut w = BinaryWriter::new();
        w.write_u32(CLI_SCHEMA_SCHEMA_V2);
        w.write_u32(self.targets.len() as u32);
        for target in &self.targets {
            w.write_str(&target.target_name);
            w.write_u32(target.root_command.0);
            w.write_u32(target.commands.len() as u32);
            for cmd in &target.commands {
                w.write_u32(cmd.id.0);
                write_opt_u32(&mut w, cmd.parent.map(|p| p.0));
                w.write_str(&cmd.name);
                write_opt_str(&mut w, cmd.summary.as_deref());
                write_opt_str(&mut w, cmd.version.as_deref());
                write_aliases(&mut w, &cmd.aliases);
                write_opt_str(&mut w, cmd.long_description.as_deref());
                write_str_vec(&mut w, &cmd.examples);
                w.write_u8(cmd.hidden as u8);
                write_deprecation(&mut w, cmd.deprecation.as_ref());
                w.write_u8(cmd.source_ref.is_some() as u8);
                if let Some(src) = &cmd.source_ref {
                    w.write_str(&src.module);
                    w.write_str(&src.declaration);
                    write_opt_str(&mut w, src.member.as_deref());
                }

                w.write_u32(cmd.options.len() as u32);
                for opt in &cmd.options {
                    w.write_u32(opt.binding.0);
                    w.write_str(&opt.canonical_name);
                    w.write_u8(opt.kind as u8);
                    write_opt_str(&mut w, opt.long.as_deref());
                    match opt.short {
                        Some(b) => {
                            w.write_u8(1);
                            w.write_u8(b);
                        }
                        None => w.write_u8(0),
                    }
                    write_opt_str(&mut w, opt.value_name.as_deref());
                    w.write_str(&opt.value_type);
                    w.write_u8(u8::from(opt.required));
                    w.write_u8(u8::from(opt.hidden));
                    write_opt_str(&mut w, opt.default_display.as_deref());
                    write_opt_str(&mut w, opt.env_var.as_deref());
                    write_opt_str(&mut w, opt.help.as_deref());
                    write_aliases(&mut w, &opt.aliases);
                    write_opt_str(&mut w, opt.section.as_deref());
                    write_opt_str(&mut w, opt.env_delimiter.as_deref());
                    write_str_vec(&mut w, &opt.possible_values);
                    w.write_u8(opt.value_hint as u8);
                    write_deprecation(&mut w, opt.deprecation.as_ref());
                    w.write_u8(opt.global as u8);
                }
                w.write_u32(cmd.positionals.len() as u32);
                for pos in &cmd.positionals {
                    w.write_u32(pos.binding.0);
                    w.write_str(&pos.canonical_name);
                    w.write_str(&pos.value_name);
                    w.write_str(&pos.value_type);
                    w.write_u8(u8::from(pos.required));
                    w.write_u8(u8::from(pos.rest));
                    w.write_u8(u8::from(pos.hidden));
                    write_opt_str(&mut w, pos.help.as_deref());
                    write_opt_str(&mut w, pos.default_display.as_deref());
                    write_str_vec(&mut w, &pos.possible_values);
                    w.write_u8(pos.value_hint as u8);
                    write_deprecation(&mut w, pos.deprecation.as_ref());
                }
                w.write_u32(cmd.constraints.len() as u32);
                for c in &cmd.constraints {
                    w.write_u8(c.kind as u8);
                    w.write_u32(c.bindings.len() as u32);
                    for b in &c.bindings {
                        w.write_u32(b.0);
                    }
                }
            }
        }
        Ok(w.into_vec())
    }

    pub fn decode(bytes: &[u8], limits: &CliSchemaLimitsV1, budget: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        reserve::<u8>(budget, bytes.len())?;
        let mut r = BinaryReader::new(bytes);
        let version = r.read_u32()?;
        let legacy = version == CLI_SCHEMA_SCHEMA_V1;
        if !legacy && version != CLI_SCHEMA_SCHEMA_V2 {
            return Err(crate::error::ContainerError::UnsupportedSectionSchema {
                section: crate::SectionKind::CliSchema,
                schema: version,
            }
            .into());
        }
        let target_count = r.read_u32()? as usize;
        if target_count > limits.max_targets {
            return Err(referential("CLI_SCHEMA target count exceeds limit"));
        }
        reserve::<CliTargetSchemaV2>(budget, target_count)?;
        let mut targets = Vec::with_capacity(target_count);
        for _ in 0..target_count {
            let target_name = r.read_str(limits.max_text_bytes)?.to_string();
            let root_command = CliCommandId(r.read_u32()?);
            let cmd_count = r.read_u32()? as usize;
            if cmd_count > limits.max_commands {
                return Err(referential("CLI_SCHEMA command count exceeds limit"));
            }
            reserve::<CliCommandNodeV2>(budget, cmd_count)?;
            let mut commands = Vec::with_capacity(cmd_count);
            for _ in 0..cmd_count {
                let id = CliCommandId(r.read_u32()?);
                let parent = read_opt_u32(&mut r)?.map(CliCommandId);
                let name = r.read_str(limits.max_text_bytes)?.to_string();
                let summary = read_opt_str(&mut r, limits.max_text_bytes)?;
                let version = read_opt_str(&mut r, limits.max_text_bytes)?;
                let aliases = read_aliases(&mut r, limits, legacy, budget)?;
                let long_description = if legacy {
                    Default::default()
                } else {
                    read_opt_str(&mut r, limits.max_text_bytes)?
                };
                let examples = if legacy {
                    Default::default()
                } else {
                    read_str_vec(budget, &mut r, limits.max_aliases, limits.max_text_bytes)?
                };
                let hidden = if legacy { Default::default() } else { read_bool(&mut r)? };
                let deprecation = if legacy {
                    Default::default()
                } else {
                    read_deprecation(&mut r, limits.max_text_bytes)?
                };
                let source_ref = if legacy {
                    Default::default()
                } else {
                    if read_bool(&mut r)? {
                        Some(CliSourceRefV2 {
                            module: r.read_str(limits.max_text_bytes)?.into(),
                            declaration: r.read_str(limits.max_text_bytes)?.into(),
                            member: read_opt_str(&mut r, limits.max_text_bytes)?,
                        })
                    } else {
                        None
                    }
                };

                let opt_count = r.read_u32()? as usize;
                if opt_count > limits.max_options {
                    return Err(referential("CLI_SCHEMA option count exceeds limit"));
                }
                reserve::<CliOptionSpecV2>(budget, opt_count)?;
                let mut options = Vec::with_capacity(opt_count);
                for _ in 0..opt_count {
                    let binding = CliBindingId(r.read_u32()?);
                    let canonical_name = r.read_str(limits.max_text_bytes)?.to_string();
                    let kind = CliOptionKindV1::from_u8(r.read_u8()?)?;
                    let long = read_opt_str(&mut r, limits.max_text_bytes)?;
                    let short = match r.read_u8()? {
                        0 => None,
                        1 => Some(r.read_u8()?),
                        tag => {
                            return Err(CodecError::InvalidTag {
                                type_name: "Option<u8>",
                                tag: u32::from(tag),
                            }
                            .into());
                        }
                    };
                    let value_name = read_opt_str(&mut r, limits.max_text_bytes)?;
                    let value_type = r.read_str(limits.max_text_bytes)?.to_string();
                    let required = read_bool(&mut r)?;
                    let hidden = read_bool(&mut r)?;
                    let default_display = read_opt_str(&mut r, limits.max_text_bytes)?;
                    let env_var = read_opt_str(&mut r, limits.max_text_bytes)?;
                    let help = read_opt_str(&mut r, limits.max_text_bytes)?;
                    let opt_aliases = read_aliases(&mut r, limits, legacy, budget)?;
                    let section = if legacy {
                        Default::default()
                    } else {
                        read_opt_str(&mut r, limits.max_text_bytes)?
                    };
                    let env_delimiter = if legacy {
                        Default::default()
                    } else {
                        read_opt_str(&mut r, limits.max_text_bytes)?
                    };
                    let possible_values = if legacy {
                        Default::default()
                    } else {
                        read_str_vec(budget, &mut r, limits.max_aliases, limits.max_text_bytes)?
                    };
                    let value_hint = if legacy { Default::default() } else { CliValueHintV2::from_u8(r.read_u8()?)? };
                    let deprecation = if legacy {
                        Default::default()
                    } else {
                        read_deprecation(&mut r, limits.max_text_bytes)?
                    };
                    let global = if legacy { Default::default() } else { read_bool(&mut r)? };

                    options.push(CliOptionSpecV2 {
                        section,
                        env_delimiter,
                        possible_values,
                        value_hint,
                        deprecation,
                        global,
                        binding,
                        canonical_name,
                        kind,
                        long,
                        short,
                        value_name,
                        value_type,
                        required,
                        hidden,
                        default_display,
                        env_var,
                        help,
                        aliases: opt_aliases,
                    });
                }
                let pos_count = r.read_u32()? as usize;
                if pos_count > limits.max_positionals {
                    return Err(referential("CLI_SCHEMA positional count exceeds limit"));
                }
                reserve::<CliPositionalSpecV2>(budget, pos_count)?;
                let mut positionals = Vec::with_capacity(pos_count);
                for _ in 0..pos_count {
                    let binding = CliBindingId(r.read_u32()?);
                    let canonical_name = r.read_str(limits.max_text_bytes)?.to_string();
                    let value_name = r.read_str(limits.max_text_bytes)?.to_string();
                    let value_type = r.read_str(limits.max_text_bytes)?.to_string();
                    let required = read_bool(&mut r)?;
                    let rest = read_bool(&mut r)?;
                    let hidden = read_bool(&mut r)?;
                    let help = read_opt_str(&mut r, limits.max_text_bytes)?;
                    let default_display = if legacy {
                        Default::default()
                    } else {
                        read_opt_str(&mut r, limits.max_text_bytes)?
                    };
                    let possible_values = if legacy {
                        Default::default()
                    } else {
                        read_str_vec(budget, &mut r, limits.max_aliases, limits.max_text_bytes)?
                    };
                    let value_hint = if legacy { Default::default() } else { CliValueHintV2::from_u8(r.read_u8()?)? };
                    let deprecation = if legacy {
                        Default::default()
                    } else {
                        read_deprecation(&mut r, limits.max_text_bytes)?
                    };

                    positionals.push(CliPositionalSpecV2 {
                        default_display,
                        possible_values,
                        value_hint,
                        deprecation,
                        binding,
                        canonical_name,
                        value_name,
                        value_type,
                        required,
                        rest,
                        hidden,
                        help,
                    });
                }
                let c_count = r.read_u32()? as usize;
                if c_count > limits.max_constraints {
                    return Err(referential("CLI_SCHEMA constraint count exceeds limit"));
                }
                reserve::<CliConstraintV2>(budget, c_count)?;
                let mut constraints = Vec::with_capacity(c_count);
                for _ in 0..c_count {
                    let tag = r.read_u8()?;
                    let kind = if legacy && tag == 2 {
                        CliConstraintKindV2::ExactlyOne
                    } else {
                        CliConstraintKindV2::from_u8(tag)?
                    };
                    let b_count = r.read_u32()? as usize;
                    if b_count > limits.max_binding_refs {
                        return Err(referential("CLI_SCHEMA binding references exceed limit"));
                    }
                    reserve::<CliBindingId>(budget, b_count)?;
                    let mut c_bindings = Vec::with_capacity(b_count);
                    for _ in 0..b_count {
                        c_bindings.push(CliBindingId(r.read_u32()?));
                    }
                    constraints.push(CliConstraintV2 { kind, bindings: c_bindings });
                }
                commands.push(CliCommandNodeV2 {
                    long_description,
                    examples,
                    hidden,
                    deprecation,
                    source_ref,
                    id,
                    parent,
                    name,
                    summary,
                    version,
                    aliases,
                    options,
                    positionals,
                    constraints,
                });
            }
            targets.push(CliTargetSchemaV2 {
                target_name,
                root_command,
                commands,
            });
        }
        if r.remaining() != 0 {
            return Err(referential(format!("CLI_SCHEMA trailing bytes: {}", r.remaining())));
        }
        let section = Self { targets };
        section.validate(limits, budget)?;
        Ok(section)
    }
}

fn write_deprecation(w: &mut BinaryWriter, d: Option<&CliDeprecationV2>) {
    w.write_u8(d.is_some() as u8);
    if let Some(d) = d {
        w.write_str(&d.message);
        write_opt_str(w, d.replacement.as_deref());
    }
}
fn read_deprecation(r: &mut BinaryReader<'_>, max: usize) -> Result<Option<CliDeprecationV2>, ArtifactError> {
    if !read_bool(r)? {
        return Ok(None);
    }
    Ok(Some(CliDeprecationV2 {
        message: r.read_str(max)?.into(),
        replacement: read_opt_str(r, max)?,
    }))
}
fn write_aliases(w: &mut BinaryWriter, aliases: &[CliAliasV2]) {
    w.write_u32(aliases.len() as u32);
    for a in aliases {
        w.write_str(&a.spelling);
        w.write_u8(a.hidden as u8);
        write_deprecation(w, a.deprecation.as_ref());
    }
}
fn read_aliases(r: &mut BinaryReader<'_>, limits: &CliSchemaLimitsV1, legacy: bool, budget: &mut AllocationBudget) -> Result<Vec<CliAliasV2>, ArtifactError> {
    let n = r.read_u32()? as usize;
    if n > limits.max_aliases {
        return Err(referential("CLI_SCHEMA too many aliases"));
    }
    reserve::<CliAliasV2>(budget, n)?;
    let mut aliases = Vec::with_capacity(n);
    for _ in 0..n {
        aliases.push(CliAliasV2 {
            spelling: r.read_str(limits.max_text_bytes)?.into(),
            hidden: !legacy && read_bool(r)?,
            deprecation: if legacy { None } else { read_deprecation(r, limits.max_text_bytes)? },
        });
    }
    Ok(aliases)
}
fn reserve<T>(budget: &mut AllocationBudget, n: usize) -> Result<(), ArtifactError> {
    budget.reserve_array::<T>(n).map_err(|_| referential("CLI_SCHEMA exceeded allocation budget"))
}
fn write_opt_u32(w: &mut BinaryWriter, v: Option<u32>) {
    match v {
        Some(n) => {
            w.write_u8(1);
            w.write_u32(n);
        }
        None => w.write_u8(0),
    }
}

fn read_opt_u32(r: &mut BinaryReader<'_>) -> Result<Option<u32>, ArtifactError> {
    match r.read_u8()? {
        0 => Ok(None),
        1 => Ok(Some(r.read_u32()?)),
        tag => Err(CodecError::InvalidTag {
            type_name: "Option<u32>",
            tag: u32::from(tag),
        }
        .into()),
    }
}

fn write_opt_str(w: &mut BinaryWriter, s: Option<&str>) {
    match s {
        Some(v) => {
            w.write_u8(1);
            w.write_str(v);
        }
        None => w.write_u8(0),
    }
}

fn read_opt_str(r: &mut BinaryReader<'_>, max_len: usize) -> Result<Option<String>, ArtifactError> {
    match r.read_u8()? {
        0 => Ok(None),
        1 => Ok(Some(r.read_str(max_len)?.to_string())),
        tag => Err(CodecError::InvalidTag {
            type_name: "Option<String>",
            tag: u32::from(tag),
        }
        .into()),
    }
}

fn write_str_vec(w: &mut BinaryWriter, items: &[String]) {
    w.write_u32(items.len() as u32);
    for item in items {
        w.write_str(item);
    }
}

fn read_str_vec(budget: &mut AllocationBudget, r: &mut BinaryReader<'_>, max: usize, max_len: usize) -> Result<Vec<String>, ArtifactError> {
    let count = r.read_u32()? as usize;
    if count > max {
        return Err(referential("CLI_SCHEMA string list exceeds limit"));
    }
    reserve::<String>(budget, count)?;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(r.read_str(max_len)?.to_string());
    }
    Ok(out)
}

fn read_bool(r: &mut BinaryReader<'_>) -> Result<bool, ArtifactError> {
    match r.read_u8()? {
        0 => Ok(false),
        1 => Ok(true),
        tag => Err(CodecError::InvalidTag {
            type_name: "bool",
            tag: u32::from(tag),
        }
        .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_section() -> CliSchemaSectionV2 {
        CliSchemaSectionV2 {
            targets: vec![CliTargetSchemaV2 {
                target_name: "server".to_string(),
                root_command: CliCommandId(0),
                commands: vec![
                    CliCommandNodeV2 {
                        long_description: Default::default(),
                        examples: Default::default(),
                        hidden: Default::default(),
                        deprecation: Default::default(),
                        source_ref: Default::default(),
                        id: CliCommandId(0),
                        parent: None,
                        name: "server".to_string(),
                        summary: Some("Run HTTP server".to_string()),
                        version: Some("1.0.0".to_string()),
                        aliases: vec![],
                        options: vec![CliOptionSpecV2 {
                            section: Default::default(),
                            env_delimiter: Default::default(),
                            possible_values: Default::default(),
                            value_hint: Default::default(),
                            deprecation: Default::default(),
                            global: Default::default(),
                            binding: CliBindingId(0),
                            canonical_name: "port".to_string(),
                            kind: CliOptionKindV1::Single,
                            long: Some("port".to_string()),
                            short: Some(b'p'),
                            value_name: Some("PORT".to_string()),
                            value_type: "Int".to_string(),
                            required: false,
                            hidden: false,
                            default_display: Some("8080".to_string()),
                            env_var: Some("SERVER_PORT".to_string()),
                            help: Some("Listen port".to_string()),
                            aliases: vec![],
                        }],
                        positionals: vec![CliPositionalSpecV2 {
                            default_display: Default::default(),
                            possible_values: Default::default(),
                            value_hint: Default::default(),
                            deprecation: Default::default(),
                            binding: CliBindingId(1),
                            canonical_name: "root".to_string(),
                            value_name: "DIR".to_string(),
                            value_type: "String".to_string(),
                            required: true,
                            rest: false,
                            hidden: false,
                            help: Some("Root directory".to_string()),
                        }],
                        constraints: vec![CliConstraintV2 {
                            kind: CliConstraintKindV2::Requires,
                            bindings: vec![CliBindingId(0), CliBindingId(1)],
                        }],
                    },
                    CliCommandNodeV2 {
                        long_description: Default::default(),
                        examples: Default::default(),
                        hidden: Default::default(),
                        deprecation: Default::default(),
                        source_ref: Default::default(),
                        id: CliCommandId(1),
                        parent: Some(CliCommandId(0)),
                        name: "check".to_string(),
                        summary: Some("Validate config".to_string()),
                        version: None,
                        aliases: vec![CliAliasV2 {
                            spelling: "c".into(),
                            hidden: false,
                            deprecation: None,
                        }],
                        options: vec![],
                        positionals: vec![],
                        constraints: vec![],
                    },
                ],
            }],
        }
    }

    #[test]
    fn roundtrip_and_determinism() {
        let section = sample_section();
        let limits = CliSchemaLimitsV1::default();
        let bytes1 = section.encode(&limits).expect("encode 1");
        let bytes2 = section.encode(&limits).expect("encode 2");
        assert_eq!(bytes1, bytes2, "encoding must be deterministic");
        let mut budget = AllocationBudget::new(1024 * 1024);
        let decoded = CliSchemaSectionV2::decode(&bytes1, &limits, &mut budget).expect("decode");
        assert_eq!(decoded, section);
    }

    #[test]
    fn rejects_malformed_binding_ref_and_duplicate_long() {
        let limits = CliSchemaLimitsV1::default();
        let mut bad_ref = sample_section();
        bad_ref.targets[0].commands[0].constraints[0].bindings.push(CliBindingId(99));
        assert!(bad_ref.encode(&limits).is_err());

        let mut dup_long = sample_section();
        let mut opt2 = dup_long.targets[0].commands[0].options[0].clone();
        opt2.binding = CliBindingId(2);
        opt2.short = Some(b'q');
        dup_long.targets[0].commands[0].options.push(opt2);
        assert!(dup_long.encode(&limits).is_err());
    }

    #[test]
    fn rejects_depth_text_budget_and_unsupported_version() {
        let limits = CliSchemaLimitsV1 {
            max_depth: 0,
            ..CliSchemaLimitsV1::default()
        };
        assert!(sample_section().encode(&limits).is_err());

        let small_text = CliSchemaLimitsV1 {
            max_text_bytes: 4,
            ..CliSchemaLimitsV1::default()
        };
        assert!(sample_section().encode(&small_text).is_err());

        let mut bytes = sample_section().encode(&CliSchemaLimitsV1::default()).unwrap();
        bytes[0] = 99; // corrupt schema version
        let mut budget = AllocationBudget::new(1024 * 1024);
        assert!(CliSchemaSectionV2::decode(&bytes, &CliSchemaLimitsV1::default(), &mut budget).is_err());
    }

    #[test]
    fn upgrade_legacy_alias_and_requires_one_of() {
        let mut w = BinaryWriter::new();
        w.write_u32(1);
        w.write_u32(1);
        w.write_str("app");
        w.write_u32(0);
        w.write_u32(1);
        w.write_u32(0);
        w.write_u8(0);
        w.write_str("app");
        w.write_u8(0);
        w.write_u8(0);
        w.write_u32(1);
        w.write_str("legacy");
        w.write_u32(0);
        w.write_u32(2);
        for (i, name) in ["left", "right"].iter().enumerate() {
            w.write_u32(i as u32);
            w.write_str(name);
            w.write_str(name);
            w.write_str("String");
            w.write_bytes(&[0, 0, 0, 0]);
        }
        w.write_u32(1);
        w.write_u8(2);
        w.write_u32(2);
        w.write_u32(0);
        w.write_u32(1);
        let limits = CliSchemaLimitsV1::default();
        let mut budget = AllocationBudget::new(65536);
        let upgraded = CliSchemaSectionV2::decode(&w.into_vec(), &limits, &mut budget).unwrap();
        let cmd = &upgraded.targets[0].commands[0];
        assert_eq!(cmd.constraints[0].kind, CliConstraintKindV2::ExactlyOne);
        assert_eq!(cmd.aliases[0].spelling, "legacy");
        assert!(!cmd.aliases[0].hidden);
        let wire = upgraded.encode(&limits).unwrap();
        assert_eq!(&wire[..4], &2u32.to_le_bytes());
        assert_eq!(CliSchemaSectionV2::decode(&wire, &limits, &mut budget).unwrap(), upgraded);
    }

    #[test]
    fn metadata_roundtrip_and_rejection() {
        let limits = CliSchemaLimitsV1::default();
        let mut section = sample_section();
        let cmd = &mut section.targets[0].commands[0];
        cmd.examples.push("server -p 1234".into());
        cmd.long_description = Some("Start server".into());
        cmd.source_ref = Some(CliSourceRefV2 {
            module: "main".into(),
            declaration: "Options".into(),
            member: None,
        });
        cmd.positionals[0].value_hint = CliValueHintV2::Dir;
        let opt = &mut cmd.options[0];
        opt.global = true;
        opt.section = Some("Networking".into());
        opt.kind = CliOptionKindV1::Repeated;
        opt.env_delimiter = Some(",".into());
        opt.possible_values = vec!["80".into(), "443".into()];
        opt.aliases.push(CliAliasV2 {
            spelling: "listen".into(),
            hidden: true,
            deprecation: Some(CliDeprecationV2 {
                message: "old".into(),
                replacement: Some("port".into()),
            }),
        });
        let wire = section.encode(&limits).unwrap();
        assert_eq!(CliSchemaSectionV2::decode(&wire, &limits, &mut AllocationBudget::new(65536)).unwrap(), section);
        assert!(CliSchemaSectionV2::decode(&wire, &limits, &mut AllocationBudget::new(wire.len())).is_err());
        assert!(CliSchemaSectionV2::decode(&wire[..wire.len() - 1], &limits, &mut AllocationBudget::new(65536)).is_err());
        section.targets[0].commands[0].options[0].env_delimiter = Some(String::new());
        assert!(section.encode(&limits).is_err());
    }
}
