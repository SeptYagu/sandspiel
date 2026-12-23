
#[derive(Default)]
struct SeedContact{try_count:u32,first:Option<(u32,usize,u8,u8)>,first_ready:Option<u32>}
struct PaidSeed{seed:usize,child:usize,tick:u32,site:usize,w:u8,bed_n:u8,reserve_n_before:u8,reserve_n_after:u8}
struct WaterTape{change:bool,contacts:BTreeMap<usize,SeedContact>,paid:Vec<PaidSeed>}
thread_local!{static R175_TAPE:RefCell<Option<WaterTape>>=const{RefCell::new(None)};}
fn start_tape(change:bool){
    R175_TAPE.with(|t|{assert!(t.borrow().is_none());*t.borrow_mut()=Some(WaterTape{change,contacts:BTreeMap::new(),paid:vec![]});});
}
fn end_tape()->WaterTape{R175_TAPE.with(|t|t.borrow_mut().take().unwrap())}
pub(crate) fn r175_ready(u:&Universe,i:usize,stock:bool,alternative:bool)->bool{
    if !stock&&!alternative{return false;}
    R175_TAPE.with(|t|{
        let mut t=t.borrow_mut();
        let Some(t)=t.as_mut() else{return false;};
        assert!(!(stock&&alternative));
        let id=u.life_trial.as_ref().unwrap().positions[i].expect("trace an actual visible native Seed");
        let c=t.contacts.entry(id).or_default();
        if stock&&c.first_ready.is_none(){c.first_ready=Some(u.simulation_ticks);}
        if alternative{
            let w=botany::water(u.cells[i].rb);
            let n=u.cells[i+1].ra;
            assert!(w>0&&n>0);
            c.try_count+=1;
            if c.first.is_none(){c.first=Some((u.simulation_ticks,i,w,n));}
        }
        t.change&&alternative
    })
}
pub(crate) fn r175_paid(u:&Universe,seed:usize,i:usize,old_seed:Cell,old_bed:Cell){
    use Species::*;
    let trace=u.life_trial.as_ref().unwrap();
    let child=trace.positions[i].expect("one real new child in same cell");
    let b=u.cells[i+1];let p=u.cells[i];
    let w=botany::water(old_seed.rb);let nr=botany::nutrient(old_seed.rb);
    assert_eq!((old_seed.species,p.species,old_bed.species,b.species),(Seed,Plant,Soil,Soil));
    assert!(w>0&&old_bed.ra>0&&nr<botany::MAX_RESERVE);
    assert_eq!((b.rb,old_bed.rb,b.ra+1,p.rb,p.ra),(0,0,old_bed.ra,botany::pack(w,nr+1),55));
    assert!(child>seed);
    assert_eq!(trace.records[child].parent,Some(seed));
    assert_eq!(trace.records[child].birth,u.simulation_ticks);
    assert!(trace.records[seed].finish.is_some_and(|(tick,reason)|tick==u.simulation_ticks&&matches!(reason,Outcome::Germinated)));
    R175_TAPE.with(|t|t.borrow_mut().as_mut().unwrap().paid.push(PaidSeed{seed,child,tick:u.simulation_ticks,site:i,
         w,bed_n:old_bed.ra,reserve_n_before:nr,reserve_n_after:nr+1}));
}
#[test]
#[ignore]
fn r175_real_internal_seed_water_guard(){
    use Species::*;
    let mut out=vec![];
    for mode in ["own-one","own-two","no-carried-water","no-bed-mineral","frozen-bed","cold-embryo",
         "four-cover-cells","dry-litter","unchanged-wet","nonvisible-dispatch","adjacent-hazard","no-free-reserve-space"] {
        let mut pair=Vec::new();
        for change in [false,true]{
            let mut s=Scenario::new(5,11);
            let (x,y)=(2,5);let i=s.idx(x,y);let j=i+1;
            let bw=u8::from(mode=="unchanged-wet")*3;
            let bn=if mode=="no-bed-mineral"{0}else{4};
            let sw=match mode {"no-carried-water"|"unchanged-wet"=>0,"own-two"=>2,_=>1};
            let sn=if mode=="no-free-reserve-space"{botany::MAX_RESERVE}else{0};
            s.u.seed_initial_simulation(316730921);
            s.u.temperatures.fill(18);
            s.set_with(x,y,Seed,30,botany::pack(sw,sn));
            if mode=="dry-litter"{s.set_with(x,y+1,Organic,botany::pack(0,bn),0);}
            else {s.set_with(x,y+1,Soil,bn,bw);}
            match mode {
                "frozen-bed"=>s.u.temperatures[j]=0,
                "cold-embryo"=>s.u.temperatures[i]=2,
                "four-cover-cells"=>for k in 1..=4{s.set_with(x,y-k,Soil,3,1);},
                "adjacent-hazard"=>s.set(x+1,y,Fire),
                _=>{}
            }
            Trial::start(&mut s.u,false);
            lifecycle::born(&mut s.u,i);
            let seed=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
            let stock_status=botany::visible_seed_condition_map(&s.u)[i];
            let budget=s.u.ecology_stats()[25..=26].to_vec();
            let before=s.u.cells[j];
            start_tape(change);
            for _ in 0..96 {
                if s.u.cells[i].species!=Seed{break;}
                s.u.simulation_ticks+=8;s.u.marks.clear();
                if mode=="nonvisible-dispatch"{botany::step_parked_seed(&mut s.u,x,y);}
                else{botany::step_cell(&mut s.u,x,y,100);}
                assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
            }
            let tape=end_tape();
            let u=&s.u;let t=u.life_trial.as_ref().unwrap();
            t.audit(u);
            let selected=matches!(mode,"own-one"|"own-two");
            let expected=(change&&selected)||mode=="unchanged-wet";
            assert_eq!(u.cells[i].species, if expected{Plant}else if mode=="adjacent-hazard"{Organic}else{Seed});
            assert_eq!(tape.paid.len(),usize::from(change&&selected));
            let contacts=tape.contacts.get(&seed);
            assert_eq!(contacts.is_some_and(|k|k.try_count>0),selected);
            if expected{
                let desc=t.positions[i].unwrap();
                assert_eq!(t.records[desc].parent,Some(seed));
                assert!(t.records[seed].finish.is_some_and(|(_,cause)|matches!(cause,Outcome::Germinated)));
                assert_eq!((u.cells[j].ra,u.cells[j].rb,u.cells[i].rb,u.cells[i].ra),
                   (before.ra-1,before.rb-u8::from(!selected),botany::pack(if selected{sw}else{1},1),55));
                assert!(rooted_food(&s).0.contains(&desc));
            }else{assert_eq!(u.cells[j],before);}
            pair.push(json!({"change":change,"physical":full_field_state(u),"budget":budget,"rooted":expected,
                "actualPaid":tape.paid.iter().map(|p|[p.seed as u32,p.child as u32,p.tick,p.site as u32,p.w as u32,
                     p.bed_n as u32,p.reserve_n_before as u32,p.reserve_n_after as u32]).collect::<Vec<_>>(),
                "beforeBed":[before.rb,before.ra],"afterBed":[u.cells[j].rb,u.cells[j].ra],
                "seedOpeningWater":sw,"childWater":if expected{botany::water(u.cells[i].rb)}else{0},
                "stockVisibleCondition":stock_status,"distinctSeed":seed,
                "trace":contacts.map(|x|json!([x.try_count,x.first,x.first_ready]))}));
        }
        assert_eq!(pair[0]["budget"],pair[1]["budget"]);
        assert_eq!(pair[0]["physical"]!=pair[1]["physical"],matches!(mode,"own-one"|"own-two"));
        out.push(json!({"fixture":mode,"pair":pair}));
    }
    fs::write(env::var("R175_RESULT").unwrap(),serde_json::to_vec(&json!({"guard":out,"fieldOnly":true})).unwrap()).unwrap();
}
