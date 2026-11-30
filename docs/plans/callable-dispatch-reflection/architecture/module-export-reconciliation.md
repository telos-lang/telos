# Module export and metadata reconciliation

## Observed cross-spec conflict

callables/functions.md §29 (MODFN-REFL-EXPORT-SELECTOR, MODFN-REFL-EXPORT-ROUTES, MODFN-REFL-EXPORT-GETTER, MODFN-REFL-EXPORT-ALIAS, MODFN-REFL-NO-NAME-COLLAPSE) specifies:
- ModuleExportKind { Behavior, Binding, StaticConstant, Declaration, Module }
- ModuleExport(selector: Selector, provider: ModuleIdentity, targetSelector: Selector, kind: ModuleExportKind)
- Module.exports -> Map<Selector, ModuleExport>; Module.export(name: Symbol) -> Option<Any> is a live Getter convenience.

reflection/metadata.md §§1,5,7–8 (META-EXPORT-TABLE-CURRENT, META-EXPORT-DESCRIPTOR, META-INTERNAL-HOOKS) retains ExportKind { Binding, Module }, Export(name,kind,module), live ExportTable, Module compatibility hooks, and Package.children -> Map<Symbol, Module>. It explicitly rejects treating historical removal proposals as ratified. These surfaces overlap on Module.exports. Both documents identify themselves as authoritative. Do not delete ExportTable, rename members, or substitute a new signature until ownership is reconciled.

Proposed architectural separation (not ratification): maintain separate selector-keyed immutable publication/provenance records and live namespace/value-access descriptors; one canonical selector-aware module behavior index; derive value/export compatibility views from it only where behavior is unambiguous. Preserve exact selector identity, remapped provider selector, and declared/effective logical arms. Avoid name collapse and double independent publication indexes. Request ratification of member naming and compatibility lifetime before changing the overlapping API.

Implementation seam: packages/universe/src/module.telos, reflect/{export,export_kind,export_table,module_identity,routes}.telos, telos-semantic/src/module_functions.rs, module query facts and core module reflection/native bindings. Add ModuleExportKind and ModuleExport as specified once reconciled; ModuleProjectionKind, BehaviorOrigin and ImplementationKind retain projection provenance (authored/module projection/forwarded etc. per actual spec). Test distinct Getter, zero-arg Method, labeled/positional variants and setter of one name, aliases and reexports, module vs static binding, value reads and source-free portability. Reflecting a module must use stable synthetic <module-behavior> Applied constructor and descriptor-only method table.

ReflectionCapability is explicitly a current live authority-bearing class, not a provisional type to remove. Preserve its identity/authority semantics; audit incomplete implementation and methods. ProjectSessionToken is explicitly current and nonportable. AttributeApplicationDescriptor is immutable data; Attribute marker trait, declaration metadata and attribute targeting obey viewer access.

MethodAcquisitionError must be a structured source-owned data type with exactly Unavailable, NoApplicableArm, AmbiguousArm, IncompatibleHolder, IncompatibleWorld, ExactSelectorRequired. This is a recoverable Result error, not VM panic or method-body exception. Unavailable redacts private-arm existence. See diagnostic/method-acquisition-errors.md; there was no declaration name match in initial census.
