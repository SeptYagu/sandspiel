from pathlib import Path
def change(p,a,b):
 s=p.read_text();assert s.count(a)==1,(p,a,s.count(a));p.write_text(s.replace(a,b))
def instrument(botany:Path,native:Path,observer:Path):
 change(botany,'fn ripe_head_open(u:&mut Universe,i:usize,x:usize)->bool {','fn ripe_head_open(u:&mut Universe,i:usize,x:usize,e:u8,a:u8,n:u8)->bool {')
 change(botany,'let Some((dx,(_gap,bed)))=','let Some((dx,(gap,bed)))=')
 change(botany,'    if (mineral<2&&side.is_none())||(water(cap.rb)>=MAX_WATER&&cap_age<4){return false;}\n    let y=(src%u.height as usize)as i32;','''    #[cfg(test)] super::lifetime::stock_hundred_planted_r210::r293_visit(u,i,gap,bed,e,a,n,mineral,side);
    if (mineral<2&&side.is_none())||(water(cap.rb)>=MAX_WATER&&cap_age<4){return false;}
    #[cfg(test)] if !super::lifetime::stock_hundred_planted_r210::r293_active(){return false;}
    let y=(src%u.height as usize)as i32;''')
 change(botany,'    super::SandApi{x:x as i32,y,universe:u}.move_to(dx,0,cap,false);\n    true','''    super::SandApi{x:x as i32,y,universe:u}.move_to(dx,0,cap,false);
    #[cfg(test)] super::lifetime::stock_hundred_planted_r210::r293_moved(u,i,gap,bed);
    true''')
 change(botany,'&& ripe_head_open(u,i,x)\n','&& ripe_head_open(u,i,x,e,a,n)\n')
 change(botany,'                u.grass_seed_birth_observation.record(u.simulation_ticks,false);','''                u.grass_seed_birth_observation.record(u.simulation_ticks,false);
                #[cfg(test)] super::lifetime::stock_hundred_planted_r210::r293_seed(u,i);''')
 change(native,'    let start=s.u.simulation_ticks;','''    r293_mode(match env::var("R293_MODE").unwrap().as_str(){"old"=>false,"active"=>true,_=>panic!("unknown R293 field mode")});
    let start=s.u.simulation_ticks;''')
 change(native,'    let mut own_age7=BTreeMap::new();','    let mut owner_age7=BTreeMap::new();\n    let mut own_age7=BTreeMap::new();')
 change(native,'        let actual_animal=|k:Species|','''        for (i,r) in t.records.iter().enumerate(){
            if r.species==Plant&&!r.arrival&&r.finish.is_none()&&r.parent.is_some_and(|p|planted.contains(&p))&&(7*DAY..8*DAY).contains(&(tick-r.birth)){
               assert!(owner_age7.insert(i,(rooted.contains(&i),food.contains(&i),tick)).is_none());
            }
        }
        let actual_animal=|k:Species|''')
 change(native,'"normalAge":true,"untreated":true,','"normalAge":true,"untreated":!r293_active(),"r293Chutes":r293_finished(&s.u),"r293FounderAge7":owner_age7,')
 with native.open('a')as f:f.write('\n'+observer.read_text())
