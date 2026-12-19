// Test-only staging. These observers accept only a shared reference to the game.
// No PRNG calls, mutation, second opportunity, debit, or admission.
use serde_json::{Value as JV, json as aj};
fn audit_donor(u:&Universe,i:usize)->JV {
    let c=u.cells[i]; let k=c.species; let temp=u.temperatures[i];
    let (w,n)=match k { Soil=>(Some(c.rb),Some(c.ra)),Organic=>(Some(water(c.ra)),Some(nutrient(c.ra))),
        Plant|TreeStem|TreeLeaf=>(Some(water(c.rb)),Some(nutrient(c.rb))),_=>(None,None) };
    let mut why=Vec::new();
    if w.is_none(){why.push("unsupported_material");}
    if matches!(k,Plant|TreeStem|TreeLeaf)&&c.ra<48{why.push("shoot_energy_lt48");}
    if temp<=0{why.push("frozen");}
    if w==Some(0){why.push("water_zero");} if n==Some(0){why.push("mineral_zero");}
    aj!({"type":format!("{:?}",k),"raw":[c.ra,c.rb],"w":w,"n":n,"temp":temp,"why":why,"pay":why.is_empty()})
}
fn audit_base(u:&Universe,i:usize)->JV{
    let h=u.height as usize;let y=i%h;let b=u.cells[i].species;
    let base=audit_donor(u,i);
    let below=if y+1<h{Some(audit_donor(u,i+1))}else{None};
    let fallback=if b!=Plant{"not_plant"}else if y+1>=h{"edge"}else if !matches!(u.cells[i+1].species,Soil|Organic){"not_ground"}else{"legal"};
    let pay=base["pay"]==true || (fallback=="legal" && below.as_ref().unwrap()["pay"]==true);
    aj!({"base":base,"below":below,"fallback":fallback,"pay":pay})
}
fn audit_legal(u:&Universe,x:i32,y:i32)->bool {
    if !(0..u.width).contains(&x) || !(1..u.height).contains(&y){return false;}
    let i=u.get_index(x,y);
    if u.cells[i-1].species!=Empty || !(5..=37).contains(&u.temperatures[i-1]) ||
        !matches!(u.cells[i].species,Organic|Soil|Plant|TreeLeaf|TreeStem) || u.temperatures[i]<=0{return false;}
    if !super::fauna::prey_site_meal(u,x,y-1){return false;}
    let p=patch(u,x,y); if p.mites<3 || p.predators!=0{return false;}
    for ax in (x-1).max(0)..=(x+1).min(u.width-1){for ay in (y-2).max(0)..=y{
        if matches!(u.cells[u.get_index(ax,ay)].species,Fire|Lava|Acid){return false;}
    }}
    true
}
fn audit_event(u:&Universe,i:usize,roll:u32)->JV{
    let h=u.height as usize;let (x,y)=((i/h) as i32,(i%h) as i32);
    assert!(audit_legal(u,x,y));assert_eq!(roll%4,3);
    let mut alt=Vec::new();let mut materials=std::collections::BTreeMap::new();
    for dx in -4i32..=4 {for dy in -4i32..=4{
        // Original patch centred on drawn BASE. Both alternative base and landing must be inside it.
        if (dx==0&&dy==0)||dx.abs()+dy.abs()>4||dx.abs()+(dy-1).abs()>4{continue;}
        let ax=x+dx;let ay=y+dy;if !(0..u.width).contains(&ax)||!(1..u.height).contains(&ay){continue;}
        let j=u.get_index(ax,ay); *materials.entry(format!("{:?}",u.cells[j].species)).or_insert(0u32)+=1;
        if !audit_legal(u,ax,ay){continue;}
        alt.push(aj!({"d":[dx,dy],"debit":audit_base(u,j)}));
    }}
    aj!({"tick":u.simulation_ticks,"base":[x,y],"landing":[x,y-1],"roll":roll,"original":audit_base(u,i),
        "alt":alt,"patch_other_base_materials":materials})
}
fn audit_slot(u:&Universe,i:usize,roll:u32){
    use std::io::Write;
    if let Ok(path)=std::env::var("PAY_AUDIT"){
        let e=audit_event(u,i,roll);
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),"{}",e).unwrap();
    }
}
#[test] fn dry_payment_matches_native_predator_and_site() {
    fn blank()->Universe{
        let mut u=Universe::new(17,14);for i in 0..u.cells.len(){u.cells[i]=Cell{species:Empty,ra:0,rb:0,clock:0};u.temperatures[i]=20;}u
    }
    let mut u=blank();let i=u.get_index(8,8);
    for k in [Soil,Organic,Plant,TreeStem,TreeLeaf,Water,Stone]{
        for ra in [0,1,15,16,47,48,64,100]{for rb in [0,1,15,16,17,255]{for t in [0,1,20]{
            u.cells[i]=Cell{species:k,ra,rb,clock:0};u.temperatures[i]=t;
            let predicted=audit_donor(&u,i)["pay"].as_bool().unwrap();
            assert_eq!(predicted,pay(&mut u,i,Predator),"{:?} {} {} {}",k,ra,rb,t);
        }}}
    }
    let mut u=blank();
    for (x,y) in [(7,6),(8,5),(6,6)] {let j=u.get_index(x,y);u.cells[j].species=Mite;}
    u.cells[i]=Cell{species:Plant,ra:10,rb:0,clock:0};u.cells[i+1]=Cell{species:Organic,ra:pack(1,1),rb:0,clock:0};
    let j=u.get_index(7,8);u.cells[j]=Cell{species:Soil,ra:1,rb:1,clock:0};
    let e=audit_event(&u,i,3);assert_eq!(e["original"]["pay"],true);
    assert!(e["alt"].as_array().unwrap().iter().any(|a|a["d"]==aj!([-1,0])&&a["debit"]["pay"]==true));
    u.cells[i+1].species=Water;assert_eq!(audit_base(&u,i)["pay"],false);
    let j=u.get_index(7,6);u.cells[j].species=Empty;assert!(!audit_legal(&u,8,8));
}
