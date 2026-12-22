// Exact matched stock constructors from R64; no candidate logic or test metadata changes.
fn controlled(case:u32)->(Scenario,Start) {
    let (rng,season,web)=match case{0=>(16,0,false),1=>(73,0,false),4=>(73,0,true),5=>(191,10,true),20=>(81727,10,true),21=>(94651,20,false),86=>(225116691,10,true),87=>(50001111,20,false),92=>(35090195,0,true),93=>(2594077034,20,false),94=>(1703112231,0,true),95=>(2831015013,20,false),116=>(3926507503,20,false),117=>(1257685217,10,true),120=>(2615305587,20,true),231=>(1956295781,10,true),232=>(682944617,30,false),_=>panic!("unexpected controlled world")};
    println!("ENERGY_FIXED {}",json!([case,rng,season,web]));
    let start=season*DAY_TICKS;let mut s=Scenario::new(301,17);let y=9;
    s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
    s.soil(0,y+1,301,16,4,super::super::soil::INITIAL_FERTILITY);
    for x in 0..301{s.set(x,16,Wall);}
    for k in 0..100{s.set_with(1+3*k,y,Plant,55,botany::pack(1,1));}
    if web {
        for patch in 0..10 {
            let x=3+30*patch;s.set(x,y,Wood);
            s.set_with(x+6,y,Organic,botany::pack(2,4),0);
            s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
        }
        for x in [35,185]{s.set(x,y-1,Predator);}
    }
    s.u.restore_simulation_ticks(start);Trial::start(&mut s.u,false);
    for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
    assert_eq!(s.count(Plant),100);
    (s,Start::Founder(start))
}
fn number(v:&Value,k:&str)->usize {v[k].as_u64().unwrap() as usize}
fn meadow(dir:PathBuf,n:usize)->(Scenario,Start){
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    assert_eq!(number(&m,"size"),n);
    let bytes=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((bytes.len(),heat.len()),(4*n*n,2*n*n));
    let mut s=Scenario::new(n,n);
    for (i,c) in bytes.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unexpected stock map material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(number(&m,"rngSeed") as u32);
    let e=s.u.ecology_stats();
    assert_eq!((e[Plant as usize],e[Mite as usize],e[Fungus as usize]),(0,0,0));
    assert_eq!((e[25] as usize,e[26] as usize,e[Seed as usize] as usize),(number(&m,"water"),number(&m,"mineral"),number(&m,"seeds")));
    let start=(number(&m,"startDay") as u32)*DAY_TICKS;
    s.u.restore_simulation_ticks(start);
    Trial::start(&mut s.u,false);
    (s,Start::Meadow(start))
}
