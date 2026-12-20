//! Stock-only lineage receipts. Sampling reads, does not mutate, Universe.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS,Outcome};
use super::super::{Cell,Species,Universe};
use self::Species::{Empty,Wall,Water,Stone,Plant,Seed,Soil,Organic,Mite,Predator,Fungus,Wood};
use std::{collections::{BTreeMap,HashSet,VecDeque},env,fs,path::PathBuf};
use serde::Serialize;
use serde_json::{json,Value};
const Q:u32=DAY_TICKS/8;
#[derive(Clone,Copy)]
enum Start { Founder(u32), Meadow }
fn family(t:&Trial,mode:Start)->Vec<Option<u8>> {
    let mut g=vec![None::<u8>;t.records.len()];
    for (id,p) in t.records.iter().enumerate() {
        if p.species!=Plant||p.arrival {continue;}
        if matches!(mode,Start::Founder(s) if p.birth==s) && p.parent.is_none(){g[id]=Some(0);continue;}
        let Some(seed_id)=p.parent else{continue;};
        let seed=&t.records[seed_id];
        if seed.species!=Seed||seed.arrival||seed.finish!=Some((p.birth,Outcome::Germinated)){continue;}
        if matches!(mode,Start::Meadow)&&seed.parent.is_none()&&seed.birth==0 {g[id]=Some(1);continue;}
        let Some(parent)=seed.parent else{continue;};
        if let Some(depth)=g[parent]{g[id]=Some((depth+1).min(4));}
    }
    g
}
fn published(g:Option<u8>)->bool{matches!(g,Some(1)|Some(2))}
fn near(u:&Universe,i:usize)->[Option<usize>;4]{
    let h=u.height as usize;let(x,y)=(i/h,i%h);
    [(y+1<h).then(||i+1),x.checked_sub(1).map(|_|i-h),
     (x+1<u.width as usize).then(||i+h),y.checked_sub(1).map(|_|i-1)]
}
fn is_bed(u:&Universe,j:usize)->bool{matches!(u.cells[j].species,Soil|Organic)}
#[derive(Default,Serialize)]
struct Track {
    first_alive_sample:Option<u32>,last_alive_sample:Option<u32>,
    first_root:Option<u32>,root_1d:Option<u32>,first_edible:Option<u32>,edible_1d:Option<u32>,
    root_samples:u32,edible_samples:u32, root_since:Option<u32>,edible_since:Option<u32>,
    last_root:Option<u32>,last_edible:Option<u32>,
    age7_sample:Option<u32>,age7_alive:Option<bool>,age7_rooted:Option<bool>,age7_edible:Option<bool>,
}
fn apply_sample(first:&mut Option<u32>,stable:&mut Option<u32>,since:&mut Option<u32>,
                last:&mut Option<u32>,count:&mut u32,yes:bool,now:u32) {
    if !yes {return;}
    first.get_or_insert(now);*count+=1;
    if last.is_none_or(|v|v+Q!=now){*since=Some(now);}
    *last=Some(now);
    if now-(*since).unwrap()>=DAY_TICKS{stable.get_or_insert(now);}
}
fn sample(u:&Universe,t:&Trial,g:&[Option<u8>],tracks:&mut Vec<Track>) {
    tracks.resize_with(t.records.len(),Track::default);
    let now=u.simulation_ticks;
    let mut rooted=vec![false;t.records.len()];
    let mut edible=vec![false;t.records.len()];
    let mut connected=vec![false;u.cells.len()];
    let mut queue=VecDeque::new();
    for (i,k) in t.positions.iter().enumerate() {
        let Some(k)=*k else{continue;};
        if !published(g[k])||u.cells[i].species!=Plant {continue;}
        if near(u,i)[..3].iter().flatten().any(|&j|is_bed(u,j)){
            rooted[k]=true;connected[i]=true;queue.push_back((i,k));
        }
    }
    while let Some((i,k))=queue.pop_front(){
        let ns=near(u,i);
        if u.cells[i].ra>=46&&ns.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){edible[k]=true;}
        for &j in ns.iter().flatten(){
            if !connected[j]&&t.positions[j]==Some(k)&&u.cells[j].species==Plant{
                connected[j]=true;queue.push_back((j,k));
            }
        }
    }
    for (k,p) in t.records.iter().enumerate() {
        if !published(g[k]) {continue;}
        let w=&mut tracks[k];
        if p.living(){w.first_alive_sample.get_or_insert(now);w.last_alive_sample=Some(now);}
        apply_sample(&mut w.first_root,&mut w.root_1d,&mut w.root_since,&mut w.last_root,&mut w.root_samples,rooted[k],now);
        apply_sample(&mut w.first_edible,&mut w.edible_1d,&mut w.edible_since,&mut w.last_edible,&mut w.edible_samples,edible[k],now);
        if now>=p.birth+7*DAY_TICKS&&w.age7_sample.is_none(){
            w.age7_sample=Some(now);w.age7_alive=Some(p.living());w.age7_rooted=Some(rooted[k]);w.age7_edible=Some(edible[k]);
        }
    }
}
fn receipt(t:&Trial,g:&[Option<u8>],obs:&[Track],last:u32)->Vec<Value> {
    let mut sprouts=vec![None;t.records.len()];
    let mut next_seed:Vec<Option<(u32,usize)>>=vec![None;t.records.len()];
    for (id,p) in t.records.iter().enumerate(){
        if published(g[id]) {
            let seed=p.parent.unwrap();
            assert!(sprouts[seed].replace(id).is_none(),"a real seed cannot produce two independent plants");
        }
        if p.species!=Seed||p.arrival{continue;}
        if let Some(m)=p.parent {
            if published(g[m])&&next_seed[m].is_none(){next_seed[m]=Some((p.birth,id));}
        }
    }
    let mut rows=Vec::new();
    for (id,s) in t.records.iter().enumerate(){
        let Some(m)=s.parent else{continue;};
        let Some(gen)=g[m] else{continue;};
        if s.species!=Seed||s.arrival||gen>1{continue;}
        let child=sprouts[id];
        assert_eq!(s.finish.is_some_and(|e|e.1==Outcome::Germinated),child.is_some());
        let traced=child.map(|c|{
            let a=&t.records[c];
            assert_eq!(g[c],Some(gen+1));
            assert_eq!(s.finish,Some((a.birth,Outcome::Germinated)));
            assert_eq!(a.parent,Some(id));
            json!({"owner":c,"birth":a.birth,"end":a.finish,"alive_at_end":a.living(),
                   "samples":&obs[c],"next_seed":next_seed[c]})
        });
        rows.push(json!({"seed":id,"mother":m,"generation":gen+1,"emitted":s.birth,"seed_end":s.finish,
            "seed_alive_at_end":s.living(),"child":traced,"last":last}));
    }
    rows
}
fn expected_direct_emissions(t:&Trial,start:Start)->[usize;2] {
    let founder=|p:&super::Individual|p.species==Plant&&!p.arrival&&p.parent.is_none()
         &&matches!(start,Start::Founder(s) if p.birth==s);
    let mut count=[0usize;2];
    for s in &t.records{
        let Some(m)=s.parent else{continue;};let p=&t.records[m];
        if s.species!=Seed||s.arrival||p.species!=Plant||p.arrival {continue;}
        if founder(p){count[0]+=1;continue;}
        let Some(old)=p.parent else{continue;};let old=&t.records[old];
        if old.species!=Seed||old.arrival||old.finish!=Some((p.birth,Outcome::Germinated)){continue;}
        match start {
            Start::Founder(_) if old.parent.is_some_and(|k|founder(&t.records[k])) => count[1]+=1,
            Start::Meadow if old.parent.is_none()&&old.birth==0 => count[1]+=1,
            _=>{},
        }
    }
    count
}
fn controlled(case:u32)->(Scenario,Start) {
    let (rng,season,web)=match case{0=>(16,0,false),1=>(73,0,false),4=>(73,0,true),5=>(191,10,true),16=>(3423217091,0,false),17=>(1195073049,10,true),_=>panic!("unexpected controlled world")};
    let start=season*DAY_TICKS;let mut s=Scenario::new(301,17);let y=9;
    s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
    s.soil(0,y+1,301,16,4,super::super::soil::INITIAL_FERTILITY);
    for x in 0..301{s.set(x,16,Wall);}
    for k in 0..100{s.set_with(1+3*k,y,Plant,55,botany::pack(1,1));}
    if web {
        for patch in 0..10 {
            let x=3+30*patch;s.set(x,y,Wood);
            s.set_with(x+6,y,Organic,botany::pack(2,4),0);
            s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
        }
        for x in [35,185]{s.set(x,y-1,Predator);}
    }
    s.u.restore_simulation_ticks(start);Trial::start(&mut s.u,false);
    for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
    assert_eq!(s.count(Plant),100);
    (s,Start::Founder(start))
}
fn rust_count(t:&Trial,k:Species)->usize { t.records.iter().filter(|i|i.species==k&&i.living()).count() }
fn number(v:&Value,k:&str)->usize {v[k].as_u64().unwrap() as usize}
fn meadow(dir:PathBuf,n:usize)->(Scenario,Start){
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    assert_eq!(number(&m,"size"),n);
    let bytes=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((bytes.len(),heat.len()),(4*n*n,2*n*n));
    let mut s=Scenario::new(n,n);
    for (i,c) in bytes.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unexpected stock map material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(number(&m,"rngSeed") as u32);
    let e=s.u.ecology_stats();
    assert_eq!((e[Plant as usize],e[Mite as usize],e[Fungus as usize]),(0,0,0));
    assert_eq!((e[25] as usize,e[26] as usize,e[Seed as usize] as usize),(number(&m,"water"),number(&m,"mineral"),number(&m,"seeds")));
    Trial::start(&mut s.u,false);
    (s,Start::Meadow)
}


#[test]
#[ignore]
fn grass_full_fate_0704_native(){
    let label=env::var("FATE_CASE").unwrap();let mode=env::var("FATE_OBSERVE").unwrap();
    assert!(matches!(mode.as_str(),"on"|"off"));
    let roots=label.starts_with("f0-");
    let n=if roots{301}else{label[1..4].parse::<usize>().unwrap()};
    let case=if roots{label[3..].parse::<u32>().unwrap()}else{99u32};
    let (mut s,start)=if roots{controlled(case)}else{meadow(PathBuf::from(env::var("FATE_FIXTURE").unwrap()),n)};
    assert!(s.u.test_partial_leaf_grazing&&s.u.test_generous_ecology&&s.u.test_root_contiguous_reach);
    let t0=s.u.simulation_ticks;let days=if roots{37}else{35};
    let initial=s.u.ecology_stats();
    super::grass_first_root_0734::configure(!roots&&mode=="on");
    let arm=env::var("RAINCAP_ARM").unwrap();
    assert!(matches!(arm.as_str(),"stock"|"cap"));
    super::grass_draining_cap_1150::configure(arm=="cap");
    assert_eq!((t0%8,t0%super::super::weather::INTERVAL),(0,0));
    let initial_plants=rust_count(s.u.life_trial.as_ref().unwrap(),Plant);
    let initial_mites:HashSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate()
        .filter(|(_,a)|a.species==Mite&&!a.arrival&&a.parent.is_none()).map(|(id,_)|id).collect();
    println!("GSS_OPEN {}",json!({"plants":initial_plants,"mites":initial_mites.len(),
                                  "rng":s.u.simulation_random_state()}));
    let initial_seed_ids:HashSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate()
        .filter(|(_,a)|a.species==Seed).map(|(id,_)|id).collect();
    let mut obs=Vec::<Track>::new();
    let mut start_rooted=HashSet::new();let mut successor_rooted=HashSet::new();
    let mut prior_rooted_gen2=HashSet::new();let mut previous_meals=0;let mut web_previous_meals=0;
    let (mut rain_day,mut prior_drop,mut prior_snow)=(0u32,0u32,0u32);
    println!("GRF_START {}",json!({"label":label,"mode":mode,"start":t0,"end":t0+days*DAY_TICKS,
             "days":days,"water":initial[25],"mineral":initial[26],"initial_seeds":initial_seed_ids.len()}));
    for slot in 0..=days*8 {
        if slot>0{
            for _ in 0..Q{
                s.u.tick();
                if s.u.simulation_ticks%8==0{
                    if mode=="on"&&!roots{super::grass_first_root_0734::close_step(&s.u);}
                    let fresh=s.u.simulation_ticks%super::super::weather::INTERVAL==0;
                    let dp=s.u.climate.precipitation- if fresh{0}else{prior_drop};
                    let sn=s.u.climate.snow- if fresh{0}else{prior_snow};
                    rain_day+=dp-sn;
                    prior_drop=s.u.climate.precipitation;prior_snow=s.u.climate.snow;
                }
            }
        }
        let t=s.u.life_trial.as_ref().unwrap();let now=s.u.simulation_ticks;
        assert_eq!(now,t0+slot*Q);
        if mode=="on"{sample(&s.u,t,&family(t,start),&mut obs);}
        if slot%8!=0 {continue;}
        let day=slot/8;
        t.audit(&s.u);
        let e=s.u.ecology_stats();
        assert_eq!(s.u.ecology_water_ledger().iter().sum::<u32>(),e[25]);
        assert_eq!(&e[25..=26],&initial[25..=26]);
        println!("GRF_LEDGER {}",json!({"day":day,"tick":now,"water":e[25],"mineral":e[26]}));
        let g=family(t,start);
        let edible=s.u.cells.iter().enumerate().filter(|&(i,c)|{
            c.species==Plant&&c.ra>=46&&t.positions[i].is_some_and(|id|g[id].is_some())&&
            near(&s.u,i)[..3].iter().flatten().any(|&j|is_bed(&s.u,j))&&
            near(&s.u,i).iter().flatten().any(|&j|matches!(s.u.cells[j].species,Empty|Mite|Fungus))
        }).count();
        let actual=s.u.test_fauna_tally[0];
        let alive=rust_count(t,Mite);
        let f1=t.records.iter().filter(|a|a.species==Mite&&!a.arrival&&a.parent.is_some_and(|id|initial_mites.contains(&id))).count();
        let f1d=t.records.iter().filter(|a|a.species==Mite&&!a.arrival&&a.parent.is_some_and(|id|initial_mites.contains(&id))&&
                a.finish.map_or(now,|v|v.0)-a.birth>=DAY_TICKS).count();
        let sum=initial_mites.iter().map(|&j|t.records[j].finish.map_or(now,|v|v.0)-t0).map(u64::from).sum::<u64>();
        println!("GSS_WEB {}",json!({"arm":arm,"day":day,"tick":now,"family_edible_contact":edible,
                 "mite_meals":actual-web_previous_meals,"mite_alive":alive,"stock_mites":initial_mites.len(),
                 "mite_direct_f1":f1,"mite_f1_day":f1d,"mite_founder_ticks":sum,
                 "fungi_alive":rust_count(t,Fungus)}));
        println!("GSC_RAIN {}",json!([day,rain_day]));rain_day=0;
        web_previous_meals=actual;
        if roots{
            if day==0{continue;}
            let g=family(t,start);
            let mut contact=HashSet::new();
            for(i,k)in t.positions.iter().enumerate(){
                let Some(id)=*k else{continue;};
                if g[id]==Some(1)&&s.u.cells[i].species==Plant&&i%s.h+1<s.h&&is_bed(&s.u,i+1){contact.insert(id);}
            }
            let out=t.records.iter().filter(|r|r.species==Seed&&!r.arrival&&r.parent.is_some_and(|k|g[k]==Some(0))).count();
            let living=t.records.iter().enumerate().filter(|(k,r)|g[*k]==Some(0)&&r.living()).count();
            println!("GRF_DAY {}",json!({"case":case,"day":day,"live_grass":e[Plant as usize],
                "high_energy_leaf":s.u.cells.iter().filter(|c|c.species==Plant&&c.ra>=46).count(),
                "F1_bed_contact":contact.len(),"mite_meals":s.u.test_fauna_tally[0],"living_mites":s.count(Mite),
                "F0_seeds":out,"live_founders":living}));
            continue;
        }
        let mut generation=vec![0u16;t.records.len()];
        for (i,r) in t.records.iter().enumerate() {
            if r.species!=Plant||r.arrival {continue;}
            let Some(seed)=r.parent else {continue;};
            let q=&t.records[seed];
            if q.species!=Seed||q.arrival||q.finish!=Some((r.birth,Outcome::Germinated)) {continue;}
            if initial_seed_ids.contains(&seed) {generation[i]=1;continue;}
            let Some(parent)=q.parent else {continue;};
            if generation[parent]!=0 {generation[i]=generation[parent]+1;}
        }
        let bed=|i:usize|matches!(s.u.cells[i].species,Soil|Species::Organic);
        let offsets=|i:usize| {
            let (x,y)=(i/n,i%n);
            [(y+1<n).then(||i+1),x.checked_sub(1).map(|_|i-n),
             (x+1<n).then(||i+n),y.checked_sub(1).map(|_|i-1)]
        };
        let rooted:HashSet<_>=t.positions.iter().enumerate().filter_map(|(i,&id)|{
            (s.u.cells[i].species==Plant &&
                offsets(i)[..3].iter().flatten().any(|&k|bed(k))).then_some(id).flatten()
        }).collect();
        let rooted_edible=t.positions.iter().enumerate().filter(|&(i,&id)|{
            let c=s.u.cells[i];
            c.species==Plant && c.ra>=46 && id.is_some_and(|k|rooted.contains(&k)) &&
            offsets(i).iter().flatten().any(|&k|matches!(s.u.cells[k].species,Species::Empty|Mite|Fungus))
        }).count();
        for &id in &rooted {
            if generation[id]==1 {start_rooted.insert(id);}
            if generation[id]>=2 {successor_rooted.insert(id);}
        }
        let alive_gen1=t.records.iter().enumerate().filter(|(i,r)|generation[*i]==1&&r.living()).count();
        let alive_gen2=t.records.iter().enumerate().filter(|(i,r)|generation[*i]>=2&&r.living()).count();
        let today_rooted_gen2:HashSet<_>=rooted.iter().copied().filter(|&id|generation[id]>=2).collect();
        let rooted_gen2=today_rooted_gen2.len();
        let rooted_gen2_consecutive=prior_rooted_gen2.intersection(&today_rooted_gen2).count();
        prior_rooted_gen2=today_rooted_gen2;
        let initial_seed_germinations=generation.iter().filter(|&&g|g==1).count();
        let natural_seeds=t.records.iter().filter(|a|a.species==Seed&&!a.arrival&&
            a.parent.is_some_and(|k|generation[k]>0)).count();
        let (mut f1,mut f1_day,mut mites,mut fungi,mut fungal_births)=(0usize,0usize,0usize,0usize,0usize);
        for a in &t.records {
            if a.species==Mite {
                mites+=usize::from(a.living());
                if !a.arrival && a.parent.is_some_and(|k|t.records[k].species==Mite&&t.records[k].arrival) {
                    f1+=1;
                    f1_day+=usize::from(a.finish.map_or(now,|v|v.0)-a.birth>=DAY_TICKS);
                }
            }
            if a.species==Fungus {
                fungi+=usize::from(a.living());
                fungal_births+=usize::from(!a.arrival&&a.parent.is_some());
            }
        }
        let cum_meals=s.u.test_fauna_tally[0];
        let meals=cum_meals.checked_sub(previous_meals).unwrap();
        previous_meals=cum_meals;
        println!("GRF_DAY {}",json!({"day":day,"tick":now,
            "water":e[25],"mineral":e[26],"rooted_edible":rooted_edible,"alive_gen1":alive_gen1,
            "alive_gen2":alive_gen2,"rooted_gen2":rooted_gen2,"rooted_gen2_consecutive":rooted_gen2_consecutive,
            "initial_seed_germinations":initial_seed_germinations,"established_gen1_ids":start_rooted.len(),
            "established_gen2_ids":successor_rooted.len(),"true_new_family_seeds":natural_seeds,
            "mite_meals":meals,"mites_alive":mites,"active_mite_f1":f1,"mite_f1_one_day":f1_day,
            "fungi_alive":fungi,"fungal_births":fungal_births}));

    }
    super::grass_first_root_0734::print_receipt(&s.u);
    super::grass_draining_cap_1150::print_receipt();
    let tr=s.u.life_trial.as_ref().unwrap();
    let count=expected_direct_emissions(tr,start);
    println!("GRF_EXPECTED {}",json!(count));
    let group=family(tr,start);let depth=if roots {0}else{1};
    let mothers:Vec<_>=tr.records.iter().enumerate().filter(|(i,_)|group[*i]==Some(depth))
        .map(|(i,r)|json!({"id":i,"birth":r.birth,"end":r.finish,"alive":r.living()})).collect();
    if roots {assert_eq!(mothers.len(),100);}
    println!("GSS_MOTHERS {}",json!(mothers));
    if mode=="on"{
        let rows=receipt(tr,&family(tr,start),&obs,s.u.simulation_ticks);
        assert_eq!(rows.iter().filter(|r|r["generation"]==1).count(),count[0]);
        assert_eq!(rows.iter().filter(|r|r["generation"]==2).count(),count[1]);
        println!("GRF_FATE_COUNT {}",rows.len());
        for row in rows {println!("GRF_FATE {}",row);}
    }else{assert!(obs.is_empty());println!("GRF_FATE_COUNT 0");}
    let mut state=Vec::<u8>::with_capacity(8*s.w*s.h);
    for c in &s.u.cells {state.extend_from_slice(&[c.species as u8,c.ra,c.rb,c.clock]);}
    for &v in &s.u.temperatures{state.extend_from_slice(&v.to_le_bytes());}
    for &v in &s.u.birth{state.extend_from_slice(&v.to_le_bytes());}
    state.extend(serde_json::to_vec(&json!({"clock":s.u.simulation_ticks(),
        "rng":s.u.simulation_random_state(),"weather":s.u.weather_checkpoint(),"bank":s.u.shared_bed_checkpoint(),
        "resources":s.u.ecology_stats(),"compartments":s.u.ecology_water_ledger(),"lineages":tr,
        "grass":s.u.grass_germination_observation(),"births":s.u.animal_birth_observation(),"deaths":s.u.animal_death_observation()})).unwrap());
    fs::write(env::var("FATE_STATE").unwrap(),state).unwrap();
}
#[test]
fn grass_full_fate_0704_micro(){
    let mut s=Scenario::new(12,10);let (mom,a,clone,third,ghost,new,empty_seed)=(s.idx(1,2),s.idx(4,2),s.idx(4,3),s.idx(4,4),s.idx(9,1),s.idx(8,1),s.idx(7,1));
    s.set_with(1,2,Plant,60,0);s.set(4,5,Soil);s.set(9,1,Plant);
    Trial::start(&mut s.u,false);
    // Mark ghost as an actual immigrant in the native identity model.
    let ghost_id=s.u.life_trial.as_ref().unwrap().positions[ghost].unwrap();
    s.u.life_trial.as_mut().unwrap().records[ghost_id].arrival=true;
    s.u.simulation_ticks=Q;
    super::grow(&mut s.u,mom,a,Seed,true);s.set(4,2,Seed);
    super::germinate(&mut s.u,a,None);s.set_with(4,2,Plant,60,0);
    super::grow(&mut s.u,a,clone,Plant,false);s.set_with(4,3,Plant,60,0);
    super::grow(&mut s.u,a,third,Plant,false);s.set_with(4,4,Plant,59,0);
    super::grow(&mut s.u,mom,empty_seed,Seed,true);s.set(7,1,Seed);
    super::grow(&mut s.u,ghost,new,Seed,true);s.set(8,1,Seed);
    let child=s.u.life_trial.as_ref().unwrap().positions[a].unwrap();
    let mut traces=Vec::new();
    for z in 1..=9 {
        s.u.simulation_ticks=z*Q;
        let tr=s.u.life_trial.as_ref().unwrap();
        sample(&s.u,tr,&family(tr,Start::Founder(0)),&mut traces);
    }
    assert_eq!((traces[child].first_root,traces[child].first_edible),(Some(Q),Some(Q)));
    assert_eq!((traces[child].root_1d,traces[child].edible_1d),(Some(9*Q),Some(9*Q)));
    let mut rows=receipt(s.u.life_trial.as_ref().unwrap(),&family(s.u.life_trial.as_ref().unwrap(),Start::Founder(0)),&traces,9*Q);
    assert_eq!(rows.len(),2);
    assert_eq!(rows.remove(0)["child"]["owner"].as_u64(),Some(child as u64));
    assert!(rows.remove(0)["child"].is_null());
    // Replace all tissue at an old coordinate: no living clone or replacement
    // can reactivate the original independent owner after its last loss.
    for(i,x,y) in [(a,4,2),(clone,4,3),(third,4,4)]{
        super::lost(&mut s.u,i,Outcome::Eaten);s.set(x,y,Empty);
    }
    super::arrive(&mut s.u,third,Plant);s.set_with(4,4,Plant,90,0);
    s.u.simulation_ticks=Q+7*DAY_TICKS;
    let tr=s.u.life_trial.as_ref().unwrap();
    sample(&s.u,tr,&family(tr,Start::Founder(0)),&mut traces);
    assert_eq!((traces[child].age7_alive,traces[child].age7_edible),(Some(false),Some(false)));
    let rows=receipt(tr,&family(tr,Start::Founder(0)),&traces,s.u.simulation_ticks);
    assert_eq!(rows[0]["child"]["end"][1].as_str(),Some("Eaten"));
}
