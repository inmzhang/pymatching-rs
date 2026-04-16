use ndarray::array;
use pymatching::{CheckMatrixOptions, Matching, MatchingError, MergeStrategy};

#[test]
fn builds_graph_from_dense_check_matrix() {
    let check_matrix = array![[1_u8, 1, 0], [0, 1, 1]];
    let matching = Matching::from_check_matrix(
        check_matrix.view(),
        CheckMatrixOptions::new().with_weights(vec![4.0, 3.0, 2.0]),
    )
    .unwrap();

    assert_eq!(matching.num_nodes(), 3);
    assert_eq!(matching.num_edges(), 3);
}

#[test]
fn load_check_matrix_accepts_faults_and_repetition_options() {
    let check_matrix = array![[1_u8, 1, 0], [0, 1, 1]];
    let faults_matrix = array![[1_u8, 0, 1], [0, 1, 1]];

    let mut matching = Matching::default();
    matching
        .load_check_matrix(
            check_matrix.view(),
            CheckMatrixOptions::new()
                .with_faults_matrix(faults_matrix.view())
                .with_merge_strategy(MergeStrategy::Replace)
                .with_repetitions(2)
                .with_timelike_weights(vec![0.5, 1.5])
                .with_measurement_error_probabilities(vec![0.15, 0.25])
                .with_virtual_boundary_node(true),
        )
        .unwrap();

    assert_eq!(matching.num_nodes(), 4);
    assert_eq!(matching.num_edges(), 8);
    assert_eq!(matching.num_fault_ids(), 2);

    let edges = matching.edges();
    assert!(edges.iter().any(|edge| {
        edge.node1 == 0
            && edge.node2 == Some(1)
            && edge.data.fault_ids == vec![1]
            && edge.data.weight == 1.0
    }));
    assert!(edges.iter().any(|edge| {
        edge.node1 == 1
            && edge.node2 == Some(3)
            && edge.data.fault_ids.is_empty()
            && edge.data.weight == 1.5
            && edge.data.error_probability == Some(0.25)
    }));
}

#[test]
fn rejects_invalid_explicit_error_probabilities() {
    let check_matrix = array![[1_u8, 1, 0], [0, 1, 1]];

    let error = Matching::from_check_matrix(
        check_matrix.view(),
        CheckMatrixOptions::new().with_error_probabilities(vec![0.25, 1.2, 0.5]),
    )
    .err()
    .expect("invalid explicit probabilities should be rejected");

    assert_eq!(
        error,
        MatchingError::InvalidProbability { probability: 1.2 }
    );
}

#[test]
fn rejects_invalid_measurement_error_probabilities() {
    let check_matrix = array![[1_u8, 1, 0], [0, 1, 1]];

    let error = Matching::from_check_matrix(
        check_matrix.view(),
        CheckMatrixOptions::new()
            .with_repetitions(2)
            .with_timelike_weights(vec![0.5, 1.5])
            .with_measurement_error_probabilities(vec![0.15, -0.1]),
    )
    .err()
    .expect("invalid measurement probabilities should be rejected");

    assert_eq!(
        error,
        MatchingError::InvalidProbability { probability: -0.1 }
    );
}

#[test]
fn load_check_matrix_failure_leaves_existing_graph_intact() {
    let mut matching = Matching::default();
    matching
        .add_edge(7, 9, pymatching::EdgeData::new(vec![3]).with_weight(2.0))
        .unwrap();

    let duplicate_edges = array![[1_u8, 1], [1, 1]];
    let error = matching
        .load_check_matrix(
            duplicate_edges.view(),
            CheckMatrixOptions::new().with_merge_strategy(MergeStrategy::Disallow),
        )
        .unwrap_err();

    match error {
        MatchingError::Upstream(message) => assert!(message.contains("already exists")),
        other => panic!("expected upstream duplicate-edge failure, got {other:?}"),
    }

    assert_eq!(matching.num_nodes(), 10);
    assert_eq!(matching.num_edges(), 1);
    assert_eq!(matching.edge_data(7, 9).unwrap().fault_ids, vec![3]);
    assert_eq!(matching.edge_data(7, 9).unwrap().weight, 2.0);
}
