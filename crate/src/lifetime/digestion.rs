//! Native litter/wood feeding diagnostic. No mutation of an active world or its RNG.
use super::{checkpoint::{advance,bytes,digest,ledger,State},*};
use std::{cell::RefCell,collections::BTreeMap};

#[derive(Default, serde::Serialize, Debug)]
struct Bite {
    count:u32,
    gained:u32,
    lost:u32,
    full_waste:u32,
    // Wood: water moved into the newly made litter. Litter: decay units spent.
    substrate_cost:u32,
}

impl Bite {
    fn record(&mut self,energy:u8,offer:u8,cost:u8) {
        assert!(energy<=100);
        let gained=offer.min(100-energy);
        self.count+=1;
        self.gained+=gained as u32;
        self.lost+=(offer-gained) as u32;
        self.full_waste+=u32::from(gained==0);
        self.substrate_cost+=cost as u32;
    }
}

#[derive(Default)]
struct Observer {
    counts:BTreeMap<(usize,u32),[Bite;2]>,
}

thread_local! {
    static OBS:RefCell<Option<Observer>> = const {RefCell::new(None)};
}

pub(crate) fn observe(u:&Universe,position:usize,energy:u8,kind:usize,offer:u8,cost:u8) {
    OBS.with(|store| {
        let mut store=store.borrow_mut();
        let Some(obs)=store.as_mut() else {return;};
        let Some(t)=u.life_trial.as_ref() else {return;};
        let id=t.positions[position].expect("fungal tissue should have an identity");
        let founder=&t.records[id];
        assert_eq!(founder.species,Fungus);
        if founder.parent.is_some() || founder.arrival {return;}
        assert!(founder.finish.is_none());
        let day=(u.simulation_ticks-founder.birth)/DAY_TICKS;
        obs.counts.entry((id,day)).or_default()[kind].record(energy,offer,cost);
    });
}

fn fixture(seed:u32,off:bool,start:u32)->Scenario {
    // Same matched food + water layout as prior founder contact diagnostics.
    use super::super::Species::{Empty,Plant,Soil,Wood};
    let mut s=seasonal_basin(seed,off,start);
    s.u.life_trial=None;
    let locations=[(6,7),(14,15),(22,23),(30,29)];
    for (x,_) in locations {
        assert_eq!(s.u.cells[s.idx(x,17)].species,Empty);
        s.set(x,17,Fungus);
    }
    let before=ledger(&s.u);
    let rng=s.u.simulation_random_state();
    let weather=s.u.weather_checkpoint();
    for (x,near_water) in locations {
        for ((x0,y0),(x1,y1),a,b) in [
            ((x-2,18),(x,18),Wood,Plant),
            ((x+2,19),(near_water,17),Soil,Empty)
        ] {
            let (i,j)=(s.idx(x0,y0),s.idx(x1,y1));
            assert_eq!((s.u.cells[i].species,s.u.cells[j].species),(a,b));
            s.u.cells.swap(i,j);
            s.u.temperatures.swap(i,j);
        }
    }
    assert_eq!(ledger(&s.u),before,"relocation must keep the initial budget");
    assert_eq!(s.u.simulation_random_state(),rng);
    assert_eq!(s.u.weather_checkpoint(),weather);
    Trial::start(&mut s.u,off);
    s
}

#[test]
fn fungal_digestion_counts_only_applied_energy_and_resource_spent() {
    let mut b=Bite::default();
    b.record(30,26,1);
    b.record(95,26,1);
    b.record(100,26,0);
    assert_eq!([b.count,b.gained,b.lost,b.full_waste,b.substrate_cost],[3,31,47,1,2]);
}

#[test]
#[ignore]
fn fungal_founder_digestion_ledger_matched() {
    let season:usize=std::env::var("LIFE_FLUX_SEASON").unwrap().parse().unwrap();
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for off in [false,true] {
        for seed in [257,263,269,271,277,281] {
            let mut measured=fixture(seed,off,start);
            let mut control=fixture(seed,off,start);
            let budget=ledger(&control.u);
            assert_eq!(digest(&bytes(&State::capture(&measured.u))),digest(&bytes(&State::capture(&control.u))));
            OBS.with(|o|assert!(o.replace(Some(Observer::default())).is_none()));
            advance(&mut measured,start+8*DAY_TICKS,&budget);
            let mut observed=OBS.with(|o|o.take().unwrap());
            advance(&mut control,start+8*DAY_TICKS,&budget);
            let exact=digest(&bytes(&State::capture(&measured.u)));
            assert_eq!(exact,digest(&bytes(&State::capture(&control.u))),"observer changed state");
            let trial=measured.u.life_trial.as_ref().unwrap();
            let founders:Vec<_>=trial.records.iter().enumerate().filter_map(|(id,f)| {
                if f.species!=Fungus || f.parent.is_some() || f.arrival {return None;}
                let (end,cause)=f.finish.map_or((measured.u.simulation_ticks,"censored".into()),|(t,c)|(t,format!("{c:?}")));
                let days:Vec<_>=(0..=8).filter_map(|d|observed.counts.remove(&(id,d))
                    .map(|day|serde_json::json!({"day":d,"wood":day[0],"litter":day[1]}))).collect();
                Some(serde_json::json!({"id":id,"ticks":end-f.birth,"cause":cause,"days":days}))
            }).collect();
            assert_eq!(founders.len(),4);
            assert!(observed.counts.is_empty(),"descendant or out-of-window tally");
            println!("FOUNDER_DIGESTION {}",serde_json::json!({"seed":seed,"season":season,
                "noExpiry":off,"state":exact,"fungi":founders}));
        }
    }
}
