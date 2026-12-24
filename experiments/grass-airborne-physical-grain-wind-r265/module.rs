// Falls only: keep the ordinary downward step unless an actual local crosswind and a
// physically clear corner permit one downwind half-cell. Stock is a passive meter.
pub(crate) fn r265_begin(u:&mut Universe,m:&str){u.test_grains.r265_mode=match m{"stock"=>1,"wind"=>2,_=>panic!("unknown air mode")};}
pub(crate) fn r265_facts(u:&Universe)->serde_json::Value{
 let k=&u.test_grains;serde_json::json!({"fallByWind":k.r265_bins,"openCorners":k.r265_open,"rows":k.r265_rows.values().collect::<Vec<_>>()})
}
impl Kernel{
 fn r265_fall(&mut self,u:&Universe,old:Pos,down:Pos,g:Grain)->Pos {
  let mode=self.r265_mode;
  if mode==0 || !Self::air(u,old){return down;}
  let (wx,_)=u.climate.wind_at(old.0/2,old.1/2);let a=wx.unsigned_abs();
  let bin=match a{0=>0,1..=10=>1,11..=20=>2,21..=35=>3,_=>4};self.r265_bins[bin]+=1;
  if a<=35{return down;}
  let Some(x)=(if wx>0{old.0.checked_add(1)}else{old.0.checked_sub(1)})else{return down;};
  let side=(x,old.1);let diag=(x,down.1);
  if !Self::air(u,side)||!Self::air(u,diag)||self.occupied(&side)||self.occupied(&diag){return down;}
  self.r265_open+=1;
  let row=self.r265_rows.entry(g.id).or_insert([g.id as i64,g.owner as i64,g.born as i64,g.w as i64,g.e as i64,u.simulation_ticks as i64,old.0 as i64,old.1 as i64,0,0,0,0,0,0,0,0]);
  row[8]=u.simulation_ticks as i64;row[9]=old.0 as i64;row[10]=old.1 as i64;row[11]=i64::from(wx);if wx>0{row[12]+=1;}else{row[13]+=1;}
  if mode==2{row[14]+=if wx>0{1}else{-1};row[15]+=1;diag}else{down}
 }
}
