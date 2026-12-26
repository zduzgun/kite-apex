//! Deterministic completion of standard heavy-only peptide fragments.
//! All positions come from the submitted PDB. Preserve explicit-H and nonstandard
//! inputs on the existing general preparation route instead of mixing conventions.
#[path="tree5.rs"] mod tree5;
pub fn ligand_tree(sdf:&str)->Option<String>{tree5::make(sdf)}
use std::fmt::Write;
type V=[f64;3];
fn add(x:V,y:V)->V{std::array::from_fn(|k|x[k]+y[k])}
fn sub(x:V,y:V)->V{std::array::from_fn(|k|x[k]-y[k])}
fn mul(x:V,a:f64)->V{x.map(|v|v*a)}
fn dot(x:V,y:V)->f64{x[0]*y[0]+x[1]*y[1]+x[2]*y[2]}
fn unit(x:V)->Option<V>{let d=dot(x,x).sqrt();(d>1e-10 && d.is_finite()).then(||mul(x,1./d))}
fn cross(x:V,y:V)->V{[x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]]}
fn d2(x:V,y:V)->f64{let d=sub(x,y);dot(d,d)}
struct Site<'a>{line:&'a str,name:&'a str,res:&'a str,el:&'a str,xyz:V,seq:i32}
fn peptide(r:&str)->bool{
 matches!(r,"GLY"|"ALA"|"SER"|"THR"|"LEU"|"ILE"|"PRO"|"ASP"|"ARG"|"CYS"|"MET"|"VAL"|"GLU"|"GLN"|"ASN"|"HIS"|"LYS"|"TYR"|"TRP"|"PHE")
}
fn hydrogens(sites:&[Site],sg:&[V],prior:Option<V>,at:&Site)->Option<Vec<V>>{
 let local=|n:&str|sites.iter().find(|s|s.name==n).map(|s|s.xyz);
 let ray=|n:&str|unit(sub(local(n)?,at.xyz));
 let bisect=|a:V,b:V|unit(add(a,b)).map(|u|vec![mul(u,-1.03)]);
 let planar=|axis:&str,guide:&str,oh:bool|{
  let u=ray(axis)?;let g=ray(guide)?;
  let v=unit(sub(g,mul(u,dot(u,g))))?;
  let len=if oh{0.99}else{1.03};
  let a=mul(u,-0.5*len);let b=mul(v,0.75f64.sqrt()*len);
  Some(if oh{vec![sub(a,b)]}else{vec![sub(a,b),add(a,b)]})
 };
 let tetra=|name:&str,len:f64,n:usize|{
  let u=ray(name)?;
  let axis=if u[0]==0.{[1.,0.,0.]}else if u[1]==0.{[0.,1.,0.]}else{[0.,0.,1.]};
  let v=unit(sub(axis,mul(u,dot(u,axis))))?;
  let w=cross(u,v);
  Some((0..n).map(|i|{
   let (sn,cs)=(-(i as f64)*std::f64::consts::TAU/3.).sin_cos();
   mul(add(mul(u,-1./3.),mul(add(mul(v,cs),mul(w,sn)),8f64.sqrt()/3.)),len)
  }).collect::<Vec<_>>())
 };
 match(at.res,at.name){
  ("PRO","N")=>Some(vec![]),
  (_,"N")=>if let Some(c)=prior{bisect(ray("CA")?,unit(sub(c,at.xyz))?)}else{tetra("CA",1.03,2)},
  ("LYS","NZ")=>tetra("CE",1.03,3),
  ("SER","OG")|("THR","OG1")=>tetra("CB",0.99,1),
  ("CYS","SG") if !sg.iter().any(|&p| (0.01..5.29).contains(&d2(p,at.xyz)))=>tetra("CB",1.37,1),
  ("TYR","OH")=>planar("CZ","CE1",true),
  ("ARG","NE")=>bisect(ray("CD")?,ray("CZ")?),
  ("ARG","NH1"|"NH2")=>planar("CZ","NE",false),
  ("ASN","ND2")=>planar("CG","CB",false),
  ("GLN","NE2")=>planar("CD","CG",false),
  ("HIS","NE2")=>bisect(ray("CD2")?,ray("CE1")?),
  ("TRP","NE1")=>bisect(ray("CD1")?,ray("CE2")?),
  _=>Some(vec![])
 }
}
/// Private in-memory interchange with the two existing search parsers.
pub fn receptor(pdb:&str)->Option<String>{
 let mut groups:Vec<Vec<Site>>=Vec::new();
 let mut sulfurs=Vec::new();
 for line in pdb.lines().filter(|s|s.starts_with("ATOM  ")||s.starts_with("HETATM")){
  if !line.is_ascii()||line.len()<78{return None}
  let res=line[17..20].trim();
  if matches!(res,"HOH"|"WAT"|"H2O"){continue}
  if !matches!(line.as_bytes()[16],b' '|b'A'|b'1'){continue}
  let name=line[12..16].trim();let el=line[76..78].trim();
  if el=="H"||el=="D"||el.is_empty(){return None}
  // Nonpeptide atoms are retained but never put through the peptide H rules.
  let xyz=[line[30..38].trim().parse().ok()?,line[38..46].trim().parse().ok()?,line[46..54].trim().parse().ok()?];
  if name=="SG"{sulfurs.push(xyz)}
  let seq=line[22..26].trim().parse().ok()?;
  if groups.last().is_none_or(|r|r[0].line[17..27]!=line[17..27]){groups.push(Vec::new());}
  groups.last_mut()?.push(Site{res,name,el,line,xyz,seq});
 }
 if groups.is_empty(){return None}
 let mut text=String::new();let mut pending=String::new();let mut hcount=0usize;
 let mut prev:Option<&Site>=None;
 for group in &groups{
  let first=&group[0];
  let prior=prev.filter(|c|peptide(first.res) && c.line[21..22]==first.line[21..22] && first.seq==c.seq+1 &&
    group.iter().any(|s|s.name=="N" && d2(s.xyz,c.xyz)<1.85*1.85)).map(|c|c.xyz);
  if prior.is_none(){text.push_str(&pending);pending.clear();}
  for a in group{
   let ty=match a.el{
    "C"=>if matches!(a.res,"HIS"|"TRP"|"TYR"|"PHE") && !matches!(a.name,"C"|"CA"|"CB"){"A"}else{"C"},
    "N"=>if a.name=="N" && prior.is_none() || a.res=="HIS"&&a.name=="ND1"{"NA"}else{"N"},
    "O"=>"OA","S"=>"SA","ZN"|"Zn"=>"Zn","Mg"|"MG"=>"Mg","Fe"|"FE"=>"Fe","Ca"|"CA"=>"Ca","Mn"|"MN"=>"Mn",
    "Na"|"NA"=>"Na","K"=>"K","P"=>"P","I"=>"I","F"=>"F","Br"|"BR"=>"Br","Cl"|"CL"=>"Cl",
    "Cu"|"CU"=>"Cu","Co"|"CO"=>"Co","Ni"|"NI"=>"Ni","Cd"|"CD"=>"Cd","Se"|"SE"=>"Se",_=>return None
   };
   writeln!(text,"{}  1.00  0.00     0.000 {ty:>2}",&a.line[..54]).ok()?;
   if !peptide(a.res){continue}
   for offset in hydrogens(group,&sulfurs,prior,a).unwrap_or_default(){
    hcount+=1;
    let [x,y,z]=add(a.xyz,offset);
    let label=format!("H{}",hcount%1000);
    writeln!(pending,"ATOM  {:5} {:>4} {}   {:8.3}{:8.3}{:8.3}  1.00  0.00     0.000 HD",hcount%100000,label,&a.line[17..27],x,y,z).ok()?;
   }
  }
  prev=group.iter().find(|s|peptide(s.res) && s.name=="C");
 }
 text.push_str(&pending);Some(text)
}

#[cfg(feature="native-h-relax")]
pub fn ligand(sdf:&str)->Result<Option<String>,String>{
 let mut records=kite3_sdf_typing::parse_sdf(sdf)?;
 if records.len()!=1 {return Ok(None)}
 let q=records.remove(0);
 let rows=sdf.lines().collect::<Vec<_>>();
 if rows.len()<5 || !rows[3].contains("V2000") || q.atoms.iter().any(|a|a.element==1){return Ok(None)}
 let n=q.atoms.len();let m=q.bonds.len();
 let (full,_,_)=q.relax_all_h()?;
 let na=full.atoms.len();let nb=full.bonds.len();
 if na>999||nb>999||rows.len()<4+n+m||!rows[3].is_ascii(){return Ok(None)}
 let mut out=rows[..3].join("\n");
 writeln!(out,"\n{na:3}{nb:3}{}", &rows[3][6..]).unwrap();
 for row in &rows[4..4+n]{writeln!(out,"{row}").unwrap();}
 for h in &full.atoms[n..]{
  let [x,y,z]=h.xyz;
  if [x,y,z].iter().any(|a|!a.is_finite()||!(-99.999999..999.999999).contains(a)){return Ok(None)}
  writeln!(out,"{x:10.6}{y:10.6}{z:10.6} H   0  0  0  0  0  0  0  0  0  0  0  0").unwrap();
 }
 for row in &rows[4+n..4+n+m]{writeln!(out,"{row}").unwrap();}
 for b in &full.bonds[m..]{writeln!(out,"{:3}{:3}  1  0",b.a+1,b.b+1).unwrap();}
 for row in &rows[4+n+m..]{writeln!(out,"{row}").unwrap();}
 Ok(Some(out))
}

/// Reproduce the coordinate grid and search budget of the PDBQT search.
/// Leave explicit-H inputs on the original path. No prepared files are read.
pub fn qvina_frame(l:&mut apex_vina::prep::PreparedLigand, sdf:&str)->Option<usize>{
 if l.heavy_atoms.len()!=l.num_sdf_atoms || l.segments.is_empty(){return None}
 let m=apex_ga::prepare::sdf::parse_molecule(sdf).ok()?;
 if m.len()!=l.num_sdf_atoms || (0..m.len()).any(|i|m.z(i)==1){return None}
 let p=m.perceive();
 let polar=(0..m.len()).filter(|&i|matches!(m.z(i),7|8|16)).map(|i|p.implicit_h[i]).sum::<usize>();
 let first=*l.segments.first()?.heavy_atoms.first()?;
 for a in &mut l.heavy_atoms{
  a.ref_xyz=a.ref_xyz.map(|x|format!("{x:.3}").parse().expect("finite input"));
 }
 let root=l.heavy_atoms[first].ref_xyz;
 l.root_origin_ref=root;
 for (i,seg) in l.segments.iter_mut().enumerate(){
   seg.ref_origin=if i==0{root}else{l.heavy_atoms[seg.pivot_heavy].ref_xyz};
 }
 let mut r2=0.;
 for h in &mut l.heavy_atoms{
   h.rel_xyz=sub(h.ref_xyz,l.segments[h.segment].ref_origin);
   l.sdf_output_atoms[h.sdf_index].rel_xyz=h.rel_xyz;
   r2+=d2(h.ref_xyz,root);
 }
 l.gyration_radius=(r2/l.heavy_atoms.len() as f64).sqrt();
 Some(l.heavy_atoms.len()+polar)
}
pub fn qvina_input(pdb:&str,path:&std::path::Path,sdf:&str,bounds:&apex_vina::box_json::DockingBox)
 ->Result<(Vec<apex_vina::prep::ReceptorAtom>,apex_vina::prep::PreparedLigand,usize,f64,bool,bool,bool),String>{
 let typed=receptor(pdb);
 let rec=match typed.as_ref(){
  Some(text)=>apex_vina::qvina_pdbqt::receptor(text,bounds)?,
  None=>apex_vina::prep::parse_receptor_str(pdb,false,Some(bounds))?
 };
 if let Some(tree)=ligand(sdf)?.as_deref().and_then(ligand_tree){
  let (lig,movable,torsions)=apex_vina::qvina_pdbqt::ligand(&tree,sdf)?;
  return Ok((rec,lig,movable,torsions,typed.is_some(),true,true))
 }
 let mut lig=apex_vina::prep::load_ligand_sdf(path)?;
 let count=qvina_frame(&mut lig,sdf);
 let movable=count.unwrap_or(lig.num_sdf_atoms);
 let torsions=lig.num_active_torsions as f64;
 Ok((rec,lig,movable,torsions,typed.is_some(),count.is_some(),false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sulfur_and_backbone_use_distinct_placement_rules() {
        let pdb = concat!(
            "ATOM      1  N   CYS A   1      -1.500   0.000   0.000  1.00  0.00           N  \n",
            "ATOM      2  CA  CYS A   1       0.000   0.000   0.000  1.00  0.00           C  \n",
            "ATOM      3  CB  CYS A   1       0.000   1.550   0.000  1.00  0.00           C  \n",
            "ATOM      4  SG  CYS A   1       0.000   3.350   0.000  1.00  0.00           S  \n",
        );
        let r = receptor(pdb).unwrap();
        let hyd: Vec<_> = r.lines().filter(|row| row.ends_with(" HD")).collect();
        assert_eq!(hyd.len(),3);
        let x:f64=hyd[2][30..38].trim().parse().unwrap();
        assert!(x>1.29 && x<1.30);
        assert!(r.lines().next().unwrap().ends_with(" NA"));
        let explicit = format!("{pdb}ATOM      5  H   CYS A   1      -1.600   0.900   0.000  1.00  0.00           H  \n");
        assert!(receptor(&explicit).is_none());
        assert!(receptor("").is_none());
        assert!(receptor("ATOM  incomplete").is_none());
    }
    #[test]
    fn disulfide_suppresses_thiol_hydrogens() {
        let pdb = concat!(
            "ATOM      1  CB  CYS A   1      -1.810   0.000   0.000  1.00  0.00           C  \n",
            "ATOM      2  SG  CYS A   1       0.000   0.000   0.000  1.00  0.00           S  \n",
            "ATOM      3  SG  CYS A   2       2.050   0.000   0.000  1.00  0.00           S  \n",
            "ATOM      4  CB  CYS A   2       3.860   0.000   0.000  1.00  0.00           C  \n",
        );
        assert!(!receptor(pdb).unwrap().contains(" HD"));
    }
    #[test]
    fn supplied_sites_do_not_get_a_second_set_of_hydrogens() {
        let input = concat!(
            "water\n  test\n\n  3  2  0  0  0  0  0  0  0  0999 V2000\n",
            "    0.0000    0.0000    0.0000 O   0  0  0  0  0  0  0  0  0  0  0  0\n",
            "    0.9600    0.0000    0.0000 H   0  0  0  0  0  0  0  0  0  0  0  0\n",
            "   -0.2000    0.9200    0.0000 H   0  0  0  0  0  0  0  0  0  0  0  0\n",
            "  1  2  1  0\n  1  3  1  0\nM  END\n$$$$\n",
        );
        assert!(ligand(input).unwrap().is_none());
    }
}

