//! Deterministic portable serialization for [`DeprecationTable`].
//!
//! Uses a versioned binary envelope (`TDEP\x01`) keyed by canonical semantic
//! identities so `@deprecated` metadata survives `.telosc` export/import
//! round-trips without depending on source re-parsing.

use crate::deprecation::{DeprecationInfo, DeprecationTable};
use crate::identity::{
    CallableId, CallableLocalId, CallableOwnerId, DataComponentId, DeclarationId, DispatchSide, FieldId, ImplId, ImplLocalId, ModuleId, VariantId,
};
use std::io;
use telos_common::selector::Selector;
use telos_modules::{ModuleComponent, ModulePath, ProjectIdentity, ResolvedProjectId};

const MAGIC: &[u8; 5] = b"TDEP\x01";

/// Returns a copy of `table` containing only portable (non-Synthetic) entries.
pub fn portable_deprecation_table(table: &DeprecationTable) -> DeprecationTable {
    let is_portable_module = |m: &ModuleId| !matches!(m.project, ProjectIdentity::Synthetic(_));
    let mut out = DeprecationTable::default();
    for (id, info) in &table.declarations {
        if is_portable_module(&id.module) {
            out.declarations.insert(id.clone(), info.clone());
        }
    }
    for (id, info) in &table.callables {
        let portable = match &id.owner {
            CallableOwnerId::Declaration(d) => is_portable_module(&d.module),
            CallableOwnerId::Variant(v) => is_portable_module(&v.owner.module),
            CallableOwnerId::Conformance(i) => is_portable_module(&i.module),
        };
        if portable {
            out.callables.insert(id.clone(), info.clone());
        }
    }
    for (id, info) in &table.fields {
        if is_portable_module(&id.owner.module) {
            out.fields.insert(id.clone(), info.clone());
        }
    }
    for (id, info) in &table.data_components {
        if is_portable_module(&id.owner.module) {
            out.data_components.insert(id.clone(), info.clone());
        }
    }
    out
}

/// Encodes `table` into a canonical deterministic byte buffer.
pub fn encode_deprecation_table(table: &DeprecationTable) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);

    write_u32(&mut out, table.declarations.len() as u32);
    for (id, info) in &table.declarations {
        write_decl_id(&mut out, id);
        write_info(&mut out, info);
    }

    write_u32(&mut out, table.callables.len() as u32);
    for (id, info) in &table.callables {
        write_callable_id(&mut out, id);
        write_info(&mut out, info);
    }

    write_u32(&mut out, table.fields.len() as u32);
    for (id, info) in &table.fields {
        write_decl_id(&mut out, &id.owner);
        write_str(&mut out, &id.name);
        write_side(&mut out, id.side);
        write_info(&mut out, info);
    }

    write_u32(&mut out, table.data_components.len() as u32);
    for (id, info) in &table.data_components {
        write_decl_id(&mut out, &id.owner);
        write_u32(&mut out, id.index);
        write_info(&mut out, info);
    }

    out
}

/// Decodes a [`DeprecationTable`] from bytes produced by [`encode_deprecation_table`].
pub fn decode_deprecation_table(bytes: &[u8]) -> Result<DeprecationTable, String> {
    if bytes.len() < MAGIC.len() || &bytes[..MAGIC.len()] != MAGIC {
        return Err("invalid DeprecationTable magic or version".to_string());
    }
    let mut r = Reader::new(&bytes[MAGIC.len()..]);
    let mut table = DeprecationTable::default();

    let decl_count = r.read_u32()? as usize;
    for _ in 0..decl_count {
        let id = read_decl_id(&mut r)?;
        let info = read_info(&mut r)?;
        table.declarations.insert(id, info);
    }

    let callable_count = r.read_u32()? as usize;
    for _ in 0..callable_count {
        let id = read_callable_id(&mut r)?;
        let info = read_info(&mut r)?;
        table.callables.insert(id, info);
    }

    let field_count = r.read_u32()? as usize;
    for _ in 0..field_count {
        let owner = read_decl_id(&mut r)?;
        let name = r.read_string()?;
        let side = read_side(&mut r)?;
        let info = read_info(&mut r)?;
        table.fields.insert(FieldId::new(owner, name, side), info);
    }

    let comp_count = r.read_u32()? as usize;
    for _ in 0..comp_count {
        let owner = read_decl_id(&mut r)?;
        let index = r.read_u32()?;
        let info = read_info(&mut r)?;
        table.data_components.insert(DataComponentId::new(owner, index), info);
    }

    if !r.is_eof() {
        return Err(format!("trailing bytes in DeprecationTable: {} remaining", r.remaining()));
    }
    Ok(table)
}

fn write_side(out: &mut Vec<u8>, side: DispatchSide) {
    out.push(match side {
        DispatchSide::Instance => 0,
        DispatchSide::Class => 1,
    });
}

fn read_side(r: &mut Reader<'_>) -> Result<DispatchSide, String> {
    match r.read_u8()? {
        0 => Ok(DispatchSide::Instance),
        1 => Ok(DispatchSide::Class),
        other => Err(format!("invalid dispatch side tag {other} in DeprecationTable")),
    }
}

fn write_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    write_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

fn write_opt_str(out: &mut Vec<u8>, s: Option<&str>) {
    match s {
        None => out.push(0),
        Some(text) => {
            out.push(1);
            write_str(out, text);
        }
    }
}

fn write_module_id(out: &mut Vec<u8>, id: &ModuleId) {
    match &id.project {
        ProjectIdentity::Universe => out.push(0),
        ProjectIdentity::Resolved(resolved) => {
            out.push(1);
            write_u32(out, resolved.raw());
        }
        ProjectIdentity::Synthetic(_) => {
            out.push(2);
        }
    }
    let components = id.path.components();
    write_u32(out, components.len() as u32);
    for comp in components {
        write_str(out, comp.as_str());
    }
}

fn write_decl_id(out: &mut Vec<u8>, id: &DeclarationId) {
    write_module_id(out, &id.module);
    write_str(out, &id.name);
}

fn write_callable_id(out: &mut Vec<u8>, id: &CallableId) {
    match &id.owner {
        CallableOwnerId::Declaration(decl) => {
            out.push(0);
            write_decl_id(out, decl);
        }
        CallableOwnerId::Variant(variant) => {
            out.push(1);
            write_decl_id(out, &variant.owner);
            write_str(out, &variant.selector.encode());
        }
        CallableOwnerId::Conformance(impl_id) => {
            out.push(2);
            write_module_id(out, &impl_id.module);
            write_u32(out, impl_id.local.0);
        }
    }
    write_str(out, &id.selector.encode());
    write_side(out, id.side);
    write_u32(out, id.local.0);
}

fn write_info(out: &mut Vec<u8>, info: &DeprecationInfo) {
    write_opt_str(out, info.message.as_deref());
    write_opt_str(out, info.replacement.as_deref());
}

fn read_module_id(r: &mut Reader<'_>) -> Result<ModuleId, String> {
    let project = match r.read_u8()? {
        0 => ProjectIdentity::Universe,
        1 => ProjectIdentity::Resolved(ResolvedProjectId::from_raw(r.read_u32()?)),
        other => return Err(format!("non-portable or invalid ProjectIdentity tag {other}")),
    };
    let count = r.read_u32()? as usize;
    let mut comps = Vec::with_capacity(count);
    for _ in 0..count {
        let s = r.read_string()?;
        comps.push(ModuleComponent::from_identifier(&s).map_err(|e| format!("invalid module component: {e:?}"))?);
    }
    let path = ModulePath::from_components(comps);
    match project {
        ProjectIdentity::Universe => Ok(ModuleId::universe(path)),
        ProjectIdentity::Resolved(resolved) => Ok(ModuleId::resolved(resolved, path)),
        ProjectIdentity::Synthetic(_) => Err("non-portable Synthetic project in DeprecationTable".to_string()),
    }
}

fn read_decl_id(r: &mut Reader<'_>) -> Result<DeclarationId, String> {
    let module = read_module_id(r)?;
    let name = r.read_string()?;
    Ok(DeclarationId::new(module, name.into()))
}

fn read_callable_id(r: &mut Reader<'_>) -> Result<CallableId, String> {
    let owner = match r.read_u8()? {
        0 => CallableOwnerId::Declaration(read_decl_id(r)?),
        1 => {
            let owner_decl = read_decl_id(r)?;
            let var_sel = Selector::decode(&r.read_string()?);
            CallableOwnerId::Variant(VariantId::new(owner_decl, var_sel))
        }
        2 => {
            let module = read_module_id(r)?;
            let local = ImplLocalId(r.read_u32()?);
            CallableOwnerId::Conformance(ImplId::new(module, local))
        }
        other => return Err(format!("unsupported callable owner tag {other} in DeprecationTable")),
    };
    let sel_str = r.read_string()?;
    let selector = Selector::decode(&sel_str);
    let side = read_side(r)?;
    let local = CallableLocalId(r.read_u32()?);
    Ok(CallableId { owner, selector, side, local })
}

fn read_info(r: &mut Reader<'_>) -> Result<DeprecationInfo, String> {
    let message = r.read_opt_string()?;
    let replacement = r.read_opt_string()?;
    Ok(DeprecationInfo::new(message, replacement))
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos == self.bytes.len()
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    fn read_u8(&mut self) -> Result<u8, String> {
        let b = *self
            .bytes
            .get(self.pos)
            .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof).to_string())?;
        self.pos += 1;
        Ok(b)
    }

    fn read_u32(&mut self) -> Result<u32, String> {
        let end = self.pos.checked_add(4).ok_or_else(|| "length overflow".to_string())?;
        let slice = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof).to_string())?;
        self.pos = end;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    fn read_string(&mut self) -> Result<String, String> {
        let len = self.read_u32()? as usize;
        let end = self.pos.checked_add(len).ok_or_else(|| "string overflow".to_string())?;
        let slice = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof).to_string())?;
        self.pos = end;
        std::str::from_utf8(slice).map(str::to_string).map_err(|e| e.to_string())
    }

    fn read_opt_string(&mut self) -> Result<Option<String>, String> {
        match self.read_u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.read_string()?)),
            other => Err(format!("invalid optional tag {other}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_module() -> ModuleId {
        crate::core_surface::universe_module(&["any"])
    }

    #[test]
    fn round_trips_all_deprecation_table_maps() {
        let module = test_module();
        let decl = DeclarationId::new(module, "Any".into());
        let sel = Selector::getter("toString").expect("valid selector");
        let callable = CallableId::new(decl.clone(), sel, DispatchSide::Instance);
        let field = FieldId::new(decl.clone(), "legacy", DispatchSide::Instance);
        let comp = DataComponentId::new(decl.clone(), 0);

        let mut table = DeprecationTable::default();
        let var_callable = CallableId {
            owner: CallableOwnerId::Variant(VariantId::new(decl.clone(), Selector::getter("Some").expect("valid variant"))),
            selector: Selector::getter("tag").expect("valid selector"),
            side: DispatchSide::Instance,
            local: CallableLocalId::PRIMARY,
        };
        let conf_callable = CallableId {
            owner: CallableOwnerId::Conformance(ImplId::new(decl.module.clone(), ImplLocalId(7))),
            selector: Selector::method("format", vec![telos_common::selector::SelectorSlot::Positional]).expect("valid selector"),
            side: DispatchSide::Instance,
            local: CallableLocalId(3),
        };
        table.declarations.insert(decl, DeprecationInfo::new(Some("old type"), Some("NewType")));
        table
            .callables
            .insert(callable, DeprecationInfo::new(Some("use Display"), Some("Display::toString")));
        table
            .callables
            .insert(var_callable, DeprecationInfo::new(Some("old variant method"), None::<&str>));
        table
            .callables
            .insert(conf_callable, DeprecationInfo::new(Some("old impl method"), Some("Debug::debugFormat")));
        table.fields.insert(field, DeprecationInfo::new(Some("old field"), None::<&str>));
        table.data_components.insert(comp, DeprecationInfo::default());

        let bytes = encode_deprecation_table(&table);
        let decoded = decode_deprecation_table(&bytes).expect("decode ok");
        assert_eq!(decoded, table);
    }

    #[test]
    fn rejects_corrupted_deprecation_bytes() {
        assert!(decode_deprecation_table(b"BAD!").is_err());
        let mut bytes = encode_deprecation_table(&DeprecationTable::default());
        bytes.push(0xFF);
        assert!(decode_deprecation_table(&bytes).is_err());
    }
}
