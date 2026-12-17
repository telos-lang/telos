use super::{Compiler, CompilerError, checked_product_count, checked_send_arity};
use crate::bytecode::Bytecode;
use crate::modules::semantic_lowering::StaticConstantRuntimeDescriptor;
use crate::value::{Value, normalize_bigint};
use telos_common::range::SourceRange;
use telos_semantic::field_key::FieldKey;
use telos_semantic::materialization::{MaterializationDescriptor, SequenceMaterializationKind};
use telos_semantic::static_value::StaticInt;

impl Compiler<'_> {
    /// Emits only construction instructions for a closed payload. In particular
    /// this never sends to the attribute initializer or evaluates its arguments.
    pub(super) fn emit_attribute_configuration(&mut self, descriptor: &StaticConstantRuntimeDescriptor, range: SourceRange) -> Result<(), CompilerError> {
        use StaticConstantRuntimeDescriptor as D;

        let instruction = match descriptor {
            D::Materialized(MaterializationDescriptor::NullaryVariant(variant)) => {
                let index = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_variant_target(variant, range)?;
                Bytecode::LoadVariantSingleton(index)
            }
            D::Materialized(descriptor) => {
                let depth = self.vm.temp_root_depth();
                let result = self
                    .vm
                    .materialize_descriptor(descriptor, &"attribute configuration")
                    .map_err(|error| CompilerError::Message(format!("unable to materialize attribute configuration: {error}")))
                    .and_then(|value| self.add_constant(value, range));
                self.vm.truncate_temp_roots(depth);
                Bytecode::Constant(result?)
            }
            D::Data { construction, components } => {
                for component in components.iter() {
                    self.emit_attribute_configuration(component, range)?;
                }
                let constructor = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_data_construction(construction.clone(), range)?;
                Bytecode::ConstructData {
                    constructor,
                    arity: checked_send_arity("attribute configuration data", components.len(), range)?,
                }
            }
            D::Variant { variant, payload } => {
                for field in payload.iter() {
                    self.emit_attribute_configuration(field, range)?;
                }
                let variant = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_variant_target(variant, range)?;
                Bytecode::ConstructVariant {
                    variant,
                    arity: checked_send_arity("attribute configuration variant", payload.len(), range)?,
                }
            }
            D::Sequence { kind, elements } => {
                for element in elements.iter() {
                    self.emit_attribute_configuration(element, range)?;
                }
                let count = checked_product_count("attribute configuration sequence", elements.len(), range)?;
                match kind {
                    SequenceMaterializationKind::Vector => Bytecode::BuildVector(count),
                    SequenceMaterializationKind::FrozenArray => Bytecode::BuildFrozenArray(count),
                }
            }
            D::Tuple(elements) => {
                for element in elements.iter() {
                    self.emit_attribute_configuration(element, range)?;
                }
                Bytecode::BuildTuple {
                    positional: checked_product_count("attribute configuration tuple", elements.len(), range)?,
                    labeled: 0,
                }
            }
            D::Record(fields) => {
                for (key, value) in fields.iter() {
                    let key = match key {
                        FieldKey::Symbol(key) => Value::symbol(self.vm.interner.intern(key)),
                        FieldKey::String(key) => self.vm.alloc_string_value(key.to_string()),
                        FieldKey::Int(StaticInt::Small(key)) => Value::int(*key),
                        FieldKey::Int(StaticInt::Large(key)) => normalize_bigint(key.as_ref().clone(), &mut self.vm.heap),
                        FieldKey::Bool(key) => Value::bool(*key),
                    };
                    let key = self.add_constant(key, range)?;
                    self.emit(Bytecode::Constant(key), range);
                    self.emit_attribute_configuration(value, range)?;
                }
                Bytecode::BuildRecord {
                    fields: checked_product_count("attribute configuration record", fields.len(), range)?,
                }
            }
            D::LabeledTuple { positionals, labeled } => {
                for value in positionals.iter() {
                    self.emit_attribute_configuration(value, range)?;
                }
                for (label, value) in labeled.iter() {
                    let label = self.vm.interner.intern(label);
                    let label = self.add_constant(Value::symbol(label), range)?;
                    self.emit(Bytecode::Constant(label), range);
                    self.emit_attribute_configuration(value, range)?;
                }
                Bytecode::BuildTuple {
                    positional: checked_product_count("attribute configuration Tuple positionals", positionals.len(), range)?,
                    labeled: checked_product_count("attribute configuration Tuple labels", labeled.len(), range)?,
                }
            }
            D::Pack { positionals, labeled } => {
                for value in positionals.iter() {
                    self.emit_attribute_configuration(value, range)?;
                }
                for (label, value) in labeled.iter() {
                    let label = self.vm.interner.intern(label);
                    let label = self.add_constant(Value::symbol(label), range)?;
                    self.emit(Bytecode::Constant(label), range);
                    self.emit_attribute_configuration(value, range)?;
                }
                Bytecode::BuildPack {
                    positional: checked_product_count("attribute configuration Pack positionals", positionals.len(), range)?,
                    labeled: checked_product_count("attribute configuration Pack labels", labeled.len(), range)?,
                }
            }
            D::BoundFamily { .. } => {
                return Err(CompilerError::Message(
                    "identity-bearing Family is not an attribute configuration descriptor".into(),
                ));
            }
            D::LayoutSlot {
                application,
                key,
                dynamic_type,
            } => {
                let value = self
                    .vm
                    .materialize_attribute_layout_slot(application, key, *dynamic_type)
                    .map_err(|error| CompilerError::Message(format!("unable to materialize layout slot: {error}")))?;
                let index = self.add_constant(value, range)?;
                Bytecode::Constant(index)
            }
            D::TypeValue { recipe, certify_test } => {
                let value = self
                    .vm
                    .materialize_type_value_descriptor(*recipe, *certify_test)
                    .map_err(|error| CompilerError::Message(format!("unable to materialize static type value: {error}")))?;
                let index = self.add_constant(value, range)?;
                Bytecode::Constant(index)
            }
        };
        self.emit(instruction, range);
        Ok(())
    }
}
