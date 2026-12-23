use telos_compiler_artifact::ValidationLimits;
use telos_compiler_artifact::semantic::static_value::{ArtifactStaticSymbolId, ArtifactStaticValueId, StaticPackBackingV1, StaticValueGraphV1, StaticValueV1};

#[test]
fn static_graph_rejects_duplicate_relocated_pack_labels() {
    let graph = StaticValueGraphV1 {
        values: vec![StaticValueV1::Unit, StaticValueV1::Unit],
        strings: vec![],
        symbols: vec!["label".into()],
        tuples: vec![],
        sequences: vec![],
        records: vec![],
        data_values: vec![],
        variant_values: vec![],
        pack_backings: vec![StaticPackBackingV1 {
            positionals: vec![],
            labels: vec![ArtifactStaticSymbolId(0), ArtifactStaticSymbolId(0)],
            labeled_values: vec![ArtifactStaticValueId(0), ArtifactStaticValueId(1)],
        }],
        packs: vec![],
        tuple_lanes: Default::default(),
    };

    let error = graph
        .validate(&ValidationLimits::default())
        .expect_err("duplicate static labels must be rejected");
    assert!(error.to_string().contains("duplicate static pack label"), "unexpected error: {error}");
}

#[test]
fn static_tuple_lane_authority_round_trips_and_rejects_duplicate_labels() {
    use telos_compiler_artifact::semantic::static_value::{ArtifactStaticTupleId, StaticTupleLaneRowsV1, StaticTupleLaneV1};

    let graph = StaticValueGraphV1 {
        values: vec![
            StaticValueV1::Unit,
            StaticValueV1::Bool { value: true },
            StaticValueV1::Tuple { id: ArtifactStaticTupleId(0) },
        ],
        strings: vec![],
        symbols: vec!["named".into()],
        tuples: vec![vec![ArtifactStaticValueId(0), ArtifactStaticValueId(1)]],
        sequences: vec![],
        records: vec![],
        data_values: vec![],
        variant_values: vec![],
        pack_backings: vec![],
        packs: vec![],
        tuple_lanes: StaticTupleLaneRowsV1 {
            rows: vec![StaticTupleLaneV1 {
                tuple: ArtifactStaticTupleId(0),
                positional_len: 1,
                labels: vec![ArtifactStaticSymbolId(0)],
            }],
            present: true,
        },
    };
    graph.validate(&ValidationLimits::default()).expect("valid labeled Tuple graph");
    let bytes = graph.encode().expect("encode V4 static-value graph");
    let decoded = StaticValueGraphV1::decode(&bytes, &ValidationLimits::default()).expect("decode V4 static-value graph");
    assert_eq!(decoded, graph);
    assert!(decoded.tuple_lanes.present);

    let mut hostile = graph;
    hostile.tuples[0].push(ArtifactStaticValueId(0));
    hostile.tuple_lanes.rows[0].labels.push(ArtifactStaticSymbolId(0));
    let error = hostile.validate(&ValidationLimits::default()).expect_err("duplicate Tuple labels must reject");
    assert!(error.to_string().contains("duplicate static Tuple label"), "unexpected error: {error}");
}

#[test]
fn metadata_labeled_tuple_round_trips_through_static_value_graph() {
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::scalar::StaticInt;
    use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeEntry, StaticValueNodeId};

    let mut nodes = (1..=4)
        .map(|value| StaticValueNodeEntry {
            node: StaticValueNode::Int(StaticInt::Small(value)),
            structural_fingerprint: Fingerprint128::ZERO,
        })
        .collect::<Vec<_>>();
    let tuple = StaticValueNode::LabeledTuple {
        positionals: Box::new([StaticValueNodeId(0), StaticValueNodeId(1)]),
        labeled: Box::new([("x".into(), StaticValueNodeId(2)), ("y".into(), StaticValueNodeId(3))]),
    };
    nodes.push(StaticValueNodeEntry {
        node: tuple.clone(),
        structural_fingerprint: Fingerprint128::ZERO,
    });
    let graph = StaticValueGraphV1::from_metadata_nodes(&nodes).unwrap();
    let bytes = graph.encode().unwrap();
    let decoded = StaticValueGraphV1::decode(&bytes, &ValidationLimits::default()).unwrap();
    assert_eq!(decoded.to_metadata_nodes().unwrap()[4].node, tuple);
}

#[test]
fn static_range_sv6_roundtrip_and_hostile_controls() {
    use telos_compiler_artifact::semantic::static_value::{
        STATIC_VALUE_GRAPH_SCHEMA_V5, STATIC_VALUE_GRAPH_SCHEMA_V6, StaticRangeBoundV1, StaticTupleLaneRowsV1,
    };
    let limits = ValidationLimits::default();
    let mut graph = StaticValueGraphV1 {
        values: vec![
            StaticValueV1::Range {
                lower: Some(StaticRangeBoundV1::Int {
                    decimal: "-184467440737095516160000".into(),
                }),
                upper: Some(StaticRangeBoundV1::Float { bits: (-0.0f64).to_bits() }),
                inclusive: true,
            },
            StaticValueV1::Range {
                lower: None,
                upper: None,
                inclusive: false,
            },
            // Non-integral bounds are legitimate Range values, not valid slice keys.
            StaticValueV1::Range {
                lower: None,
                upper: Some(StaticRangeBoundV1::Float { bits: 0.5f64.to_bits() }),
                inclusive: false,
            },
        ],
        tuple_lanes: StaticTupleLaneRowsV1 { rows: vec![], present: true },
        ..Default::default()
    };
    let bytes = graph.encode().unwrap();
    assert_eq!(&bytes[..4], &STATIC_VALUE_GRAPH_SCHEMA_V6.to_le_bytes());
    let decoded = StaticValueGraphV1::decode(&bytes, &limits).unwrap();
    assert_eq!(decoded, graph);
    assert_eq!(decoded.validate(&limits).unwrap().len(), 3);
    let metadata_nodes = decoded.to_metadata_nodes().unwrap();
    assert_eq!(metadata_nodes.len(), 3);
    assert!(matches!(metadata_nodes[0].node, telos_type_meta::static_value::StaticValueNode::Range(_)));
    let roundtripped = StaticValueGraphV1::from_metadata_nodes(&metadata_nodes).unwrap();
    assert_eq!(roundtripped.values, decoded.values);

    let mut downgraded = bytes.clone();
    downgraded[..4].copy_from_slice(&STATIC_VALUE_GRAPH_SCHEMA_V5.to_le_bytes());
    assert!(StaticValueGraphV1::decode(&downgraded, &limits).is_err());
    let mut legacy = StaticValueGraphV1 {
        tuple_lanes: StaticTupleLaneRowsV1 { rows: vec![], present: true },
        ..Default::default()
    }
    .encode()
    .unwrap();
    legacy[..4].copy_from_slice(&STATIC_VALUE_GRAPH_SCHEMA_V5.to_le_bytes());
    assert!(StaticValueGraphV1::decode(&legacy, &limits).is_ok());

    graph.values[0] = StaticValueV1::Range {
        lower: None,
        upper: None,
        inclusive: true,
    };
    assert!(graph.encode().is_err());
    for decimal in ["-0", "00", "+1", "", "1.0", "1e3"] {
        graph.values[0] = StaticValueV1::Range {
            lower: Some(StaticRangeBoundV1::Int { decimal: decimal.into() }),
            upper: None,
            inclusive: false,
        };
        assert!(graph.validate(&limits).is_err(), "malformed Int {decimal:?}");
    }
    graph.values[0] = StaticValueV1::Range {
        lower: Some(StaticRangeBoundV1::Int { decimal: "123456789".into() }),
        upper: None,
        inclusive: false,
    };
    let mut tight = limits;
    tight.max_string_bytes = 4;
    assert!(graph.validate(&tight).is_err(), "Range endpoint must obey string budget");
}
