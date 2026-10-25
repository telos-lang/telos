//! Runtime type reflection and capability-scoped metadata queries.
//!
//! Exposes runtime type reflection and capability queries:
//! - Kind descriptors ([`KindDescriptor`], [`AtomicKind`], [`FunctionKind`], [`Type`])
//! - Type descriptors ([`TypeDescriptor`], [`AppliedType`], [`UnionType`], [`TupleType`], [`RecordType`])
//! - Type parameters and generic signatures ([`TypeParameter`], [`GenericSignature`])
//! - Typing contexts and relation results ([`TypingContext`], [`TypingResult`], [`TypeRelationResult`])

expose .kind
expose .type_descriptor
expose .type_parameter
expose .generic_signature
expose .signature
expose .type_use
expose .result
expose .evidence
expose .context
