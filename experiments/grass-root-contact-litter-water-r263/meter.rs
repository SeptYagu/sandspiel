// Temporary native A/B receipt for a terminally dry, already rooted, living shoot.
#[cfg(test)] pub(crate) mod r263 {
    use super::*;
    use std::{cell::RefCell,collections::BTreeMap};
    #[derive(Default)] struct Meter {mode:Option<bool>,seen:BTreeMap<usize,[u32;3]>,paid:Vec<[i64;16]>}
    thread_local!{static M:RefCell<Meter>=RefCell::new(Meter::default());}
    pub(crate) fn begin(d:&str){M.with(|m|*m.borrow_mut()=Meter{mode:Some(match d{"standard"|"share"=>false,"wet"=>true,_=>panic!("unknown litter mode")}),..Default::default()});}
    pub(super) fn try_at(u:&mut Universe,i:usize) {
        let c=u.cells[i];
        if c.species!=Species::Plant||water(c.rb)!=0||c.ra>36||c.ra==0||!(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[i]) {return;}
        let enabled=M.with(|m|m.borrow().mode);if enabled.is_none(){return;}
        let h=u.height as usize;let edges=near(i/h,i%h,u.width as usize,h);
        let j=match edges[..3].iter().flatten().copied().find(|&j|u.cells[j].species==Species::Organic&&u.temperatures[j]>0&&water(u.cells[j].ra)>=2){Some(j)=>j,None=>return};
        let x=u.cells[j];let id=u.life_trial.as_ref().and_then(|t|t.positions[i]).expect("living shoot identity");let t=u.simulation_ticks;
        M.with(|m|{let mut m=m.borrow_mut();let a=m.seen.entry(id).or_insert([t,t,0]);a[1]=t;a[2]+=1;
            if enabled==Some(true){
                u.cells[j].ra=pack(water(x.ra)-1,nutrient(x.ra));u.cells[i].rb=pack(1,nutrient(c.rb));
                m.paid.push([t as i64,id as i64,i as i64,j as i64,c.ra as i64,u.temperatures[i] as i64,u.temperatures[j] as i64,c.rb as i64,u.cells[i].rb as i64,x.ra as i64,u.cells[j].ra as i64,x.rb as i64,u.cells[j].rb as i64,u.cells[i].ra as i64,u.birth[i] as i64,u.birth[j] as i64]);
            }
        });
    }
    pub(crate) fn facts()->serde_json::Value{M.with(|m|{let m=m.borrow();serde_json::json!({"eligible":m.seen,"paid":m.paid})})}
    #[test] fn urgent_live_root_takes_only_one_surplus_litter_water(){
        use crate::{lifetime::Trial,Species::*};
        let check=|mode:&str,dir:i32,ground:Species,res:u8,soilwet:u8,energy:u8,already:u8,pt:i16,gt:i16,expect:bool| {
            let mut u=Universe::new(9,9);let i=u.get_index(4,4);
            let j=match dir{0=>i+1,1=>i-9,2=>i+9,3=>i-1,4=>i+10,_=>panic!()};
            u.cells[i]=Cell{species:Plant,ra:energy,rb:pack(already,2),clock:0};u.temperatures[i]=pt;
            // A real separate dry/wet supporting soil lets even above/diagonal controls survive.
            let s=i-9;u.cells[s]=Cell{species:Soil,ra:0,rb:soilwet,clock:0};u.temperatures[s]=20;
            u.cells[j]=Cell{species:ground,ra:pack(res,3),rb:47,clock:0};u.temperatures[j]=gt;
            Trial::start(&mut u,false);let host=u.cells[i];let old=u.cells[j];let rng=u.simulation_random_state();let budget=u.ecology_stats()[25..27].to_vec();
            begin(mode);transport_at(&mut u,&[i]);let q=facts();let paid=q["paid"].as_array().unwrap();assert_eq!(paid.len(),usize::from(expect));
            assert_eq!(u.simulation_random_state(),rng);assert_eq!(u.ecology_stats()[25..27],budget);
            assert_eq!(u.cells[i].species,Plant);assert_eq!(u.cells[i].ra,host.ra);assert_eq!(nutrient(u.cells[i].rb),nutrient(host.rb));
            assert_eq!(u.cells[j].rb,old.rb);assert_eq!(u.cells[j].ra+u8::from(expect),old.ra);
            if expect{assert_eq!(water(u.cells[i].rb),1);assert_eq!(water(u.cells[j].ra)+1,res);assert_eq!(nutrient(u.cells[j].ra),3);}
            if mode=="share"&&dir==0&&res==2 {assert_eq!(q["eligible"].as_object().unwrap().len(),1);}
        };
        for dir in [0,1,2]{check("wet",dir,Organic,2,0,36,0,20,20,true);}
        check("share",0,Organic,2,0,36,0,20,20,false);
        for w in [0,1]{check("wet",0,Organic,w,0,36,0,20,20,false);}
        for dir in [3,4]{check("wet",dir,Organic,2,0,36,0,20,20,false);}
        check("wet",0,Organic,2,1,36,0,20,20,false);check("wet",0,Organic,2,0,36,1,20,20,false);
        check("wet",0,Organic,2,0,37,0,20,20,false);check("wet",0,Organic,2,0,0,0,20,20,false);
        check("wet",0,Organic,2,0,36,0,0,20,false);check("wet",0,Organic,2,0,36,0,20,0,false);
        check("wet",0,Stone,2,0,36,0,20,20,false);
    }
}
