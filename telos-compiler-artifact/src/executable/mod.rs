//! Portable executable recipes, independent of live VM state.
//!
//! Instruction decoding is the first implemented boundary. Complete image
//! validation and VM materialization are separate prerequisites to execution.

pub mod compatibility;
pub mod constant;
pub mod image;
pub mod instruction;
pub mod module;
pub mod prototype;
pub mod semantic;
pub mod staging;
pub mod wrapper;

/// Legacy closed executable image schema. New readers continue to decode it.
pub const EXECUTABLE_SCHEMA_V1: u32 = 1;
/// Executable image schema that adds portable foreign detached-method references.
pub const EXECUTABLE_SCHEMA_V2: u32 = 2;
/// Executable image schema that adds portable existential recipes and instructions.
pub const EXECUTABLE_SCHEMA_V3: u32 = 3;
/// Executable image schema that adds private bilateral-probe control and bottom intrinsics.
pub const EXECUTABLE_SCHEMA_V4: u32 = 4;
/// Class-recipe schema with explicit `is_base` runtime metadata.
pub const EXECUTABLE_SCHEMA_V5: u32 = 5;
/// Executable image schema 6 with portable bytecode ABI 5, which adds the
/// `LoadCallKeySelector` instruction for typed interception call keys.
pub const EXECUTABLE_SCHEMA_V6: u32 = 6;
/// Executable image schema 7. Prototype rows retain portable typed send-site
/// caller contracts as instruction-to-semantic-construction relocations.
pub const EXECUTABLE_SCHEMA_V7: u32 = 7;
/// Executable image schema 8 with reified membership targets and lexical viewers.
pub const EXECUTABLE_SCHEMA_V8: u32 = 8;
/// Executable image schema 9 with exact value-type retention and portable bytecode ABI 7.
pub const EXECUTABLE_SCHEMA_V9: u32 = 9;
/// Executable image schema 10. Prototype send-site rows carry explicit proven
/// or checked boundary kinds instead of checked caller contracts only.
pub const EXECUTABLE_SCHEMA_V10: u32 = 10;
/// Executable image schema 11. Semantic pools carry portable proxy-creation
/// specs and prototypes persist instruction-indexed proxy-creation sites.
pub const EXECUTABLE_SCHEMA_V11: u32 = 11;
/// Executable image schema 12. Semantic pools carry portable structural-surface
/// type-test specs and prototypes persist instruction-indexed resolved
/// associated-call environments.
pub const EXECUTABLE_SCHEMA_V12: u32 = 12;
/// Executable image schema 13. Semantic pools carry portable variant-construction
/// specs, prototypes persist instruction-indexed variant-construction sites, and
/// trait requirement invocations carry optional method-level call environments
/// for generic trait methods.
pub const EXECUTABLE_SCHEMA_V13: u32 = 13;
/// Executable image schema 14. Send-site rows carry caller receiver surfaces.
pub const EXECUTABLE_SCHEMA_V14: u32 = 14;
/// Executable image schema 15. Proven send sites retain compiler-owned argument
/// and result contracts in addition to the schema-14 caller surface.
pub const EXECUTABLE_SCHEMA_V15: u32 = 15;
/// Proof-directed live Family acquisition inventories.
pub const EXECUTABLE_SCHEMA_V16: u32 = 16;
/// Per-member trait evidence for acquired pattern Families.
pub const EXECUTABLE_SCHEMA_V17: u32 = 17;
/// Exact assumed-evidence Family acquisition.
pub const EXECUTABLE_SCHEMA_V18: u32 = 18;
/// Pattern assumed/abstract/existential Family evidence and exact existential Family acquisition.
pub const EXECUTABLE_SCHEMA_V19: u32 = 19;
/// Receiver-independent live `UnboundFamily` acquisition.
pub const EXECUTABLE_SCHEMA_V20: u32 = 20;
/// Compiler-certified Family restriction evidence attached to exact call sites.
pub const EXECUTABLE_SCHEMA_V21: u32 = 21;
/// Compiler-certified runtime membership carrier operations (`TypeTestRuntime`,
/// `RuntimeTestAsTest`, `RuntimeTestAdmits`, `RuntimeTestNarrow`) and pool rows.
pub const EXECUTABLE_SCHEMA_V22: u32 = 22;
/// Reified applied type-form values use existing exact type recipe rows.
pub const EXECUTABLE_SCHEMA_V23: u32 = 23;
/// Compiler-certified proper-type union operation.
pub const EXECUTABLE_SCHEMA_V24: u32 = 24;
/// Compiler-certified proper-type relation operations.
pub const EXECUTABLE_SCHEMA_V25: u32 = 25;
/// Compiler-certified first-class TypeForm equality and hashing through RuntimeTypeOp.
pub const EXECUTABLE_SCHEMA_V26: u32 = 26;
/// Compiler-certified proper-type intersection construction.
pub const EXECUTABLE_SCHEMA_V27: u32 = 27;
/// Associated family targets retaining exact variant construction recipes.
pub const EXECUTABLE_SCHEMA_V28: u32 = 28;
/// Checked conformance recipes attached to direct variant construction sites.
pub const EXECUTABLE_SCHEMA_V29: u32 = 29;
/// Authenticated case-local trait requirement dispatch.
pub const EXECUTABLE_SCHEMA_V30: u32 = 30;
/// Executable case-trait invocation-site authority and operand provenance anchors.
pub const EXECUTABLE_SCHEMA_V31: u32 = 31;
/// Authenticated immutable case-call result binding initialization anchors.
pub const EXECUTABLE_SCHEMA_V32: u32 = 32;
/// Compiler-certified proxy handler evidence coordinates.
pub const EXECUTABLE_SCHEMA_V33: u32 = 33;
/// Exact source-owned rest modes in callable type recipes.
pub const EXECUTABLE_SCHEMA_V34: u32 = 34;
/// Structural callable value-contract roles.
pub const EXECUTABLE_SCHEMA_V35: u32 = 35;
/// Declared structural rest selector domains (no instruction changes).
pub const EXECUTABLE_SCHEMA_V36: u32 = 36;
/// Proof-directed runtime-intrinsic semantic pool rows and bytecodes.
pub const EXECUTABLE_SCHEMA_V37: u32 = 37;
/// Proof-directed runtime-intrinsic wrapper certificates and `CertifiedWrapper` authority.
pub const EXECUTABLE_SCHEMA_V38: u32 = 38;
/// Ordered open Tuple runtime type recipes with independent remainder lanes.
pub const EXECUTABLE_SCHEMA_V39: u32 = 39;
/// Checked Tuple integer result descriptors attached to exact proven sends.
pub const EXECUTABLE_SCHEMA_V40: u32 = 40;
/// Checked lane-relative Tuple reads.
pub const EXECUTABLE_SCHEMA_V41: u32 = 41;
/// Tuple operands proved across lexical activations, with recipe-owned keys.
pub const EXECUTABLE_SCHEMA_V42: u32 = 42;
/// Operation-tagged checked Tuple descriptors with exact Symbol key constants.
pub const EXECUTABLE_SCHEMA_V43: u32 = 43;
/// Checked Tuple RangeSlice descriptors carrying exact integral Range bound recipe roots.
pub const EXECUTABLE_SCHEMA_V44: u32 = 44;
/// Stable Tuples closure: retires `Pack` opcodes, adds `TryGetTupleLabel` (`160`), `RestWindow` (`161..=165`), `ReflectTuple*` (`166..=167`).
pub const EXECUTABLE_SCHEMA_V45: u32 = 45;
/// Inert actual scalar argument candidates; bytecode ABI unchanged.
pub const EXECUTABLE_SCHEMA_V46: u32 = 46;
/// Checked module-rest pack call environments (same bytecode ABI).
pub const EXECUTABLE_SCHEMA_V47: u32 = 47;
/// Foreign-provider checked pack calls through canonical linked module reads (ABI 21).
pub const EXECUTABLE_SCHEMA_V48: u32 = 48;
/// Serialized console-intrinsic specification pool (`TCIN\x01`, ABI 21).
pub const EXECUTABLE_SCHEMA_V49: u32 = 49;
/// Pattern matching completion: 14 pure pattern opcodes (`171..=184`, ABI 22) and wildcard `SelectorBaseV1::Any` (`tag 3`) / `SelectorKindPatternV1::Any` (`tag 4`).
pub const EXECUTABLE_SCHEMA_V50: u32 = 50;
/// Runtime-checked existential packs for `Dynamic` values (`185`, ABI 23).
pub const EXECUTABLE_SCHEMA_V51: u32 = 51;
/// Packed receiver requirements in generic conformance recipes (ABI 23).
pub const EXECUTABLE_SCHEMA_V52: u32 = 52;
/// Call-site selectors on trait rest invocations (ABI 23).
pub const EXECUTABLE_SCHEMA_V53: u32 = 53;
/// Previous portable instruction set, retained for explicit compatibility checks.
pub const PORTABLE_BYTECODE_ABI_V1: u32 = 1;
/// Portable instruction set including owner-local static-constant reads.
pub const PORTABLE_BYTECODE_ABI_V2: u32 = 2;
/// Portable instruction set including existential pack and dispatch operations.
pub const PORTABLE_BYTECODE_ABI_V3: u32 = 3;
/// Portable instruction set including bottom intrinsics and bilateral probe arm/disarm.
/// `JumpIfUnsupported` is not valid in this instruction set.
pub const PORTABLE_BYTECODE_ABI_V4: u32 = 4;
/// Portable instruction set adding `LoadCallKeySelector` for typed interception
/// call keys. Paired with executable schema 6.
pub const PORTABLE_BYTECODE_ABI_V5: u32 = 5;
/// Portable instruction set adding `TypeTestReified`. Paired with schema 8.
pub const PORTABLE_BYTECODE_ABI_V6: u32 = 6;
/// Portable instruction set adding `RetainRuntimeType`. Paired with schema 9.
pub const PORTABLE_BYTECODE_ABI_V7: u32 = 7;
/// Adds MakeAcquiredFamily.
pub const PORTABLE_BYTECODE_ABI_V8: u32 = 8;
/// Adds MakeAssumedFamily.
pub const PORTABLE_BYTECODE_ABI_V9: u32 = 9;
/// Adds MakeExistentialFamily.
pub const PORTABLE_BYTECODE_ABI_V10: u32 = 10;
/// Adds MakeUnboundFamily.
pub const PORTABLE_BYTECODE_ABI_V11: u32 = 11;
/// Adds TypeTestRuntime, RuntimeTestAsTest, RuntimeTestAdmits, RuntimeTestNarrow.
pub const PORTABLE_BYTECODE_ABI_V12: u32 = 12;
/// Adds ReifyTypeForm.
pub const PORTABLE_BYTECODE_ABI_V13: u32 = 13;
/// Adds RuntimeTypeUnion.
pub const PORTABLE_BYTECODE_ABI_V14: u32 = 14;
/// Adds RuntimeTypeOp with proper-type subtype/equivalence operations.
pub const PORTABLE_BYTECODE_ABI_V15: u32 = 15;
/// Extends RuntimeTypeOp with first-class TypeForm equality and unary hash operations.
pub const PORTABLE_BYTECODE_ABI_V16: u32 = 16;
/// Adds RuntimeTypeIntersection.
pub const PORTABLE_BYTECODE_ABI_V17: u32 = 17;
/// Adds authenticated case-local trait requirement dispatch.
pub const PORTABLE_BYTECODE_ABI_V18: u32 = 18;
/// Adds proof-directed runtime-intrinsic bytecodes (`TryRuntimeIntrinsic`, `RuntimeIntrinsic`).
pub const PORTABLE_BYTECODE_ABI_V19: u32 = 19;
pub const PORTABLE_BYTECODE_ABI_V20: u32 = 20;
/// Adds `TryGetTupleLabel` (`160`), `RestWindow` (`161..=165`), `ReflectTuple*` (`166..=167`).
pub const PORTABLE_BYTECODE_ABI_V21: u32 = 21;
/// Adds 14 pure pattern opcodes (`171..=184`) for pattern matching completion.
pub const PORTABLE_BYTECODE_ABI_V22: u32 = 22;
/// Adds `PackExistentialChecked` (`185`).
pub const PORTABLE_BYTECODE_ABI_V23: u32 = 23;
pub const EMITTER_ABI_V1: u32 = 1;
pub const VM_OPERAND_FRAME_ABI_V1: u32 = 1;
pub const NATIVE_RUNTIME_ABI_V1: u32 = 1;
