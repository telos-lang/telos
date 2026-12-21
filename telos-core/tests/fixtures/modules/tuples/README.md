# Tuple package fixtures

The provider exports tuple shapes, a constant and selector-qualified functions.
The consumer checks imported values, lookup and suffix results, then prints a
fixed success marker. The host test compares cold source output with execution
of the consumer artifact after removing both source trees. Source-denied runs
also assert the marker directly.

The host test `modules_tuple_artifacts::tuple_exports_survive_source_denied_package_loading`
builds the two packages from these manifests and sources. It supplies the root
module exports in the temporary copy.
