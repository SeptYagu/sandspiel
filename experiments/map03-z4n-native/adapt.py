from pathlib import Path
p=Path('crate/src/lifetime/ordinary0804.rs');s=p.read_text();key='let (mut u,n,meta)=if envname=="basin"{';assert s.count(key)==1
s=s.replace(key,'''let (mut u,n,meta)=if let Ok(path)=env::var("NATIVE_CASE") {
        assert_eq!(envname,"grassland");assert_eq!(season,0);assert!(!off&&!buffer);
        let m:Value=serde_json::from_slice(&fs::read(format!("{path}/meta.json")).unwrap()).unwrap();
        let n=m["n"].as_u64().unwrap() as usize;assert!(n==300||n==450);
        let mut u=from_case(&path,n,m["sim"].as_u64().unwrap() as u32);
        u.restore_simulation_ticks(start);Trial::start(&mut u,off);(u,n,m)
    }else if envname=="basin"{''');p.write_text(s)
