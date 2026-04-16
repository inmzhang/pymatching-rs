use pymatching::{EdgeData, EdgeRecord, Matching, MatchingError};

#[test]
fn edge_data_defaults_error_probability_to_none() {
    let edge = EdgeData::new(vec![2, 3]).with_weight(1.5);

    assert_eq!(edge.error_probability, None);

    let edge = edge.with_error_probability(0.125);
    assert_eq!(edge.error_probability, Some(0.125));
}

#[test]
fn add_edge_and_boundary_edge_update_graph_counts() {
    let mut matching = Matching::default();
    matching
        .add_edge(
            0,
            1,
            EdgeData::new(vec![2, 3])
                .with_weight(1.5)
                .with_error_probability(0.125),
        )
        .unwrap();
    matching
        .add_boundary_edge(
            0,
            EdgeData::new(vec![5])
                .with_weight(0.75)
                .with_error_probability(0.05),
        )
        .unwrap();

    assert!(matching.has_edge(0, 1));
    assert!(matching.has_boundary_edge(0));
    assert_eq!(matching.num_nodes(), 2);
    assert_eq!(matching.num_edges(), 2);
    assert_eq!(matching.num_fault_ids(), 6);
    assert_eq!(
        matching.boundary_nodes().collect::<Vec<_>>(),
        Vec::<usize>::new()
    );
}

#[test]
fn invalid_error_probability_is_rejected() {
    let mut matching = Matching::default();
    let error = matching
        .add_edge(0, 1, EdgeData::new(vec![0]).with_error_probability(1.5))
        .unwrap_err();

    assert!(matches!(error, MatchingError::InvalidProbability { .. }));
}

#[test]
fn edge_accessors_round_trip_edge_metadata() {
    let mut matching = Matching::default();
    let data = EdgeData::new(vec![0, 2])
        .with_weight(2.5)
        .with_error_probability(0.25);

    matching.add_edge(3, 7, data.clone()).unwrap();

    assert_eq!(matching.edge_data(3, 7).unwrap(), &data);
}

#[test]
fn missing_edge_uses_typed_error_variant() {
    let matching = Matching::default();

    let error = matching.edge_data(1, 9).unwrap_err();

    assert!(matches!(
        error,
        MatchingError::MissingEdge { node1: 1, node2: 9 }
    ));
}

#[test]
fn missing_boundary_edge_uses_typed_error_variant() {
    let matching = Matching::default();

    let error = matching.boundary_edge_data(4).unwrap_err();

    assert!(matches!(
        error,
        MatchingError::MissingBoundaryEdge { node: 4 }
    ));
}

#[test]
fn graph_accessors_round_trip_boundary_and_edge_state() {
    let mut matching = Matching::default();
    let edge = EdgeData::new(vec![1, 4])
        .with_weight(1.25)
        .with_error_probability(0.2);
    let boundary_edge = EdgeData::new(vec![5])
        .with_weight(0.75)
        .with_error_probability(0.1);

    matching.add_edge(2, 5, edge.clone()).unwrap();
    matching
        .add_boundary_edge(2, boundary_edge.clone())
        .unwrap();
    matching.set_boundary_nodes([3, 9]);
    matching.ensure_num_fault_ids(8);

    assert_eq!(matching.boundary().collect::<Vec<_>>(), vec![3, 9]);
    assert_eq!(matching.boundary_nodes().collect::<Vec<_>>(), vec![3, 9]);
    assert_eq!(matching.boundary_edge_data(2).unwrap(), &boundary_edge);
    assert_eq!(matching.num_fault_ids(), 8);
    assert_eq!(matching.num_nodes(), 10);
    assert_eq!(matching.num_detectors(), 8);
    assert_eq!(
        matching.edges(),
        vec![
            EdgeRecord::new(2, Some(5), edge),
            EdgeRecord::new(2, None, boundary_edge),
        ]
    );
}

#[test]
fn edges_follow_upstream_insertion_order() {
    let mut matching = Matching::default();
    let first = EdgeData::new(vec![9])
        .with_weight(1.1)
        .with_error_probability(0.11);
    let boundary = EdgeData::new(vec![4])
        .with_weight(0.7)
        .with_error_probability(0.07);
    let last = EdgeData::new(vec![2])
        .with_weight(3.3)
        .with_error_probability(0.33);

    matching.add_edge(9, 10, first.clone()).unwrap();
    matching.add_boundary_edge(4, boundary.clone()).unwrap();
    matching.add_edge(1, 2, last.clone()).unwrap();

    assert_eq!(
        matching.edges(),
        vec![
            EdgeRecord::new(9, Some(10), first),
            EdgeRecord::new(4, None, boundary),
            EdgeRecord::new(1, Some(2), last),
        ]
    );
}

#[test]
fn duplicate_edge_failures_are_reported_as_upstream_errors() {
    let mut matching = Matching::default();
    let edge = EdgeData::new(vec![1])
        .with_weight(1.0)
        .with_error_probability(0.2);

    matching.add_edge(0, 1, edge.clone()).unwrap();
    let error = matching.add_edge(0, 1, edge).unwrap_err();

    match error {
        MatchingError::Upstream(message) => assert!(message.contains("already exists")),
        other => panic!("expected upstream error, got {other:?}"),
    }
}
