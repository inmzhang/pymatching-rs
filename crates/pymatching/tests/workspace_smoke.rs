use pymatching::{upstream_commit, Matching};

#[test]
fn safe_crate_exposes_metadata_and_default_matching() {
    assert_eq!(
        upstream_commit(),
        "c60642af5a5b342d633e2e2b818b9fdb9696e828"
    );
    let matching = Matching::default();
    assert_eq!(matching.num_nodes(), 0);
    assert_eq!(matching.num_edges(), 0);
}
