// Test-only assay. Ordinary Wood is the same in both arms; only its
// orthogonal contact with an already tracked founder differs.
use super::*;

fn assay(seed:u64,off:bool,near:bool)->(Option<u32>,u8,u8) {
    let mut s=Scenario::new(7,5);
    s.u.seed_initial_simulation(seed as u32);
    for x in 0..7 {
        for y in [0,4] {s.set(x,y,Species::Wall);}
    }
    for y in 0..5 {for x in [0,6] {s.set(x,y,Species::Wall);}}
    s.set(3,3,Species::Wall);
    s.set_with(3,2,Fungus,35,botany::pack(4,0));
    let wood_x=if near{4}else{5};
    s.set(wood_x,2,Species::Wood);
    let i=3*5+2;
    let j=(wood_x*5+2) as usize;
    s.u.temperatures[i]=100;
    s.u.temperatures[j]=100;
    Trial::start(&mut s.u,off);
    let stock=s.u.ecology_stats()[25..=26].to_vec();
    let mut after=35;
    let mut before=35;
    let mut feed=None;
    for phase in 0..16 {
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[i],Some(0));
        before=s.u.cells[i].ra;
        botany::step_cell(&mut s.u,3,2,100);
        after=s.u.cells[i].ra;
        if s.u.cells[j].species!=Species::Wood {
            assert!(matches!(s.u.cells[j].species,Species::Organic|Species::Fungus));
            assert!(after>=before+14,"expected measurable net energy from real Wood digestion");
            feed=Some(phase);
            break;
        }
        assert!(after<=before,"no energy boost without eating");
    }
    let trial=s.u.life_trial.as_ref().unwrap();
    trial.audit(&s.u);
    assert_eq!(trial.positions[i],Some(0));
    assert!(!trial.records[0].arrival && trial.records[0].parent.is_none());
    assert_eq!(s.u.ecology_stats()[25..=26],stock);
    (feed,before,after)
}

#[test]
fn ordinary_wood_contact_feeds_existing_founder_positive_control() {
    for off in [false,true] {
        let mut treated=0;
        for seed in [257,263,269,271,277,281,283,293,307,311,313,317] {
            let (near,_,_)=assay(seed,off,true);
            let (sham,_,_)=assay(seed,off,false);
            assert_eq!(sham,None);
            treated+=usize::from(near.is_some());
        }
        assert!(treated>=6,"positive control must deliver a real meal to most founders");
        println!("FOOD_POSITIVE_CONTROL no_expiry={off} fed={treated}/12");
    }
}
