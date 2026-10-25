//! Introspection and reflection abstractions.
//!
//! Provides the reflection architecture for Telos programs:
//! - Modules and packages ([`Module`], [`Package`], [`ChildModuleTable`])
//! - Projects and manifests ([`Project`], [`ProjectManifest`])
//! - Export tables and export descriptors ([`ExportTable`], [`Export`], [`ExportKind`])
//! - Selectors and invocations ([`Selector`], [`SelectorPattern`], [`Message`])
//! - Structural typing and product/sum representations ([`Product`], [`Sum`], [`UnorderedShape`])
//! - Type reflection and typing contexts ([`universe.reflection.typing`])

expose .module
expose .package_object
expose .project
expose .project_manifest
expose .package_info
expose .package_author
expose .package_requirement
expose .resolved_project_dependency
expose .module_dependency
expose .export_table
expose .export
expose .export_kind
expose .child_module_table
expose .module_identity
expose .package_identity
expose .project_identity
expose .uri
expose .selector
expose .message
expose .attribute
expose .implementation
expose .typing
expose .structural
