//! Same-input checks of the raw ligand preparation against the original export (RDKit `AddHs` coordinates after the
//! 4-decimal SDF round trip, Meeko `rigid_macrocycles=True` torsion tree): hydrogen coordinates, torsion list,
//! parent-before-child order, moving sets and pose centre, compared as bit patterns.
#[path = "fixtures/raw_expected.rs"]
mod expected;

use apex_ga::prepare::ligand::prepare_ligand;
use apex_ga::pose::PoseArrays;

fn check(sdf: &str, xyz0: &[u64], bj: &[usize], bk: &[usize], order: &[usize], mv_ptr: &[usize], mv_idx: &[usize], center: [u64; 3]) {
    let lig = prepare_ligand(sdf, true).expect("prepare");
    let pose: PoseArrays = lig.topology.pose_arrays();
    let got: Vec<u64> = pose.xyz0.iter().flatten().map(|v| v.to_bits()).collect();
    assert_eq!(got.len(), xyz0.len(), "atom count");
    let first = got.iter().zip(xyz0).position(|(a, b)| a != b);
    assert_eq!(first, None, "first differing coordinate (flat index)");
    assert_eq!(pose.bond_j, bj, "torsion parents");
    assert_eq!(pose.bond_k, bk, "torsion children");
    assert_eq!(pose.order, order, "application order");
    assert_eq!(pose.mv_ptr, mv_ptr);
    assert_eq!(pose.mv_idx, mv_idx);
    assert_eq!(pose.center.map(f64::to_bits), center, "pose centre");
}

#[test]
fn raw_4zxy_ligand_equals_original_preparation() {
    check(include_str!("fixtures/4zxy_query.sdf"), expected::C4ZXY_XYZ0, expected::C4ZXY_BOND_J, expected::C4ZXY_BOND_K,
          expected::C4ZXY_ORDER, expected::C4ZXY_MV_PTR, expected::C4ZXY_MV_IDX, expected::C4ZXY_CENTER);
}

#[test]
fn raw_5tuo_ligand_equals_original_preparation() {
    check(include_str!("fixtures/5tuo_query.sdf"), expected::C5TUO_XYZ0, expected::C5TUO_BOND_J, expected::C5TUO_BOND_K,
          expected::C5TUO_ORDER, expected::C5TUO_MV_PTR, expected::C5TUO_MV_IDX, expected::C5TUO_CENTER);
}
