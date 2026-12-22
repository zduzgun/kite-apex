//! Hydrogen placement exactly as OpenBabel's `OBMol::AddHydrogens()` does it for a 3D molecule
//! (`OBBuilder::GetNewBondVector`, 3D branch), because GNINA centres the CNN grid on the mean of ALL
//! ligand atoms including the polar hydrogens OpenBabel adds.
//!
//! Hydrogens are added atom by atom in index order, and every new hydrogen immediately becomes a
//! neighbour of its parent. Later placements (torsion reference = "last neighbour of the neighbour")
//! therefore depend on hydrogens placed earlier on other atoms, including C-H hydrogens that are
//! deleted afterwards. Neighbour order is bond-creation order.

use crate::mol::Mol;

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: V3) -> V3 {
    let n = norm(a);
    if n == 0.0 {
        a
    } else {
        mul(a, 1.0 / n)
    }
}

/// OpenBabel covalent radii (Angstrom) used for the new X-H bond length.
fn ob_covalent_radius(z: u8) -> f64 {
    match z {
        1 => 0.31,
        5 => 0.84,
        6 => 0.76,
        7 => 0.71,
        8 => 0.66,
        9 => 0.57,
        14 => 1.11,
        15 => 1.07,
        16 => 1.05,
        17 => 1.02,
        34 => 1.20,
        35 => 1.20,
        53 => 1.39,
        _ => 0.76,
    }
}

/// `CorrectedBondRad`: covalent radius scaled by 0.95 (sp2) or 0.90 (sp).
fn corrected_bond_radius(z: u8, hyb: u8) -> f64 {
    let r = ob_covalent_radius(z);
    match hyb {
        2 => r * 0.95,
        1 => r * 0.90,
        _ => r,
    }
}

/// X-H bond length OpenBabel uses when it adds a hydrogen to an atom of element `z`.
pub fn xh_bond_length(z: u8, hyb: u8) -> f64 {
    corrected_bond_radius(1, 0) + corrected_bond_radius(z, hyb)
}

fn is_carboxyl_oxygen(mol: &Mol, atom: usize) -> bool {
    if mol.z(atom) != 8 || mol.deg(atom) != 1 {
        return false;
    }
    let c = mol.atoms[atom].adj[0].0;
    mol.z(c) == 6 && mol.atoms[c].adj.iter().filter(|&&(o, _)| mol.z(o) == 8 && mol.deg(o) == 1).count() >= 2
}

/// Position of a new hydrogen on `atom` (3D branch of `OBBuilder::GetNewBondVector`).
/// `None` where OpenBabel falls back to a random direction (no reproducible reference).
pub fn new_h_position(mol: &Mol, atom: usize, hyb: &[u8], length: f64) -> Option<V3> {
    let p = mol.atoms[atom].xyz;
    let deg = mol.deg(atom);
    let h = hyb[atom];
    let newbond: V3 = match deg {
        0 => return Some(add(p, [length, 0.0, 0.0])),
        1 => {
            let nbr = mol.atoms[atom].adj[0].0;
            let bond1_raw = sub(p, mol.atoms[nbr].xyz);
            let mut bond2 = [0.0; 3];
            let carboxyl = is_carboxyl_oxygen(mol, atom);
            if hyb[nbr] != 1 {
                for &(nbr2, _) in &mol.atoms[nbr].adj {
                    if nbr2 == atom {
                        continue;
                    }
                    bond2 = sub(mol.atoms[nbr].xyz, mol.atoms[nbr2].xyz);
                    if carboxyl && mol.z(nbr2) == 8 {
                        break;
                    }
                }
            }
            let bond1 = unit(bond1_raw);
            let v1 = cross(bond1, bond2);
            if norm(bond2) == 0.0 || norm(v1) == 0.0 {
                return None;
            }
            let v2 = unit(cross(bond1, v1));
            match h {
                2 => sub(bond1, mul(v2, (60.0f64).to_radians().tan())),
                3 => sub(bond1, mul(v2, (180.0f64 - 109.471).to_radians().tan())),
                1 | 4 | 5 => bond1,
                6 => sub(bond1, mul(v2, 1.0e12)),
                _ => return None,
            }
        }
        2 => {
            let n1 = mol.atoms[atom].adj[0].0;
            let n2 = mol.atoms[atom].adj[1].0;
            let b1 = unit(sub(p, mol.atoms[n1].xyz));
            let b2 = unit(sub(p, mol.atoms[n2].xyz));
            let v1 = unit(add(b1, b2));
            match h {
                2 => v1,
                3 => {
                    let v2 = unit(cross(b1, b2));
                    add(v2, mul(v1, (2.0f64).sqrt() / 2.0))
                }
                6 => cross(b1, b2),
                _ => return None,
            }
        }
        3 => {
            let b: Vec<V3> = (0..3).map(|k| unit(sub(p, mol.atoms[mol.atoms[atom].adj[k].0].xyz))).collect();
            match h {
                3 => add(add(b[0], b[1]), b[2]),
                4 => b[2],
                5 => {
                    let v1 = unit(cross(b[0], b[2]));
                    add(v1, mul(b[2], (30.0f64).to_radians().tan()))
                }
                6 => b[0],
                _ => return None,
            }
        }
        4 => {
            let b: Vec<V3> = (0..4).map(|k| unit(sub(p, mol.atoms[mol.atoms[atom].adj[k].0].xyz))).collect();
            match h {
                6 => b[1],
                5 => {
                    let v1 = unit(cross(b[0], b[2]));
                    add(mul(v1, -1.0), mul(b[2], (30.0f64).to_radians().tan()))
                }
                _ => return None,
            }
        }
        5 => {
            if h == 6 {
                unit(sub(p, mol.atoms[mol.atoms[atom].adj[2].0].xyz))
            } else {
                return None;
            }
        }
        _ => return None,
    };
    if norm(newbond) == 0.0 || !newbond.iter().all(|v| v.is_finite()) {
        return None;
    }
    Some(add(p, mul(unit(newbond), length)))
}

/// A deterministic stand-in for OpenBabel's random fallback: a direction perpendicular to the first bond
/// (or the x axis for an isolated atom). Parity with GNINA is impossible here because OpenBabel is random.
pub fn fallback_h_position(mol: &Mol, atom: usize, length: f64) -> V3 {
    let p = mol.atoms[atom].xyz;
    let d = if mol.deg(atom) == 0 {
        [1.0, 0.0, 0.0]
    } else {
        let b = unit(sub(p, mol.atoms[mol.atoms[atom].adj[0].0].xyz));
        let trial = if b[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let perp = unit(cross(b, trial));
        unit(add(mul(b, 0.3333), mul(perp, 0.9428)))
    };
    add(p, mul(d, length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nh_length_is_openbabel_value() {
        assert!((xh_bond_length(7, 3) - 1.02).abs() < 1e-12);
        assert!((xh_bond_length(8, 3) - 0.97).abs() < 1e-12);
        assert!((xh_bond_length(6, 2) - (0.31 + 0.76 * 0.95)).abs() < 1e-12);
    }

    #[test]
    fn methane_like_carbon_gets_tetrahedral_hydrogens() {
        // C with one heavy neighbour (X), neighbour has another neighbour (Y) for the torsion reference
        let mut m = Mol::default();
        let y = m.add_atom(6, [-1.5, 0.9, 0.0], 0, false);
        let x = m.add_atom(6, [0.0, 0.0, 0.0], 0, false);
        let c = m.add_atom(6, [1.4, 0.3, 0.2], 0, false);
        m.add_bond(y, x, 1);
        m.add_bond(x, c, 1);
        let hyb = vec![3u8; 3];
        let len = xh_bond_length(6, 3);
        let mut hs = Vec::new();
        for _ in 0..3 {
            let pos = new_h_position(&m, c, &hyb, len).expect("placed");
            let h = m.add_atom(1, pos, 0, true);
            m.add_bond(c, h, 1);
            hs.push(h);
        }
        // all four substituent directions pairwise ~109.47 degrees
        let dirs: Vec<V3> = m.atoms[c].adj.iter().map(|&(n, _)| unit(sub(m.atoms[n].xyz, m.atoms[c].xyz))).collect();
        for i in 0..4 {
            for j in (i + 1)..4 {
                let ang = dot(dirs[i], dirs[j]).acos().to_degrees();
                assert!((ang - 109.47).abs() < 0.5, "angle {i}-{j} = {ang}");
            }
        }
    }
}
