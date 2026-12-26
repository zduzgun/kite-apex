//! PDB nomenclature for the GNINA arm. These are search features, not
//! formal protonation assignments. Explicit H, ionization and unknown
//! residues keep the structural perception path.
pub fn donor(res: &str, name: &str, z: u8) -> Option<bool> {
    let yes = match (z, res, name) {
        // Modified purines, hydroxyarginine, amides and peptide nitrogens.
        (7, "2KA", "N1" | "N9") | (7, "HRG", "NE" | "NH1") => true,
        (7, "B12", "N59") | (7, "UNK", "N") => true,
        (7, "CRO", "N1") | (7,"YCC","N1"|"N2") => true,
        (8,"YCC","O1") => false,
        (8,"Y9E","O12") => true,
        (7, "NAG" | "NDG" | "NGA", "N2") => true,
        (7, "SEP" | "TPO" | "PTR" | "FME" | "MSE" | "CSO" | "CSD" | "CSS" |
            "NLE" | "CME" | "ELY" | "HRG", "N") => true,
        (7, "FAD" | "FMN", "N3") => true,
        (7, "GMP" | "GDP" | "GTP" | "GCP" | "5GP", "N1" | "N2") => true,
        (7, "COA", "N4P" | "N8P") | (7, "ANP", "N3B") => true,
        (8, "SER", "OG") | (8, "THR", "OG1") | (8, "TYR", "OH") => true,
        (8, "SEP" | "TPO" | "PTR", "O1P" | "O2P" | "O3P") => false,
        (8, "SO3" | "SO4" | "PO4", "O1" | "O2" | "O3" | "O4") => false,
        (8, "ADP" | "GDP" | "CDP" | "UDP", "O2A" | "O2B" | "O3B") => true,
        (8, "ATP" | "GTP" | "CTP" | "UTP" | "ANP" | "GCP", "O2A" | "O2B" | "O2G" | "O3G") => true,
        (8, "ADP" | "GDP" | "CDP" | "UDP" | "ATP" | "GTP" | "CTP" |
            "UTP" | "ANP" | "GCP", "O1A" | "O1B" | "O1G") => false,
        // Inositol phosphate: distinguish terminal OH from bridging oxygens.
        (8, "5AI", "O03" | "O04" | "O05" | "O07" | "O10" | "O12") => true,
        (8, "CDL", "OB3" | "OB4") => false,
        (8, "5GP", "OP2" | "OP3") => true,
        (8, "FAD", "O2A" | "O2P") => true,
        (8, "FMN" | "PLP", "O2P" | "O3P") => true,
        (8, "FAD" | "FMN" | "PLP", "O1P") | (8, "PLP", "O4A") => false,
        (8, "NAD" | "NAP" | "NDP", "O2A") | (8, "NDP", "O2N") => true,
        (8, "NAD" | "NAP", "O2N") | (8, "NAD" | "NAP" | "NDP", "O1A" | "O1N" | "O1X") => false,
        (8, "NAP" | "NDP", "O2X" | "O3X") => true,
        (8, "COA", "O2A" | "O5A" | "O8A" | "O9A") | (8, "SAH", "OXT") => true,
        _ => return None,
    };
    Some(yes)
}

pub fn aromatic(res: &str, atom: &str) -> Option<bool> {
    match (res, atom) {
        ("CRO","C1"|"C2"|"CA2")|("YCC","C1"|"C2"|"C3"|"C4"|"C5"|"C6")=>Some(false),
        ("NAD" | "NAP" | "NDP", "C2N" | "C3N" | "C4N" | "C5N" | "C6N") => Some(res != "NDP"),
        ("FAD" | "FMN", "C6" | "C7" | "C8" | "C9") => Some(true),
        ("HEA", "CHA" | "CHB" | "CHC" | "CHD" | "C1A" | "C2A" | "C3A" | "C4A" |
             "C1B" | "C4B" | "C1C" | "C2C" | "C3C" | "C4C" | "C1D" | "C4D") => Some(true),
        ("HEA", "C2B" | "C3B" | "C2D" | "C3D") => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chemical_roles_are_scoped_by_component_and_element() {
        assert_eq!(donor("NAG", "N2", 7), Some(true));
        assert_eq!(donor("NAG", "N2", 8), None);
        assert_eq!(donor("ATP", "O2B", 8), Some(true));
        assert_eq!(donor("SO4", "O2", 8), Some(false));
        assert_eq!(donor("UNK", "O2B", 8), None);
        assert_ne!(aromatic("NAP", "C2N"), aromatic("NDP", "C2N"));
    }
}

// Almost overlapping heteroatoms occur in some experimental structures.
// Only the GNINA compatibility channels use this proximity convention.
// No inferred hydrogen is written into the user's molecule.
type Pt=[f64;3];
fn sub(a:Pt,b:Pt)->Pt{std::array::from_fn(|k|a[k]-b[k])}
fn add(a:Pt,b:Pt)->Pt{std::array::from_fn(|k|a[k]+b[k])}
fn mul(a:Pt,f:f64)->Pt{a.map(|x|x*f)}
fn dot(a:Pt,b:Pt)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn unit(a:Pt)->Option<Pt>{let r=dot(a,a).sqrt();(r>1e-8).then(||mul(a,1./r))}
fn cross(a:Pt,b:Pt)->Pt{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}

pub struct Site<'a>{
 pub xyz:Pt,pub res:usize,pub kind:&'a str,pub name:&'a str,
 pub oxygen:bool,pub explicit:bool
}
fn polar_sites(i:usize,s:&[Site],adj:&[Vec<usize>],groups:&[Vec<usize>],emit:&mut impl FnMut(Pt)){
 let a=&s[i];if a.explicit{return}
 let origin=a.xyz;
 let ray=|q:usize|sub(s[q].xyz,origin);
 let local=|key:&str|groups[a.res].iter().find(|&&j|s[j].name==key).map(|&j|ray(j));
 let planar=|axis:Pt,next:Pt|{
   let ax=unit(axis)?;
   let side=unit(sub(next,mul(ax,dot(next,ax))))?;
   Some((mul(ax,-0.5),mul(side,(0.75f64).sqrt())))
 };
 let emit_n=|v:Pt| add(origin,mul(v,1.03));
 match (a.kind,a.name){
  ("PRO","N")=>{},
  (_,"N")=>{
   let Some(u)=local("CA").and_then(unit) else{return};
   let Some(v)=adj[i].iter().copied().find(|&j|s[j].res!=a.res && s[j].name=="C" && s[j].kind!="ACE").and_then(|j|unit(ray(j)))else{
     // Uncapped amino terminus (also the convention at a modified-residue break).
     let basis=if u[2].abs()>0.9999{[0.,1.,0.]}else{[0.,0.,1.]};
     if let Some(v)=unit(sub(basis,mul(u,dot(u,basis)))){
        let w=cross(u,v);
        for radial in [v,add(mul(v,-0.5),mul(w,-(0.75f64).sqrt()))]{
           emit(emit_n(add(mul(u,-1./3.),mul(radial,8.0f64.sqrt()/3.))));
        }
     }
     return
   };
   if let Some(dir)=unit(add(u,v)){emit(emit_n(mul(dir,-1.)));}
  }
  ("ARG","NE")=>{
   if let (Some(u),Some(v))=(local("CD").and_then(unit),local("CZ").and_then(unit)){
    if let Some(dir)=unit(add(u,v)){emit(emit_n(mul(dir,-1.)));}
   }
  }
  ("ARG","NH1"|"NH2")|("GLN","NE2")|("ASN","ND2")|("TYR","OH")=>{
   let (parent,plane)=match a.kind{"ARG"=>("CZ","NE"),"GLN"=>("CD","CG"),"ASN"=>("CG","CB"),_=>("CZ","CE1")};
   if let (Some(u),Some(v))=(local(parent),local(plane)){
    if let Some((x,y))=planar(u,v){
      if a.kind=="TYR"{emit(add(origin,mul(sub(x,y),0.99)))}
      else{emit(emit_n(add(x,y)));emit(emit_n(sub(x,y)));}
    }
   }
  }
  ("LYS","NZ")=>{
   let Some(u)=local("CE").and_then(unit) else{return};
   let basis=if u[2].abs()>0.9999{[0.,1.,0.]}else{[0.,0.,1.]};
   if let Some(v)=unit(sub(basis,mul(u,dot(u,basis)))){
    let w=cross(u,v);
    for k in 0..3{
     let (sn,cs)=(k as f64*std::f64::consts::TAU/3.).sin_cos();
     let radial=add(mul(v,cs),mul(w,sn));
     emit(emit_n(add(mul(u,-1./3.),mul(radial,8.0f64.sqrt()/3.))));
    }
   }
  }
  _=>{}
 }
}
pub fn contact_channels(s:&[Site],adj:&[Vec<usize>])->Vec<bool>{
 use std::collections::HashMap;
 let mut groups=vec![Vec::new();s.iter().map(|a|a.res+1).max().unwrap_or(0)];
 let cell=|p:Pt|p.map(|x|(x/2.5).floor() as i32);
 let mut oxy=HashMap::<[i32;3],Vec<usize>>::new();
 for (i,a) in s.iter().enumerate(){
  groups[a.res].push(i);
  if a.oxygen && !a.explicit{oxy.entry(cell(a.xyz)).or_default().push(i)}
 }
 let mut result=vec![false;s.len()];
 for i in 0..s.len(){
  polar_sites(i,s,adj,&groups,&mut |h|{
    let h=h.map(|x|(x*1000.).round()/1000.);
    let [x,y,z]=cell(h);
    for dx in -1..=1{for dy in -1..=1{for dz in -1..=1{
     if let Some(neighbors)=oxy.get(&[x+dx,y+dy,z+dz]){
      for &j in neighbors{
       let delta=sub(s[j].xyz,h);
       let d2=dot(delta,delta);
       if j!=i && d2<1.21*1.21{
         // An intervening heavy atom suppresses the virtual bond.
         let parent=sub(s[i].xyz,h);
         let sep=sub(s[i].xyz,s[j].xyz);
         if dot(parent,parent)<d2 && dot(sep,sep)<d2{continue}
         result[j]=true;
       }
      }
     }
    }}}
  });
 }
 result
}
