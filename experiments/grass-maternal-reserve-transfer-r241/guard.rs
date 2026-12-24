
#[test]
fn r241_real_maternal_reserve_and_exclusions(){
    let mut cases=0;
    for mode in ["crown","energy","water","both"] {
        for (e,w) in [(76u8,4u8),(77,4),(78,5),(79,6),(84,6),(99,5),(100,6)]{
            let mut s=stem(true,true,false);let i=s.idx(X,Y);
            s.u.cells[i].ra=e;s.u.cells[i].rb=botany::pack(w,0);
            r241_mode(&mut s.u,mode);
            let before=stock_plus_small(&s.u);
            assert!(offer(&mut s.u,i,w,0,e));verify(&s,before);
            let k=&s.u.test_grains;
            assert_eq!(k.born.len(),1);let (tick,loc,owner,birth_e,ids)=k.born[0];
            let &(t,l,o,source_e,source_w,ee,ww,huskw)=k.r241_transfers.last().unwrap();
            assert_eq!((tick,loc,owner,birth_e),(t,l,o,source_e as usize));
            assert_eq!((source_e,source_w),(e,w));
            let se=ee.iter().copied().sum::<u8>();let sw=ww.iter().copied().sum::<u8>();
            assert_eq!(se,if mode=="energy"||mode=="both"{e}else{76});
            assert_eq!(sw,if mode=="water"||mode=="both"{w}else{4});assert_eq!(sw+huskw,w);
            assert_eq!(k.grains.len(),4);
            for j in 0..4{let q=k.grains.values().find(|g|g.id==ids[j]).unwrap();
                assert_eq!((q.e,q.w,q.owner,q.born),(ee[j],ww[j],owner,tick));assert!(ee[j]>=19&&ww[j]>=1);}
            assert_eq!(k.husks.values().map(|r|r.w).sum::<u32>(),u32::from(huskw));
            assert_eq!(s.u.cells[i].species,Species::Empty);
            assert!(s.u.life_trial.as_ref().unwrap().records[owner].finish.is_none());
            cases+=1;
        }
        // Below-threshold and nonterminal cannot mint bodies or consume even one owned unit.
        for (e,w,n,root) in [(75,4,0,false),(76,3,0,false),(85,5,1,false),(84,6,0,true)] {
            let mut s=stem(true,true,false);let i=s.idx(X,if root{Y+1}else{Y});
            s.u.cells[i].ra=e;s.u.cells[i].rb=botany::pack(w,n);r241_mode(&mut s.u,mode);
            let before=stock_plus_small(&s.u);let raw=state(&s.u);assert!(!offer(&mut s.u,i,w,n,e));
            assert_eq!(raw,state(&s.u));assert_eq!(before,stock_plus_small(&s.u));assert!(s.u.test_grains.r241_transfers.is_empty());
        }
    }
    println!("R241_RESERVE {{\"paidHeadCases\":{},\"excluded\":16}}",cases);
}
