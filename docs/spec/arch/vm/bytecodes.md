# Bytecode and executable chunks

**Status:** implemented representation, source-inspected at 9c848a004.
Primary owners: `telos-core/src/bytecode.rs`, `chunk.rs`, and `vm/dispatch.rs`.

## Executable chunks

A Chunk owns typed Rust Bytecode instructions, Value constants, source spans,
and a source_id indexing the module source for diagnostics. Inline send
caches and global caches are separate vectors parallel to code. Executable
semantic specifications are stored in a typed pool. Variant construction
specifications, specialization caches, resolved call environments, send sites,
and proxy creation evidence are associated with instruction indices.
Structural surface tests have their own specification vector.

The send_sites_recorded flag distinguishes authoritative persisted send-site
metadata from source-lowered/prototype chunks: a missing row in the former
is Unrecorded, not an implicit proven site. This is an important boundary
between the executable metadata and the runtime's dispatch decisions.

## Instruction inventory

The following is the complete dense index/name inventory taken directly from
BYTECODE_NAMES and checked against Bytecode::VARIANTS (144).
The index is an implementation bookkeeping identity, **not a portable wire
tag**. Operand layouts and actual instruction behavior are owned by the
Bytecode enum and the dispatch loop. Portable artifact contracts are
specified by [Telosc](../../compiler/telosc.md).

| Dense index | Instruction |
| ---: | --- |
| 0 | `Constant` |
| 1 | `Nil` |
| 2 | `True` |
| 3 | `False` |
| 4 | `Pop` |
| 5 | `GetLocal` |
| 6 | `SetLocal` |
| 7 | `DefineGlobal` |
| 8 | `GetGlobal` |
| 9 | `SetGlobal` |
| 10 | `GetField` |
| 11 | `SetField` |
| 12 | `GetSelf` |
| 13 | `Invoke` |
| 14 | `SuperSend` |
| 15 | `Class` |
| 16 | `Method` |
| 17 | `Return` |
| 18 | `ReturnNonLocal` |
| 19 | `Closure` |
| 20 | `GetUpvalue` |
| 21 | `SetUpvalue` |
| 22 | `CloseUpvalue` |
| 23 | `Jump` |
| 24 | `JumpIfFalse` |
| 25 | `JumpIfNone` |
| 26 | `Loop` |
| 27 | `GuardBool` |
| 28 | `GuardBlock` |
| 29 | `NewInstance` |
| 30 | `Dup` |
| 31 | `WrapSome` |
| 32 | `GetLinked` |
| 33 | `MakeFamily` |
| 34 | `FinalizeClass` |
| 35 | `InvokeLocal` |
| 36 | `InvokeConst` |
| 37 | `GuardSymbol` |
| 38 | `BuildTuple` |
| 39 | `BuildRecord` |
| 40 | `BeginMapLiteral` |
| 41 | `MapLiteralInsertUnique` |
| 42 | `FinishMapLiteral` |
| 43 | `BeginSetLiteral` |
| 44 | `SetLiteralAdd` |
| 45 | `FinishSetLiteral` |
| 46 | `BuildRange` |
| 47 | `InvokeCompilerInternal` |
| 48 | `BuildList` |
| 49 | `NewArgumentPack` |
| 50 | `PackPushPositional` |
| 51 | `PackReserveStaticLabel` |
| 52 | `PackReserveComputedLabel` |
| 53 | `PackFillReservedLabel` |
| 54 | `PackExpandLabels` |
| 55 | `PackExpandComplete` |
| 56 | `PackTryExpandTuplePositionals` |
| 57 | `InvokePack` |
| 58 | `SuperSendPack` |
| 59 | `FinishTuplePack` |
| 60 | `ReserveScratchLocal` |
| 61 | `ReleaseScratchLocal` |
| 62 | `BeginListLiteral` |
| 63 | `ListLiteralAppend` |
| 64 | `FinishListLiteral` |
| 65 | `ListTryExpandTuplePositionals` |
| 66 | `NewRecordLiteralBuilder` |
| 67 | `RecordLiteralAppend` |
| 68 | `RecordLiteralExpandLabels` |
| 69 | `FinishRecordLiteral` |
| 70 | `MapLiteralExpandLabels` |
| 71 | `GetEllipsis` |
| 72 | `BilateralPreferReflected` |
| 73 | `TryInvokeExact` |
| 74 | `JumpIfUnsupported` |
| 75 | `ValidateOrdering` |
| 76 | `Same` |
| 77 | `RaiseUnsupported` |
| 78 | `RaiseNonIterableStarOperand` |
| 79 | `Enum` |
| 80 | `VariantMethod` |
| 81 | `FinalizeEnum` |
| 82 | `LoadVariantSingleton` |
| 83 | `ConstructVariant` |
| 84 | `MakeResolvedBoundMethod` |
| 85 | `InvokeResolvedAssociated` |
| 86 | `MakeAssociatedFamily` |
| 87 | `InvokeAssociatedFamilyStatic` |
| 88 | `InvokeAssociatedFamilyPack` |
| 89 | `IsVariant` |
| 90 | `GetVariantPayload` |
| 91 | `MatchInvariantFailure` |
| 92 | `InvokeSubscriptSetPack` |
| 93 | `Data` |
| 94 | `FinalizeData` |
| 95 | `LoadDataSingleton` |
| 96 | `ConstructData` |
| 97 | `GetDataComponent` |
| 98 | `BuildStaticTuple` |
| 99 | `BuildStaticRecord` |
| 100 | `InvokeConditional` |
| 101 | `MakeConditionalFamily` |
| 102 | `InvokeSpecialized` |
| 103 | `InvokeTraitSelected` |
| 104 | `InvokeTraitRequirement` |
| 105 | `MakeTraitBoundMethod` |
| 106 | `GetDataProductSlot` |
| 107 | `UninitializedBinding` |
| 108 | `GetLocalChecked` |
| 109 | `GetUpvalueChecked` |
| 110 | `GetGlobalChecked` |
| 111 | `GetFieldChecked` |
| 112 | `FinishPack` |
| 113 | `BuildStaticPack` |
| 114 | `BuildPack` |
| 115 | `GuardFieldKey` |
| 116 | `RecordLiteralCheckKey` |
| 117 | `LoadTypeParameterClass` |
| 118 | `BuildArray` |
| 119 | `BeginArrayLiteral` |
| 120 | `ArrayLiteralAppend` |
| 121 | `FinishArrayLiteral` |
| 122 | `ArrayTryExpandTuplePositionals` |
| 123 | `BuildVector` |
| 124 | `VectorExpandExactPositionals` |
| 125 | `FinishVectorLiteral` |
| 126 | `BeginVectorLiteral` |
| 127 | `CopyVector` |
| 128 | `TypeTestClasses` |
| 129 | `LoadStaticConstant` |
| 130 | `TypeTestAnyOf` |
| 131 | `PackExistential` |
| 132 | `InvokeExistentialRequirement` |
| 133 | `BottomIntrinsic` |
| 134 | `ArmBilateralCandidate` |
| 135 | `DisarmBilateralCandidate` |
| 136 | `RouteArm` |
| 137 | `RouteArmSlot` |
| 138 | `LoadCallKeySelector` |
| 139 | `TypeTestSurface` |
| 140 | `TypeTestReified` |
| 141 | `RetainRuntimeType` |
| 142 | `BuildFrozenArray` |
| 143 | `MakeAcquiredFamily` |
