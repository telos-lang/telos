//! Executable compatibility is independent from compiler-image compatibility.

use crate::executable::constant::{MethodSignatureV1, StableClassRefV1};
use crate::executable::{
    EMITTER_ABI_V1, EXECUTABLE_SCHEMA_V2, EXECUTABLE_SCHEMA_V3, EXECUTABLE_SCHEMA_V4, EXECUTABLE_SCHEMA_V5, EXECUTABLE_SCHEMA_V6, EXECUTABLE_SCHEMA_V7,
    EXECUTABLE_SCHEMA_V8, EXECUTABLE_SCHEMA_V9, EXECUTABLE_SCHEMA_V10, EXECUTABLE_SCHEMA_V11, EXECUTABLE_SCHEMA_V12, EXECUTABLE_SCHEMA_V13,
    EXECUTABLE_SCHEMA_V14, NATIVE_RUNTIME_ABI_V1, PORTABLE_BYTECODE_ABI_V2, PORTABLE_BYTECODE_ABI_V3, PORTABLE_BYTECODE_ABI_V4, PORTABLE_BYTECODE_ABI_V5,
    PORTABLE_BYTECODE_ABI_V6, PORTABLE_BYTECODE_ABI_V7, VM_OPERAND_FRAME_ABI_V1,
};
use crate::module_world::{Decode, Wire, record, tagged};
use crate::{ArtifactError, BinaryWriter, ValidationLimits};

tagged!(CompilationProfileV1 {
    0 => Debug,
    1 => Release,
    2 => Unchecked,
});

record!(PortableNativeAnchorV1 {
    binding_key: String,
    owner: StableClassRefV1,
    signature: MethodSignatureV1,
    contract_identity: Option<String>,
});

record!(PrimordialRoleV1 {
    role: String,
    class: StableClassRefV1,
});

record!(ExecutableCompatibilityV1 {
    executable_schema: u32,
    portable_bytecode_abi: u32,
    emitter_abi: u32,
    native_runtime_abi: u32,
    native_executable_abi_digest: [u8; 32],
    compilation_profile: CompilationProfileV1,
    vm_operand_frame_abi: u32,
});

impl ExecutableCompatibilityV1 {
    /// Builds the schema 2 compatibility header from canonically ordered ABI
    /// anchors. Use [`Self::current_with_existentials`] when the executable
    /// contains existential pack or requirement-invocation recipes.
    pub fn current(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V2,
            PORTABLE_BYTECODE_ABI_V2,
        )
    }

    /// Builds the compatibility header used when executable pools contain
    /// existential pack or requirement-invocation recipes.
    pub fn current_with_existentials(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V3,
            PORTABLE_BYTECODE_ABI_V3,
        )
    }

    /// Builds the schema 4 compatibility header. Only schema 4 images are
    /// executable: they carry the private bilateral-probe control forms and
    /// bottom intrinsics, and never `JumpIfUnsupported`.
    pub fn current_v4(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V4,
            PORTABLE_BYTECODE_ABI_V4,
        )
    }

    /// Builds schema 5 compatibility while retaining portable bytecode ABI 4.
    /// Schema 5 changes class-recipe metadata but introduces no new instruction.
    pub fn current_v5(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V5,
            PORTABLE_BYTECODE_ABI_V4,
        )
    }

    /// Builds schema 6 compatibility with portable bytecode ABI 5. Schema 6
    /// adds the `LoadCallKeySelector` instruction for typed interception call keys.
    pub fn current_v6(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V6,
            PORTABLE_BYTECODE_ABI_V5,
        )
    }

    /// Builds schema 7 compatibility while retaining portable bytecode ABI 5.
    /// Schema 7 adds prototype send-site caller-contract relocations only.
    pub fn current_v7(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V7,
            PORTABLE_BYTECODE_ABI_V5,
        )
    }

    /// Builds schema 8 compatibility with reified membership bytecode ABI 6.
    pub fn current_v8(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V8,
            PORTABLE_BYTECODE_ABI_V6,
        )
    }

    /// Builds schema 9 compatibility with exact value type retention bytecode ABI 7.
    pub fn current_v9(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V9,
            PORTABLE_BYTECODE_ABI_V7,
        )
    }

    /// Builds schema 10 compatibility: explicit proven and checked send-site
    /// rows over the unchanged portable bytecode ABI 7.
    pub fn current_v10(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V10,
            PORTABLE_BYTECODE_ABI_V7,
        )
    }

    /// Builds schema 11 compatibility: portable proxy-creation evidence over
    /// the unchanged portable bytecode ABI 7.
    pub fn current_v11(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V11,
            PORTABLE_BYTECODE_ABI_V7,
        )
    }

    /// Builds schema 12 compatibility: portable structural-surface type tests
    /// and resolved associated-call environments over portable bytecode ABI 7.
    pub fn current_v12(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V12,
            PORTABLE_BYTECODE_ABI_V7,
        )
    }

    /// Builds schema 13 compatibility: portable variant-construction
    /// specializations and trait-requirement call environments over portable
    /// bytecode ABI 7.
    pub fn current_v13(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V13,
            PORTABLE_BYTECODE_ABI_V7,
        )
    }

    /// Builds schema 14 compatibility with unchanged portable bytecode ABI 7.
    pub fn current_v14(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            EXECUTABLE_SCHEMA_V14,
            PORTABLE_BYTECODE_ABI_V7,
        )
    }

    /// Builds schema 15 compatibility with compiler-proven site contracts and
    /// unchanged portable bytecode ABI 7.
    pub fn current_v15(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V15,
            PORTABLE_BYTECODE_ABI_V7,
        )
    }

    pub fn current_v16(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V16,
            super::PORTABLE_BYTECODE_ABI_V8,
        )
    }

    pub fn current_v17(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V17,
            super::PORTABLE_BYTECODE_ABI_V8,
        )
    }

    pub fn current_v18(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V18,
            super::PORTABLE_BYTECODE_ABI_V9,
        )
    }

    pub fn current_v19(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V19,
            super::PORTABLE_BYTECODE_ABI_V10,
        )
    }

    pub fn current_v20(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V20,
            super::PORTABLE_BYTECODE_ABI_V11,
        )
    }

    pub fn current_v21(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V21,
            super::PORTABLE_BYTECODE_ABI_V11,
        )
    }

    pub fn current_v22(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V22,
            super::PORTABLE_BYTECODE_ABI_V12,
        )
    }

    pub fn current_v23(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V23,
            super::PORTABLE_BYTECODE_ABI_V13,
        )
    }

    pub fn current_v24(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V24,
            super::PORTABLE_BYTECODE_ABI_V14,
        )
    }

    pub fn current_v25(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V25,
            super::PORTABLE_BYTECODE_ABI_V15,
        )
    }

    pub fn current_v26(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V26,
            super::PORTABLE_BYTECODE_ABI_V16,
        )
    }

    pub fn current_v27(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V27,
            super::PORTABLE_BYTECODE_ABI_V17,
        )
    }

    pub fn current_v30(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V30,
            super::PORTABLE_BYTECODE_ABI_V18,
        )
    }

    /// Builds schema 31 compatibility for executable case-provenance rows.
    /// The bytecode ABI stays at 18 because this schema adds side metadata and
    /// does not change instruction encoding.
    pub fn current_v31(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V31,
            super::PORTABLE_BYTECODE_ABI_V18,
        )
    }

    /// Builds schema 32 compatibility for authenticated case-result binding
    /// initialization anchors. The bytecode ABI stays at 18 because this schema
    /// adds side metadata and does not change instruction encoding.
    pub fn current_v32(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V32,
            super::PORTABLE_BYTECODE_ABI_V18,
        )
    }

    /// Builds schema 33 compatibility for certified proxy handler evidence.
    pub fn current_v33(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V33,
            super::PORTABLE_BYTECODE_ABI_V18,
        )
    }

    /// Schema 34 adds exact rest callable recipes, not instructions.
    pub fn current_v34(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V34,
            super::PORTABLE_BYTECODE_ABI_V18,
        )
    }

    /// Schema 36 adds declared structural rest domains, not instructions.
    pub fn current_v36(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V36,
            super::PORTABLE_BYTECODE_ABI_V18,
        )
    }

    /// Schema 37 adds proof-directed runtime-intrinsic semantic pool rows and
    /// portable bytecode ABI 19 (`TryRuntimeIntrinsic`, `RuntimeIntrinsic`).
    pub fn current_v37(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V37,
            super::PORTABLE_BYTECODE_ABI_V19,
        )
    }

    /// Schema 38 adds typed runtime-intrinsic wrapper certificates and
    /// `CertifiedWrapper` authority without changing portable bytecode ABI 19.
    pub fn current_v38(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V38,
            super::PORTABLE_BYTECODE_ABI_V19,
        )
    }

    /// Schema 48 permits a foreign-provider checked module-rest call. The
    /// semantic and operand-flow admission checks remain mandatory.
    pub fn current_v48(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V48,
            super::PORTABLE_BYTECODE_ABI_V21,
        )
    }

    /// Schema 49 adds serialized console-intrinsic specification pools (`TCIN\x01`).
    pub fn current_v49(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V49,
            super::PORTABLE_BYTECODE_ABI_V21,
        )
    }

    /// Schema 50 adds 14 pure pattern opcodes (`171..=184`, ABI 22) and wildcard selector pattern tags.
    pub fn current_v50(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V50,
            super::PORTABLE_BYTECODE_ABI_V22,
        )
    }

    /// Schema 53 adds call-site selectors on trait rest invocations without a new instruction.
    pub fn current_v53(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V53,
            super::PORTABLE_BYTECODE_ABI_V23,
        )
    }

    /// Schema 52 adds packed receiver requirements without a new instruction.
    pub fn current_v52(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V52,
            super::PORTABLE_BYTECODE_ABI_V23,
        )
    }

    /// Schema 51 adds runtime-checked existential packs (`185`, ABI 23).
    pub fn current_v51(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V51,
            super::PORTABLE_BYTECODE_ABI_V23,
        )
    }

    /// Schema 47 permits a checked call environment on a local module-rest pack send.
    pub fn current_v47(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V47,
            super::PORTABLE_BYTECODE_ABI_V21,
        )
    }

    /// Schema 46 carries scalar argument candidates under ABI 21.
    pub fn current_v46(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V46,
            super::PORTABLE_BYTECODE_ABI_V21,
        )
    }

    /// Schema 45 retires proper Pack identities and adds `160..=167` under portable bytecode ABI 21.
    pub fn current_v45(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V45,
            super::PORTABLE_BYTECODE_ABI_V21,
        )
    }

    /// Schema 44 adds checked Tuple `RangeSlice` descriptors carrying exact
    /// integral Range bound recipe roots without changing portable bytecode ABI 20.
    pub fn current_v44(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V44,
            super::PORTABLE_BYTECODE_ABI_V20,
        )
    }

    /// Schema 43 tags checked Tuple operations and carries exact Symbol
    /// key constants without changing portable bytecode ABI 20.
    pub fn current_v43(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V43,
            super::PORTABLE_BYTECODE_ABI_V20,
        )
    }

    /// Checked operation descriptors share the lane-read instruction set.
    pub fn current_v42(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V42,
            super::PORTABLE_BYTECODE_ABI_V20,
        )
    }

    pub fn current_v41(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V41,
            super::PORTABLE_BYTECODE_ABI_V20,
        )
    }

    pub fn current_v40(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V40,
            super::PORTABLE_BYTECODE_ABI_V19,
        )
    }

    pub fn current_v39(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V39,
            super::PORTABLE_BYTECODE_ABI_V19,
        )
    }

    /// Schema 35 adds structural rest value roles, not instructions.
    pub fn current_v35(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V35,
            super::PORTABLE_BYTECODE_ABI_V18,
        )
    }

    pub fn current_v29(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V29,
            super::PORTABLE_BYTECODE_ABI_V17,
        )
    }

    pub fn current_v28(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
    ) -> Result<Self, ArtifactError> {
        Self::current_for_schema(
            compilation_profile,
            native_anchors,
            primordial_roles,
            super::EXECUTABLE_SCHEMA_V28,
            super::PORTABLE_BYTECODE_ABI_V17,
        )
    }

    fn current_for_schema(
        compilation_profile: CompilationProfileV1,
        native_anchors: &[PortableNativeAnchorV1],
        primordial_roles: &[PrimordialRoleV1],
        executable_schema: u32,
        portable_bytecode_abi: u32,
    ) -> Result<Self, ArtifactError> {
        Ok(Self {
            executable_schema,
            portable_bytecode_abi,
            emitter_abi: EMITTER_ABI_V1,
            native_runtime_abi: NATIVE_RUNTIME_ABI_V1,
            native_executable_abi_digest: native_executable_abi_digest(NATIVE_RUNTIME_ABI_V1, native_anchors, primordial_roles)?,
            compilation_profile,
            vm_operand_frame_abi: VM_OPERAND_FRAME_ABI_V1,
        })
    }
}

/// Hashes canonical native executable identity without observing function
/// addresses or registration order. Callers sort anchors by `binding_key` and
/// primordial roles by `role` before calling; the order is then validated and
/// streamed into the domain-separated digest.
pub fn native_executable_abi_digest(
    native_runtime_abi: u32,
    anchors: &[PortableNativeAnchorV1],
    primordial_roles: &[PrimordialRoleV1],
) -> Result<[u8; 32], ArtifactError> {
    fn encoded<T: Wire>(value: &T) -> Result<Vec<u8>, ArtifactError> {
        let mut writer = BinaryWriter::new();
        value.write(&mut writer)?;
        Ok(writer.into_vec())
    }

    if anchors.windows(2).any(|pair| pair[0].binding_key >= pair[1].binding_key) {
        return Err(ArtifactError::LimitExceeded("native ABI anchors must be strictly sorted by binding key".into()));
    }
    if primordial_roles.windows(2).any(|pair| pair[0].role >= pair[1].role) {
        return Err(ArtifactError::LimitExceeded("primordial roles must be strictly sorted by role".into()));
    }

    let mut hasher = blake3::Hasher::new_derive_key("telos.telosc.executable.native-abi.v1");
    hasher.update(&native_runtime_abi.to_le_bytes());
    hasher.update(
        &u64::try_from(anchors.len())
            .map_err(|_| ArtifactError::LimitExceeded("native anchor count exceeds digest width".into()))?
            .to_le_bytes(),
    );
    for anchor in anchors {
        let row = encoded(anchor)?;
        hasher.update(
            &u64::try_from(row.len())
                .map_err(|_| ArtifactError::LimitExceeded("native anchor row exceeds digest width".into()))?
                .to_le_bytes(),
        );
        hasher.update(&row);
    }
    hasher.update(
        &u64::try_from(primordial_roles.len())
            .map_err(|_| ArtifactError::LimitExceeded("primordial role count exceeds digest width".into()))?
            .to_le_bytes(),
    );
    for role in primordial_roles {
        let row = encoded(role)?;
        hasher.update(
            &u64::try_from(row.len())
                .map_err(|_| ArtifactError::LimitExceeded("primordial role row exceeds digest width".into()))?
                .to_le_bytes(),
        );
        hasher.update(&row);
    }
    Ok(*hasher.finalize().as_bytes())
}
