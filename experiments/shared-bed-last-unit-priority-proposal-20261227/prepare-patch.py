"""Construct exact unexecuted, default-off shared bed last-unit candidate."""
import pathlib,json,hashlib,difflib,tempfile,subprocess,tomllib
root=pathlib.Path.cwd();base=root/'sand-shared-bed-priority-source-original-20261227';d=pathlib.Path(tempfile.mkdtemp(prefix='shared-bed-last-unit-candidate-',dir=root))
pins={'crate/Cargo.toml':'a599530be8c133981bc3474c5673be41f62eb294','crate/src/botany.rs':'31fb7542bd415be46864545720be5a4d1ce141e9','crate/src/shared_bed.rs':'4b9a1cdae6081dca3c8350a4a36f294c410bc9ca'}
def git(s):
 b=s.encode();return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()
old={p:(base/p).read_text()for p in pins};assert all(git(t)==pins[p]for p,t in old.items())
def replace(s,a,b):assert s.count(a)==1,a;return s.replace(a,b)
feature='shared-bed-seed-last-unit-priority'
cargo=replace(old['crate/Cargo.toml'],'seed-open-side-clearance = []\n','seed-open-side-clearance = []\n# Independent opt-in: ready real shared seed access to last units from adequately supplied host.\nshared-bed-seed-last-unit-priority = []\n')
botany=old['crate/src/botany.rs']
a='''            let (mut a,mut b)=(water(u.cells[i].rb),nutrient(u.cells[i].rb));
            if a<MAX_WATER && u.cells[j].rb>0 {u.cells[j].rb-=1;a+=1;}
'''
b='''            let (mut a,mut b)=(water(u.cells[i].rb),nutrient(u.cells[i].rb));
            // Keep ordinary host survival and all other roots ahead of this
            // narrow last-unit allocation. Re-evaluate real reserves each pass.
            #[cfg(feature="shared-bed-seed-last-unit-priority")]
            let (reserve_w,reserve_n)=if j==i+1&&a>=3&&b>=2&&u.cells[i].ra>=50 {
                super::shared_bed::last_units_for_ready_seed(u,i,j)
            }else{(false,false)};
            #[cfg(not(feature="shared-bed-seed-last-unit-priority"))]
            let (reserve_w,reserve_n)=(false,false);
            if a<MAX_WATER && u.cells[j].rb>0 && !reserve_w {u.cells[j].rb-=1;a+=1;}
'''
botany=replace(botany,a,b)
botany=replace(botany,'            if b<MAX_RESERVE && u.cells[j].ra>0 && b<4 && a>0 {\n','            if b<MAX_RESERVE && u.cells[j].ra>0 && b<4 && a>0 && !reserve_n {\n')
a='''/// The current visible seed's gate. Match the plant pass: hard danger,
'''
b='''// Reuse the actual parked germination gate without projecting a hidden
// seed, consuming RNG, or creating resources. Caller checks the real claim,
// emergence opening and reachable direct Soil.
#[cfg(feature="shared-bed-seed-last-unit-priority")]
pub(super) fn actual_parked_seed_ready(u:&Universe,i:usize,seed:Cell,birth:u16)->bool {
    let (w,h)=(u.width as usize,u.height as usize);
    let (x,y)=(i/h,i%h);
    let t=u.temperatures[i];
    if seed.species!=Species::Seed||birth==0||u.marks.skip(i,seed.clock,u.generation)||
        tissue_hazard(u,&near(x,y,w,h),t).is_some(){return false;}
    let expired=matches!(lifecycle::stage(Species::Seed,u.simulation_ticks,birth),Stage::Expired);
    #[cfg(test)] let expired=expired&&!u.life_trial.as_ref().is_some_and(|v|v.no_expiry);
    !expired&&grass_seed_site(u,i,y,(TEMP_MIN..=TEMP_MAX).contains(&t),false)==SeedSite::Ready
}

/// The current visible seed's gate. Match the plant pass: hard danger,
'''
botany=replace(botany,a,b)
shared=old['crate/src/shared_bed.rs']
a='''pub(super) fn try_park(u:&mut Universe,src:usize)->bool{
'''
b='''// Only a real currently ready hidden grass seed can retain the last actual
// unit of its own direct bed. Host reserves checked by ordinary transport.
// No transfer, projection or RNG occurs here.
#[cfg(feature="shared-bed-seed-last-unit-priority")]
pub(super) fn last_units_for_ready_seed(u:&Universe,k:usize,bed:usize)->(bool,bool){
    let h=u.height as usize;let y=k%h;
    if y==0||y+1>=h||bed!=k+1||u.cells[k].species!=Plant||
        u.cells[k-1].species!=Empty||u.cells[bed].species!=Soil{return (false,false);}
    let Some(q)=u.shared_bed.slots.get(&k)else{return (false,false);};
    if !botany::actual_parked_seed_ready(u,k,q.cell,q.birth){return (false,false);}
    // Any retained unit must be actually needed for the existing ordinary
    // paid Seed germination, never a full-reserve or zero-resource shortcut.
    (u.cells[bed].rb==1&&botany::water(q.cell.rb)<botany::MAX_WATER,
     u.cells[bed].ra==1&&botany::nutrient(q.cell.rb)<botany::MAX_RESERVE)
}

pub(super) fn try_park(u:&mut Universe,src:usize)->bool{
'''
shared=replace(shared,a,b)
shared+='''
#[cfg(test)]
mod shared_bed_last_unit_priority_tests {
    use super::*;
    use crate::{lifetime::Trial,scenarios::Scenario};
    fn germ(u:&Universe)->u32 {u.grass_germination_observation()[1..].chunks_exact(3).map(|r|r[1]+r[2]).sum()}
    #[test]
    fn actual_shared_bed_last_unit_priority_protects_existing_host_and_claims(){
        let on=cfg!(feature="shared-bed-seed-last-unit-priority");
        let mut paid=[0u32;3];let mut hosts=[0u32;3];let mut negative=0u32;
        for seed in 1..=128u32 {for mode in 0..=10u8{
            let mut s=Scenario::new(17,17);
            for x in 0..17{for y in 0..17{s.set(x,y,Wall);}}
            s.u.test_shared_bed=true;s.u.seed_initial_simulation(seed);s.u.restore_simulation_ticks(0);
            let (hw,hn,sw,sn,e)=match mode{
                0=>(6,2,3,1,50),1=>(3,4,1,3,50),2=>(3,2,1,1,50),
                3=>(2,4,1,3,50),4=>(6,1,3,1,50),5=>(3,2,0,3,50),6=>(3,2,3,0,50),
                7=>(3,2,1,1,50),8=>(3,2,1,1,49),9=>(3,2,1,1,50),10=>(3,2,1,1,50),_=>unreachable!()
            };
            s.set_with(8,11,Plant,e,botany::pack(hw,hn));s.set_with(8,12,Soil,sn,sw);
            s.set_with(2,2,Soil,4-hn,6-hw);
            s.set(8,9,Empty);s.set(7,10,Empty);
            if mode!=9{s.set_with(8,10,Seed,30,if mode==10{botany::pack(6,14)}else{botany::pack(1,1)});}
            else{s.set(8,10,Empty);}
            s.u.temperatures.fill(20);Trial::start(&mut s.u,false);s.u.start_grass_mineral_flow_observation();
            let stock=s.u.ecology_stats()[25..=26].to_vec();let host=s.idx(8,11);let bed=s.idx(8,12);
            s.run(1);
            if mode!=9{assert_eq!(s.u.shared_bed.checkpoint()[0],host as u32);}
            else{assert!(s.u.shared_bed.checkpoint().is_empty());}
            if mode==7{s.set(8,10,Wall);} // genuine parked before a zero-unit cover control
            s.run(7);let drawn=s.u.grass_mineral_flow_observation()[3];
            assert_eq!(&s.u.ecology_stats()[25..=26],stock.as_slice());
            if mode==0||mode==2{
                assert_eq!(drawn,if on{0}else{1},"last direct mineral preference");
            }
            if mode==1||mode==2{
                if !on{assert_eq!(s.u.cells[bed].rb,0);}
                else if germ(&s.u)==0{assert_eq!(s.u.cells[bed].rb,1);}
            }
            s.run(248);assert_eq!(&s.u.ecology_stats()[25..=26],stock.as_slice());
            assert_eq!(s.u.grass_seed_birth_observation()[1..].chunks_exact(3).map(|r|r[1]+r[2]).sum::<u32>(),0);
            assert!(s.u.natural_colony_arrivals()[2..].iter().all(|&v|v==0));
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
            let n=germ(&s.u);assert!(n<=1);
            if mode<3{paid[mode as usize]+=n;hosts[mode as usize]+=u32::from(s.u.cells[host].species==Plant);}
            else{assert_eq!(n,0,"shortage, blocked, full seed or low host control mode {mode}");negative+=1;}
        }}
        assert_eq!(hosts,[128,128,128]);
        if on{assert!(paid.iter().all(|&n|n>0));}else{assert_eq!(paid,[0,0,0]);}
        assert_eq!(negative,1024);
        println!("ACTUAL_SHARED_BED_LAST_UNIT ordinary_paid={paid:?} host_live={hosts:?} controls={negative} default_on={on}");
    }
}
'''
new={'crate/Cargo.toml':cargo,'crate/src/botany.rs':botany,'crate/src/shared_bed.rs':shared}
for p,t in old.items():
 q=d/p;q.parent.mkdir(parents=True,exist_ok=True);q.write_text(t)
patch=''.join('diff --git a/'+p+' b/'+p+'\n'+''.join(difflib.unified_diff(old[p].splitlines(keepends=True),new[p].splitlines(keepends=True),fromfile='a/'+p,tofile='b/'+p))for p in sorted(new))
f=root/'sand-shared-bed-last-unit-priority-candidate-20261227.patch';f.write_text(patch)
subprocess.run(['git','apply','--check',str(f)],cwd=d,check=True);subprocess.run(['git','apply',str(f)],cwd=d,check=True);assert all((d/p).read_text()==new[p]for p in new)
subprocess.run(['git','apply','-R','--check',str(f)],cwd=d,check=True);subprocess.run(['git','apply','-R',str(f)],cwd=d,check=True);assert all((d/p).read_text()==old[p]for p in old)
a=tomllib.loads(old['crate/Cargo.toml']);b=tomllib.loads(new['crate/Cargo.toml']);assert b['features'].pop(feature)==[];assert a==b
r={'scope':'passive independent shared-bed last-unit priority candidate for existing adequately supplied hosts; no compile/CI, default unchanged','source':'b72407973f07b6cbf9f27c7c98d2657ae0729b01','tree':'97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9','feature':feature,'files':{p:{'beforeGit':git(old[p]),'afterGit':git(new[p]),'afterSHA256':hashlib.sha256(new[p].encode()).hexdigest()}for p in new},'patchBytes':len(f.read_bytes()),'patchGit':git(patch),'patchSHA256':hashlib.sha256(f.read_bytes()).hexdigest(),'nativeTestActualExecuted':False}
(root/'sand-shared-bed-last-unit-priority-static-20261227.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(r))
