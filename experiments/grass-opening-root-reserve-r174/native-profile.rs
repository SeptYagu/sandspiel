use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const PROFILE_GOAL:u8=12;
const DIRECT_DAYS:u32=42;
const ALL_DAYS:u32=49;
const DAY:u32=crate::climate::DAY_TICKS;

fn finite_root_plan(u:&Universe)->Vec<(usize,usize)>{
    use Species::*;
    let w=u.width as usize;let h=u.height as usize;
    let mut n=u.cells.iter().map(|c|c.ra).collect::<Vec<_>>();
    let mut plan=Vec::new();
    for x in 0..w{
        for y in 1..h.saturating_sub(2){
            let i=x*h+y;
            if u.cells[i].species!=Soil || !matches!(u.cells[i-1].species,Empty|Seed|Plant){continue;}
            let depth=(0..(h-y).min(9)).take_while(|&z|u.cells[i+z].species==Soil).count();
            if depth<3{continue;}
            for receiver in [i,i+1]{
                for source in (i+2..i+depth).rev(){
                    while n[receiver]<PROFILE_GOAL && n[source]>1{
                        n[source]-=1;n[receiver]+=1;plan.push((source,receiver));
                    }
                }
            }
        }
    }
    plan
}
fn apply_profile(u:&mut Universe,arm:&str,plan:&[(usize,usize)]){
    use Species::*;
    assert!(matches!(arm,"stock"|"redistributed"|"enriched"));
    if arm=="stock"{return;}
    for &(src,dst) in plan{
        assert_eq!(u.cells[src].species,Soil);
        assert_eq!(u.cells[dst].species,Soil);
        assert!(u.cells[dst].ra<PROFILE_GOAL);
        if arm=="redistributed"{assert!(u.cells[src].ra>1);u.cells[src].ra-=1;}
        u.cells[dst].ra+=1;
    }
}
fn no_changed_geometry(u:&Universe,before:&[crate::Cell]) -> String{
    use Species::*;
    assert_eq!(before.len(),u.cells.len());
    let canonical=|c:&crate::Cell|[c.species as u8,if c.species==Soil{0}else{c.ra},c.rb,c.clock];
    for (a,b) in before.iter().zip(u.cells.iter()) {
        assert_eq!(canonical(a),canonical(b));
        if b.species==Soil {assert!(b.ra<=crate::soil::MAX_FERTILITY);}
    }
    format!("{:x}",Sha256::digest(before.iter().flat_map(canonical).collect::<Vec<_>>()))
}
fn profile_receipt(u:&mut Universe,arm:&str)->Value {
    let before=u.cells.clone();let start=u.ecology_stats()[25..=26].to_vec();
    let plan=finite_root_plan(u);assert_eq!(plan,finite_root_plan(u));
    let rng=u.simulation_random_state();
    let heat=format!("{:x}",Sha256::digest(serde_json::to_vec(&u.temperatures).unwrap()));
    apply_profile(u,arm,&plan);
    let geometry=no_changed_geometry(u,&before);
    assert_eq!(rng,u.simulation_random_state());
    assert_eq!(heat,format!("{:x}",Sha256::digest(serde_json::to_vec(&u.temperatures).unwrap())));
    let after=u.ecology_stats()[25..=26].to_vec();
    assert_eq!(after[0],start[0]);
    assert_eq!(after[1],start[1]+if arm=="enriched"{plan.len() as u32}else{0});
    let mut target=BTreeMap::<usize,(u8,u8)>::new();
    for &(i,j) in &plan{
        assert_eq!(i/u.height as usize,j/u.height as usize);
        assert!(i>j&& i-j<=8);
        target.insert(j,(before[j].ra,u.cells[j].ra));
        if arm=="redistributed"{assert!(u.cells[i].ra>=1);}else{assert_eq!(u.cells[i].ra,before[i].ra);}
    }
    let actual_profile_sha=format!("{:x}",Sha256::digest(u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>()));
    let plan_sha=format!("{:x}",Sha256::digest(serde_json::to_vec(&plan).unwrap()));
    let surface_sha=format!("{:x}",Sha256::digest(serde_json::to_vec(&target).unwrap()));
    json!({"planPhysicalUnits":plan.len(),"receivers":target.len(),"before":start,"after":after,"geometryMaterialWater":geometry,
       "exactHeat":heat,"planSHA":plan_sha,"surfaceSHA":surface_sha,"physicalProfileSHA":actual_profile_sha})
}

#[test]
#[ignore]
fn r174_true_finite_opening_profile_guard(){
    use Species::*;
    let run=|arm:&str|{
        let mut s=Scenario::new(9,12);
        s.u.seed_initial_simulation(2339212493);
        for (x,deep) in [(1,5),(3,3)]{
            for y in 3..12{s.set_with(x,y,Soil,if y<5{4}else{deep},3);}
            for y in 3..12{let j=s.idx(x,y);s.u.temperatures[j]=14;}
        }
        s.set_with(3,2,Seed,30,0);
        s.set(5,2,Water);
        for y in 3..12 {s.set_with(5,y,Soil,9,2);}
        s.set_with(6,3,Soil,4,3);
        s.set_with(6,4,Soil,4,3);
        s.set(6,5,Stone);
        for y in 6..12{s.set_with(6,y,Soil,14,3);}
        s.set_with(7,3,Organic,botany::pack(4,7),23);
        let original=finite_root_plan(&s.u);
        assert_eq!(original.len(),30);
        assert!(original.iter().all(|(a,b)|a/12==b/12&&[1usize,3].contains(&(a/12))));
        let initially=s.u.cells.clone();
        let report=profile_receipt(&mut s.u,arm);
        for x in 5..=8{
            let range=x*12..(x+1)*12;
            assert_eq!(&s.u.cells[range.clone()],&initially[range]);
        }
        assert_eq!(s.u.cells[s.idx(5,2)].species,Water);
        assert_eq!(s.u.cells[s.idx(3,2)].species,Seed);
        let expected=if arm=="stock"{[4,4,4,4]}else{[12,12,12,10]};
        let v=[s.u.cells[s.idx(1,3)].ra,s.u.cells[s.idx(1,4)].ra,s.u.cells[s.idx(3,3)].ra,s.u.cells[s.idx(3,4)].ra];
        assert_eq!(v,expected);
        (report,v)
    };
    let (s,ss)=run("stock");let (r,rr)=run("redistributed");let (e,ee)=run("enriched");
    for k in ["before","geometryMaterialWater","exactHeat","planSHA","planPhysicalUnits","receivers"].iter(){
        assert_eq!(s[*k],r[*k]);assert_eq!(s[*k],e[*k]);
    }
    assert_eq!(r["surfaceSHA"],e["surfaceSHA"]);assert_ne!(r["physicalProfileSHA"],e["physicalProfileSHA"]);
    assert_eq!(s["before"],r["after"]);assert_eq!(e["after"][1].as_u64().unwrap()-r["after"][1].as_u64().unwrap(),30);
    fs::write(env::var("R174_RESULT").unwrap(),serde_json::to_vec(&json!({"scope":"opening only",
         "stock":s,"redistributed":r,"enriched":e,"stockSurface":ss,"redistributedSurface":rr,"enrichedSurface":ee})).unwrap()).unwrap();
}
