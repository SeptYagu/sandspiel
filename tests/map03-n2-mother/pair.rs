
#[test] #[ignore]
fn paired_maternal_first_differences(){
 let n:usize=env::var("N2_SIZE").unwrap().parse().unwrap();let seed:u32=env::var("N2_ID").unwrap().parse().unwrap();
 let dir=env::var("N2_CASE").unwrap();let meta:Vec<[i64;3]>=serde_json::from_slice(&fs::read(format!("{}/meta.json",dir)).unwrap()).unwrap();
 let mut a=from_case(&dir,n,0x4d415000+seed);let mut b=from_case(&dir,n,0x4d415000+seed);
 a.test_n2_shed=false;b.test_n2_shed=true;Trial::start(&mut a,false);Trial::start(&mut b,false);
 parity(&a,&b);crate::lifetime::n2_route::arm_pair();
 let mut first=None;let mut rng=None;let mut world=None;let mut region:[Option<Value>;3]=[None,None,None];
 let raw=|u:&Universe,i:usize|json!([u.cells[i],u.temperatures[i],u.birth[i]]);
 for t in 1..=END{
   let ra=a.rng.position;let rb=b.rng.position;
   a.tick();let x=crate::lifetime::n2_route::popop();b.tick();let y=crate::lifetime::n2_route::popop();
   if first.is_none(){assert_eq!(x.is_some(),y.is_some());if let (Some((t1,i1,d1,p,q,mo)),Some((t2,i2,d2,v,w,mc)))=(x,y){
     assert_eq!((t1,i1,d1,p,q),(t2,i2,d2,v,w));assert!(!mo&&mc&&p==q&&v==w);first=Some(json!({"t":t,"i":i1,"dx":d1,"pre":format!("{p:016x}"),"post":format!("{q:016x}")}));
   }}
   if rng.is_none()&&a.rng.position!=b.rng.position{rng=Some(json!({"t":t,"start":[format!("{ra:016x}"),format!("{rb:016x}")],"end":[format!("{:016x}",a.rng.position),format!("{:016x}",b.rng.position)]}));}
   if first.is_none(){assert!(a.cells==b.cells&&a.temperatures==b.temperatures&&a.birth==b.birth&&a.rng.position==b.rng.position);continue;}
   if region.iter().any(Option::is_none){
     // Scan one time per tick until first divergence in each window is witnessed.
     if world.is_none()||region[2].is_none(){
       for i in 0..n*n{
          if a.cells[i]==b.cells[i]&&a.temperatures[i]==b.temperatures[i]&&a.birth[i]==b.birth[i]{continue;}
          let ds:Vec<_>=meta.iter().map(|p|((i/n) as i64-p[0]).abs().max(((i%n) as i64-p[1]).abs())).collect();
          let rec=||json!({"t":t,"i":i,"ds":ds,"old":raw(&a,i),"new":raw(&b,i)});
          if world.is_none(){world=Some(rec());}
          if ds.iter().all(|d|*d>12)&&region[2].is_none(){region[2]=Some(rec());}
          for k in 0..2{if ds[k]<=12&&region[k].is_none(){region[k]=Some(rec());}}
          if world.is_some()&&region[2].is_some(){break;}
       }
     }
     for k in 0..2{if region[k].is_some(){continue;}
       let cx=meta[k][0];let cy=meta[k][1];
       'outer:for x in (cx-12).max(0)..=(cx+12).min(n as i64-1){for y in (cy-12).max(0)..=(cy+12).min(n as i64-1){
         let i=x as usize*n+y as usize;if a.cells[i]!=b.cells[i]||a.birth[i]!=b.birth[i]||a.temperatures[i]!=b.temperatures[i]{
           region[k]=Some(json!({"t":t,"i":i,"old":raw(&a,i),"new":raw(&b,i)}));break 'outer;}
       }}
     }
   }
   if rng.is_some()&&world.is_some()&&region.iter().all(Option::is_some){break;}
 }
 fs::write("pair.json",serde_json::to_vec(&json!({"first":first,"world":world,"rng":rng,"region":region,"meta":meta})).unwrap()).unwrap();
}
