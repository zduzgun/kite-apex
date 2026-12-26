//! Polar-H relaxation for a fixed input conformer. No target, pose, score,
//! PDB code or precomputed atom assignment enters the objective.
use super::{Ligand, InAtom, InBond};
use apex_ga::prepare::mol::Mol;
use chematic_core::{Atom as CA, MoleculeBuilder, Element, BondOrder};
use chematic_ff::rdkit_mmff::RdkitMmffField;

type V=[f64;3];
fn field(m:&Mol)->Result<RdkitMmffField,String>{
    let p=m.perceive();
    let mut b=MoleculeBuilder::new();
    let mut indices=Vec::new();
    let mut coords=Vec::new();
    for (i,a) in m.atoms.iter().enumerate(){
        let mut atom=CA::new(Element::from_atomic_number(a.z).ok_or("unsupported element")?);
        atom.charge=i8::try_from(a.charge).map_err(|_|"invalid charge")?;
        atom.aromatic=p.aromatic_atom[i];
        atom.hydrogen_count=Some(0);
        indices.push(b.add_atom(atom)); coords.push(a.xyz);
    }
    for (i,bd) in m.bonds.iter().enumerate(){
        let order=if p.aromatic_bond[i] { BondOrder::Aromatic } else {match bd.order {
            1=>BondOrder::Single,2=>BondOrder::Double,3=>BondOrder::Triple,
            4=>BondOrder::Aromatic,_=>return Err("unsupported MMFF bond order".to_owned())
        }};
        b.add_bond(indices[bd.a],indices[bd.b],order).map_err(|e|format!("{e:?}"))?;
    }
    let mol=b.build();
    // Prevent a silent change when an unpatched registry build is used.
    if m.bonds.iter().any(|b| b.order==2 && matches!((m.z(b.a),m.z(b.b)),(7,16)|(16,7))) {
        let types=chematic_ff::assign_mmff94_numeric_types(&mol).map_err(|e|format!("{e:?}"))?;
        if m.atoms.iter().enumerate().any(|(i,a)|a.z==1 && types[i]!=28
              && m.adj[i].iter().any(|&(j,_)|types[j]==48)) {
            return Err("MMFF type 48 needs the private H-type correction. See NATIVE3.md".into());
        }
    }
    RdkitMmffField::new(&mol,&coords,100.0,true).map_err(|e|format!("MMFF94 failed: {e:?}"))
}

fn residual(ff:&RdkitMmffField,xyz:&[V],n:usize)->f64{
    let mut g=vec![0.;xyz.len()*3];
    ff.gradient(xyz.as_flattened(),&mut g);
    g[..3*n].iter().map(|v|v*v).sum::<f64>().sqrt()
}

fn add(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn sub(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn mul(a:V,k:f64)->V{a.map(|x|x*k)}
fn dot(a:V,b:V)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn unit(a:V)->Option<V>{let r=dot(a,a).sqrt();(r>1e-9).then(||mul(a,1./r))}
const GOAL:f64=0.05;
struct Site{at:usize,h:Vec<usize>,axis:V,reflect:bool,nitrogen:bool,oxygen:bool}
impl Site{
 fn from(m:&Mol,i:usize,start:usize)->Option<Self>{
    let z=m.z(i);
    if !matches!(z,7|8|16){return None}
    let h=m.adj[i].iter().map(|a|a.0).filter(|&j|j>=start&&m.z(j)==1).collect::<Vec<_>>();
    if h.is_empty(){return None}
    let others=m.adj[i].iter().map(|a|a.0).filter(|&j|m.z(j)!=1).collect::<Vec<_>>();
    let ray=|j:usize|sub(m.atoms[j].xyz,m.atoms[i].xyz);
    let (axis,reflect)=match *others.as_slice(){
      [j]=>(unit(ray(j))?,false),
      [j,k] if h.len()==1 && z==7 && m.atoms[i].charge==0=>(unit(cross(ray(j),ray(k)))?,true),
      _=>return None
    };
    Some(Self{at:i,axis,h,reflect,nitrogen:z==7&&m.atoms[i].charge==0,oxygen:z==8})
 }
 fn apply(&self,p:&mut [V],deg:f64){
   let a=self.axis;let origin=p[self.at];let (s,c)=deg.to_radians().sin_cos();
   for &j in &self.h{
     let x=sub(p[j],origin);
     let d=if self.reflect{sub(x,mul(a,2.*dot(a,x)))}else{
       add(add(mul(x,c),mul(cross(a,x),s)),mul(a,dot(a,x)*(1.-c)))};
     p[j]=add(origin,d);
   }
 }
}
struct Relaxer{
 ff:RdkitMmffField, fixed:usize, best:Vec<V>,err:f64,trials:u32,
}
impl Relaxer{
 fn attempt(&mut self,mut p:Vec<V>)->Result<bool,String>{
   self.trials+=1;
   let ff=&mut self.ff;
   for i in 0..self.fixed{ff.restraints_mut().add_fixed_point(i).map_err(|e|format!("{e:?}"))?;}
   let status=ff.minimize(p.as_flattened_mut(),300,1e-7);
   ff.restraints_mut().clear();
   if p[..self.fixed]!=self.best[..self.fixed]{return Err("fixed atoms moved".into())}
   if status<0 || p.iter().flatten().any(|x|!x.is_finite()){return Ok(false)}
   let e=residual(ff,&p,self.fixed);
   if e.is_finite() && e<self.err-1.0e-4{self.best=p;self.err=e;return Ok(true)}
   Ok(false)
 }
 fn solve(&mut self,sites:&[Site])->Result<(),String>{
   if !self.attempt(self.best.clone())?{return Err("MMFF94 relaxation failed".into())}
   if self.err<GOAL{return Ok(())}
   for _ in 0..2{
     let mut changed=false;
     for site in sites{
       let init=self.best.clone();
       let angles:&[f64]=if site.reflect{&[180.]}else if site.h.len()==1{&[60.,120.,180.,240.,300.]}else{&[120.,240.]};
       for &angle in angles{
         let mut p=init.clone();
         site.apply(&mut p,angle);
         changed|=self.attempt(p)?;
         if self.err<GOAL{return Ok(())}
       }
     }
     if !changed{break}
   }
   let oxy=sites.iter().filter(|s|s.oxygen&&s.h.len()==1).collect::<Vec<_>>();
   for _ in 0..2{
     let start=self.err;
     let mut grad=vec![0.;3*self.best.len()];
     self.ff.gradient(self.best.as_flattened(),&mut grad);
     let g=|i:usize|grad[3*i..3*i+3].iter().map(|x|x*x).sum::<f64>().sqrt();
     let mut pairs=Vec::new();
     for (idx,a) in oxy.iter().enumerate(){
       for b in &oxy[idx+1..]{
          let d=sub(self.best[a.at],self.best[b.at]);
          if dot(d,d)<36.{pairs.push((g(a.at)+g(b.at),a,b))}
       }
     }
     pairs.sort_by(|a,b|b.0.total_cmp(&a.0));
     for (_,a,b) in pairs.into_iter().take(6){
       let origin=self.best.clone();
       for x in [120.,240.,180.,60.,300.]{
        for y in [120.,240.,180.,60.,300.]{
         let mut p=origin.clone();a.apply(&mut p,x);b.apply(&mut p,y);
         self.attempt(p)?;
         if self.err<GOAL{return Ok(())}
        }
       }
     }
     if self.err>=start-1e-4{break}
   }
   let orig=self.best.clone();
   // Deterministic bounded scan, independent of docking RNG.
   let mut seq=0x243f6a88u32;
   for t in 0..256{
      let mut p=orig.clone();
      for s in sites.iter().filter(|s|s.nitrogen){
        if s.reflect || s.h.len()==2{s.apply(&mut p,[60.,180.,300.,0.,120.,240.][t%6]);}
      }
      if t>=6{
        for s in &oxy{
          seq^=seq<<13;seq^=seq>>17;seq^=seq<<5;
          s.apply(&mut p,[0.,0.,0.,60.,120.,180.,240.,300.][(seq&7)as usize]);
        }
      }
      self.attempt(p)?;
      if self.err<GOAL || (oxy.is_empty() && t>=5){break}
   }
   Ok(())
 }
}
impl Ligand{
 /// Complete only missing polar sites. All supplied coordinates are fixed.
 pub fn relax_polar_h(&self)->Result<(Self,f64,u32),String>{
    self.relax_sites(false)
 }
 /// Keep all hydrogen sites for the GA search, without moving any input atom.
 pub fn relax_all_h(&self)->Result<(Self,f64,u32),String>{
    self.relax_sites(true)
 }
 fn relax_sites(&self,all:bool)->Result<(Self,f64,u32),String>{
    let input=self.graph()?;
    let start=input.len();
    let mut m=input.with_explicit_hydrogens()?;
    // The GA helper uses four decimal SDF precision. Restore the original
    // coordinates before constructing the field and never move them.
    m.atoms[..start].clone_from_slice(&input.atoms);
    if !m.bonds.iter().any(|b|b.b>=start && (all || m.z(b.a)!=6)){
       return Ok((self.clone(),0.,0))
    }
    let sites=(0..start).filter_map(|i|Site::from(&m,i,start)).collect::<Vec<_>>();
    let mut solver=Relaxer{ff:field(&m)?,fixed:start,best:m.atoms.iter().map(|a|a.xyz).collect(),err:f64::INFINITY,trials:0};
    solver.solve(&sites)?;
    // GA writes a six-decimal ligand frame. The optimizer can exit on a
    // small displacement even if the force on the free H sites is nonzero.
    // Only accept strictly decreasing squared free-site gradient norms.
    if all {
        let free=3*start;
        let mut g=vec![0.;solver.best.len()*3];
        let norm2=|v:&[f64]|v[free..].iter().map(|u|u*u).sum::<f64>();
        solver.ff.gradient(solver.best.as_flattened(),&mut g);
        for _ in 0..32 {
            let old=norm2(&g);
            if !old.is_finite() || old<=1e-12 || old>1e-4 {break}
            let mut next=solver.best.clone();
            for (x,dx) in next.as_flattened_mut()[free..].iter_mut().zip(&g[free..]){
                *x-=1e-3*dx;
            }
            g.fill(0.);
            solver.ff.gradient(next.as_flattened(),&mut g);
            let new=norm2(&g);
            if !new.is_finite() || new>=old {break}
            solver.best=next;
        }
        solver.err=residual(&solver.ff,&solver.best,start);
    }
    let mut out=self.clone();
    for bond in &m.bonds{
       if bond.b<start || (!all && m.z(bond.a)==6){continue}
       let xyz=solver.best[bond.b];
       let b=out.atoms.len();
       out.atoms.push(InAtom{element:1,symbol:"H".into(),charge:0,xyz});
       out.bonds.push(InBond{a:bond.a,b,order:1});
    }
    Ok((out,solver.err,solver.trials))
 }
}
