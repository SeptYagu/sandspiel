// Native observation only. No serialised simulation state, unpaid arrivals or trial identities.
#[cfg(test)] pub(crate) mod r262 {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    #[derive(Default)]
    struct Meter {
        mode:Option<bool>, // None = all unrelated tests normal
        eligible:Vec<(u32,usize,[u8;5])>,
        paid:Vec<(u32,usize,usize,usize,[u8;5],[u8;4],[u8;4])>,
        meals:BTreeMap<usize,Vec<(u32,u8)>>,
    }
    thread_local!{static M:RefCell<Meter>=RefCell::new(Meter::default());}
    pub(crate) fn begin(on:bool){M.with(|p|*p.borrow_mut()=Meter{mode:Some(on),..Default::default()});}
    pub(super) fn proposal(u:&Universe,i:usize,p:&Patch)->bool{
        let v=[p.grass,p.leaves,p.seeds,p.trees,p.fungi];if v.iter().sum::<u8>()<4{return false;}
        M.with(|m|{let mut m=m.borrow_mut();if m.mode.is_some(){m.eligible.push((u.simulation_ticks,i,v));} m.mode.unwrap_or(false)})
    }
    pub(super) fn before(c:Cell)->[u8;4]{
        let (w,n,e)=match c.species {Soil=>(c.rb,c.ra,0),Organic=>(water(c.ra),nutrient(c.ra),0),
        Plant|TreeStem|TreeLeaf=>(water(c.rb),nutrient(c.rb),c.ra),_=>(0,0,0)};[c.species as u8,w,n,e]
    }
    pub(super) fn commit(u:&Universe,i:usize,p:&Patch,c:Cell,d:Cell){
        let donor=if u.cells[i]!=c{i}else{i+1};let a=before(if donor==i{c}else{d});let b=before(u.cells[donor]);
        assert_eq!((a[0],a[1],a[2]),(b[0],b[1]+1,b[2]+1));assert_eq!(a[3]-b[3],if matches!(u.cells[donor].species,Plant|TreeStem|TreeLeaf){12}else{0});
        if let Some(t)=&u.life_trial{let id=t.positions[i-1].unwrap();M.with(|m|{let mut m=m.borrow_mut();assert_eq!(m.mode,Some(true));
           assert!(m.meals.insert(id,Vec::new()).is_none());m.paid.push((u.simulation_ticks,i,donor,id,[p.grass,p.leaves,p.seeds,p.trees,p.fungi],a,b));});}
    }
    pub(crate) fn meal(u:&Universe,i:usize,j:usize){if u.cells[i].species!=Mite{return;}
        if let Some(id)=u.life_trial.as_ref().and_then(|t|t.positions[i]){M.with(|m|{if let Some(r)=m.borrow_mut().meals.get_mut(&id){r.push((u.simulation_ticks,u.cells[j].species as u8));}});}
    }
    pub(crate) fn facts()->serde_json::Value{M.with(|m|{let m=m.borrow();serde_json::json!({"eligible":m.eligible,"paid":m.paid,"meals":m.meals})})}
}
