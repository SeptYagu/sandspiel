// In-process physical receipts use the same production rule, not a reimplementation.
use super::*;
use crate::{climate,scenarios::Scenario,Species::{Plant,Organic,Soil,Stone,Wall}};
const D:u32=climate::DAY_TICKS;
fn available(day:u32,real_night:bool,skip:bool)->u32 {
    (day*D..(day+1)*D).find(|&t|t%8==0&&t/8%40==0&&((t/8%80==40)==skip)&&
        if real_night {climate::daylight(t)==0} else {climate::daylight(t)>=70}).unwrap()
}
fn bed(age_days:u32,real_night:bool,skip:bool,temp:i16,wet:u8,floor:Species,bottom_temp:i16,shade:bool)->(Scenario,usize,u32){
    let mut s=Scenario::new(5,7);let i=2*7+2;
    s.set_with(2,2,Plant,1,pack(wet,2));s.set_with(2,3,floor,4,3);
    if shade{s.set(2,0,Wall);}
    s.u.temperatures[i]=temp;s.u.temperatures[i+1]=bottom_temp;
    lifecycle::born(&mut s.u,i);
    let tick=available(age_days,real_night,skip);
    s.u.restore_simulation_ticks(tick);s.u.marks.clear();
    (s,i,tick)
}
fn pass(s:&mut Scenario) {
    let l=climate::light_at(&s.u,2,2);
    let before=s.u.ecology_stats()[25..=26].to_vec();
    step_cell(&mut s.u,2,2,l);
    assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());
}
#[test]
fn actual_night_rest_and_normal_paid_wake() {
    let (mut s,i,t)=bed(2,true,true,20,2,Soil,12,false);
    assert!(matches!(lifecycle::stage_at(&s.u,i),Stage::Mature));
    assert_eq!(climate::daylight(t),0);assert_eq!(climate::light_at(&s.u,2,2),0);
    let born=s.u.birth[i];let c=s.u.cells[i];pass(&mut s);
    assert_eq!(s.u.cells[i],c);assert_eq!(s.u.birth[i],born);
    assert_eq!(s.count(Plant),1);
    let wake=(t+1..t+D).find(|&u|u%8==0&&climate::daylight(u)>=LIGHT_MIN&&transpiration_window(i,(u/8) as usize)).unwrap();
    s.u.restore_simulation_ticks(wake);s.u.marks.clear();pass(&mut s);
    assert_eq!(s.u.cells[i].species,Plant);assert!(s.u.cells[i].ra>1);
    assert_eq!(water(s.u.cells[i].rb),1);assert_eq!(s.u.birth[i],born);
    assert_eq!(s.count(Plant),1);
}
#[test]
fn real_guards_do_not_prolong_old_dark_or_lethal_cases() {
    for (age,night,skip,temp,w,floor,ft,shade) in [
        (2,true,false,20,2,Soil,12,false),(2,true,true,20,0,Soil,12,false),
        (2,false,true,20,2,Soil,12,true),(2,true,true,20,2,Stone,12,false),
        (2,true,true,20,2,Soil,0,false),(2,true,true,56,2,Soil,12,false),(2,true,true,43,2,Soil,12,false),
        (2,true,true,-13,2,Soil,12,false),(30,true,true,20,2,Soil,12,false),
        (37,true,true,20,2,Soil,12,false),(0,true,true,20,2,Soil,12,false),
    ] {
        let (mut s,i,t)=bed(age,night,skip,temp,w,floor,ft,shade);
        if age==0 {lifecycle::born(&mut s.u,i);}
        assert_eq!(climate::light_at(&s.u,2,2),0);
        pass(&mut s);
        assert_eq!(s.u.cells[i].species,Organic,"corner at {t}, age {age}, night {night}, heat {temp}, water {w}, soil {floor:?}");
    }
    let (mut s,i,_)=bed(2,true,true,20,2,Soil,12,false);
    s.set(1,2,Species::Fire);pass(&mut s);assert_eq!(s.u.cells[i].species,Organic);
    let (mut s,i,_)=bed(2,true,true,20,2,Soil,12,false);
    let twilight=2*D+2240;
    assert_eq!(twilight/8%80,40);
    assert!((1..LIGHT_MIN).contains(&climate::daylight(twilight)));
    s.u.restore_simulation_ticks(twilight);s.u.marks.clear();pass(&mut s);
    assert_eq!(s.u.cells[i].species,Organic);

}
