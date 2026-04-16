#![cfg(feature = "sprs")]

use pymatching::Matching;
use sprs::CsMat;

#[test]
fn try_from_csc_check_matrix_builds_matching() {
    let matrix = CsMat::new_csc(
        (2, 3),
        vec![0, 1, 3, 4],
        vec![0, 0, 1, 1],
        vec![1_u8, 1, 1, 1],
    );
    let matching = Matching::try_from(&matrix).unwrap();
    assert_eq!(matching.num_edges(), 3);
}

#[test]
fn try_from_csr_check_matrix_builds_matching() {
    let matrix = CsMat::new((2, 3), vec![0, 2, 4], vec![0, 1, 1, 2], vec![1_u8, 1, 1, 1]);
    let matching = Matching::try_from(&matrix).unwrap();
    assert_eq!(matching.num_edges(), 3);
}
