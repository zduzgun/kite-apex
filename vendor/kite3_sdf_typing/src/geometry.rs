//! KITE molecular geometry for CNN features. Inputs are the atoms and bonds
//! of one SD record. No file reads, receptor identity, model outputs or scores.
use apex_ga::prepare::mol::{Mol,Perception};
type V=[f64;3];
fn plus(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn diff(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn mul(a:V,v:f64)->V{a.map(|x|x*v)}
fn dot(a:V,b:V)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn norm(a:V)->V{let r=dot(a,a).sqrt();if r>1e-13{mul(a,1.0/r)}else{[0.;3]}}
fn normal_to(axis:V, v:V)->V{
    let perp=diff(v,mul(axis,dot(v,axis)));
    if dot(perp,perp)>1e-18 {return norm(perp);}
    let t=if axis[2].abs()<0.9{[0.,0.,1.]}else{[1.,0.,0.]};
    norm(cross(t,axis))
}
fn planar(m:&Mol,i:usize,ar:&[bool])->bool{
    let n=m.z(i);
    if n==6{return ar[i] || m.adj[i].iter().any(|&(_,b)|m.bonds[b].order>1);}
    if !matches!(n,7|8|16){return false;}
    if m.adj[i].iter().any(|&(_,b)|m.bonds[b].order>1) {return true;}
    if m.atoms[i].charge>0{return false;}
    m.adj[i].iter().any(|&(j,_)|{
        (matches!(m.z(j),6|7) && ((ar[j] && (n!=8||m.z(j)==6))||m.adj[j].iter().any(|&(_,b)|m.bonds[b].order>=2)))
         || (n==8 && m.z(j)==6 && m.adj[j].iter().filter(|&&(k,_)|m.z(k)==8 && m.degree(k)==1).count()>=2)
    })
}
fn trigonal_or_tetrahedral(m:&Mol,i:usize,adj:&[Vec<usize>],xyz:&[V],flat:bool)->V{
    let origin=xyz[i];
    let axes=adj[i].iter().map(|&j|norm(diff(xyz[j],origin))).collect::<Vec<_>>();
    match axes.as_slice(){
        []=>[1.,0.,0.],
        &[a]=>{
            let q=adj[i][0];
            let mut options=adj[q].iter().copied().filter(|&k|k!=i);
            let preferred=if m.z(i)==8 && m.z(q)==6 { options.clone().find(|&k| k<m.len() && m.z(k)==8 && adj[k].len()==1) }else{None};
            let ref_axis=preferred.or_else(||options.next_back()).map(|j|diff(xyz[q],xyz[j])).unwrap_or([0.,0.,1.]);
            let radial=normal_to(a,ref_axis);
            let theta=if flat{120.0f64}else{109.471f64}.to_radians();
            plus(mul(a,theta.cos()),mul(radial,theta.sin()))
        }
        &[a,b]=>{
            let bis=norm(mul(plus(a,b),-1.0));
            if flat {bis}
            else {plus(mul(bis,(1.0f64/3.).sqrt()),mul(norm(cross(a,b)),(2.0f64/3.).sqrt()))}
        }
        _=>norm(mul(axes.iter().copied().fold([0.;3],plus),-1.0)),
    }
}
pub(super) fn prepare(m:&Mol,p:&Perception)->Result<(Vec<bool>,Vec<(usize,usize,bool)>,Vec<V>,Vec<u8>),String>{
    let n=m.len();
    let mut ar=p.aromatic_atom.clone();
    // A hypervalent sulfur interrupts delocalization in that cycle. Shared
    // atoms may still participate in an intact aromatic ring.
    for ring in &p.rings {
        if ring.iter().any(|&i|m.z(i)==16 && m.explicit_valence(i)>2) {
            for &i in ring {
                if !p.rings.iter().any(|r|!std::ptr::eq(r,ring) && r.contains(&i) && r.iter().all(|&k|p.aromatic_atom[k])){ar[i]=false;}
            }
        }
    }
    let mut adj=vec![Vec::new();n];
    for b in &m.bonds {adj[b.a].push(b.b);adj[b.b].push(b.a);}
    let mut xyz:Vec<V>=m.atoms.iter().map(|a|a.xyz).collect();
    let mut z:Vec<_>=m.atoms.iter().map(|a|a.z).collect();
    if xyz.iter().flatten().any(|a|!a.is_finite()){return Err("nonfinite SD coordinate".into());}
    let mut sites=Vec::new();
    for i in 0..n {
        if z[i]==1 {continue;}
        sites.push((i,i,false));
        let flat=planar(m,i,&ar);
        let r=match z[i]{6=>0.76,7=>0.71,8=>0.66,16=>1.05,15=>1.07,_=>0.75};
        let distance=0.31+r*(if flat {0.95}else{1.0});
        for _ in 0..p.implicit_h[i]{
            let a=trigonal_or_tetrahedral(m,i,&adj,&xyz,flat);
            if dot(a,a)<0.5 {return Err(format!("invalid ligand geometry at atom {}",i+1));}
            adj[i].push(z.len());
            z.push(1);
            xyz.push(plus(xyz[i],mul(norm(a),distance)));
        }
        if z[i]!=6{
            for &j in &adj[i]{if z[j]==1 {sites.push((j,i,true));}}
        }
    }
    for i in 0..n{if z[i]==1 && adj[i].is_empty(){sites.push((i,i,true));}}
    let pos=sites.iter().map(|s|xyz[s.0]).collect();
    let elem=sites.iter().map(|s|z[s.0]).collect();
    Ok((ar,sites,pos,elem))
}
// For GNINA only. Infer once in the input conformer. The rigid fragments
// then carry their own hydrogens through each Monte Carlo move.
#[cfg(not(feature = "native-h-relax"))]
pub(super) fn search_site(m:&Mol,ar:&[bool],i:usize,default:V)->V{
    let origin=m.atoms[i].xyz;
    let axis0=norm(diff(default,origin));
    if m.z(i)==7 {
        let length=if planar(m,i,ar){1.012}else{1.025};
        return plus(origin,mul(axis0,length));
    }
    if m.z(i)!=8 || m.atoms[i].charge!=0 || m.adj[i].len()!=1 {return default;}
    let (j,b)=m.adj[i][0];
    if m.z(j)!=6 || m.bonds[b].order!=1{return default;}
    let axis=norm(diff(m.atoms[j].xyz,origin));
    let radial=normal_to(axis,axis0);
    let tangent=cross(axis,radial);
    if dot(axis,axis)<0.99 {return default;}
    let flat=planar(m,i,ar);
    let theta=(if flat{109.5_f64}else{108.5_f64}).to_radians();
    let base=plus(origin,mul(axis,theta.cos()*0.972));
    // Approximate conformer selection, not a force-field minimization.
    // Conjugated OH tends to stay in-plane; alkyl OH favours staggered
    // rotamers. Penalize short contacts and prefer accessible acceptors.
    let mut best=(f64::INFINITY,default);
    for step in 0..72 {
        let phi=(step as f64*5.0).to_radians();
        let ray=plus(mul(radial,phi.cos()),mul(tangent,phi.sin()));
        let h=plus(base,mul(ray,theta.sin()*0.972));
        let mut cost=if flat {2.0*phi.sin().powi(2)} else {0.28*(1.0-(3.0*phi).cos())};
        for (k,a) in m.atoms.iter().enumerate(){
            if k==i || k==j || a.z==1 {continue;}
            let delta=diff(a.xyz,h);
            let r=dot(delta,delta).sqrt();
            let accept=matches!(a.z,7|8) && a.charge<=0 &&
                !(a.z==7 && (m.degree(k)>=3 || planar(m,k,ar) && m.degree(k)<2));
            let bound=if accept{1.74}else{2.28};
            cost+=10.0*(bound-r).max(0.0).powi(2);
            if accept && r>0.0 && r<2.7 && !m.adj[j].iter().any(|&(a,_)|a==k) {
                let alignment=dot(norm(diff(h,origin)),mul(delta,1.0/r)).max(0.0);
                cost-=1.6*alignment.powi(2)*(-((r-1.91)/0.45).powi(2)).exp();
            }
        }
        if cost<best.0 {best=(cost,h);}
    }
    best.1
}
