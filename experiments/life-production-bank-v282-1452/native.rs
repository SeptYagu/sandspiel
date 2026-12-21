//! Observation-only, uninterrupted, normal vs expiry-off mixed LIFE reference.
use super::*;
use sha2::{Digest,Sha256};
use serde_json::{json,Value};

const DAYS:u32=50;
const MIXED_START:[(&str,Species,usize);4]=[("grass",Plant,25),("mite",Mite,4),
    ("predator",Predator,1),("fungus",Fungus,4)];
const SEEDS:[[u32;5];4]=[
    [1972802761,3868787199,2196999604,1212764708,1385249256],[ 2541194336,46796082,3829842108,3560289224,1310751712 ],[ 2881155229,2334711074,1595431137,1052045017,1687952118 ],[ 3850999877,13309503,397167024,3118465799,2107737703 ],
];

fn seal(v:&Value)->String{
    format!("{:x}",Sha256::digest(&serde_json::to_vec(v).unwrap()))
}

fn opening(s:&Scenario)->Value{
    let u=&s.u; let t=u.life_trial.as_ref().unwrap();
    // Keep all observable paired opening state except exactly Trial.no_expiry.
    json!({"ticks":u.simulation_ticks,"cells":&u.cells,"temperatures":&u.temperatures,
        "birth":&u.birth,"winds":&u.winds,"burns":&u.burns,"wind_source":u.has_fluid_source(),
        "calm":u.calm_gpu,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
        "positions":&t.positions,"individuals":&t.records,"bank":u.shared_bed_checkpoint(),
        "moving":t.moving,"rest":t.rest,"cooldown":t.cooldown,"thermalTick":u.thermal_tick,
        "germinationStart":u.grass_germination_observation(),"seedBirthStart":u.grass_seed_birth_observation(),
        "inventory":u.ecology_stats(),"physical_water":u.ecology_water_ledger(),
        "tally":u.test_fauna_tally})
}

fn report(s:&Scenario,season:usize,seed:u32,age:bool,day:u32,water:u32,mineral:u32){
    let u=&s.u;
    let t=u.life_trial.as_ref().unwrap();
    assert!(u.test_shared_bed&&u.test_generous_ecology&&t.no_expiry==age);
    t.audit(u);
    let e=u.ecology_stats();
    let w=u.ecology_water_ledger();
    assert_eq!((e[25],e[26],w.iter().copied().sum::<u32>()),(water,mineral,water));
    let bank=u.shared_bed_checkpoint();
    assert_eq!(bank.len()%3,0);
    let conditions=u.grass_seed_conditions();
    assert_eq!(conditions.len(),9);
    let parked=conditions[8];
    assert!(parked as usize<=bank.len()/3);
    assert_eq!(conditions[..8].iter().copied().sum::<u32>()+parked,e[Seed as usize]);
    let stock:Vec<_>=MIXED_START.iter().map(|(_,kind,_)|e[*kind as usize]).collect();
    let founders:Vec<_>=MIXED_START.iter().map(|(_,kind,_)|t.records.iter()
        .filter(|p|p.species==*kind&&p.birth==season as u32*10*DAY_TICKS&&p.parent.is_none()
                 &&!p.arrival&&p.living()).count()).collect();
    let history=u.grass_germination_observation();
    assert!(!history.is_empty()&&(history.len()-1)%3==0);
    let ab: [u64;2]=history[1..].chunks_exact(3).fold([0,0],|mut q,x|{
        q[0]+=x[1] as u64;q[1]+=x[2] as u64;q
    });
    println!("LIFE_BANK_DAILY {}",json!({"season":season,"seed":seed,"ageOff":age,"day":day,
        "ticks":u.simulation_ticks,"water":e[25],"mineral":e[26],"waterPhases":w,
        "speciesPresent":stock,"originalAlive":founders,"parkedSeeds":parked,"bankEntries":bank.len()/3,
        "germinationsRolling":ab,"germinationCalendarFirst":history[1],"germinationCalendarLast":history[history.len()-3],
        "realMeals":u.test_fauna_tally}));
}

#[test]
#[ignore]
fn current_mixed_cohorts_with_production_shared_bed(){
    let season=std::env::var("LIFE_BANK_SEASON").unwrap().parse::<usize>().unwrap();
    let batch=std::env::var("LIFE_BANK_BATCH").unwrap().parse::<usize>().unwrap();
    assert!(season<4&&batch<2);
    let start=season as u32*10*DAY_TICKS;
    let horizon=start+DAYS*DAY_TICKS;
    let seeds=&SEEDS[season][if batch==0{0..3}else{3..5}];
    assert_eq!(seeds.len(),if batch==0{3}else{2});
    for &seed in seeds {
        let mut first:Option<String>=None;
        for age in [false,true] {
            let mut s=seasonal_basin_layout(seed,age,start,true);
            s.u.test_shared_bed=true;
            let e=s.u.ecology_stats();
            let t=s.u.life_trial.as_ref().unwrap();
            assert_eq!(t.no_expiry,age);
            assert_eq!(s.u.simulation_ticks,start);
            assert!(s.u.test_generous_ecology&&s.u.test_root_contiguous_reach&&s.u.test_predator_route&&
                s.u.test_partial_leaf_grazing&&s.u.test_animal_cost_stride==0&&s.u.test_plant_day_cost_stride==1);
            assert_eq!(s.u.test_predator_sight,super::super::fauna::SIGHT);
            assert!(!t.rest&&t.cooldown==0);
            assert!(s.u.shared_bed_checkpoint().is_empty());
            t.audit(&s.u);
            let before=opening(&s);let digest=seal(&before);
            if age{assert_eq!(first.as_ref(),Some(&digest),"opening changed beyond no_expiry");}
            else {first=Some(digest.clone());}
            let ids:Vec<_>=t.records.iter().enumerate().filter(|(_,r)|r.birth==start&&!r.arrival&&r.parent.is_none())
                .map(|(i,r)|(i,r.species)).collect();
            assert_eq!(ids.len(),34);
            for (_,kind,n) in MIXED_START{assert_eq!(ids.iter().filter(|(_,s)|*s==kind).count(),n);}
            println!("LIFE_BANK_OPEN {}",json!({"season":season,"seed":seed,"ageOff":age,"start":start,
                "horizon":horizon,"inputDigest":digest,"water":e[25],"mineral":e[26],"founders":ids,
                "w":s.w,"h":s.h,"bankEnabled":s.u.test_shared_bed}));
            report(&s,season,seed,age,0,e[25],e[26]);
            // Never restart/restore: the existing hidden bank and each native lineage ID stays in this Universe.
            for day in 1..=DAYS {
                s.run(DAY_TICKS);
                assert_eq!(s.u.simulation_ticks,start+day*DAY_TICKS);
                report(&s,season,seed,age,day,e[25],e[26]);
            }
            let t=s.u.life_trial.as_ref().unwrap();
            let mut own=vec![0usize;t.records.len()];
            for o in &t.records{
                let Some(m)=o.parent else{continue;};
                if !o.arrival && (t.records[m].species==o.species ||
                      (t.records[m].species==Plant&&o.species==Seed)) { own[m]+=1; }
            }
            for (id,k) in ids {
                let row=&t.records[id];
                assert_eq!((row.species,row.parent,row.arrival,row.birth),(k,None,false,start));
                let endpoint=row.finish.map(|p|p.0).unwrap_or(horizon);
                assert!(endpoint>=start&&endpoint<=horizon);
                assert_eq!(row.living(),row.finish.is_none());
                if age { assert!(!matches!(row.finish,Some((_,Outcome::Expired))),"expiry switch changed scope incorrectly"); }
                println!("LIFE_BANK_FOUNDER {}",json!({"season":season,"seed":seed,"ageOff":age,"id":id,
                  "species":k,"birth":row.birth,"finish":row.finish,"observed":endpoint-row.birth,
                  "censored":row.finish.is_none(),"designedTicks":lifecycle::assigned_limit_ticks(k,row.birth),
                  "ownBirths":own[id]}));
            }
            let counted=t.records.iter().filter(|r|r.species==Seed&&!r.arrival&&r.parent.is_some_and(|m|t.records[m].species==Plant)).count();
            let proof=s.u.grass_seed_birth_observation();
            let reported=proof[1..].chunks_exact(3).map(|c|c[1]as usize+c[2]as usize).sum::<usize>();
            assert_eq!(counted,reported);
            println!("LIFE_BANK_CLOSED {}",json!({"season":season,"seed":seed,"ageOff":age,"terminal":horizon,
                "grassSeedsAllParents":counted,"grassSeedsPhysicalObserver":reported}));
        }
    }
    println!("LIFE_BANK_WITNESS {} {} {}",season,batch,seeds.len());
}
