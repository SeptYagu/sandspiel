#[test]
fn r286b_protect_sole_water_if_last_mineral_or_two_real_grains(){
    let mut hit=[0;4];let mut misses=0;
    for (n,occ) in [(1u8,2usize),(1,4),(3,2),(3,4)]{
        let keep=n==1||occ==2;
        for seed in 1..=40u32{
            let mut a=crowded_paid_fixture(53021,false,true);let mut b=crowded_paid_fixture(53021,false,true);
            let i=a.idx(SITE_X,SITE_Y);let p=(2*SITE_X,2*SITE_Y+1);
            for (s,m) in [(&mut a,"preserve"),(&mut b,"last-or-two")]{
                let generation=s.u.generation;s.u.restore_simulation_random_state(seed,59,generation);
                r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r256_begin(&mut s.u,"stuck");r286_begin(&mut s.u,m);
                s.u.cells[i+1].rb=1;s.u.cells[i+1].ra=n;
                if occ==2{
                    // Controlled real relocation only: leave both lower subslots
                    // on the original crowded site, move two paid upper siblings
                    // to real other empty cells without resetting any body or ID.
                    for (src,dst) in [((2*SITE_X,2*SITE_Y),(0,2*SITE_Y+1)),((2*SITE_X+1,2*SITE_Y),(2,2*SITE_Y+1))]{
                        assert_eq!(s.u.cells[Kernel::grid(&s.u,dst)].species,Species::Empty);
                        let g=s.u.test_grains.grains.remove(&src).unwrap();assert!(s.u.test_grains.grains.insert(dst,g).is_none());
                    }
                }
                assert_eq!(s.u.test_grains.density(&s.u,i),occ);
            }
            let actual=a.u.test_grains.grains.clone();assert_eq!(actual,b.u.test_grains.grains);let g=actual[&p];assert_eq!(g.w,1);
            let material=stock_plus_small(&a.u);assert_eq!(material,stock_plus_small(&b.u));
            let pre=a.u.rng.position;assert_eq!(pre,b.u.rng.position);let mut draw=a.u.rng.clone();let chance=if a.u.generous_ecology(){2i32}else{4i32};let roll=draw.gen_range(0..chance);
            for s in [&mut a,&mut b]{
                let mut k=std::mem::take(&mut s.u.test_grains);let g=k.grains[&p];k.r256_after_transport(&mut s.u,p,g);s.u.test_grains=k;verify(s,material);
            }
            let ka=&a.u.test_grains;let kb=&b.u.test_grains;
            if roll!=0{
                misses+=1;assert_eq!(a.u.rng.position,pre);assert_eq!(b.u.rng.position,pre);assert_eq!(ka.grains,actual);assert_eq!(kb.grains,actual);assert!(ka.r256_paid.is_empty()&&kb.r256_paid.is_empty());continue;
            }
            hit[usize::from(n!=1)*2+usize::from(occ!=2)]+=1;
            assert_eq!(a.u.rng.position,draw.position);assert_eq!(b.u.rng.position,draw.position);
            assert_eq!(ka.r256_paid.len(),1);assert_eq!(kb.r256_paid.len(),1);assert_eq!(ka.r286_paid.len(),1);assert_eq!(kb.r286_paid.len(),usize::from(keep));
            let(ra,sa)=&ka.r256_paid[0];let(rb,sb)=&kb.r256_paid[0];assert_eq!(&ra[..10],&rb[..10]);assert_eq!(&ra[11..],&rb[11..]);assert_eq!(sa,sb);assert_eq!(sa.len(),occ-1);assert_eq!(ka.grains,kb.grains);
            assert_eq!((a.u.cells[i+1].ra,b.u.cells[i+1].ra),(n-1,n-1));assert_eq!((a.u.cells[i+1].rb,b.u.cells[i+1].rb),(1,u8::from(keep)));
            assert_eq!((botany::water(a.u.cells[i].rb),botany::water(b.u.cells[i].rb)),(1,if keep{1}else{2}));
            assert_eq!(a.u.cells[i].species,Species::Plant);assert_eq!(b.u.cells[i].species,Species::Plant);assert_eq!(a.u.cells[i].ra,b.u.cells[i].ra);
            for s in [&a,&b]{let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].parent,Some(g.id));}
            for [x,y,id]in sa{let p=(*x,*y);assert_eq!(ka.grains[&p],actual[&p]);assert_eq!(kb.grains[&p],actual[&p]);assert_eq!(actual[&p].id,*id);}
        }
    }
    assert!(hit.iter().all(|v|*v>0)&&misses>0);
    println!("R286b actual native paid N1/3 × occurrence2/4 hits {:?}, unchanged failed draws {}",hit,misses);
}
