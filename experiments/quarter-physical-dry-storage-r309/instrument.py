from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);k=src/'lifetime/seed_grains_r70/mod.rs';n=src/'lifetime/stock_hundred_planted_r210.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(k,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r308_active:bool,r308_rolls:u64,r308_old_pass:u64,r308_new_pass:u64,r308_paid:u64,r308_changed:u64,r308_examples:Vec<serde_json::Value>,')
ch(k,'let key=before^(g.id as u64).rotate_left(17)^(i as u64).rotate_left(37)^u64::from(u.simulation_ticks).rotate_left(53);\n                crate::SimulationRandom::new(key).gen_range(0..chance)','self.r308_actual_dry_roll(u,p,g,i,chance,before)')
ch(k,'        u.grass_observation.record(u.simulation_ticks,false);\n        if self.r243_watch','        u.grass_observation.record(u.simulation_ticks,false);\n        if self.r308_active&&dw==0&&self.r252_mode==3 {assert_eq!(g.w,1);assert_eq!(bed.rb,0);assert_eq!(u.cells[j].ra+1,bed.ra);assert_eq!(u.cells[j].rb,bed.rb);assert_eq!(botany::water(u.cells[i].rb),g.w);self.r308_paid+=1;}\n        if self.r243_watch')
ch(n,'packet::r306_begin(&mut s.u);','packet::r306_begin(&mut s.u);packet::r308_begin(&mut s.u);\n    let mut r308_bank_days=Vec::new();')
ch(n,'        packet_days.push(json!(','        r308_bank_days.push(packet::r308_bank_snapshot(u,day));\n        packet_days.push(json!(')
ch(n,'"r306":packet::r306_report(&s.u),','"r308":packet::r308_report(&s.u),"r308BankDays":r308_bank_days,"r306":packet::r306_report(&s.u),')
with k.open('a')as o:o.write((lab/'module.rs').read_text())
