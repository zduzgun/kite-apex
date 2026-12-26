//! A deterministic, in-memory coordinate and branch stream for both native searches.
//! Input is a freshly hydrogen-completed ligand. No reference poses or files.
use apex_ga::prepare::mol::Mol;
use std::fmt::Write;
type Edge = (usize,usize,usize); // next group, anchor, pivot

pub(super) fn make(sdf:&str)->Option<String>{
 let mut m=apex_ga::prepare::sdf::parse_molecule(sdf).ok()?;
 if m.is_empty() || m.len()>999 || m.z(0)==1 {return None}
 let p=m.perceive();
 // Geometry perception uses sorted neighbors. Only the output traversal uses file order.
 for row in &mut m.adj {row.sort_by_key(|&(_,bi)|bi);}
 let unsat=|i:usize|m.adj[i].iter().any(|&(_,k)|m.bonds[k].order==3);
 let carbonyl=|i:usize| m.z(i)==6 && m.adj[i].iter().any(|&(j,k)|matches!(m.z(j),8|16)&&m.bonds[k].order==2);
 // A planar amide/amidine N with equivalent substituents has no
 // distinct trans orientation. Refine element/bond neighborhoods to
 // recognize equivalent ring paths without consulting input atom IDs.
 let mut cls:Vec<usize>=m.atoms.iter().map(|a|a.z as usize*256+(a.charge+128)as usize).collect();
 for _ in 0..m.len(){
  let keys:Vec<_>=(0..m.len()).map(|i|{
   let mut nbr:Vec<_>=m.adj[i].iter().map(|&(j,k)|(if p.aromatic_bond[k]{4}else{m.bonds[k].order},cls[j])).collect();
   nbr.sort_unstable();(cls[i],nbr)
  }).collect();
  let mut sorted=keys.clone();sorted.sort_unstable();sorted.dedup();
  let next:Vec<_>=keys.iter().map(|k|sorted.binary_search(k).unwrap()).collect();
  if cls==next{break}cls=next;
 }
 let amide=|i:usize,j:usize|{
   if m.z(i)!=7 || p.aromatic_atom[i] || m.degree(i)!=3 || m.z(j)!=6 || !m.adj[j].iter().any(|&(k,b)|matches!(m.z(k),7|8|16)&&m.bonds[b].order==2&&!p.aromatic_bond[b]){return false}
   let subs:Vec<_>=m.adj[i].iter().filter(|&&(k,_)|k!=j).map(|&(k,_)|k).collect();
   subs.len()==2 && (m.z(subs[0])==1||m.z(subs[1])==1||cls[subs[0]]==cls[subs[1]])
 };
 let keep=|i:usize|m.z(i)!=1 || m.adj[i].iter().any(|&(j,_)|matches!(m.z(j),7|8|16));
 let external=|i:usize|m.adj[i].iter().filter(|&&(j,_)|keep(j)).count()>1;
 let cuts=m.bonds.iter().enumerate().map(|(k,b)|{
   let (i,j)=(b.a,b.b);
   !p.ring_bonds[k] && m.z(i)!=1 && m.z(j)!=1 && external(i)&&external(j)
      && (b.order==3 || (b.order==1 && !unsat(i)&& !unsat(j)&& !amide(i,j)&& !amide(j,i)))
 }).collect::<Vec<_>>();
 let mut types=Vec::new();
 for i in 0..m.len(){
  let deloc=m.adj[i].iter().any(|&(j,k)|m.bonds[k].order==1 && (carbonyl(j) || p.aromatic_atom[j]));
  let ty=match m.z(i){
   1=>"HD", 6 if p.aromatic_atom[i]=>"A",6=>"C",
   7 if m.atoms[i].charge>0 || (p.aromatic_atom[i] && m.degree(i)>=3) || (!p.aromatic_atom[i] && deloc && m.degree(i)>=3)=>"N",
   7=>"NA",8=>"OA",9=>"F",15=>"P",16 if m.degree(i)>2=>"S",16=>"SA",17=>"Cl",35=>"Br",53=>"I",_=>return None
  };
  types.push(ty);
 }
 // Discover the rigid groups in bond insertion order before rerooting.
 let mut groups:Vec<Vec<usize>>=Vec::new();
 let mut edges:Vec<Vec<Edge>>=Vec::new();
 let mut seen=vec![false;m.len()];
 fn visit(i:usize,parent:Option<(usize,usize)>,groups:&mut Vec<Vec<usize>>,edges:&mut Vec<Vec<Edge>>,m:&Mol,cuts:&[bool],seen:&mut [bool],keep:&dyn Fn(usize)->bool)->Option<()>{
  let g=groups.len();
  if g>128||seen[i]{return None}
  groups.push(vec![i]);seen[i]=true;
  edges.push(Vec::new());
  if let Some((pg,x))=parent{
   edges[pg].push((g,x,i));edges[g].push((pg,i,x));
  }
  let mut q=0;
  let mut next=Vec::new();
  while q<groups[g].len(){
   let a=groups[g][q]; q+=1;
   for &(j,k) in &m.adj[a]{
    if seen[j]|| !keep(j){continue}
    if cuts[k]{next.push((a,j));}else{groups[g].push(j);seen[j]=true}
   }
  }
  for (a,b) in next {visit(b,Some((g,a)),groups,edges,m,cuts,seen,keep)?;}
  Some(())
 }
 visit(0,None,&mut groups,&mut edges,&m,&cuts,&mut seen,&keep)?;
 if (0..m.len()).any(|i|keep(i)&& !seen[i]){return None}
 // Terminal satellites affect the centre before they are
 // merged into rigid bodies. Count one virtual leaf per such atom.
 let satellite=|i:usize|{
  m.adj[i].iter().filter(|&&(j,_)|keep(j)).count()==1 &&
   m.adj[i].iter().any(|&(j,k)|keep(j) && ((m.bonds[k].order==1 && !unsat(j) && !amide(i,j) && !amide(j,i)) || (m.bonds[k].order==3 && m.z(i)==6 && m.z(j)==6)))
 };
 let core:Vec<usize>=groups.iter().map(|atoms|atoms.iter().filter(|&&i|!satellite(i)).count()).collect();
 fn depth(g:usize,parent:usize,edges:&[Vec<Edge>],groups:&[Vec<usize>],core:&[usize])->usize{
  edges[g].iter().filter(|&&(j,_,_)|j!=parent)
    .map(|&(j,_,_)|depth(j,g,edges,groups,core)+1)
    .chain(std::iter::once(usize::from(groups[g].len()>core[g]))).max().unwrap_or(0)
 }
 let root=(0..groups.len()).min_by_key(|&g|(depth(g,usize::MAX,&edges,&groups,&core),std::cmp::Reverse(core[g]),g))?;
 for g in 0..groups.len(){
  if g==root{groups[g].sort_unstable();continue}
  groups[g].sort_by_key(|&i|satellite(i));
 }
 let mut serial=vec![0;m.len()];
 let mut stream=String::new();
 let mut idx=String::from("REMARK INDEX MAP");
 let mut num=0;
 // Iterative preorder, pivot first. Close branches after their descendants.
 let mut stack=vec![(root,None::<Edge>,false)];
 while let Some((g,via,close))=stack.pop(){
  if close{
   let (_,a,b)=via?;
   writeln!(stream,"ENDBRANCH {:3} {:3}",serial[a],serial[b]).ok()?;continue
  }
  if let Some((_,a,_))=via{
   writeln!(stream,"BRANCH {:3} {:3}",serial[a],num+1).ok()?;
   stack.push((g,via,true));
  }else{stream.push_str("ROOT\n")}
  let pivot=via.map(|(_,_,b)|b);
  for i in pivot.into_iter().chain(groups[g].iter().copied().filter(|&i|Some(i)!=pivot)){
   num+=1;serial[i]=num;
   write!(idx," {} {}",i+1,num).ok()?;
   let [x,y,z]=m.atoms[i].xyz;
   if [x,y,z].iter().any(|a|!a.is_finite()|| !(-999.999..9999.999).contains(a)){return None}
   let ty=types[i];
   let el=apex_ga::prepare::mol::element_symbol(m.z(i));
   writeln!(stream,"ATOM  {num:5} {el:>2}   UNL     1    {x:8.3}{y:8.3}{z:8.3}  1.00  0.00     0.000 {ty:<2}").ok()?;
  }
  if via.is_none(){stream.push_str("ENDROOT\n")}
  for &(j,x,y) in edges[g].iter().rev(){
   if via.is_none_or(|(a,_,_)|a!=j){stack.push((j,Some((g,x,y)),false));}
  }
 }
 Some(format!("{idx}\n{stream}TORSDOF {}\n",groups.len()-1))
}