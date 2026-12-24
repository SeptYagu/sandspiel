from pathlib import Path

def change(p,a,b):
 s=p.read_text();assert s.count(a)==1,(p,a,s.count(a));p.write_text(s.replace(a,b))
def instrument(botany:Path,native:Path,observer:Path):
 change(botany,'let carried=stored==0&&visible&&bed.species==Species::Soil&&minerals<=1&&water(u.cells[i].rb)>0&&y>0&&','''let mineral_scope=minerals<=1;
    #[cfg(test)] let mineral_scope=mineral_scope||crate::lifetime::stock_hundred_planted_r210::r292_broad_mode();
    let carried=stored==0&&visible&&bed.species==Species::Soil&&mineral_scope&&water(u.cells[i].rb)>0&&y>0&&''')
 change(botany,'if u.temperatures[j]<=0 {SeedSite::Temperature}\n    else if stored==0&&!carried {SeedSite::Dry}', '''#[cfg(test)] let carried=carried&&crate::lifetime::stock_hundred_planted_r210::r292_active();
    if u.temperatures[j]<=0 {SeedSite::Temperature}
    else if stored==0&&!carried {SeedSite::Dry}''')
 change(botany,'if grass_seed_site(u,i,y,suitable,observe_direct)==SeedSite::Ready&&','''#[cfg(test)] let actual_dry=crate::lifetime::stock_hundred_planted_r210::r292_visit(u,i,y,suitable,observe_direct);
            if grass_seed_site(u,i,y,suitable,observe_direct)==SeedSite::Ready&&''')
 change(botany,'if observe_direct {u.grass_observation.record(u.simulation_ticks,false);}','''if observe_direct {u.grass_observation.record(u.simulation_ticks,false);}
                #[cfg(test)] crate::lifetime::stock_hundred_planted_r210::r292_paid(u,actual_dry,dw,dn);''')
 change(native,'let (mut s,m,roster,placement)=open_and_plant(&label,&arm);','''let (mut s,m,roster,placement)=open_and_plant(&label,&arm);
    let r292_mode=env::var("R292_MODE").unwrap();r292_begin(&r292_mode);''')
 change(native,'"normalAge":true,"untreated":true,','"normalAge":true,"untreated":r292_mode=="old","r292":r292_take(),')
 with native.open('a')as f:f.write('\n'+observer.read_text())
