
#[test]
fn r286_actual_soil_last_water_remains_with_real_paid_crowded_grain(){
    let mut hits=[0;3];let mut failures=0;
    for (scenario,water) in [("sole",1u8),("more",2),("dry",0)].iter().enumerate(){
        let (_,wet)=water;
        for seed in 1..=40u32{
            let mut a=crowded_paid_fixture(53021,false,true);
            let mut b=crowded_paid_fixture(53021,false,true);
            let i=a.idx(SITE_X,SITE_Y);let p=(2*SITE_X,2*SITE_Y+1);
            for (s,m) in [(&mut a,"stuck"),(&mut b,"preserve")]{
                let generation=s.u.generation;s.u.restore_simulation_random_state(seed,59,generation);
                r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r256_begin(&mut s.u,"stuck");r286_begin(&mut s.u,m);
                s.u.cells[i+1].rb=*wet; // controlled equal starting bed, not a field injection
            }
            let orig=a.u.test_grains.grains.clone();assert_eq!(orig,b.u.test_grains.grains);let g=orig[&p];assert_eq!(g.w,1);
            let budget=stock_plus_small(&a.u);assert_eq!(budget,stock_plus_small(&b.u));
            let n=a.u.cells[i+1].ra;let pre=a.u.rng.position;assert_eq!(pre,b.u.rng.position);
            let mut simulated_draw=a.u.rng.clone();let chance=if a.u.generous_ecology(){2i32}else{4i32};let roll=simulated_draw.gen_range(0..chance);
            for s in [&mut a,&mut b]{
                let mut k=std::mem::take(&mut s.u.test_grains);let g=k.grains[&p];k.r256_after_transport(&mut s.u,p,g);s.u.test_grains=k;verify(s,budget);
            }
            let ka=&a.u.test_grains;let kb=&b.u.test_grains;
            assert!(ka.r286_paid.is_empty());
            if *wet==0||roll!=0{
                failures+=1;assert_eq!(a.u.rng.position,pre);assert_eq!(b.u.rng.position,pre);assert_eq!(ka.grains,orig);assert_eq!(kb.grains,orig);assert!(ka.r256_paid.is_empty()&&kb.r256_paid.is_empty()&&kb.r286_paid.is_empty());continue;
            }
            hits[scenario]+=1;
            assert_eq!(a.u.rng.position,simulated_draw.position);assert_eq!(b.u.rng.position,simulated_draw.position);
            assert_eq!(ka.r256_paid.len(),1);assert_eq!(kb.r256_paid.len(),1);
            let (ra,sa)=&ka.r256_paid[0];let (rb,sb)=&kb.r256_paid[0];
            assert_eq!(&ra[..10],&rb[..10]);assert_eq!(&ra[11..],&rb[11..]);assert_eq!(sa,sb);assert_eq!(sa.len(),3);
            assert_eq!(ka.grains,kb.grains);assert_eq!((a.u.cells[i+1].ra,b.u.cells[i+1].ra),(n-1,n-1));
            assert_eq!(a.u.life_trial.as_ref().unwrap().positions[i],b.u.life_trial.as_ref().unwrap().positions[i]);
            for s in [&a,&b]{let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].parent,Some(g.id));}
            assert_eq!(a.u.cells[i].species,Species::Plant);assert_eq!(a.u.cells[i].ra,b.u.cells[i].ra);
            let expect=u8::from(*wet==1);assert_eq!(kb.r286_paid.len(),usize::from(expect));
            assert_eq!((a.u.cells[i+1].rb,b.u.cells[i+1].rb),(*wet-1,*wet-1+expect));assert_eq!((botany::water(a.u.cells[i].rb),botany::water(b.u.cells[i].rb)),(2,2-expect));
            for [x,y,id]in sa{let p=(*x,*y);assert_eq!(ka.grains[&p],orig[&p]);assert_eq!(kb.grains[&p],orig[&p]);assert_eq!(orig[&p].id,*id);}
        }
    }
    assert!(hits[0]>0&&hits[1]>0&&hits[2]==0&&failures>0);
    for why in ["open","mineral","cold","occupied","upper"]{
        let mut s=crowded_paid_fixture(53021,false,true);let i=s.idx(SITE_X,SITE_Y);r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r256_begin(&mut s.u,"stuck");r286_begin(&mut s.u,"preserve");s.u.cells[i+1].rb=1;
        let p=(2*SITE_X,2*SITE_Y+usize::from(why!="upper"));
        match why{"open"=>s.set(SITE_X-1,SITE_Y,Species::Empty),"mineral"=>s.u.cells[i+1].ra=0,"cold"=>s.u.temperatures[i+1]=0,"occupied"=>s.set(SITE_X,SITE_Y,Species::Wall),_=>{}};
        let pre=s.u.rng.position;let budget=stock_plus_small(&s.u);let mut k=std::mem::take(&mut s.u.test_grains);let g=k.grains[&p];k.r256_after_transport(&mut s.u,p,g);assert_eq!(k.grains[&p],g);assert!(k.r286_paid.is_empty()&&k.r256_paid.is_empty());assert_eq!(s.u.rng.position,pre);s.u.test_grains=k;verify(&s,budget);
    }
    println!("R286 actual paid crowd fixture hits per sole, more, dry: {:?}; failed opportunities unchanged {}",hits,failures);
}
