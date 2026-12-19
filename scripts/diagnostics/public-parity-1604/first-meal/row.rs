// Test-runner-only, not compiled into the canonical checkout or release.
use super::*;
use std::io::{Write,BufWriter};
use std::fs::File;
use std::cell::RefCell;
thread_local!{static FILE: RefCell<Option<BufWriter<File>>> = RefCell::new(None);}
pub(super) fn mask(u:&Universe,ns:&[Option<usize>;4],k:u8)->i64{
 ns.iter().enumerate().fold(0i64,|m,(bit,j)|m|if let Some(j)=*j {let yes=match k{0=>u.cells[j].species==Species::Wood,1=>fungus_can_digest_litter(u,j),2=>u.cells[j].species==Species::Organic,_=>true};if yes{1<<bit}else{0}}else{0})
}
pub(super) struct Row(pub [i64;40]);
impl Drop for Row{fn drop(&mut self){
 FILE.with(|f|{let mut f=f.borrow_mut();let w=f.get_or_insert_with(||BufWriter::new(File::create(format!("{}.trace",std::env::var("FUNGAL_OUT").unwrap())).unwrap())); serde_json::to_writer(&mut *w,&self.0[..]).unwrap();w.write_all(b"\n").unwrap();});
}}
pub(super) fn start(u:&Universe,i:usize)->Option<Row>{
 if std::env::var_os("FUNGAL_OUT").is_none(){return None;}
 let (id,off)=super::super::lifetime::first_meal_f0(u,i)?;
 let (w,h)=(u.width as usize,u.height as usize);let(x,y)=(i/h,i%h);let ns=near(x,y,w,h);let c=u.cells[i];let mut a=Row([-1;40]);
 let mut r2ed=0;let mut r2raw=0;
 for dx in -2i32..=2 {for dy in -2i32..=2{if dx.abs()+dy.abs()!=2{continue;}let xx=x as i32+dx;let yy=y as i32+dy;if xx<0||yy<0||xx>=w as i32||yy>=h as i32{continue;}let j=xx as usize*h+yy as usize;
 if u.cells[j].species==Species::Wood||fungus_can_digest_litter(u,j){r2ed+=1;}if matches!(u.cells[j].species,Species::Wood|Species::Organic){r2raw+=1;}}}
 a.0[0]=(u.simulation_ticks) as i64;
 a.0[1]=(id) as i64;
 a.0[2]=(off) as i64;
 a.0[3]=(i) as i64;
 a.0[4]=(0) as i64;
 a.0[5]=(u.temperatures[i]) as i64;
 a.0[6]=(c.ra) as i64;
 a.0[7]=(water(c.rb)) as i64;
 a.0[8]=(nutrient(c.rb)) as i64;
 a.0[9]=(w) as i64;
 a.0[10]=(h) as i64;
 a.0[11]=(u.simulation_ticks/8) as i64;
 a.0[12]=(u.generous_ecology()) as i64;
 a.0[16]=(mask(u,&ns,0)) as i64;
 a.0[17]=(mask(u,&ns,1)) as i64;
 a.0[18]=(mask(u,&ns,2)) as i64;
 a.0[19]=(r2ed) as i64;
 a.0[20]=(r2raw) as i64;
 a.0[21]=(ns.iter().flatten().count()) as i64;
 a.0[27]=(0) as i64;
 a.0[32]=(0) as i64;
 a.0[39]=(0) as i64;
 Some(a)
}