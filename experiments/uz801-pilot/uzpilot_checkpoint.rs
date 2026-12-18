//! Durable state for one exact native observer fixture; not a public save format.
use super::{Cell, Species, Universe, Wind, thermal};
use sha2::{Digest,Sha256};
use std::{fs,io,path::{Path,PathBuf}};
use std::io::{Read,Write};
use std::os::unix::{fs::{MetadataExt,OpenOptionsExt},io::AsRawFd};

const MAGIC:&[u8]=b"SANDUZ801-CHECKPOINT\x02";
pub fn map_name(n:u8)->&'static str{if n==1{"riverbend-meadow-v1"}else{"fixed-mixed-shore-v1"}}
pub fn map_seed(seed:u32,n:u8)->u32{if n==1{seed^0x10001}else{seed}}
const GRID:u32=300;
const MAX:usize=1024*1024;
const CURRENT:&str="observer.v2.checkpoint";
const NEXT:&str=".observer.v2.pending";
const SPECIES:&[Species]={
    use super::Species::*;
    &[Empty,Wall,Sand,Water,Gas,Cloner,Fire,Wood,Lava,Ice,Empty,Plant,Acid,
      Stone,Dust,Mite,Oil,Rocket,Fungus,Seed,Steam,Cloud,Soil,Organic,Predator,TreeSeed,TreeRoot,TreeStem,TreeLeaf]
};
pub const MAX_TICK:u32=1_000_000_000;
extern "C" {fn geteuid()->u32; fn flock(fd:i32,op:i32)->i32;}

fn invalid(s:&'static str)->io::Error {io::Error::new(io::ErrorKind::InvalidData,s)}
fn push(out:&mut Vec<u8>,words:impl IntoIterator<Item=u32>){
    for n in words{out.extend_from_slice(&n.to_le_bytes());}
}
fn section(out:&mut Vec<u8>,words:Vec<u32>){
    push(out,[words.len() as u32]);push(out,words);
}
fn encode(u:&Universe, engine:&str, seed:u32, map:u8)->io::Result<Vec<u8>>{
    let n=u.simulation_ticks();
    if (u.width,u.height)!=(GRID as i32,GRID as i32)||n>MAX_TICK||
        u.thermal_tick!=n as u8||u.generation!=(n as u8).wrapping_mul(2)||
        !u.calm_gpu||u.fluid_source.is_some()||
        u.winds.iter().any(|v|*v!=(Wind{dx:126,dy:126,density:0,pressure:0}))||
        u.burns.iter().any(|v|*v!=(Wind{dx:0,dy:0,density:0,pressure:0})){
        return Err(invalid("world is outside the exact calm fixture"));
    }
    let mut out=Vec::with_capacity(840*1024);
    out.extend_from_slice(MAGIC);out.extend_from_slice(engine.as_bytes());out.push(map);
    let rng=u.simulation_random_state();
    push(&mut out,[GRID,GRID,map_seed(seed,map),n,rng[0],rng[1],rng[2]]);
    for i in 0..u.cells.len(){
        let c=u.cells[i];
        out.extend_from_slice(&[c.species as u8,c.ra,c.rb,c.clock]);
        out.extend_from_slice(&u.temperatures[i].to_le_bytes());
        out.extend_from_slice(&u.birth[i].to_le_bytes());
    }
    section(&mut out,u.weather_checkpoint().into_iter().map(|x|x as u32).collect());
    section(&mut out,u.shared_bed_checkpoint());
    section(&mut out,u.animal_birth_observation());
    section(&mut out,u.animal_death_observation());
    let h=Sha256::digest(&out);
    out.extend_from_slice(&h);
    if out.len()>MAX{return Err(invalid("checkpoint exceeds size cap"));}
    Ok(out)
}
struct Input<'a>(&'a[u8]);
impl<'a> Input<'a>{
    fn take(&mut self,len:usize)->io::Result<&'a[u8]>{
        let (a,b)=self.0.split_at_checked(len).ok_or_else(||invalid("short checkpoint"))?;
        self.0=b;Ok(a)
    }
    fn little(&mut self)->io::Result<u32>{
        use std::convert::TryInto;
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn section(&mut self, max:u32)->io::Result<Vec<u32>>{
        let len=self.little()?;
        if len>max{return Err(invalid("checkpoint section too large"));}
        (0..len).map(|_|self.little()).collect()
    }
}
fn decode(bytes:&[u8],engine:&str,seed:u32)->io::Result<(Universe,u8)>{
    use std::convert::TryInto;
    if bytes.len()<32||bytes.len()>MAX{return Err(invalid("checkpoint size invalid"));}
    let (payload, hash)=bytes.split_at(bytes.len()-32);
    if &Sha256::digest(payload)[..]!=hash{return Err(invalid("checkpoint checksum mismatch"));}
    let mut rd=Input(payload);
    if rd.take(MAGIC.len())?!=MAGIC||rd.take(engine.len())?!=engine.as_bytes(){return Err(invalid("checkpoint identifier or compatibility mismatch"));}
    let map=rd.take(1)?[0];
    if map>1||rd.little()?!=GRID||rd.little()?!=GRID||rd.little()?!=map_seed(seed,map){
        return Err(invalid("checkpoint version, engine, map or seed mismatch"));
    }
    let n=rd.little()?;let lo=rd.little()?;let hi=rd.little()?;let generation=rd.little()?;
    if n>MAX_TICK||generation!=(n as u8).wrapping_mul(2) as u32{return Err(invalid("checkpoint clock invalid"));}
    let mut u=Universe::new(GRID as i32,GRID as i32);
    u.restore_simulation_ticks(n);u.restore_simulation_random_state(lo,hi,generation as u8);
    for i in 0..u.cells.len(){
        let c=rd.take(8)?;
        let species=*SPECIES.get(c[0] as usize).filter(|s|**s as u8==c[0]).ok_or_else(||invalid("checkpoint species invalid"))?;
        let temp=i16::from_le_bytes(c[4..6].try_into().unwrap());
        if !(thermal::MIN..=thermal::MAX).contains(&temp){return Err(invalid("checkpoint temperature invalid"));}
        u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        u.temperatures[i]=temp;u.birth[i]=u16::from_le_bytes(c[6..8].try_into().unwrap());
    }
    u.confirm_calm_wind();
    let weather=rd.section(2200)?.into_iter().map(|n|n as i32).collect();
    if !u.restore_weather_checkpoint(weather)||!u.restore_shared_bed_checkpoint(rd.section(8192*3)?)||
        !u.restore_animal_birth_observation(rd.section(85)?)||!u.restore_animal_death_observation(rd.section(309)?)||
        !rd.0.is_empty() {return Err(invalid("checkpoint state is invalid"));}
    // Root/flood caches, marks, dispatch and weather scratch are rebuilt by the
    // same engine before use. This format intentionally has no browser/undo state.
    Ok((u,map))
}
fn own_file(path:&Path)->io::Result<fs::Metadata>{
    let m=fs::symlink_metadata(path)?;
    if !m.is_file()||m.mode()&0o777!=0o600||m.uid()!=unsafe{geteuid()}||m.nlink()!=1||m.len()>MAX as u64{
        return Err(invalid("state entry is not a private bounded regular file"));
    }
    Ok(m)
}
pub struct State{dir:PathBuf,lock:fs::File,has_checkpoint:bool,pub map:u8}
impl State{
    pub fn open(dir:PathBuf,resume:bool,engine:&str,seed:u32,new_map:u8)->io::Result<(Self,Option<Universe>)>{
        let m=fs::symlink_metadata(&dir)?;
        if !dir.is_absolute()||!m.is_dir()||m.uid()!=unsafe{geteuid()}||m.mode()&0o777!=0o700{
            return Err(invalid("use an absolute experiment-only directory owned by this account, mode 0700"));
        }
        let lock=fs::File::open(&dir)?;
        if unsafe{flock(lock.as_raw_fd(),2|4)}!=0{return Err(invalid("state directory already locked"));}
        if !resume && fs::read_dir(&dir)?.next().is_some(){
            return Err(invalid("new world requires an empty state directory; use --resume only for known state"));
        }
        let (world,map)=if resume{
            let current=dir.join(CURRENT);
            let m=own_file(&current)?;
            let mut buf=Vec::with_capacity(m.len() as usize);
            fs::File::open(&current)?.take((MAX+1) as u64).read_to_end(&mut buf)?;
            let (u,map)=decode(&buf,engine,seed)?;
            if encode(&u,engine,seed,map)?!=buf{return Err(invalid("checkpoint encoding is not canonical"));}
            (Some(u),map)
        }else{(None,new_map)};
        Ok((Self{dir,lock,has_checkpoint:resume,map},world))
    }
    pub fn persist(&mut self,u:&Universe,engine:&str,seed:u32)->io::Result<()>{
        let out=encode(u,engine,seed,self.map)?;
        let to=self.dir.join(CURRENT);let tmp=self.dir.join(NEXT);
        if self.has_checkpoint{own_file(&to)?;}else if fs::symlink_metadata(&to).is_ok(){return Err(invalid("unexpected existing state"));}
        match own_file(&tmp){
            Ok(_) if self.has_checkpoint=>fs::remove_file(&tmp)?,
            Ok(_)=>return Err(invalid("uncommitted first checkpoint; preserve it for review")),
            Err(e) if e.kind()==io::ErrorKind::NotFound=>{},
            Err(e)=>return Err(e),
        }
        let mut f=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&tmp)?;
        f.write_all(&out)?;f.sync_all()?;drop(f);
        fs::rename(&tmp,&to)?;self.lock.sync_all()?;
        self.has_checkpoint=true;
        Ok(())
    }
}
