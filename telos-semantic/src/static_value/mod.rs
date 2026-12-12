//! Snapshot-safe semantic values used by compile-time evaluation.

pub(crate) mod artifact;
pub mod membership;
pub(crate) mod store;
pub(crate) mod testability;
pub use testability::{RUNTIME_TEST_MAX_DEPTH, RUNTIME_TEST_MAX_STEPS, runtime_test_nominal_is_admitted};

pub use artifact::{
    BudgetedDeclarationResolver, BudgetedVariantResolver, EmptyStaticValueContractLookup, StaticExportContext, StaticRelocation, StaticValueContractLookup,
    import_static_value_graph, import_static_value_graph_into_store_with_allocation_budget,
    import_static_value_graph_into_store_with_allocation_budget_and_contract_lookup, import_static_value_graph_with_allocation_budget,
    import_static_value_graph_with_allocation_budget_and_contract_lookup,
};
pub use store::{
    StaticBoundFamily, StaticDataValue, StaticDataValueId, StaticFloat, StaticInt, StaticPackBacking, StaticPackBackingId, StaticPackData, StaticPackId,
    StaticRecordField, StaticRecordId, StaticSequenceData, StaticSequenceFamily, StaticSequenceId, StaticStringId, StaticSymbolId, StaticTupleData, StaticTupleId,
    StaticValueData, StaticValueId, StaticValueRef, StaticValueStore, StaticValueStoreError, StaticValueStoreId, StaticVariantValue, StaticVariantValueId,
    static_float_eq, static_float_hash,
};
