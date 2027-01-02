//! Formal control-flow graph representation for callable bodies (Spec 04.5).

use crate::identity::{FlowEdgeId, FlowNodeId, PredicateId};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_ast::ast::{BlockExpr, Expr, MethodCallExpr, PackItem, Statement};
use telos_common::range::SourceRange;
use telos_type_meta::allocation::{AllocationBudget, AllocationError, BudgetedSortedMap};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FlowNodeKind {
    Entry,
    Exit,
    Statement(usize),
    BranchCondition,
    LoopHeader,
    Join,
    Throw,
    Unreachable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FlowEdgeKind {
    Normal,
    TrueBranch,
    FalseBranch,
    BackEdge,
    Break,
    Continue,
    Return,
    Throw,
    Unreachable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlowNode {
    pub id: FlowNodeId,
    pub kind: FlowNodeKind,
    pub range: SourceRange,
    pub predecessors: Vec<FlowEdgeId>,
    pub successors: Vec<FlowEdgeId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlowEdge {
    pub id: FlowEdgeId,
    pub source: FlowNodeId,
    pub target: FlowNodeId,
    pub kind: FlowEdgeKind,
    pub predicate: Option<PredicateId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct TransferOpId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopTransferKind {
    While,
    WhileLet,
    WhileTrueMethod,
    For,
}

#[derive(Clone, Debug)]
pub enum FlowTransferOp<'ast> {
    Entry,
    Statement(&'ast Statement),
    Expr(&'ast Expr),
    BranchCondition(&'ast Expr),
    LoopHeader { kind: LoopTransferKind, range: SourceRange },
    Join,
    Throw(SourceRange),
    Exit,
    Unreachable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoopRegionDescriptor {
    pub header: FlowNodeId,
    pub condition_node: Option<FlowNodeId>,
    pub exit_join: FlowNodeId,
    pub body_entry: Option<FlowNodeId>,
    pub back_edges: Vec<FlowEdgeId>,
    pub kind: LoopTransferKind,
    pub range: SourceRange,
}

#[derive(Clone, Debug, Default)]
pub struct ExecutableFlowAttachment<'ast> {
    pub node_transfers: BTreeMap<FlowNodeId, TransferOpId>,
    pub transfer_ops: Vec<FlowTransferOp<'ast>>,
    pub loop_regions: BTreeMap<FlowNodeId, LoopRegionDescriptor>,
}

impl<'ast> ExecutableFlowAttachment<'ast> {
    pub fn record_node_transfer(&mut self, node_id: FlowNodeId, op: FlowTransferOp<'ast>) -> TransferOpId {
        let id = TransferOpId(self.transfer_ops.len());
        self.transfer_ops.push(op);
        self.node_transfers.insert(node_id, id);
        id
    }

    pub fn transfer_for_node(&self, node_id: FlowNodeId) -> Option<(TransferOpId, &FlowTransferOp<'ast>)> {
        let &op_id = self.node_transfers.get(&node_id)?;
        let op = self.transfer_ops.get(op_id.0)?;
        Some((op_id, op))
    }

    pub fn transfer_op(&self, op_id: TransferOpId) -> Option<&FlowTransferOp<'ast>> {
        self.transfer_ops.get(op_id.0)
    }

    pub fn loop_region(&self, header: FlowNodeId) -> Option<&LoopRegionDescriptor> {
        self.loop_regions.get(&header)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FlowTransferSource {
    Entry,
    Exit,
    Statement(SourceRange),
    BranchCondition(SourceRange),
    LoopHeader(SourceRange),
    Join,
    Throw(SourceRange),
    Unreachable,
}

impl FlowTransferSource {
    fn from_kind(kind: &FlowNodeKind, range: SourceRange) -> Self {
        match kind {
            FlowNodeKind::Entry => Self::Entry,
            FlowNodeKind::Exit => Self::Exit,
            FlowNodeKind::Statement(_) => Self::Statement(range),
            FlowNodeKind::BranchCondition => Self::BranchCondition(range),
            FlowNodeKind::LoopHeader => Self::LoopHeader(range),
            FlowNodeKind::Join => Self::Join,
            FlowNodeKind::Throw => Self::Throw(range),
            FlowNodeKind::Unreachable => Self::Unreachable,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct SourceFlowGraph {
    nodes: BTreeMap<FlowNodeId, FlowNode>,
    edges: BTreeMap<FlowEdgeId, FlowEdge>,
    transfer_sources: BTreeMap<FlowNodeId, FlowTransferSource>,
    entry: Option<FlowNodeId>,
    exits: Vec<FlowNodeId>,
    next_node_id: u32,
    next_edge_id: u32,
}

#[derive(Debug)]
struct FrozenFlowGraphData {
    nodes: BudgetedSortedMap<FlowNodeId, FlowNode>,
    edges: BudgetedSortedMap<FlowEdgeId, FlowEdge>,
    entry: Option<FlowNodeId>,
    exits: Vec<FlowNodeId>,
}

#[derive(Clone, Debug)]
enum FlowGraphStorage {
    Source(SourceFlowGraph),
    Frozen(Arc<FrozenFlowGraphData>),
}

/// Error returned when mutation is attempted on an imported frozen graph.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("an imported frozen flow graph is immutable")]
pub struct FrozenFlowGraphMutationError;

enum FlowGraphMapIter<'a, K, V> {
    Source(std::collections::btree_map::Iter<'a, K, V>),
    Frozen(std::slice::Iter<'a, (K, V)>),
}

impl<'a, K, V> Iterator for FlowGraphMapIter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Source(iter) => iter.next(),
            Self::Frozen(iter) => iter.next().map(|(key, value)| (key, value)),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Self::Source(iter) => iter.size_hint(),
            Self::Frozen(iter) => iter.size_hint(),
        }
    }
}

impl<K, V> ExactSizeIterator for FlowGraphMapIter<'_, K, V> {}

struct FlowGraphMapValues<'a, K, V>(FlowGraphMapIter<'a, K, V>);

impl<'a, K, V> Iterator for FlowGraphMapValues<'a, K, V> {
    type Item = &'a V;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(_, value)| value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<K, V> ExactSizeIterator for FlowGraphMapValues<'_, K, V> {}

struct FlowGraphMapKeys<'a, K, V>(FlowGraphMapIter<'a, K, V>);

impl<'a, K, V> Iterator for FlowGraphMapKeys<'a, K, V> {
    type Item = &'a K;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(key, _)| key)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<K, V> ExactSizeIterator for FlowGraphMapKeys<'_, K, V> {}

/// Control-flow graph within a callable body. Imported graphs use immutable,
/// explicitly budgeted ordered buffers; source graphs retain mutable maps.
#[derive(Clone, Debug)]
pub struct FlowGraph {
    storage: FlowGraphStorage,
}

impl Default for FlowGraph {
    fn default() -> Self {
        Self {
            storage: FlowGraphStorage::Source(SourceFlowGraph::default()),
        }
    }
}

impl FlowGraph {
    /// Creates an empty mutable source graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reconstructs a frozen graph from maps whose backing buffers were charged
    /// before construction. The graph and its shared frozen backing are charged
    /// before their Arc allocations are requested.
    pub(crate) fn from_budgeted(
        allocations: &mut AllocationBudget,
        nodes: BudgetedSortedMap<FlowNodeId, FlowNode>,
        edges: BudgetedSortedMap<FlowEdgeId, FlowEdge>,
        entry: Option<FlowNodeId>,
        exits: Vec<FlowNodeId>,
    ) -> Result<Arc<Self>, AllocationError> {
        let frozen = allocations.arc(FrozenFlowGraphData { nodes, edges, entry, exits })?;
        allocations.arc(Self {
            storage: FlowGraphStorage::Frozen(frozen),
        })
    }

    /// Returns a node by its stable graph-local identifier.
    pub fn node(&self, id: &FlowNodeId) -> Option<&FlowNode> {
        match &self.storage {
            FlowGraphStorage::Source(graph) => graph.nodes.get(id),
            FlowGraphStorage::Frozen(graph) => graph.nodes.get(id),
        }
    }

    /// Returns an edge by its stable graph-local identifier.
    pub fn edge(&self, id: &FlowEdgeId) -> Option<&FlowEdge> {
        match &self.storage {
            FlowGraphStorage::Source(graph) => graph.edges.get(id),
            FlowGraphStorage::Frozen(graph) => graph.edges.get(id),
        }
    }

    /// Iterates over nodes in ascending graph-local identifier order.
    pub fn node_entries(&self) -> impl ExactSizeIterator<Item = (&FlowNodeId, &FlowNode)> + '_ {
        self.node_map_iter()
    }

    fn node_map_iter(&self) -> FlowGraphMapIter<'_, FlowNodeId, FlowNode> {
        match &self.storage {
            FlowGraphStorage::Source(graph) => FlowGraphMapIter::Source(graph.nodes.iter()),
            FlowGraphStorage::Frozen(graph) => FlowGraphMapIter::Frozen(graph.nodes.as_entries().iter()),
        }
    }

    /// Iterates over edges in ascending graph-local identifier order.
    pub fn edge_entries(&self) -> impl ExactSizeIterator<Item = (&FlowEdgeId, &FlowEdge)> + '_ {
        self.edge_map_iter()
    }

    fn edge_map_iter(&self) -> FlowGraphMapIter<'_, FlowEdgeId, FlowEdge> {
        match &self.storage {
            FlowGraphStorage::Source(graph) => FlowGraphMapIter::Source(graph.edges.iter()),
            FlowGraphStorage::Frozen(graph) => FlowGraphMapIter::Frozen(graph.edges.as_entries().iter()),
        }
    }

    /// Iterates over nodes in ascending graph-local identifier order.
    pub fn nodes(&self) -> impl ExactSizeIterator<Item = &FlowNode> + '_ {
        FlowGraphMapValues(self.node_map_iter())
    }

    /// Iterates over edges in ascending graph-local identifier order.
    pub fn edges(&self) -> impl ExactSizeIterator<Item = &FlowEdge> + '_ {
        FlowGraphMapValues(self.edge_map_iter())
    }

    /// Iterates over node identifiers in ascending order.
    pub fn node_ids(&self) -> impl ExactSizeIterator<Item = &FlowNodeId> + '_ {
        FlowGraphMapKeys(self.node_map_iter())
    }

    /// Iterates over edge identifiers in ascending order.
    pub fn edge_ids(&self) -> impl ExactSizeIterator<Item = &FlowEdgeId> + '_ {
        FlowGraphMapKeys(self.edge_map_iter())
    }

    /// Returns the number of graph nodes.
    pub fn node_count(&self) -> usize {
        match &self.storage {
            FlowGraphStorage::Source(graph) => graph.nodes.len(),
            FlowGraphStorage::Frozen(graph) => graph.nodes.len(),
        }
    }

    /// Returns the number of graph edges.
    pub fn edge_count(&self) -> usize {
        match &self.storage {
            FlowGraphStorage::Source(graph) => graph.edges.len(),
            FlowGraphStorage::Frozen(graph) => graph.edges.len(),
        }
    }

    /// Returns the graph entry node, if one is set.
    pub fn entry(&self) -> Option<FlowNodeId> {
        match &self.storage {
            FlowGraphStorage::Source(graph) => graph.entry,
            FlowGraphStorage::Frozen(graph) => graph.entry,
        }
    }

    /// Returns graph exits in semantic source order.
    pub fn exits(&self) -> &[FlowNodeId] {
        match &self.storage {
            FlowGraphStorage::Source(graph) => &graph.exits,
            FlowGraphStorage::Frozen(graph) => &graph.exits,
        }
    }

    /// Adds a node to a mutable source graph.
    pub fn try_add_node(&mut self, kind: FlowNodeKind, range: SourceRange) -> Result<FlowNodeId, FrozenFlowGraphMutationError> {
        let FlowGraphStorage::Source(graph) = &mut self.storage else {
            return Err(FrozenFlowGraphMutationError);
        };
        let id = FlowNodeId(graph.next_node_id);
        graph.next_node_id += 1;
        let transfer_source = FlowTransferSource::from_kind(&kind, range);
        graph.nodes.insert(
            id,
            FlowNode {
                id,
                kind,
                range,
                predecessors: Vec::new(),
                successors: Vec::new(),
            },
        );
        graph.transfer_sources.insert(id, transfer_source);
        Ok(id)
    }

    /// Attaches or overrides the checker-local transfer source for a mutable node.
    pub fn attach_transfer_source(&mut self, node: FlowNodeId, source: FlowTransferSource) -> Result<(), FrozenFlowGraphMutationError> {
        let FlowGraphStorage::Source(graph) = &mut self.storage else {
            return Err(FrozenFlowGraphMutationError);
        };
        graph.transfer_sources.insert(node, source);
        Ok(())
    }

    /// Returns the checker-local transfer source attached to `node`, if any.
    pub fn transfer_source(&self, node: FlowNodeId) -> Option<&FlowTransferSource> {
        match &self.storage {
            FlowGraphStorage::Source(graph) => graph.transfer_sources.get(&node),
            FlowGraphStorage::Frozen(_) => None,
        }
    }

    /// Adds an edge to a mutable source graph.
    pub fn try_add_edge(&mut self, source: FlowNodeId, target: FlowNodeId, predicate: Option<PredicateId>) -> Result<FlowEdgeId, FrozenFlowGraphMutationError> {
        self.add_edge_with_kind(source, target, FlowEdgeKind::Normal, predicate)
    }

    /// Adds a node, returning an error if this graph is frozen.
    pub fn add_node(&mut self, kind: FlowNodeKind, range: SourceRange) -> Result<FlowNodeId, FrozenFlowGraphMutationError> {
        self.try_add_node(kind, range)
    }

    /// Adds a normal edge, returning an error if this graph is frozen.
    pub fn add_edge(&mut self, source: FlowNodeId, target: FlowNodeId, predicate: Option<PredicateId>) -> Result<FlowEdgeId, FrozenFlowGraphMutationError> {
        self.try_add_edge(source, target, predicate)
    }

    /// Adds a typed edge, returning an error if this graph is frozen.
    pub fn add_edge_with_kind(
        &mut self,
        source: FlowNodeId,
        target: FlowNodeId,
        kind: FlowEdgeKind,
        predicate: Option<PredicateId>,
    ) -> Result<FlowEdgeId, FrozenFlowGraphMutationError> {
        let FlowGraphStorage::Source(graph) = &mut self.storage else {
            return Err(FrozenFlowGraphMutationError);
        };
        let id = FlowEdgeId(graph.next_edge_id);
        graph.next_edge_id += 1;
        graph.edges.insert(
            id,
            FlowEdge {
                id,
                source,
                target,
                kind,
                predicate,
            },
        );
        if let Some(s) = graph.nodes.get_mut(&source) {
            s.successors.push(id);
        }
        if let Some(t) = graph.nodes.get_mut(&target) {
            t.predecessors.push(id);
        }
        Ok(id)
    }

    /// Returns mutable access to a source node, or an error for a frozen graph.
    pub fn try_node_mut(&mut self, id: &FlowNodeId) -> Result<Option<&mut FlowNode>, FrozenFlowGraphMutationError> {
        let FlowGraphStorage::Source(graph) = &mut self.storage else {
            return Err(FrozenFlowGraphMutationError);
        };
        Ok(graph.nodes.get_mut(id))
    }

    /// Sets the entry node on a mutable source graph.
    pub fn try_set_entry(&mut self, entry: Option<FlowNodeId>) -> Result<(), FrozenFlowGraphMutationError> {
        let FlowGraphStorage::Source(graph) = &mut self.storage else {
            return Err(FrozenFlowGraphMutationError);
        };
        graph.entry = entry;
        Ok(())
    }

    /// Appends an exit in semantic source order on a mutable source graph.
    pub fn try_push_exit(&mut self, exit: FlowNodeId) -> Result<(), FrozenFlowGraphMutationError> {
        let FlowGraphStorage::Source(graph) = &mut self.storage else {
            return Err(FrozenFlowGraphMutationError);
        };
        graph.exits.push(exit);
        Ok(())
    }

    fn add_source_node(&mut self, kind: FlowNodeKind, range: SourceRange) -> FlowNodeId {
        self.try_add_node(kind, range).expect("source CFG construction uses mutable graph storage")
    }

    fn add_source_edge(&mut self, source: FlowNodeId, target: FlowNodeId, kind: FlowEdgeKind, predicate: Option<PredicateId>) {
        self.add_edge_with_kind(source, target, kind, predicate)
            .expect("source CFG construction uses mutable graph storage");
    }

    fn set_source_entry(&mut self, entry: Option<FlowNodeId>) {
        self.try_set_entry(entry).expect("source CFG construction uses mutable graph storage");
    }

    fn push_source_exit(&mut self, exit: FlowNodeId) {
        self.try_push_exit(exit).expect("source CFG construction uses mutable graph storage");
    }

    /// Checks if this graph contains cycle candidates or loop back-edges.
    pub fn is_acyclic(&self) -> bool {
        !self.nodes().any(|n| matches!(n.kind, FlowNodeKind::LoopHeader)) && !self.edges().any(|e| matches!(e.kind, FlowEdgeKind::BackEdge))
    }

    /// Returns the set of reachable nodes from the entry node.
    pub fn reachable_nodes(&self) -> BTreeSet<FlowNodeId> {
        let mut reachable = BTreeSet::new();
        let Some(entry_id) = self.entry() else {
            return reachable;
        };

        let mut worklist = vec![entry_id];
        reachable.insert(entry_id);

        while let Some(curr) = worklist.pop() {
            if let Some(node) = self.node(&curr) {
                for edge_id in &node.successors {
                    if let Some(edge) = self.edge(edge_id) {
                        if reachable.insert(edge.target) {
                            worklist.push(edge.target);
                        }
                    }
                }
            }
        }

        reachable
    }

    /// Builds a canonical control-flow graph from a callable's body statements.
    pub fn from_statements(statements: &[Statement]) -> Self {
        Self::build_internal(statements, None)
    }

    /// Builds a canonical control-flow graph together with its transient AST transfer attachment.
    pub fn from_statements_with_transfers<'ast>(statements: &'ast [Statement]) -> (Self, ExecutableFlowAttachment<'ast>) {
        let mut attachment = ExecutableFlowAttachment::default();
        let graph = Self::build_internal(statements, Some(&mut attachment));
        (graph, attachment)
    }

    fn build_internal<'ast>(statements: &'ast [Statement], mut attachment: Option<&mut ExecutableFlowAttachment<'ast>>) -> Self {
        let mut graph = FlowGraph::new();
        let r0 = SourceRange { start: 0, end: 0 };
        let entry = graph.add_source_node(FlowNodeKind::Entry, r0);
        graph.set_source_entry(Some(entry));
        if let Some(att) = attachment.as_deref_mut() {
            att.record_node_transfer(entry, FlowTransferOp::Entry);
        }

        let mut builder = CfgBuilder {
            graph,
            loop_stack: Vec::new(),
            attachment,
        };

        let active_tails = builder.build_statements(statements, vec![entry]);

        if !active_tails.is_empty() {
            let exit_node = builder.graph.add_source_node(FlowNodeKind::Exit, r0);
            builder.record_transfer(exit_node, FlowTransferOp::Exit);
            for tail in active_tails {
                builder.graph.add_source_edge(tail, exit_node, FlowEdgeKind::Return, None);
            }
            builder.graph.push_source_exit(exit_node);
        }

        builder.graph
    }
}

struct LoopTarget {
    header: FlowNodeId,
    exit_join: FlowNodeId,
}

struct CfgBuilder<'a, 'ast> {
    graph: FlowGraph,
    loop_stack: Vec<LoopTarget>,
    attachment: Option<&'a mut ExecutableFlowAttachment<'ast>>,
}

impl<'a, 'ast> CfgBuilder<'a, 'ast> {
    fn record_transfer(&mut self, node_id: FlowNodeId, op: FlowTransferOp<'ast>) {
        if let Some(att) = self.attachment.as_deref_mut() {
            att.record_node_transfer(node_id, op);
        }
    }

    fn record_loop_region(&mut self, descriptor: LoopRegionDescriptor) {
        if let Some(att) = self.attachment.as_deref_mut() {
            att.loop_regions.insert(descriptor.header, descriptor);
        }
    }

    #[allow(deprecated)]
    /// Builds flow for a branch or loop body. A lexical block contributes its
    /// statements; any other expression is a single flow expression. Braced
    /// and brace-less bodies therefore share one flow shape.
    fn build_branch_flow(&mut self, branch: &'ast Expr, stmt_idx: usize, incoming: Vec<FlowNodeId>) -> Vec<FlowNodeId> {
        match branch {
            Expr::LexicalBlock(block) => self.build_statements(&block.body, incoming),
            other => self.build_expression_flow(other, other.range(), stmt_idx, incoming),
        }
    }

    fn build_statements(&mut self, statements: &'ast [Statement], mut incoming: Vec<FlowNodeId>) -> Vec<FlowNodeId> {
        for (idx, stmt) in statements.iter().enumerate() {
            if incoming.is_empty() {
                // Statements following unreachable paths
                let unreach_node = self.graph.add_source_node(FlowNodeKind::Unreachable, stmt_range(stmt));
                self.record_transfer(unreach_node, FlowTransferOp::Unreachable);
                incoming = vec![unreach_node];
                continue;
            }

            match stmt {
                Statement::Let(binding) => {
                    let node = self.graph.add_source_node(FlowNodeKind::Statement(idx), binding.range);
                    self.record_transfer(node, FlowTransferOp::Statement(stmt));
                    for prev in incoming {
                        self.graph.add_source_edge(prev, node, FlowEdgeKind::Normal, None);
                    }
                    incoming = vec![node];
                }
                Statement::Return(ret) => {
                    let ret_node = self.graph.add_source_node(FlowNodeKind::Exit, ret.range);
                    self.record_transfer(ret_node, FlowTransferOp::Statement(stmt));
                    for prev in incoming {
                        self.graph.add_source_edge(prev, ret_node, FlowEdgeKind::Return, None);
                    }
                    self.graph.push_source_exit(ret_node);
                    incoming = Vec::new();
                }
                Statement::Throw { expr: _, range } => {
                    let throw_node = self.graph.add_source_node(FlowNodeKind::Throw, *range);
                    self.record_transfer(throw_node, FlowTransferOp::Throw(*range));
                    for prev in incoming {
                        self.graph.add_source_edge(prev, throw_node, FlowEdgeKind::Throw, None);
                    }
                    self.graph.push_source_exit(throw_node);
                    incoming = Vec::new();
                }
                Statement::Break { range } => {
                    if let Some(target) = self.loop_stack.last() {
                        let exit_join = target.exit_join;
                        for prev in incoming {
                            self.graph.add_source_edge(prev, exit_join, FlowEdgeKind::Break, None);
                        }
                    } else {
                        let err_node = self.graph.add_source_node(FlowNodeKind::Exit, *range);
                        self.record_transfer(err_node, FlowTransferOp::Statement(stmt));
                        for prev in incoming {
                            self.graph.add_source_edge(prev, err_node, FlowEdgeKind::Break, None);
                        }
                    }
                    incoming = Vec::new();
                }
                Statement::Continue { range } => {
                    if let Some(target) = self.loop_stack.last() {
                        let header = target.header;
                        for prev in incoming {
                            self.graph.add_source_edge(prev, header, FlowEdgeKind::Continue, None);
                        }
                    } else {
                        let err_node = self.graph.add_source_node(FlowNodeKind::Exit, *range);
                        self.record_transfer(err_node, FlowTransferOp::Statement(stmt));
                        for prev in incoming {
                            self.graph.add_source_edge(prev, err_node, FlowEdgeKind::Continue, None);
                        }
                    }
                    incoming = Vec::new();
                }
                Statement::Semicolon { .. } => {}
                Statement::For(for_stmt) => {
                    let header_node = self.graph.add_source_node(FlowNodeKind::LoopHeader, for_stmt.range);
                    self.record_transfer(
                        header_node,
                        FlowTransferOp::LoopHeader {
                            kind: LoopTransferKind::For,
                            range: for_stmt.range,
                        },
                    );
                    for prev in incoming {
                        self.graph.add_source_edge(prev, header_node, FlowEdgeKind::Normal, None);
                    }

                    let loop_exit_join = self.graph.add_source_node(FlowNodeKind::Join, for_stmt.range);
                    self.record_transfer(loop_exit_join, FlowTransferOp::Join);
                    self.loop_stack.push(LoopTarget {
                        header: header_node,
                        exit_join: loop_exit_join,
                    });

                    // Body statements
                    let body_tails = self.build_branch_flow(&for_stmt.body, idx, vec![header_node]);
                    for tail in body_tails {
                        self.graph.add_source_edge(tail, header_node, FlowEdgeKind::BackEdge, None);
                    }

                    // Loop exit false-branch
                    self.graph.add_source_edge(header_node, loop_exit_join, FlowEdgeKind::FalseBranch, None);

                    self.loop_stack.pop();
                    let back_edges = self
                        .graph
                        .node(&header_node)
                        .map(|n| {
                            n.predecessors
                                .iter()
                                .copied()
                                .filter(|eid| self.graph.edge(eid).is_some_and(|e| e.kind == FlowEdgeKind::BackEdge))
                                .collect()
                        })
                        .unwrap_or_default();
                    self.record_loop_region(LoopRegionDescriptor {
                        header: header_node,
                        condition_node: None,
                        exit_join: loop_exit_join,
                        body_entry: self
                            .graph
                            .node(&header_node)
                            .and_then(|n| n.successors.first().copied())
                            .and_then(|eid| self.graph.edge(&eid))
                            .map(|e| e.target)
                            .filter(|t| *t != loop_exit_join),
                        back_edges,
                        kind: LoopTransferKind::For,
                        range: for_stmt.range,
                    });
                    incoming = vec![loop_exit_join];
                }
                Statement::Expr { expr, range } => {
                    incoming = self.build_expression_flow(expr, *range, idx, incoming);
                }
                #[allow(deprecated)]
                Statement::Function(_)
                | Statement::Class(_)
                | Statement::Data(_)
                | Statement::Trait(_)
                | Statement::Protocol(_)
                | Statement::Impl(_)
                | Statement::TypeAlias(_)
                | Statement::TypeDefinition(_)
                | Statement::Export(_) => {
                    let node = self.graph.add_source_node(FlowNodeKind::Statement(idx), stmt_range(stmt));
                    self.record_transfer(node, FlowTransferOp::Statement(stmt));
                    for prev in incoming {
                        self.graph.add_source_edge(prev, node, FlowEdgeKind::Normal, None);
                    }
                    incoming = vec![node];
                }
            }
        }
        incoming
    }

    fn build_expression_flow(&mut self, expr: &'ast Expr, expr_range: SourceRange, stmt_idx: usize, incoming: Vec<FlowNodeId>) -> Vec<FlowNodeId> {
        match expr {
            Expr::MethodCall(call) => {
                if let Some(res) = self.build_method_call_flow(expr, call, incoming.clone()) {
                    return res;
                }
            }
            Expr::IfLet(if_let) => {
                let cond_node = self.graph.add_source_node(FlowNodeKind::BranchCondition, if_let.range);
                self.record_transfer(cond_node, FlowTransferOp::BranchCondition(expr));
                for prev in incoming {
                    self.graph.add_source_edge(prev, cond_node, FlowEdgeKind::Normal, None);
                }
                let then_tails = self.build_branch_flow(&if_let.then_branch, stmt_idx, vec![cond_node]);
                let else_tails = if let Some(else_branch) = &if_let.else_branch {
                    self.build_branch_flow(else_branch, stmt_idx, vec![cond_node])
                } else {
                    vec![cond_node]
                };

                let mut all_tails = Vec::new();
                all_tails.extend(then_tails);
                all_tails.extend(else_tails);

                if !all_tails.is_empty() {
                    let join_node = self.graph.add_source_node(FlowNodeKind::Join, if_let.range);
                    self.record_transfer(join_node, FlowTransferOp::Join);
                    for tail in all_tails {
                        self.graph.add_source_edge(tail, join_node, FlowEdgeKind::Normal, None);
                    }
                    return vec![join_node];
                }
                return Vec::new();
            }
            Expr::If(if_expr) => {
                let cond_node = self.graph.add_source_node(FlowNodeKind::BranchCondition, if_expr.range);
                self.record_transfer(cond_node, FlowTransferOp::BranchCondition(expr));
                for prev in incoming {
                    self.graph.add_source_edge(prev, cond_node, FlowEdgeKind::Normal, None);
                }
                let then_tails = self.build_branch_flow(&if_expr.then_branch, stmt_idx, vec![cond_node]);
                let else_tails = match &if_expr.else_branch {
                    Some(else_branch) => self.build_branch_flow(else_branch, stmt_idx, vec![cond_node]),
                    None => vec![cond_node],
                };
                let mut all_tails = then_tails;
                all_tails.extend(else_tails);
                if all_tails.is_empty() {
                    return Vec::new();
                }
                let join_node = self.graph.add_source_node(FlowNodeKind::Join, if_expr.range);
                self.record_transfer(join_node, FlowTransferOp::Join);
                for tail in all_tails {
                    self.graph.add_source_edge(tail, join_node, FlowEdgeKind::Normal, None);
                }
                return vec![join_node];
            }
            Expr::While(while_expr) => {
                let header_node = self.graph.add_source_node(FlowNodeKind::LoopHeader, while_expr.range);
                self.record_transfer(
                    header_node,
                    FlowTransferOp::LoopHeader {
                        kind: LoopTransferKind::While,
                        range: while_expr.range,
                    },
                );
                for prev in incoming {
                    self.graph.add_source_edge(prev, header_node, FlowEdgeKind::Normal, None);
                }

                let condition_tails = self.build_expression_flow(&while_expr.condition, while_expr.condition.range(), stmt_idx, vec![header_node]);
                let cond_node = self.graph.add_source_node(FlowNodeKind::BranchCondition, while_expr.condition.range());
                self.record_transfer(cond_node, FlowTransferOp::BranchCondition(&while_expr.condition));
                for tail in condition_tails {
                    self.graph.add_source_edge(tail, cond_node, FlowEdgeKind::Normal, None);
                }

                let loop_exit_join = self.graph.add_source_node(FlowNodeKind::Join, while_expr.range);
                self.record_transfer(loop_exit_join, FlowTransferOp::Join);
                self.loop_stack.push(LoopTarget {
                    header: header_node,
                    exit_join: loop_exit_join,
                });

                let body_tails = self.build_branch_flow(&while_expr.body, stmt_idx, vec![cond_node]);
                for tail in body_tails {
                    self.graph.add_source_edge(tail, header_node, FlowEdgeKind::BackEdge, None);
                }

                self.graph.add_source_edge(cond_node, loop_exit_join, FlowEdgeKind::FalseBranch, None);
                self.loop_stack.pop();
                let back_edges = self
                    .graph
                    .node(&header_node)
                    .map(|n| {
                        n.predecessors
                            .iter()
                            .copied()
                            .filter(|eid| self.graph.edge(eid).is_some_and(|e| e.kind == FlowEdgeKind::BackEdge))
                            .collect()
                    })
                    .unwrap_or_default();
                self.record_loop_region(LoopRegionDescriptor {
                    header: header_node,
                    condition_node: Some(cond_node),
                    exit_join: loop_exit_join,
                    body_entry: self
                        .graph
                        .node(&cond_node)
                        .and_then(|n| n.successors.first().copied())
                        .and_then(|eid| self.graph.edge(&eid))
                        .map(|e| e.target)
                        .filter(|t| *t != loop_exit_join),
                    back_edges,
                    kind: LoopTransferKind::While,
                    range: while_expr.range,
                });
                return vec![loop_exit_join];
            }
            Expr::WhileLet(while_let) => {
                let header_node = self.graph.add_source_node(FlowNodeKind::LoopHeader, while_let.range);
                self.record_transfer(
                    header_node,
                    FlowTransferOp::LoopHeader {
                        kind: LoopTransferKind::WhileLet,
                        range: while_let.range,
                    },
                );
                for prev in incoming {
                    self.graph.add_source_edge(prev, header_node, FlowEdgeKind::Normal, None);
                }

                let cond_node = self.graph.add_source_node(FlowNodeKind::BranchCondition, while_let.range);
                self.record_transfer(cond_node, FlowTransferOp::BranchCondition(expr));
                self.graph.add_source_edge(header_node, cond_node, FlowEdgeKind::Normal, None);

                let loop_exit_join = self.graph.add_source_node(FlowNodeKind::Join, while_let.range);
                self.record_transfer(loop_exit_join, FlowTransferOp::Join);
                self.loop_stack.push(LoopTarget {
                    header: header_node,
                    exit_join: loop_exit_join,
                });

                let body_tails = self.build_branch_flow(&while_let.body, stmt_idx, vec![cond_node]);
                for tail in body_tails {
                    self.graph.add_source_edge(tail, header_node, FlowEdgeKind::BackEdge, None);
                }

                self.graph.add_source_edge(cond_node, loop_exit_join, FlowEdgeKind::FalseBranch, None);
                self.loop_stack.pop();
                let back_edges = self
                    .graph
                    .node(&header_node)
                    .map(|n| {
                        n.predecessors
                            .iter()
                            .copied()
                            .filter(|eid| self.graph.edge(eid).is_some_and(|e| e.kind == FlowEdgeKind::BackEdge))
                            .collect()
                    })
                    .unwrap_or_default();
                self.record_loop_region(LoopRegionDescriptor {
                    header: header_node,
                    condition_node: Some(cond_node),
                    exit_join: loop_exit_join,
                    body_entry: self
                        .graph
                        .node(&cond_node)
                        .and_then(|n| n.successors.first().copied())
                        .and_then(|eid| self.graph.edge(&eid))
                        .map(|e| e.target)
                        .filter(|t| *t != loop_exit_join),
                    back_edges,
                    kind: LoopTransferKind::WhileLet,
                    range: while_let.range,
                });
                return vec![loop_exit_join];
            }
            Expr::LexicalBlock(block) => return self.build_statements(&block.body, incoming),
            Expr::Let(let_expr) => {
                // Like a `let` statement, the head is one binding node; the
                // body continues the flow from it.
                let binding_range: SourceRange = (let_expr.range.start..let_expr.initializer.range().end).into();
                let node = self.graph.add_source_node(FlowNodeKind::Statement(stmt_idx), binding_range);
                self.record_transfer(node, FlowTransferOp::Expr(expr));
                for prev in incoming {
                    self.graph.add_source_edge(prev, node, FlowEdgeKind::Normal, None);
                }
                return self.build_branch_flow(&let_expr.body, stmt_idx, vec![node]);
            }
            _ => {}
        }

        // Ordinary expression
        let node = self.graph.add_source_node(FlowNodeKind::Statement(stmt_idx), expr_range);
        self.record_transfer(node, FlowTransferOp::Expr(expr));
        for prev in incoming {
            self.graph.add_source_edge(prev, node, FlowEdgeKind::Normal, None);
        }
        vec![node]
    }

    fn build_method_call_flow(&mut self, expr: &'ast Expr, call: &'ast MethodCallExpr, incoming: Vec<FlowNodeId>) -> Option<Vec<FlowNodeId>> {
        match call.method.as_str() {
            "ifTrue:ifFalse:" | "ifTrue" if has_labeled_arg(&call.args, "ifFalse") => {
                let then_block = positional_block(&call.args, 0)?;
                let else_block = labeled_block(&call.args, "ifFalse")?;
                let cond_node = self.graph.add_source_node(FlowNodeKind::BranchCondition, call.range);
                self.record_transfer(cond_node, FlowTransferOp::BranchCondition(expr));
                for prev in incoming {
                    self.graph.add_source_edge(prev, cond_node, FlowEdgeKind::Normal, None);
                }

                let then_tails = self.build_statements(&then_block.body, vec![cond_node]);
                let else_tails = self.build_statements(&else_block.body, vec![cond_node]);

                let mut all_tails = Vec::new();
                all_tails.extend(then_tails);
                all_tails.extend(else_tails);

                if !all_tails.is_empty() {
                    let join_node = self.graph.add_source_node(FlowNodeKind::Join, call.range);
                    self.record_transfer(join_node, FlowTransferOp::Join);
                    for tail in all_tails {
                        self.graph.add_source_edge(tail, join_node, FlowEdgeKind::Normal, None);
                    }
                    Some(vec![join_node])
                } else {
                    Some(Vec::new())
                }
            }
            "ifTrue" => {
                let then_block = positional_block(&call.args, 0)?;
                let cond_node = self.graph.add_source_node(FlowNodeKind::BranchCondition, call.range);
                self.record_transfer(cond_node, FlowTransferOp::BranchCondition(expr));
                for prev in incoming {
                    self.graph.add_source_edge(prev, cond_node, FlowEdgeKind::Normal, None);
                }

                let then_tails = self.build_statements(&then_block.body, vec![cond_node]);
                let join_node = self.graph.add_source_node(FlowNodeKind::Join, call.range);
                self.record_transfer(join_node, FlowTransferOp::Join);

                for tail in then_tails {
                    self.graph.add_source_edge(tail, join_node, FlowEdgeKind::Normal, None);
                }
                // False branch directly to join
                self.graph.add_source_edge(cond_node, join_node, FlowEdgeKind::FalseBranch, None);

                Some(vec![join_node])
            }
            "ifFalse" => {
                let else_block = positional_block(&call.args, 0)?;
                let cond_node = self.graph.add_source_node(FlowNodeKind::BranchCondition, call.range);
                self.record_transfer(cond_node, FlowTransferOp::BranchCondition(expr));
                for prev in incoming {
                    self.graph.add_source_edge(prev, cond_node, FlowEdgeKind::Normal, None);
                }

                let else_tails = self.build_statements(&else_block.body, vec![cond_node]);
                let join_node = self.graph.add_source_node(FlowNodeKind::Join, call.range);
                self.record_transfer(join_node, FlowTransferOp::Join);

                for tail in else_tails {
                    self.graph.add_source_edge(tail, join_node, FlowEdgeKind::Normal, None);
                }
                // True branch directly to join
                self.graph.add_source_edge(cond_node, join_node, FlowEdgeKind::TrueBranch, None);

                Some(vec![join_node])
            }
            "whileTrue" => {
                let header_node = self.graph.add_source_node(FlowNodeKind::LoopHeader, call.range);
                self.record_transfer(
                    header_node,
                    FlowTransferOp::LoopHeader {
                        kind: LoopTransferKind::WhileTrueMethod,
                        range: call.range,
                    },
                );
                for prev in incoming {
                    self.graph.add_source_edge(prev, header_node, FlowEdgeKind::Normal, None);
                }

                let cond_node = self.graph.add_source_node(FlowNodeKind::BranchCondition, call.range);
                self.record_transfer(cond_node, FlowTransferOp::BranchCondition(expr));
                self.graph.add_source_edge(header_node, cond_node, FlowEdgeKind::Normal, None);

                let loop_exit_join = self.graph.add_source_node(FlowNodeKind::Join, call.range);
                self.record_transfer(loop_exit_join, FlowTransferOp::Join);
                self.loop_stack.push(LoopTarget {
                    header: header_node,
                    exit_join: loop_exit_join,
                });

                if let Some(body_block) = positional_block(&call.args, 0) {
                    let body_tails = self.build_statements(&body_block.body, vec![cond_node]);
                    for tail in body_tails {
                        self.graph.add_source_edge(tail, header_node, FlowEdgeKind::BackEdge, None);
                    }
                }

                self.graph.add_source_edge(cond_node, loop_exit_join, FlowEdgeKind::FalseBranch, None);
                self.loop_stack.pop();
                let back_edges = self
                    .graph
                    .node(&header_node)
                    .map(|n| {
                        n.predecessors
                            .iter()
                            .copied()
                            .filter(|eid| self.graph.edge(eid).is_some_and(|e| e.kind == FlowEdgeKind::BackEdge))
                            .collect()
                    })
                    .unwrap_or_default();
                self.record_loop_region(LoopRegionDescriptor {
                    header: header_node,
                    condition_node: Some(cond_node),
                    exit_join: loop_exit_join,
                    body_entry: self
                        .graph
                        .node(&cond_node)
                        .and_then(|n| n.successors.first().copied())
                        .and_then(|eid| self.graph.edge(&eid))
                        .map(|e| e.target)
                        .filter(|t| *t != loop_exit_join),
                    back_edges,
                    kind: LoopTransferKind::WhileTrueMethod,
                    range: call.range,
                });
                Some(vec![loop_exit_join])
            }
            _ => None,
        }
    }
}

fn positional_block(args: &[PackItem], index: usize) -> Option<&BlockExpr> {
    match args.get(index)? {
        PackItem::Positional { expr: Expr::Block(block), .. } => Some(block),
        _ => None,
    }
}

fn labeled_block<'a>(args: &'a [PackItem], label_name: &str) -> Option<&'a BlockExpr> {
    for arg in args {
        if let PackItem::Labeled {
            label: telos_ast::ast::PackLabel::Static { text, .. },
            value: Expr::Block(block),
            ..
        } = arg
            && text == label_name
        {
            return Some(block);
        }
    }
    None
}

fn has_labeled_arg(args: &[PackItem], label_name: &str) -> bool {
    args.iter().any(|arg| {
        if let PackItem::Labeled {
            label: telos_ast::ast::PackLabel::Static { text, .. },
            ..
        } = arg
        {
            return text == label_name;
        }
        false
    })
}

#[allow(deprecated)]
fn stmt_range(stmt: &Statement) -> SourceRange {
    match stmt {
        Statement::Function(function) => function.fn_range,
        Statement::Class(c) => c.range,
        Statement::Data(d) => d.range,
        Statement::Trait(t) => t.range,
        Statement::Protocol(p) => p.range,
        Statement::TypeDefinition(t) => t.range,
        Statement::TypeAlias(t) => t.range,
        Statement::Let(l) => l.range,
        Statement::Return(r) => r.range,
        Statement::Expr { range, .. } => *range,
        Statement::For(f) => f.range,
        Statement::Break { range } => *range,
        Statement::Continue { range } | Statement::Semicolon { range } => *range,
        Statement::Throw { range, .. } => *range,
        Statement::Export(e) => e.range,
        Statement::Impl(i) => i.range,
    }
}

#[cfg(test)]
mod frozen_storage_tests {
    use super::*;

    #[test]
    fn frozen_clones_share_storage_and_reject_mutation_while_source_clones_are_isolated() {
        let mut allocations = AllocationBudget::new(4096);
        let nodes = BudgetedSortedMap::from_sorted_entries(Vec::new()).expect("empty node map is ordered");
        let edges = BudgetedSortedMap::from_sorted_entries(Vec::new()).expect("empty edge map is ordered");
        let frozen = FlowGraph::from_budgeted(&mut allocations, nodes, edges, None, Vec::new()).expect("frozen graph allocation");
        let mut frozen_clone = frozen.as_ref().clone();
        let (FlowGraphStorage::Frozen(left), FlowGraphStorage::Frozen(right)) = (&frozen.storage, &frozen_clone.storage) else {
            panic!("imported graph must retain frozen storage after clone");
        };
        assert!(Arc::ptr_eq(left, right));
        assert_eq!(
            frozen_clone.add_node(FlowNodeKind::Entry, SourceRange::default()),
            Err(FrozenFlowGraphMutationError)
        );
        assert_eq!(frozen_clone.try_set_entry(Some(FlowNodeId(0))), Err(FrozenFlowGraphMutationError));
        assert_eq!(frozen_clone.try_push_exit(FlowNodeId(0)), Err(FrozenFlowGraphMutationError));

        let mut source = FlowGraph::new();
        source.add_node(FlowNodeKind::Entry, SourceRange::default()).expect("source graph is mutable");
        let mut source_clone = source.clone();
        source_clone
            .add_node(FlowNodeKind::Exit, SourceRange::default())
            .expect("source clone is mutable");
        assert_eq!(source.node_count(), 1);
        assert_eq!(source_clone.node_count(), 2);
    }

    #[test]
    fn from_statements_with_transfers_assigns_distinct_transfer_ids_on_range_collisions() {
        let shared_range = SourceRange { start: 10, end: 50 };
        let statements = vec![Statement::Expr {
            range: shared_range,
            expr: Expr::While(Box::new(telos_ast::ast::WhileExpr {
                condition: Expr::Boolean {
                    value: true,
                    range: shared_range,
                },
                body: Expr::LexicalBlock(Box::new(telos_ast::ast::LexicalBlock {
                    body: vec![Statement::Expr {
                        range: shared_range,
                        expr: Expr::Boolean {
                            value: false,
                            range: shared_range,
                        },
                    }],
                    range: shared_range,
                })),
                range: shared_range,
            })),
        }];

        let (graph, attachment) = FlowGraph::from_statements_with_transfers(&statements);
        assert_eq!(graph.node_count(), attachment.node_transfers.len());
        assert_eq!(attachment.loop_regions.len(), 1);
        let region = attachment.loop_regions.values().next().expect("loop region recorded");
        assert_eq!(region.kind, LoopTransferKind::While);
        assert!(region.condition_node.is_some());
        assert_ne!(region.header, region.exit_join);
        let (header_op_id, header_op) = attachment.transfer_for_node(region.header).expect("header op");
        let (exit_op_id, exit_op) = attachment.transfer_for_node(region.exit_join).expect("exit op");
        assert_ne!(header_op_id, exit_op_id);
        assert!(matches!(
            header_op,
            FlowTransferOp::LoopHeader {
                kind: LoopTransferKind::While,
                ..
            }
        ));
        assert!(matches!(exit_op, FlowTransferOp::Join));
    }
}
