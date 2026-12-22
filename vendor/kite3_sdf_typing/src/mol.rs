//! Molecular graph and the OpenBabel-style perception GNINA's ligand preparation relies on:
//! rings (SSSR), aromaticity, hybridization and implicit hydrogen counts.
//!
//! GNINA reads a ligand with OpenBabel, calls `AddHydrogens()`, then types atoms from the resulting
//! molecule. Which atoms get hydrogens, and what hybridization they have, is decided by OpenBabel's
//! `atomtyp.txt` tables (INTHYB and IMPVAL). They are re-implemented here as code, in file order
//! ("later matching pattern wins"), for the elements that occur in drug-like ligands.

use std::collections::{HashSet, VecDeque};

#[derive(Clone, Debug)]
pub struct Atom {
    pub z: u8,
    pub xyz: [f64; 3],
    pub charge: i32,
    /// (neighbour atom, bond index) in bond-creation order, like OpenBabel's neighbour iteration.
    pub adj: Vec<(usize, usize)>,
    pub added_h: bool,
}

#[derive(Clone, Debug)]
pub struct Bond {
    pub a: usize,
    pub b: usize,
    pub order: u8,
}

#[derive(Clone, Debug, Default)]
pub struct Mol {
    pub atoms: Vec<Atom>,
    pub bonds: Vec<Bond>,
}

impl Mol {
    pub fn add_atom(&mut self, z: u8, xyz: [f64; 3], charge: i32, added_h: bool) -> usize {
        self.atoms.push(Atom { z, xyz, charge, adj: Vec::new(), added_h });
        self.atoms.len() - 1
    }

    pub fn add_bond(&mut self, a: usize, b: usize, order: u8) -> usize {
        let bi = self.bonds.len();
        self.bonds.push(Bond { a, b, order });
        self.atoms[a].adj.push((b, bi));
        self.atoms[b].adj.push((a, bi));
        bi
    }

    pub fn deg(&self, i: usize) -> usize {
        self.atoms[i].adj.len()
    }

    pub fn z(&self, i: usize) -> u8 {
        self.atoms[i].z
    }

    pub fn order(&self, bi: usize) -> u8 {
        self.bonds[bi].order
    }

    pub fn has_order(&self, i: usize, order: u8) -> bool {
        self.atoms[i].adj.iter().any(|&(_, b)| self.bonds[b].order == order)
    }

    pub fn n_order(&self, i: usize, order: u8) -> usize {
        self.atoms[i].adj.iter().filter(|&&(_, b)| self.bonds[b].order == order).count()
    }
}

/// Everything perceived about a molecule.
#[derive(Clone, Debug)]
pub struct Perception {
    pub rings: Vec<Vec<usize>>,
    pub in_ring: Vec<bool>,
    pub arom: Vec<bool>,
    pub arom_bond: Vec<bool>,
    pub hyb: Vec<u8>,
}

// ----------------------------------------------------------------------------------------------
// Rings
// ----------------------------------------------------------------------------------------------

fn shortest_path_avoiding(mol: &Mol, src: usize, dst: usize, skip_bond: usize) -> Option<Vec<usize>> {
    let n = mol.atoms.len();
    let mut prev = vec![usize::MAX; n];
    let mut seen = vec![false; n];
    let mut q = VecDeque::new();
    seen[src] = true;
    q.push_back(src);
    while let Some(u) = q.pop_front() {
        if u == dst {
            break;
        }
        for &(v, b) in &mol.atoms[u].adj {
            if b == skip_bond || seen[v] {
                continue;
            }
            seen[v] = true;
            prev[v] = u;
            q.push_back(v);
        }
    }
    if !seen[dst] {
        return None;
    }
    let mut path = vec![dst];
    let mut cur = dst;
    while cur != src {
        cur = prev[cur];
        path.push(cur);
    }
    path.reverse();
    Some(path)
}

fn edge_between(mol: &Mol, a: usize, b: usize) -> usize {
    mol.atoms[a].adj.iter().find(|&&(n, _)| n == b).map(|&(_, bi)| bi).expect("edge exists")
}

/// Smallest set of smallest rings (ring atoms in cycle order).
pub fn sssr(mol: &Mol) -> Vec<Vec<usize>> {
    let n = mol.atoms.len();
    let m = mol.bonds.len();
    // connected components
    let mut comp = vec![usize::MAX; n];
    let mut ncomp = 0;
    for s in 0..n {
        if comp[s] != usize::MAX {
            continue;
        }
        let mut stack = vec![s];
        comp[s] = ncomp;
        while let Some(u) = stack.pop() {
            for &(v, _) in &mol.atoms[u].adj {
                if comp[v] == usize::MAX {
                    comp[v] = ncomp;
                    stack.push(v);
                }
            }
        }
        ncomp += 1;
    }
    let cyc = m + ncomp - n;
    if cyc == 0 {
        return Vec::new();
    }
    // candidate cycles: shortest cycle through every bond
    let mut cands: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
    let mut seen: HashSet<Vec<usize>> = HashSet::new();
    for (bi, bd) in mol.bonds.iter().enumerate() {
        if let Some(path) = shortest_path_avoiding(mol, bd.a, bd.b, bi) {
            let mut edges: Vec<usize> = path.windows(2).map(|w| edge_between(mol, w[0], w[1])).collect();
            edges.push(bi);
            edges.sort_unstable();
            if seen.insert(edges.clone()) {
                cands.push((path, edges));
            }
        }
    }
    cands.sort_by(|x, y| x.1.len().cmp(&y.1.len()).then_with(|| x.1.cmp(&y.1)));
    // GF(2) independence over the bond space
    let words = (m + 63) / 64;
    let mut basis: Vec<(Vec<u64>, usize)> = Vec::new(); // (vector, pivot bit)
    let mut rings = Vec::new();
    for (path, edges) in cands {
        let mut v = vec![0u64; words];
        for &e in &edges {
            v[e / 64] |= 1u64 << (e % 64);
        }
        for (bvec, piv) in &basis {
            if v[piv / 64] >> (piv % 64) & 1 == 1 {
                for w in 0..words {
                    v[w] ^= bvec[w];
                }
            }
        }
        let pivot = (0..m).find(|&e| v[e / 64] >> (e % 64) & 1 == 1);
        if let Some(p) = pivot {
            basis.push((v, p));
            rings.push(path);
            if rings.len() == cyc {
                break;
            }
        }
    }
    rings
}

// ----------------------------------------------------------------------------------------------
// Aromaticity
// ----------------------------------------------------------------------------------------------

/// Number of hydrogens an atom would carry if only its element/charge decided (used while the
/// aromatic ring test needs "is this ring N an N-H / N-R donor?").
fn rough_h(mol: &Mol, i: usize) -> usize {
    let a = &mol.atoms[i];
    let target = match a.z {
        6 => 4i32 - a.charge.abs(),
        7 => 3 + a.charge,
        8 => 2 + a.charge,
        16 | 34 => 2 + a.charge,
        15 => 3 + a.charge,
        _ => return 0,
    };
    let used: i32 = a.adj.iter().map(|&(_, b)| mol.bonds[b].order as i32).sum();
    (target - used).max(0) as usize
}

/// pi electrons an atom donates when it belongs to the ring set `inset`; `None` if it cannot be part of
/// an aromatic ring.
fn pi_electrons(mol: &Mol, i: usize, inset: &[bool]) -> Option<u32> {
    let a = &mol.atoms[i];
    let mut ring_double = 0;
    let mut exo_double: Option<u8> = None;
    for &(j, b) in &a.adj {
        match mol.bonds[b].order {
            3 => return None,
            2 => {
                if inset[j] {
                    ring_double += 1;
                } else if exo_double.is_some() {
                    return None;
                } else {
                    exo_double = Some(mol.atoms[j].z);
                }
            }
            _ => {}
        }
    }
    if ring_double > 1 || (ring_double == 1 && exo_double.is_some()) {
        return None;
    }
    let deg = a.adj.len();
    match a.z {
        6 => {
            if ring_double == 1 {
                Some(1)
            } else if let Some(t) = exo_double {
                if matches!(t, 7 | 8 | 16) {
                    Some(0)
                } else {
                    None
                }
            } else if a.charge == -1 && deg + rough_h(mol, i) <= 3 {
                Some(2)
            } else if a.charge == 1 && deg + rough_h(mol, i) <= 3 {
                Some(0)
            } else {
                None
            }
        }
        7 => {
            if ring_double == 1 {
                Some(1)
            } else if exo_double.is_some() {
                None
            } else if a.charge >= 1 {
                None
            } else if a.charge == -1 || deg + rough_h(mol, i) == 3 {
                Some(2)
            } else {
                None
            }
        }
        8 => {
            if ring_double == 1 {
                Some(1)
            } else if exo_double.is_none() && deg == 2 && a.charge == 0 {
                Some(2)
            } else {
                None
            }
        }
        16 | 34 => {
            if ring_double == 1 {
                Some(1)
            } else if exo_double.is_none() && deg == 2 && a.charge == 0 {
                Some(2)
            } else {
                None
            }
        }
        15 => {
            if ring_double == 1 {
                Some(1)
            } else if exo_double.is_none() && deg + rough_h(mol, i) == 3 && a.charge == 0 {
                Some(2)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn is_huckel(e: u32) -> bool {
    e >= 2 && (e - 2) % 4 == 0
}

fn ring_bonds(mol: &Mol, ring: &[usize]) -> Vec<usize> {
    let k = ring.len();
    (0..k).map(|t| edge_between(mol, ring[t], ring[(t + 1) % k])).collect()
}

/// Aromatic atoms and bonds. Candidate sets are single SSSR rings and unions of up to three
/// edge-sharing rings of a ring system (so that fused systems with any Kekule form are recognised).
fn aromaticity(mol: &Mol, rings: &[Vec<usize>]) -> (Vec<bool>, Vec<bool>) {
    let n = mol.atoms.len();
    let mut arom = vec![false; n];
    let mut arom_bond = vec![false; mol.bonds.len()];
    let nr = rings.len();
    let rbonds: Vec<Vec<usize>> = rings.iter().map(|r| ring_bonds(mol, r)).collect();
    // adjacency between rings = share at least one bond
    let shares: Vec<Vec<bool>> = (0..nr)
        .map(|x| (0..nr).map(|y| x != y && rbonds[x].iter().any(|b| rbonds[y].contains(b))).collect())
        .collect();
    let mut subsets: Vec<Vec<usize>> = Vec::new();
    for r in 0..nr {
        if (5..=7).contains(&rings[r].len()) {
            subsets.push(vec![r]);
        }
    }
    for x in 0..nr {
        for y in (x + 1)..nr {
            if shares[x][y] && (5..=7).contains(&rings[x].len()) && (5..=7).contains(&rings[y].len()) {
                subsets.push(vec![x, y]);
                for z in (y + 1)..nr {
                    if (shares[x][z] || shares[y][z]) && (5..=7).contains(&rings[z].len()) {
                        subsets.push(vec![x, y, z]);
                    }
                }
            }
        }
    }
    for sub in subsets {
        let mut inset = vec![false; n];
        for &r in &sub {
            for &a in &rings[r] {
                inset[a] = true;
            }
        }
        let mut e = 0u32;
        let mut ok = true;
        for a in 0..n {
            if inset[a] {
                match pi_electrons(mol, a, &inset) {
                    Some(v) => e += v,
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
        }
        if ok && is_huckel(e) {
            for a in 0..n {
                if inset[a] {
                    arom[a] = true;
                }
            }
            for &r in &sub {
                for &b in &rbonds[r] {
                    arom_bond[b] = true;
                }
            }
        }
    }
    (arom, arom_bond)
}

// ----------------------------------------------------------------------------------------------
// Hybridization (OpenBabel atomtyp.txt INTHYB; later patterns override earlier ones)
// ----------------------------------------------------------------------------------------------

fn nbr_has_pi_other(mol: &Mol, x: usize, except: usize, arom_bond: &[bool]) -> bool {
    mol.atoms[x].adj.iter().any(|&(y, b)| y != except && (mol.bonds[b].order >= 2 || arom_bond[b]))
}

pub fn hybridization(mol: &Mol, arom: &[bool], arom_bond: &[bool]) -> Vec<u8> {
    let n = mol.atoms.len();
    let mut hyb = vec![3u8; n];
    for i in 0..n {
        let a = &mol.atoms[i];
        let deg = a.adj.len();
        let dbl = mol.n_order(i, 2);
        let tri = mol.n_order(i, 3);
        let mut h = 3u8;
        match a.z {
            6 => {
                if arom[i] || dbl > 0 {
                    h = 2;
                }
                if tri > 0 || dbl >= 2 {
                    h = 1;
                }
            }
            7 => {
                if arom[i]
                    || dbl > 0
                    || a.adj.iter().any(|&(x, _)| {
                        matches!(mol.atoms[x].z, 6 | 7 | 8) && nbr_has_pi_other(mol, x, i, arom_bond)
                    })
                {
                    h = 2;
                }
                if deg <= 3 && a.adj.iter().any(|&(x, _)| arom[x]) {
                    h = 2;
                }
                if tri > 0 || (deg == 2 && dbl == 2) {
                    h = 1;
                }
            }
            8 => {
                if arom[i]
                    || dbl > 0
                    || a.adj.iter().any(|&(x, _)| {
                        matches!(mol.atoms[x].z, 6 | 7 | 8) && nbr_has_pi_other(mol, x, i, arom_bond)
                    })
                {
                    h = 2;
                }
                // carboxylate-like [#8D1][#6][#8D1]
                if deg == 1 {
                    let c = a.adj[0].0;
                    if mol.atoms[c].z == 6 && mol.atoms[c].adj.iter().filter(|&&(o, _)| o != i && mol.atoms[o].z == 8 && mol.deg(o) == 1).count() >= 1 {
                        h = 2;
                    }
                }
                if tri > 0 {
                    h = 1;
                }
            }
            16 => {
                if arom[i] || (deg == 1 && dbl > 0) {
                    h = 2;
                }
                if deg == 6 {
                    h = 6;
                }
            }
            15 => {
                if deg == 1 && dbl > 0 {
                    h = 2;
                }
                let val: u32 = a.adj.iter().map(|&(_, b)| mol.bonds[b].order as u32).sum();
                if deg == 5 || val == 5 {
                    h = 5;
                }
            }
            5 => {
                h = if deg == 4 { 3 } else { 2 };
            }
            _ => {}
        }
        hyb[i] = h;
    }
    hyb
}

// ----------------------------------------------------------------------------------------------
// Implicit valence (OpenBabel atomtyp.txt IMPVAL; later patterns override earlier ones)
// ----------------------------------------------------------------------------------------------

/// Total number of neighbours (explicit + implicit hydrogens) OpenBabel expects for the atom, or
/// `None` if no IMPVAL pattern applies (then no hydrogens are added).
pub fn implicit_valence(mol: &Mol, i: usize, p: &Perception) -> Option<usize> {
    let a = &mol.atoms[i];
    let deg = a.adj.len();
    let hyb = p.hyb[i];
    let ar = false; // aromaticity is not yet perceived when OpenBabel evaluates IMPVAL (see perceive())
    let ch = a.charge;
    let dbl = mol.n_order(i, 2);
    let tri = mol.n_order(i, 3);
    let in_ring = p.in_ring[i];
    let mut v: Option<usize> = None;
    match a.z {
        1 => {}
        5 => {
            v = Some(3);
            if ch == 1 {
                v = Some(2);
            }
            if ch == -1 {
                v = Some(4);
            }
        }
        6 => {
            if hyb == 3 {
                v = Some(4);
            }
            if hyb == 2 {
                v = Some(3);
            }
            if hyb == 1 {
                v = Some(2);
            }
            if ch == 1 {
                v = Some(match hyb {
                    3 => 3,
                    2 => 2,
                    _ => 1,
                });
                if dbl > 0 {
                    v = Some(2);
                }
                if tri > 0 {
                    v = Some(1);
                }
            }
            if ch == -1 {
                v = Some(match hyb {
                    3 => 3,
                    2 => 2,
                    _ => 1,
                });
            }
        }
        7 => {
            if ar {
                v = Some(2);
                if ch == 1 {
                    v = Some(3);
                }
            } else {
                if hyb == 3 {
                    v = Some(3);
                    if ch == 1 {
                        v = Some(4);
                    }
                }
                if hyb == 2 {
                    v = Some(3);
                }
                if deg == 1 && hyb == 1 {
                    v = Some(1);
                }
                if deg == 2 && hyb == 1 {
                    v = Some(2);
                }
                // N bonded to a terminal oxygen (N-oxide, hydroxylamine): [$(N([OD1])*)]
                if a.adj.iter().any(|&(o, _)| mol.atoms[o].z == 8 && mol.deg(o) == 1) && deg >= 2 {
                    v = Some(3);
                }
                // amide-type N-C=O with aliphatic carbonyl carbon
                if a.adj.iter().any(|&(c, b)| {
                    mol.atoms[c].z == 6
                        && true
                        && mol.bonds[b].order == 1
                        && mol.atoms[c].adj.iter().any(|&(o, bb)| o != i && mol.atoms[o].z == 8 && mol.bonds[bb].order == 2)
                }) {
                    v = Some(3);
                }
                // nitro-like N(~O)~O with two terminal oxygens
                if a.adj.iter().filter(|&&(o, _)| mol.atoms[o].z == 8 && mol.deg(o) == 1).count() >= 2 {
                    v = Some(3);
                }
                // amidine N-C=N, both nitrogens outside rings
                if !in_ring
                    && a.adj.iter().any(|&(c, _)| {
                        mol.atoms[c].z == 6
                            && true
                            && mol.atoms[c].adj.iter().any(|&(n2, bb)| n2 != i && mol.atoms[n2].z == 7 && !p.in_ring[n2] && mol.bonds[bb].order == 2)
                    })
                {
                    v = Some(3);
                }
                if dbl > 0 {
                    v = Some(2);
                }
                // [Nr0]=C[Nr0]
                if !in_ring
                    && a.adj.iter().any(|&(c, b)| {
                        mol.bonds[b].order == 2
                            && mol.atoms[c].z == 6
                            && mol.atoms[c].adj.iter().any(|&(n2, _)| n2 != i && mol.atoms[n2].z == 7 && !p.in_ring[n2])
                    })
                {
                    v = Some(2);
                }
                // [N+r0]=C[Nr0]
                if ch == 1
                    && !in_ring
                    && a.adj.iter().any(|&(c, b)| {
                        mol.bonds[b].order == 2
                            && mol.atoms[c].z == 6
                            && mol.atoms[c].adj.iter().any(|&(n2, _)| n2 != i && mol.atoms[n2].z == 7 && !p.in_ring[n2])
                    })
                {
                    v = Some(3);
                }
                if ch == -1 && deg == 1 && dbl > 0 {
                    v = Some(1);
                }
                if ch == -1 && hyb == 1 {
                    v = Some(1);
                }
                if ch == -1 {
                    v = Some(2);
                }
                if ch == -1 && dbl > 0 {
                    v = Some(1);
                }
                if ch == 1 && tri > 0 {
                    v = Some(2);
                }
                if ch == 1 && dbl > 0 {
                    v = Some(3);
                }
                if ch == 1 && dbl >= 2 {
                    v = Some(2);
                }
            }
        }
        8 => {
            v = Some(2);
            if ch == -1 {
                v = Some(1);
            }
            if ch <= -2 {
                v = Some(0);
            }
            if ch == 1 {
                v = Some(3);
            }
            if dbl > 0 {
                v = Some(1);
            }
            if ch == 1 && hyb == 1 {
                v = Some(1);
            }
            if tri > 0 {
                v = Some(1);
            }
        }
        9 | 17 | 35 | 53 => {
            if deg == 0 {
                v = Some(if ch == -1 { 0 } else { 1 });
            }
        }
        14 => {
            v = Some(4);
            if dbl > 0 {
                v = Some(3);
            }
        }
        15 => {
            if deg == 4 {
                v = Some(4);
            }
            if deg == 3 || deg == 2 {
                v = Some(3);
            }
            if deg == 1 || deg == 0 {
                v = Some(3);
            }
            if mol.atoms[i].adj.iter().any(|&(c, b)| mol.bonds[b].order == 2 && mol.atoms[c].z == 6) {
                v = Some(2);
            }
            if mol.atoms[i].adj.iter().any(|&(c, b)| mol.bonds[b].order == 2 && mol.atoms[c].z == 8) {
                v = Some(4);
            }
            if mol.atoms[i].adj.iter().filter(|&&(c, b)| mol.bonds[b].order == 2 && mol.atoms[c].z == 8).count() >= 2 {
                v = Some(3);
            }
            if tri > 0 {
                v = Some(1);
            }
        }
        16 => {
            v = Some(2);
            if deg == 1 && dbl > 0 {
                v = Some(1);
            }
            let dbl_o = mol.atoms[i].adj.iter().filter(|&&(c, b)| mol.bonds[b].order == 2 && mol.atoms[c].z == 8).count();
            if deg == 3 && dbl_o == 2 && mol.atoms[i].adj.iter().any(|&(c, b)| mol.bonds[b].order == 1 && mol.atoms[c].z == 8) {
                v = Some(4);
            }
            if deg == 2 && dbl_o == 1 && mol.atoms[i].adj.iter().any(|&(c, b)| mol.bonds[b].order == 1 && mol.atoms[c].z == 8) {
                v = Some(3);
            }
            if deg == 1 && ch == -1 {
                v = Some(1);
            }
        }
        _ => {}
    }
    v
}

/// Hydrogens OpenBabel's `AddHydrogens` would add to atom `i`.
pub fn implicit_h(mol: &Mol, i: usize, p: &Perception) -> usize {
    match implicit_valence(mol, i, p) {
        Some(v) => v.saturating_sub(mol.deg(i)),
        None => 0,
    }
}

/// Full perception on the current molecule.
pub fn perceive(mol: &Mol) -> Perception {
    let n = mol.atoms.len();
    let rings = sssr(mol);
    let mut in_ring = vec![false; n];
    for r in &rings {
        for &a in r {
            in_ring[a] = true;
        }
    }
    let (arom, arom_bond) = aromaticity(mol, &rings);
    // OpenBabel evaluates the INTHYB / IMPVAL tables before aromaticity is perceived (measured against GNINA:
    // an aromatic N-H receives its hydrogen), so those tables see no aromatic atoms. The aromatic flags are
    // only used afterwards, for the carbon atom types.
    let none_atom = vec![false; n];
    let none_bond = vec![false; mol.bonds.len()];
    let hyb = hybridization(mol, &none_atom, &none_bond);
    Perception { rings, in_ring, arom, arom_bond, hyb }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(n: usize, doubles: &[usize], z: &[u8]) -> Mol {
        let mut m = Mol::default();
        for k in 0..n {
            m.add_atom(z[k], [k as f64, 0.0, 0.0], 0, false);
        }
        for k in 0..n {
            let o = if doubles.contains(&k) { 2 } else { 1 };
            m.add_bond(k, (k + 1) % n, o);
        }
        m
    }

    #[test]
    fn benzene_is_aromatic_with_two_kekule_forms() {
        for dbl in [[0usize, 2, 4], [1, 3, 5]] {
            let m = ring(6, &dbl, &[6; 6]);
            let p = perceive(&m);
            assert!(p.arom.iter().all(|&a| a), "{:?}", dbl);
        }
    }

    #[test]
    fn cyclohexene_and_pyrrole_like_rings() {
        let m = ring(6, &[0], &[6; 6]);
        assert!(!perceive(&m).arom.iter().any(|&a| a));
        // furan: O + two C=C
        let f = ring(5, &[1, 3], &[8, 6, 6, 6, 6]);
        assert!(perceive(&f).arom.iter().all(|&a| a));
        // cyclopentadiene is not aromatic
        let cp = ring(5, &[1, 3], &[6; 5]);
        assert!(!perceive(&cp).arom.iter().any(|&a| a));
    }

    #[test]
    fn naphthalene_both_kekule_forms() {
        // atoms 0..5 ring A, 4 and 5 shared with ring B (6..9)
        for variant in 0..2 {
            let mut m = Mol::default();
            for k in 0..10 {
                m.add_atom(6, [k as f64, 0.0, 0.0], 0, false);
            }
            // two valid Kekule forms; in the second one the fusion atoms 4 and 5 are double-bonded OUT of
            // ring B (and ring A for atom 4), so only the fused-system test can recognise it
            let (kek_a, kek_b): (Vec<(usize, usize)>, Vec<(usize, usize)>) = if variant == 0 {
                (vec![(0, 1), (2, 3), (4, 5)], vec![(6, 7), (8, 9)])
            } else {
                (vec![(1, 2), (3, 4), (5, 0)], vec![(6, 7), (8, 9)])
            };
            let dbl: HashSet<(usize, usize)> = kek_a.into_iter().chain(kek_b).collect();
            let edges = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0), (5, 6), (6, 7), (7, 8), (8, 9), (9, 4)];
            for &(a, b) in &edges {
                let o = if dbl.contains(&(a, b)) || dbl.contains(&(b, a)) { 2 } else { 1 };
                m.add_bond(a, b, o);
            }
            let p = perceive(&m);
            assert!(p.arom.iter().all(|&a| a), "variant {variant}");
        }
    }
}
