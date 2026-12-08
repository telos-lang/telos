//! Version 1 of the incremental query evidence graph and its binary codec.
//!
//! Encoding is deterministic: nodes are sorted by [`StableQueryKeyV1`], each
//! node's edges are sorted by dependency key, and no arena id, revision, or
//! allocation-order artifact is written. Two processes that reach the same
//! semantic state therefore produce identical bytes.

use super::policy::incremental_query_persistence;
use crate::artifact::portable_query_kind;
use crate::db::{QueryFingerprint, QueryKey, SemanticDb};
use crate::metadata::stable_identity::{SourceRevisionReceipt, StableIdentityContext};
use std::collections::BTreeMap;
#[cfg(feature = "perf-observability")]
use std::time::Instant;
use telos_compiler_artifact::codec::{BinaryReader, BinaryWriter};
use telos_compiler_artifact::error::CodecError;
use telos_compiler_artifact::query::PortableQueryKindV1;
use telos_modules::project::ProjectUniverse;
use thiserror::Error;

/// Magic bytes identifying an incremental evidence graph (`"TELOSIQG"`).
pub const INCREMENTAL_GRAPH_MAGIC: &[u8; 8] = b"TELOSIQG";

/// Schema version written by this module.
pub const INCREMENTAL_GRAPH_SCHEMA_V1: u32 = 1;

/// Failure to decode or validate an incremental evidence graph.
///
/// Every variant is recoverable: the caller discards the graph and builds cold.
#[derive(Debug, Error)]
pub enum IncrementalGraphError {
    /// The payload does not start with [`INCREMENTAL_GRAPH_MAGIC`].
    #[error("invalid incremental graph magic")]
    InvalidMagic,
    /// The payload was written by an unknown schema.
    #[error("unsupported incremental graph schema {found} (expected {expected})")]
    UnsupportedSchema {
        /// Schema this decoder understands.
        expected: u32,
        /// Schema recorded in the payload.
        found: u32,
    },
    /// The graph was produced by a different compiler build.
    #[error("incremental graph producer mismatch")]
    ProducerMismatch,
    /// A query kind tag is not a known [`PortableQueryKindV1`].
    #[error("unknown portable query kind {0}")]
    UnknownKind(u16),
    /// Nodes are not strictly ordered by key, or edges by dependency key.
    #[error("incremental graph is not canonically ordered")]
    NonCanonicalOrder,
    /// Bytes remain after the last node.
    #[error("{0} trailing bytes after incremental graph")]
    TrailingBytes(usize),
    /// A decode budget was exceeded.
    #[error("incremental graph exceeds {item} budget ({count} > {limit})")]
    BudgetExceeded {
        /// Budgeted item.
        item: &'static str,
        /// Count found in the payload.
        count: usize,
        /// Configured limit.
        limit: usize,
    },
    /// Low-level codec failure, including truncation and invalid UTF-8.
    #[error("incremental graph codec error: {0}")]
    Codec(#[from] CodecError),
}

/// Allocation limits enforced while decoding untrusted graph bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IncrementalGraphBudget {
    /// Maximum number of evidence nodes.
    pub max_nodes: usize,
    /// Maximum dependency edges on one node.
    pub max_edges_per_node: usize,
    /// Maximum dependency edges across the whole graph.
    pub max_total_edges: usize,
    /// Maximum byte length of one stable owner key.
    pub max_owner_key_len: usize,
}

impl Default for IncrementalGraphBudget {
    fn default() -> Self {
        Self {
            max_nodes: 1 << 20,
            max_edges_per_node: 1 << 16,
            max_total_edges: 1 << 24,
            max_owner_key_len: 64 * 1024,
        }
    }
}

/// Relocation-independent identity of one query.
///
/// The owner key is the same stable owner encoding the canonical artifact
/// uses, so it names projects, modules, declarations, and callables by
/// meaning rather than by arena slot.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StableQueryKeyV1 {
    /// Logical query computation.
    pub kind: PortableQueryKindV1,
    /// Stable owner encoding for the query subject.
    pub owner: Box<str>,
}

impl StableQueryKeyV1 {
    /// Builds the stable key for a live query key, or `None` when the kind has
    /// no portable owner encoding.
    pub fn from_query_key(key: &QueryKey, identity: &StableIdentityContext<'_>) -> Option<Self> {
        let owner = match key {
            // Parsed modules are never artifact roots, so the artifact owner
            // encoding omits them; the graph names them by module.
            QueryKey::ParsedModule(module) => {
                let module = crate::metadata::stable_identity::to_stable_module_with_context(module, identity);
                format!("module:{}", serde_json::to_string(&module).ok()?)
            }
            _ => crate::artifact::export::portable_query_owner_key(key, identity).ok()?,
        };
        Some(Self {
            kind: portable_query_kind(key.kind())?,
            owner: owner.into_boxed_str(),
        })
    }
}

/// One dependency observation: the dependency's product fingerprint as seen
/// when the dependent was computed or last validated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IncrementalDependencyEdgeV1 {
    /// Dependency query.
    pub dependency: StableQueryKeyV1,
    /// Product fingerprint observed for the dependency.
    pub observed_fingerprint: QueryFingerprint,
}

/// Persisted evidence for one ready query.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IncrementalQueryEvidenceV1 {
    /// Query identity.
    pub key: StableQueryKeyV1,
    /// Direct input fingerprint the product was computed from.
    pub input_fingerprint: QueryFingerprint,
    /// Fingerprint of the produced value.
    pub product_fingerprint: QueryFingerprint,
    /// Dependencies observed by the computation, sorted by key.
    pub dependencies: Box<[IncrementalDependencyEdgeV1]>,
    /// Digest of a cached value object, when one was stored. Reserved for
    /// value caching; version 1 producers always write `None`.
    pub value: Option<[u8; 32]>,
}

/// A whole incremental evidence graph for one package generation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IncrementalQueryGraphV1 {
    /// Schema version, always [`INCREMENTAL_GRAPH_SCHEMA_V1`] when encoded here.
    pub schema: u32,
    /// Semantic producer fingerprint of the compiler build that wrote it.
    pub producer: [u8; 32],
    /// Evidence nodes, strictly ordered by key.
    pub nodes: Box<[IncrementalQueryEvidenceV1]>,
}

impl IncrementalQueryGraphV1 {
    /// Builds a graph from unordered nodes, establishing canonical order.
    ///
    /// A later duplicate key replaces an earlier one.
    pub fn new(producer: [u8; 32], nodes: impl IntoIterator<Item = IncrementalQueryEvidenceV1>) -> Self {
        let mut ordered = BTreeMap::new();
        for mut node in nodes {
            let mut edges = std::mem::take(&mut node.dependencies).into_vec();
            edges.sort_by(|left, right| {
                left.dependency
                    .cmp(&right.dependency)
                    .then(left.observed_fingerprint.cmp(&right.observed_fingerprint))
            });
            edges.dedup();
            node.dependencies = edges.into_boxed_slice();
            ordered.insert(node.key.clone(), node);
        }
        Self {
            schema: INCREMENTAL_GRAPH_SCHEMA_V1,
            producer,
            nodes: ordered.into_values().collect(),
        }
    }

    /// Returns the evidence recorded for `key`.
    pub fn get(&self, key: &StableQueryKeyV1) -> Option<&IncrementalQueryEvidenceV1> {
        self.nodes.binary_search_by(|node| node.key.cmp(key)).ok().map(|index| &self.nodes[index])
    }

    /// Encodes the graph into its deterministic byte form.
    pub fn encode(&self) -> Vec<u8> {
        self.encode_with_producer(&self.producer)
    }

    /// Encodes the graph as if written by `producer`.
    ///
    /// Capture sites deep in the compiler do not know the semantic producer
    /// fingerprint; the build closure that does stamps it here.
    pub fn encode_with_producer(&self, producer: &[u8; 32]) -> Vec<u8> {
        let mut writer = BinaryWriter::new();
        writer.write_bytes(INCREMENTAL_GRAPH_MAGIC);
        writer.write_u32(self.schema);
        writer.write_fixed(producer);
        writer.write_u32(u32::try_from(self.nodes.len()).expect("incremental graph node count fits u32"));
        for node in self.nodes.iter() {
            write_key(&mut writer, &node.key);
            writer.write_fixed(node.input_fingerprint.as_bytes());
            writer.write_fixed(node.product_fingerprint.as_bytes());
            writer.write_optional(node.value.as_ref(), |writer, digest| writer.write_fixed(digest));
            writer.write_u32(u32::try_from(node.dependencies.len()).expect("incremental graph edge count fits u32"));
            for edge in node.dependencies.iter() {
                write_key(&mut writer, &edge.dependency);
                writer.write_fixed(edge.observed_fingerprint.as_bytes());
            }
        }
        writer.into_vec()
    }

    /// Decodes and validates graph bytes written by a producer whose semantic
    /// fingerprint is `expected_producer`.
    pub fn decode(bytes: &[u8], expected_producer: &[u8; 32], budget: IncrementalGraphBudget) -> Result<Self, IncrementalGraphError> {
        let mut reader = BinaryReader::new(bytes);
        if &reader.read_fixed::<8>()? != INCREMENTAL_GRAPH_MAGIC {
            return Err(IncrementalGraphError::InvalidMagic);
        }
        let schema = reader.read_u32()?;
        if schema != INCREMENTAL_GRAPH_SCHEMA_V1 {
            return Err(IncrementalGraphError::UnsupportedSchema {
                expected: INCREMENTAL_GRAPH_SCHEMA_V1,
                found: schema,
            });
        }
        let producer = reader.read_fixed::<32>()?;
        if &producer != expected_producer {
            return Err(IncrementalGraphError::ProducerMismatch);
        }
        let node_count = within(reader.read_u32()? as usize, budget.max_nodes, "node")?;
        // Every node needs at least its fixed-width fields, so a count larger
        // than the payload can hold is rejected before allocating.
        const MIN_NODE_BYTES: usize = 2 + 4 + 16 + 16 + 1 + 4;
        within(node_count, reader.remaining() / MIN_NODE_BYTES, "node payload")?;
        let mut nodes: Vec<IncrementalQueryEvidenceV1> = Vec::with_capacity(node_count);
        let mut total_edges = 0_usize;
        for _ in 0..node_count {
            let key = read_key(&mut reader, budget)?;
            if nodes.last().is_some_and(|previous| previous.key >= key) {
                return Err(IncrementalGraphError::NonCanonicalOrder);
            }
            let input_fingerprint = QueryFingerprint::new(reader.read_fixed::<16>()?);
            let product_fingerprint = QueryFingerprint::new(reader.read_fixed::<16>()?);
            let value = reader.read_optional(|reader| reader.read_fixed::<32>())?;
            let edge_count = within(reader.read_u32()? as usize, budget.max_edges_per_node, "per-node edge")?;
            total_edges = total_edges.saturating_add(edge_count);
            within(total_edges, budget.max_total_edges, "total edge")?;
            const MIN_EDGE_BYTES: usize = 2 + 4 + 16;
            within(edge_count, reader.remaining() / MIN_EDGE_BYTES, "edge payload")?;
            let mut dependencies: Vec<IncrementalDependencyEdgeV1> = Vec::with_capacity(edge_count);
            for _ in 0..edge_count {
                let dependency = read_key(&mut reader, budget)?;
                let observed_fingerprint = QueryFingerprint::new(reader.read_fixed::<16>()?);
                let edge = IncrementalDependencyEdgeV1 {
                    dependency,
                    observed_fingerprint,
                };
                if dependencies
                    .last()
                    .is_some_and(|previous| (&previous.dependency, previous.observed_fingerprint) >= (&edge.dependency, edge.observed_fingerprint))
                {
                    return Err(IncrementalGraphError::NonCanonicalOrder);
                }
                dependencies.push(edge);
            }
            nodes.push(IncrementalQueryEvidenceV1 {
                key,
                input_fingerprint,
                product_fingerprint,
                dependencies: dependencies.into_boxed_slice(),
                value,
            });
        }
        if reader.remaining() != 0 {
            return Err(IncrementalGraphError::TrailingBytes(reader.remaining()));
        }
        Ok(Self {
            schema,
            producer,
            nodes: nodes.into_boxed_slice(),
        })
    }
}

fn within(count: usize, limit: usize, item: &'static str) -> Result<usize, IncrementalGraphError> {
    if count > limit {
        return Err(IncrementalGraphError::BudgetExceeded { item, count, limit });
    }
    Ok(count)
}

fn write_key(writer: &mut BinaryWriter, key: &StableQueryKeyV1) {
    writer.write_u16(key.kind as u16);
    writer.write_str(&key.owner);
}

fn read_key(reader: &mut BinaryReader<'_>, budget: IncrementalGraphBudget) -> Result<StableQueryKeyV1, IncrementalGraphError> {
    let raw = reader.read_u16()?;
    let kind = PortableQueryKindV1::from_raw(raw).ok_or(IncrementalGraphError::UnknownKind(raw))?;
    let owner = reader.read_str(budget.max_owner_key_len)?;
    Ok(StableQueryKeyV1 { kind, owner: owner.into() })
}

/// Captures evidence for every ready local query whose family persists
/// evidence ([`incremental_query_persistence`]) and whose key and
/// dependencies all have portable encodings.
///
/// A query with any session-only or non-portable dependency is omitted: its
/// reuse could not be validated in another process, so recording it would be
/// unsound. Advisory (editor lint) families are session-only.
///
/// `projects` must know every resolved project the database names; stable
/// identity has no portable encoding for an unknown resolved project.
pub fn capture_incremental_graph(db: &SemanticDb, projects: &ProjectUniverse, producer: [u8; 32]) -> IncrementalQueryGraphV1 {
    let receipt = SourceRevisionReceipt::default();
    let identity = StableIdentityContext::new(projects).with_source_revisions(&receipt);
    let graph = capture_with_identity(db, &identity, producer);
    // Evidence is optional. Discard it conservatively if a source revision
    // changed while stable keys were being emitted.
    if !receipt.is_current(projects) {
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_distribution_sample("incremental_graph.source_revision_changed", 1);
        return IncrementalQueryGraphV1::new(producer, []);
    }
    graph
}

fn capture_with_identity(db: &SemanticDb, identity: &StableIdentityContext<'_>, producer: [u8; 32]) -> IncrementalQueryGraphV1 {
    #[cfg(feature = "perf-observability")]
    let perf = telos_observability::PerfContext::current_thread();
    #[cfg(feature = "perf-observability")]
    let detailed = perf.collects_details();

    let nodes = db.ready_query_evidence().filter_map(|(key, input, product, edges)| {
        if !incremental_query_persistence(key.kind()).persists_evidence() {
            return None;
        }

        #[cfg(feature = "perf-observability")]
        let node_started = detailed.then(Instant::now);
        #[cfg(feature = "perf-observability")]
        let key_started = detailed.then(Instant::now);
        let stable_key = StableQueryKeyV1::from_query_key(key, identity)?;
        #[cfg(feature = "perf-observability")]
        if let Some(started) = key_started {
            perf.record_distribution_sample(
                "incremental_graph.stable_query_key_ns",
                u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX),
            );
        }

        #[cfg(feature = "perf-observability")]
        let edges_started = detailed.then(Instant::now);
        let dependencies = edges
            .iter()
            .map(|edge| {
                if !incremental_query_persistence(edge.dependency.kind()).persists_evidence() {
                    return None;
                }
                Some(IncrementalDependencyEdgeV1 {
                    dependency: StableQueryKeyV1::from_query_key(&edge.dependency, identity)?,
                    observed_fingerprint: edge.observed_fingerprint.fingerprint(),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        #[cfg(feature = "perf-observability")]
        if let Some(started) = edges_started {
            perf.record_distribution_sample(
                "incremental_graph.dependency_conversion_ns",
                u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX),
            );
            perf.record_distribution_sample("incremental_graph.dependencies_per_node", u64::try_from(dependencies.len()).unwrap_or(u64::MAX));
        }
        #[cfg(feature = "perf-observability")]
        if let Some(started) = node_started {
            perf.record_distribution_sample(
                "incremental_graph.node_capture_ns",
                u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX),
            );
        }

        Some(IncrementalQueryEvidenceV1 {
            key: stable_key,
            input_fingerprint: input.fingerprint(),
            product_fingerprint: product.fingerprint(),
            dependencies: dependencies.into_boxed_slice(),
            value: None,
        })
    });

    #[cfg(feature = "perf-observability")]
    {
        // The lazy iterator performs identity conversion; measure that
        // separately from the actual ordering/deduplication operation.
        if perf.is_enabled() {
            let nodes = perf.with_span(telos_observability::PerfPhase::IncrementalGraphNodeCapture, |_| nodes.collect::<Vec<_>>());
            return perf.with_span(telos_observability::PerfPhase::IncrementalGraphCanonicalization, |_| {
                IncrementalQueryGraphV1::new(producer, nodes)
            });
        }
        return IncrementalQueryGraphV1::new(producer, nodes);
    }
    #[cfg(not(feature = "perf-observability"))]
    {
        IncrementalQueryGraphV1::new(producer, nodes)
    }
}

#[cfg(test)]
mod source_revision_capture_tests {
    use super::*;
    use crate::db::{DependencyEdge, InputFingerprint, ProductFingerprint, QueryValue};
    use telos_modules::{ModuleComponent, ModuleId, ModulePath};

    #[test]
    fn source_revision_receipt_preserves_graph_bytes_and_invalidates_between_captures() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("main.telos");
        std::fs::write(&source, "first").unwrap();
        let mut projects = ProjectUniverse::new();
        let id = projects.load_synthetic_root("sample", root.path(), "main").unwrap();
        let key = |name| {
            QueryKey::ParsedModule(ModuleId::resolved(
                id,
                ModulePath::from_components(vec![ModuleComponent::from_identifier(name).unwrap()]),
            ))
        };
        let first = key("main");
        let second = key("other");
        let mut db = SemanticDb::new();
        let revision = db.revision();
        db.publish_ready(
            first.clone(),
            revision,
            InputFingerprint::ZERO,
            ProductFingerprint::ZERO,
            QueryValue::from_bytes([]),
            [],
        )
        .unwrap();
        db.publish_ready(
            second.clone(),
            revision,
            InputFingerprint::ZERO,
            ProductFingerprint::ZERO,
            QueryValue::from_bytes([]),
            [DependencyEdge {
                dependent: second,
                dependency: first,
                observed_fingerprint: ProductFingerprint::ZERO,
            }],
        )
        .unwrap();
        let producer = [7; 32];
        let uncached = StableIdentityContext::new(&projects);
        let expected = capture_with_identity(&db, &uncached, producer);
        assert_eq!(expected.nodes.len(), 2);
        assert_eq!(expected.nodes.iter().map(|node| node.dependencies.len()).sum::<usize>(), 1);
        assert_eq!(capture_incremental_graph(&db, &projects, producer).encode(), expected.encode());

        let receipt = SourceRevisionReceipt::default();
        let cached = uncached.with_source_revisions(&receipt);
        assert_eq!(capture_with_identity(&db, &cached, producer).encode(), expected.encode());
        assert!(receipt.is_current(&projects));

        // Persistent change during one capture is detected; the next capture
        // gets the new source generation rather than reusing the old digest.
        std::fs::write(&source, "second").unwrap();
        assert!(!receipt.is_current(&projects));
        assert_eq!(capture_with_identity(&db, &cached, producer).encode(), expected.encode());
        let mut prior = expected;
        for operation in 0..4 {
            match operation {
                0 => {}
                1 => std::fs::write(root.path().join("extra.telos"), "extra").unwrap(),
                2 => std::fs::rename(root.path().join("extra.telos"), root.path().join("renamed.telos")).unwrap(),
                3 => std::fs::remove_file(root.path().join("renamed.telos")).unwrap(),
                _ => unreachable!(),
            }
            let fresh = capture_incremental_graph(&db, &projects, producer);
            assert_eq!(fresh.encode(), capture_with_identity(&db, &uncached, producer).encode());
            assert_ne!(fresh.encode(), prior.encode());
            prior = fresh;
        }
    }
}
