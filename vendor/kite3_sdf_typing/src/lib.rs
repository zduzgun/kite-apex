//! SDF ligand typing for the KITE CNN grid.
//!
//! Molecular graph perception uses the RDKit-based preparation
//! in apex_ga. The geometry module constructs polar sites independently. CNN channel assignments and the voxel grid ABI are preserved.

mod sdf;
mod geometry;
#[cfg(feature = "native-h-relax")]
mod relax;
mod types;

use apex_ga::prepare::mol::{Atom, Bond, Mol};

pub use sdf::{atomic_number, parse_sdf, InAtom, InBond, Ligand};
pub use types::{ligand_channel, xs_radius, LIGAND_CHANNEL_BASE, POLAR_H_CHANNEL, POLAR_H_RADIUS};

use types::{is_heteroatom, smina_covalent_radius};

/// One typed ligand atom, ready to be voxelized: `channel` is the combined 28-channel index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypedAtom {
    pub xyz: [f32; 3],
    pub channel: usize,
    pub radius: f32,
}

/// An atom of the prepared (GNINA-style) ligand, for diagnostics and verification.
#[derive(Clone, Debug)]
pub struct PreparedAtom {
    pub element: u8,
    pub xyz: [f64; 3],
    /// Index (in the input SDF) of the heavy atom this atom is, or the heavy parent of a polar hydrogen.
    pub parent: usize,
    pub atom_index: usize,
    pub is_hydrogen: bool,
    /// The hydrogen was added by the preparation (not present in the input file).
    pub added: bool,
    pub aromatic: bool,
    pub channel: usize,
    pub radius: f32,
}

/// The ligand as GNINA sees it after its own preparation.
#[derive(Clone, Debug)]
pub struct Prepared {
    pub atoms: Vec<PreparedAtom>,
    /// Mean of all atom coordinates (heavy + polar hydrogens), the GNINA grid centre.
    pub center: [f64; 3],
}

impl Ligand {
    /// Complete missing polar sites without displacing supplied atoms.
    /// Preserve explicitly supplied hydrogens and all input indices.
    #[cfg(feature = "native-h-relax")]
    pub fn with_search_hydrogens(&self) -> Result<Self,String> {
        self.relax_polar_h().map(|(m,_,_)|m)
    }

    #[cfg(not(feature = "native-h-relax"))]
    pub fn with_search_hydrogens(&self) -> Result<Self,String> {
        let graph=self.graph()?;
        let p=graph.perceive();
        let (ar,sites,coords,_)=geometry::prepare(&graph,&p)?;
        let mut result=self.clone();
        for ((idx,parent,h),xyz) in sites.into_iter().zip(coords) {
            if !h || idx<self.atoms.len() {continue;}
            let xyz=geometry::search_site(&graph,&ar,parent,xyz);
            let b=result.atoms.len();
            result.atoms.push(InAtom{element:1,symbol:"H".into(),charge:0,xyz});
            result.bonds.push(InBond{a:parent,b,order:1});
        }
        Ok(result)
    }

    fn graph(&self) -> Result<Mol, String> {
        let atoms = self.atoms.iter().map(|a| Atom {
            z: a.element,
            xyz: a.xyz,
            charge: a.charge,
        }).collect();
        let bonds = self.bonds.iter().map(|b| Bond {
            a: b.a, b: b.b, order: b.order,
        }).collect();
        Mol::new(atoms, bonds)
    }

    /// Prepare the ligand in input atom order and add polar hydrogens.
    pub fn prepare(&self) -> Result<Prepared, String> {
        if self.atoms.is_empty() {
            return Err(format!("ligand {:?} has no atoms", self.name));
        }
        let input = self.graph()?;
        let p = input.perceive();
        let n_in = input.len();
        let (aromatic,keep,pos,el)=geometry::prepare(&input,&p)?;
        let m=keep.len();
        if m==0{return Err("empty typed ligand".into());}
        let mut bonded_hd = vec![false; m];
        let mut bonded_het = vec![false; m];
        for a in 0..m {
            for b in (a + 1)..m {
                let d2 = (0..3).map(|c| (pos[a][c] - pos[b][c]).powi(2)).sum::<f64>();
                let lim = 1.1 * (smina_covalent_radius(el[a]) + smina_covalent_radius(el[b]));
                if d2 < lim * lim {
                    if el[b] == 1 {
                        bonded_hd[a] = true;
                    }
                    if el[a] == 1 {
                        bonded_hd[b] = true;
                    }
                    if is_heteroatom(el[b]) {
                        bonded_het[a] = true;
                    }
                    if is_heteroatom(el[a]) {
                        bonded_het[b] = true;
                    }
                }
            }
        }
        let mut atoms = Vec::with_capacity(m);
        let mut sum = [0.0f64; 3];
        for (t, &(k, parent, is_h)) in keep.iter().enumerate() {
            let z = el[t];
            let aromatic = !is_h && aromatic.get(k).copied().unwrap_or(false);
            let channel = ligand_channel(z, aromatic, bonded_hd[t], bonded_het[t]);
            let radius = xs_radius(z);
            for c in 0..3 {
                sum[c] += pos[t][c];
            }
            atoms.push(PreparedAtom {
                element: z,
                xyz: pos[t],
                parent,
                atom_index: k,
                is_hydrogen: is_h,
                added: is_h && k >= n_in,
                aromatic,
                channel,
                radius,
            });
        }
        let center = [sum[0] / m as f64, sum[1] / m as f64, sum[2] / m as f64];
        Ok(Prepared { atoms, center })
    }

    /// Per-atom perception table for diagnostics: input index, element, charge, degree, neighbours with bond
    /// orders, aromatic flag, hybridization, ring membership, implicit hydrogens added.
    pub fn debug_table(&self) -> String {
        let mol = match self.graph() {
            Ok(mol) => mol,
            Err(error) => return format!("Invalid ligand: {error}"),
        };
        let p = mol.perceive();
        let mut s = String::new();
        for i in 0..mol.atoms.len() {
            let nb: Vec<String> = mol.adj[i]
                .iter()
                .map(|&(j, b)| format!("{}{}{}", self.atoms[j].symbol, j + 1, if mol.bonds[b].order == 2 { "=" } else if mol.bonds[b].order == 3 { "#" } else { "-" }))
                .collect();
            s += &format!(
                "{:>3} {:<2} chg={:+} deg={} arom={} hyb={:?} ring={} impH={} nbrs=[{}]\n",
                i + 1,
                self.atoms[i].symbol,
                mol.atoms[i].charge,
                mol.degree(i),
                p.aromatic_atom[i] as u8,
                p.hyb[i],
                p.atom_in_ring[i] as u8,
                p.implicit_h[i],
                nb.join(" ")
            );
        }
        s
    }

    /// Typed ligand atoms (polar hydrogens included as channel 13, radius 0.37) and the GNINA grid centre.
    pub fn typed_atoms(&self) -> Result<(Vec<TypedAtom>, [f32; 3]), String> {
        let prep = self.prepare()?;
        let typed = prep
            .atoms
            .iter()
            .map(|a| TypedAtom { xyz: [a.xyz[0] as f32, a.xyz[1] as f32, a.xyz[2] as f32], channel: a.channel, radius: a.radius })
            .collect();
        let center = [prep.center[0] as f32, prep.center[1] as f32, prep.center[2] as f32];
        if !center.iter().all(|c| c.is_finite()) {
            return Err(format!("ligand {:?}: non-finite coordinates", self.name));
        }
        Ok((typed, center))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_hydrogens_are_never_replaced() {
        let mut t = parse_sdf(TAURINE).unwrap().remove(0).with_search_hydrogens().unwrap();
        assert_eq!(t.atoms.len(),10);
        t.atoms[7].xyz[1]+=0.04;
        let completed=t.with_search_hydrogens().unwrap();
        assert_eq!(completed.bonds.len(),t.bonds.len());
        assert_eq!(completed.atoms.len(),t.atoms.len());
        for (a,b) in t.atoms.iter().zip(&completed.atoms) {assert_eq!(a.xyz,b.xyz);}
    }

    #[cfg(not(feature = "native-h-relax"))]
    #[test]
    fn missing_alcohol_hydrogen_is_a_rigidly_attached_polar_site() {
        let atom=|symbol:&str,element,xyz| InAtom{symbol:symbol.into(),element,xyz,charge:0};
        let lig = Ligand{name:"alcohol".into(),atoms:vec![
            atom("C",6,[-1.51,0.0,0.0]),atom("C",6,[0.0,0.0,0.0]),atom("O",8,[0.52,1.3,0.0])
        ],bonds:vec![InBond{a:0,b:1,order:1},InBond{a:1,b:2,order:1}]};
        let completed=lig.with_search_hydrogens().unwrap();
        assert_eq!(completed.atoms.len(),4);
        assert_eq!(completed.atoms[3].element,1);
        assert_eq!((completed.bonds[2].a,completed.bonds[2].b),(2,3));
        let r2=(0..3).map(|k|(completed.atoms[3].xyz[k]-lig.atoms[2].xyz[k]).powi(2)).sum::<f64>();
        assert!((r2.sqrt()-0.972).abs()<1e-9);
        assert_eq!(completed.with_search_hydrogens().unwrap().atoms.len(),4);
    }

    #[cfg(feature = "native-h-relax")]
    #[test]
    fn fixed_heavy_frame_is_preserved() {
        let atom=|symbol:&str,element,xyz| InAtom{symbol:symbol.into(),element,xyz,charge:0};
        let lig = Ligand{name:"alcohol".into(),atoms:vec![
            atom("C",6,[-1.51,0.0,0.0]),atom("C",6,[0.0,0.0,0.0]),atom("O",8,[0.52,1.3,0.0])
        ],bonds:vec![InBond{a:0,b:1,order:1},InBond{a:1,b:2,order:1}]};
        let completed=lig.with_search_hydrogens().unwrap();
        assert_eq!(completed.atoms.len(),4);
        assert_eq!(completed.atoms[3].element,1);
        assert_eq!((completed.bonds[2].a,completed.bonds[2].b),(2,3));
        let r2=(0..3).map(|k|(completed.atoms[3].xyz[k]-lig.atoms[2].xyz[k]).powi(2)).sum::<f64>();
        assert!((0.8..1.1).contains(&r2.sqrt()));
        for (old,new) in lig.atoms.iter().zip(&completed.atoms){assert_eq!(old.xyz,new.xyz);}
        let retry=lig.with_search_hydrogens().unwrap();
        assert_eq!(completed.atoms[3].xyz,retry.atoms[3].xyz);
        assert_eq!(completed.with_search_hydrogens().unwrap().atoms.len(),4);
    }

    const TAURINE: &str = "KITE3_Pose_1\n  KITE3_RS          3D\n\n  7  6  0  0  0  0  0  0  0  0999 V2000\n   25.4161  141.5403  146.8726 N   0  0  0  0  0  0  0  0  0  0  0  0\n   24.1631  141.5294  146.0540 C   0  0  0  0  0  0  0  0  0  0  0  0\n   23.8638  142.9235  145.5705 C   0  0  0  0  0  0  0  0  0  0  0  0\n   25.1007  143.3493  144.3991 S   0  0  0  0  0  0  0  0  0  0  0  0\n   24.6308  144.6560  143.9538 O   0  0  0  0  0  0  0  0  0  0  0  0\n   26.3089  143.3380  145.2090 O   0  0  0  0  0  0  0  0  0  0  0  0\n   24.9586  142.2674  143.4316 O   0  0  0  0  0  0  0  0  0  0  0  0\n  1  2  1  0  0  0  0\n  2  3  1  0  0  0  0\n  3  4  1  0  0  0  0\n  4  5  2  0  0  0  0\n  4  6  2  0  0  0  0\n  4  7  1  0  0  0  0\nM  CHG  2   1   1   7  -1\nM  END\n$$$$\n";

    #[test]
    fn taurine_pose_keeps_channel_order_and_polar_hydrogens() {
        let lig = &parse_sdf(TAURINE).unwrap()[0];
        let (atoms, center) = lig.typed_atoms().unwrap();
        // 7 heavy atoms + 3 polar hydrogens on N
        assert_eq!(atoms.len(), 10);
        let channels: Vec<usize> = atoms.iter().map(|a| a.channel).collect();
        // N donor, 3x polar H (channel 13), C, C, S, O, O, O
        assert_eq!(channels, vec![22, 13, 13, 13, 15, 15, 25, 23, 23, 23]);
        assert!(atoms.iter().filter(|a| a.channel == 13).all(|a| a.radius == 0.37));
        let got = lig.prepare().unwrap();
        for (axis, coordinate) in center.into_iter().enumerate() {
            let mean = got.atoms.iter().map(|a| a.xyz[axis]).sum::<f64>() / got.atoms.len() as f64;
            assert_eq!(coordinate, mean as f32);
        }
    }
}
