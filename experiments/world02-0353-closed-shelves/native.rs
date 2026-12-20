// Native diagnostic; ordinary production code is unmodified.
use super::*;
use super::Species::Soil;
use std::{collections::{BTreeMap,HashSet},fs,path::{Path,PathBuf}};
use serde_json::{json,Value};

fn number(x:&Value)->usize {x.as_u64().unwrap() as usize}
fn kv(x:&Value,k:&str)->usize {number(&x[k])}
fn inputs(dir:&Path)->(Value,Vec<u8>,Vec<u8>){
    (serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap(),
     fs::read(dir.join("cells.bin")).unwrap(),fs::read(dir.join("heat.bin")).unwrap())
}

#[test]
#[ignore]
fn world02_closed_shelf_native() {
    let loc=PathBuf::from(std::env::var("WORLD02_FIXTURE").unwrap());
    let arm=std::env::var("WORLD02_ARM").unwrap();
    assert!(matches!(arm.as_str(),"v1"|"shelves"));
    let (m0,base,heat0)=inputs(&loc.join("v1"));
    let (m1,changed,heat)=inputs(&loc.join("shelves"));
    let n=kv(&m0,"size");
    assert!(n==300||n==450);
    assert_eq!((base.len(),changed.len(),heat.len()),(4*n*n,4*n*n,2*n*n));
    assert_eq!(heat,heat0);
    assert_eq!(kv(&m0,"startTick"),0);
    for name in ["size","seed","startTick","simulationSeed","variant","geometry","heat","waterMask",
                 "pairBase","pairAdjusted","totals","status","shelves","transfer"] {
        assert_eq!(m0[name],m1[name],"{name}");
    }
    let transfers=m0["transfer"].as_array().unwrap();
    let shelves=m0["shelves"].as_array().unwrap();
    assert!(shelves.len()==2||shelves.is_empty());
    let mut expected=BTreeMap::<usize,i16>::new();
    let mut surface=Vec::new();
    let mut seen_layers=HashSet::new();
    if shelves.is_empty() {assert!(transfers.is_empty());}
    for t in transfers {
        let layer=kv(t,"layer");let x=kv(t,"x");let a=kv(t,"donor");let b=kv(t,"bufferDonor");
        let w1=kv(t,"reserveWater");let w2=kv(t,"bufferWater");let mineral=kv(t,"surfaceMineral");
        assert_eq!((layer/n,a,b),(x,layer+5,layer+6));
        assert!(seen_layers.insert(layer));
        assert!(w1>0&&w2<=2);assert_eq!(mineral,1);
        assert!((0..=6).all(|d|base[(layer+d)*4]==Soil as u8));
        assert!(matches!(base[(layer-1)*4],0|19));
        for (i,k,d) in [(layer+1,2,w1 as i16),(layer+2,2,w2 as i16),
                (a,2,-(w1 as i16)),(b,2,-(w2 as i16)),(layer,1,1),(a,1,-1)] {
            *expected.entry(i*4+k).or_default()+=d;
        }
        assert_eq!(changed[layer*4+2],base[layer*4+2]);
        assert_eq!(changed[(layer+1)*4+2],changed[layer*4+2]+2);
        assert_eq!(changed[(layer+2)*4+2]+1,changed[(layer+1)*4+2]);
        assert!(changed[(layer+1)*4+2]<super::super::soil::CAPACITY);
        assert!(changed[a*4+1]>0&&changed[a*4+2]>0&&changed[b*4+2]>0);
        surface.push(layer);
    }
    let mut checked_shelves=HashSet::new();
    for shelf in shelves {
        let first=kv(shelf,"start");let last=kv(shelf,"end");
        let c=shelf["columns"].as_array().unwrap();
        assert_eq!(c.len(),last-first+1);
        assert!(c.iter().any(|z|base[(kv(z,"surface")-1)*4]==Seed as u8));
        for (i,row) in c.iter().enumerate() {
            let top=kv(row,"surface");
            assert_eq!((kv(row,"x"),top/n),(first+i,first+i));
            assert!(checked_shelves.insert(top));
        }
    }
    assert_eq!(seen_layers,checked_shelves);
    for (i,(&a,&b)) in base.iter().zip(&changed).enumerate() {
        assert_eq!(i16::from(b)-i16::from(a),expected.get(&i).copied().unwrap_or(0));
    }

    let mut s=Scenario::new(n,n);
    let raw=if arm=="v1" {&base}else{&changed};
    for (i,c) in raw.chunks_exact(4).enumerate() {
        let species=match c[0]{0=>Species::Empty,1=>Species::Wall,3=>Species::Water,
             13=>Species::Stone,19=>Seed,22=>Soil,_=>panic!("unexpected initial material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    assert!(s.u.test_partial_leaf_grazing&&s.u.test_root_contiguous_reach&&s.u.test_generous_ecology);
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(kv(&m0,"simulationSeed") as u32);
    assert_eq!(s.u.simulation_ticks,0);
    let initial=s.u.ecology_stats();
    let totals=&m0["totals"];
    assert_eq!(initial[25] as usize,kv(totals,"liquid")+kv(totals,"soilWater"));
    assert_eq!(initial[26] as usize,kv(totals,"minerals")+kv(totals,"structureMinerals"));
    assert_eq!(initial[Seed as usize] as usize,kv(totals,"seeds"));
    assert_eq!((initial[Plant as usize],initial[Mite as usize],initial[Fungus as usize]),(0,0,0));

    Trial::start(&mut s.u,false);
    let initial_seed_ids:HashSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate()
        .filter(|(_,r)|r.species==Seed).map(|(i,_)|i).collect();
    assert_eq!(initial_seed_ids.len(),kv(totals,"seeds"));
    let mut start_rooted=HashSet::new();
    let mut successor_rooted=HashSet::new();
    let mut prior_moist=None;
    let mut previous_meals=0u32;
    for day in 0..=35u32 {
        if day>0 {s.run(DAY_TICKS);}
        let t=s.u.life_trial.as_ref().unwrap();
        t.audit(&s.u);
        let now=s.u.simulation_ticks;
        assert_eq!(now,day*DAY_TICKS);
        let e=s.u.ecology_stats();
        assert_eq!(&e[25..=26],&initial[25..=26]);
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
        let rooted_gen2=rooted.iter().filter(|&&id|generation[id]>=2).count();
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
        let valid_wet=|i:usize|{
            let c=s.u.cells[i];
            s.u.temperatures[i]>0 && match c.species {
                Soil=>c.ra>0&&c.rb>0,
                Species::Organic=>botany::water(c.ra)>0&&botany::nutrient(c.ra)>0,
                _=>false,
            }
        };
        let moist:HashSet<_>=surface.iter().copied().filter(|&i|valid_wet(i)).collect();
        let rewet=prior_moist.as_ref().map_or(0,|p:&HashSet<usize>|moist.difference(p).count());
        prior_moist=Some(moist.clone());
        let connected=surface.iter().filter(|&&i|valid_wet(i)&&valid_wet(i+1)).count();
        let cum_meals=s.u.test_fauna_tally[0];
        let meals=cum_meals.checked_sub(previous_meals).unwrap();
        previous_meals=cum_meals;
        println!("WORLD02_DAY {}",json!({"arm":arm,"seed":m0["seed"],"size":n,"day":day,"tick":now,
            "water":e[25],"mineral":e[26],"rooted_edible":rooted_edible,"alive_gen1":alive_gen1,
            "alive_gen2":alive_gen2,"rooted_gen2":rooted_gen2,"established_gen1_ids":start_rooted.len(),
            "established_gen2_ids":successor_rooted.len(),"true_new_family_seeds":natural_seeds,
            "mite_meals":meals,"mites_alive":mites,"active_mite_f1":f1,"mite_f1_one_day":f1_day,
            "fungi_alive":fungi,"fungal_births":fungal_births,
            "wet_surface_sites":moist.len(),"wet_connected_sites":connected,"daily_rewetted_sites":rewet}));
    }
}
