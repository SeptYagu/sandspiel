//! Sparse physical storage for paid independent quarter-grains and husks.
//! No observer identity, new world grid, physics, free payment or default
//! activation. A caller must first validate the real source/bed/food and
//! commit exactly its matching matter transfer.

use std::collections::{BTreeMap,BTreeSet};
use std::convert::TryFrom;

pub(super) type Pos=(usize,usize);
const MAX_LIVE:usize=4096; // existing actual native quarter limit
const STRIDE:usize=5;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Grain {
    pub(super) born:u32,
    pub(super) water:u8,
    pub(super) energy:u8,
}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
pub(super) struct Husk {
    pub(super) quarter_mineral:u32,
    pub(super) water:u32,
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub(super) struct Bank{
    pub(super) grains:BTreeMap<Pos,Grain>,
    pub(super) husks:BTreeMap<Pos,Husk>,
}
fn dimensions(width:usize,height:usize)->Option<(usize,usize,usize)>{
    let w=width.checked_mul(2)?;
    let h=height.checked_mul(2)?;
    let n=w.checked_mul(h)?;
    (w>0&&h>0&&u32::try_from(n).is_ok()).then_some((w,h,n))
}
fn ordinal(p:Pos,width:usize,height:usize)->Option<u32>{
    let (w,h,_)=dimensions(width,height)?;
    if p.0>=w||p.1>=h{return None;}
    u32::try_from(p.0*h+p.1).ok()
}
fn valid(g:Grain)->bool{
    g.water<=1&&(12..=100).contains(&g.energy)
}
impl Bank{
    /// Actual one-coarse-cell 2×2 physical footprint. Four slots are distinct,
    /// or the whole insertion is declined. Caller still owns source payment.
    pub(super) fn insert_paid_packet(&mut self,cell:usize,width:usize,height:usize,
        grains:[Grain;4])->bool{
        let Some((_,_,n))=dimensions(width,height) else{return false;};
        if cell>=n/4||self.grains.len()+4>MAX_LIVE||grains.iter().any(|&g|!valid(g)){return false;}
        let x=(cell/height)*2;let y=(cell%height)*2;
        let slots=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)];
        if slots.iter().any(|p|self.grains.contains_key(p)){return false;}
        for (p,g) in slots.iter().copied().zip(grains.iter().copied()){assert!(self.grains.insert(p,g).is_none());}
        true
    }

    /// Move a single still-living grain, never overwrite real occupancy.
    /// Geometric eligibility and phase ordering are checked by the physics.
    pub(super) fn move_grain(&mut self,from:Pos,to:Pos,width:usize,height:usize)->bool{
        if from==to||ordinal(to,width,height).is_none()||self.grains.contains_key(&to){return false;}
        let Some(g)=self.grains.remove(&from)else{return false;};
        assert!(self.grains.insert(to,g).is_none());true
    }

    /// Convert the one real quarter structural mineral to local husk and
    /// leave exactly the caller's untransferred water in it. No germination,
    /// feeding, temperature outcome or new water is manufactured here.
    pub(super) fn finish_grain(&mut self,p:Pos,left_water:u8)->Option<Grain>{
        let g=*self.grains.get(&p)?;
        if left_water>g.water{return None;}
        let h=self.husks.get(&p).copied().unwrap_or_default();
        let next=Husk{quarter_mineral:h.quarter_mineral.checked_add(1)?,water:h.water.checked_add(u32::from(left_water))?};
        assert_eq!(self.grains.remove(&p),Some(g));self.husks.insert(p,next);Some(g)
    }

    /// All stored material remains location-bearing, with unit mineral
    /// counted exactly in quarters rather than rounded separately per tile.
    pub(super) fn totals(&self)->(u64,u64){
        let water=self.grains.values().map(|g|u64::from(g.water)).sum::<u64>()
            +self.husks.values().map(|h|u64::from(h.water)).sum::<u64>();
        let q=self.grains.len() as u64+self.husks.values().map(|h|u64::from(h.quarter_mineral)).sum::<u64>();
        (water,q)
    }

    /// Deterministic sparse physical checkpoint, not a new save format yet.
    /// Row = dense quarter-coordinate ordinal, tagged E/W, birth tick,
    /// husk quarter-mineral, husk water. Previous observed g.temp was
    /// only test lineage endpoint metadata; actual movement/age/germination
    /// use the real current coarse temperature, not stored grain temperature.
    /// Existing old shared-bed format remains separate.
    pub(super) fn checkpoint(&self,width:usize,height:usize)->Option<Vec<u32>>{
        dimensions(width,height)?;
        if self.grains.len()>MAX_LIVE||self.totals().1%4!=0{return None;}
        let keys:BTreeSet<_>=self.grains.keys().chain(self.husks.keys()).copied().collect();
        let mut out=Vec::with_capacity(keys.len().checked_mul(STRIDE)?);
        for p in keys{
            let key=ordinal(p,width,height)?;
            let h=self.husks.get(&p).copied().unwrap_or_default();
            let (meta,born)=if let Some(&g)=self.grains.get(&p){
                if !valid(g){return None;}
                (1u32<<16|u32::from(g.water)<<8|u32::from(g.energy),g.born)
            }else{(0,0)};
            if meta==0&&h==Husk::default(){return None;}
            out.extend_from_slice(&[key,meta,born,h.quarter_mineral,h.water]);
        }
        Some(out)
    }

    /// Reject an invalid, duplicate, unordered, physically incomplete or
    /// out-of-bounds packet checkpoint atomically. Whole-material sum is
    /// conserved as a multiple of four at stable checkpoint boundaries.
    pub(super) fn decode(words:&[u32],width:usize,height:usize)->Option<Self>{
        let (_,h,n)=dimensions(width,height)?;
        if words.len()%STRIDE!=0||words.len()/STRIDE>n{return None;}
        let mut out=Self::default();let mut last=None;
        for row in words.chunks_exact(STRIDE){
            let k=row[0] as usize;
            if k>=n||last.is_some_and(|p|p>=k){return None;}
            last=Some(k);let p=(k/h,k%h);
            let (meta,born)=(row[1],row[2]);
            let husk=Husk{quarter_mineral:row[3],water:row[4]};
            if meta!=0{
                if meta>>16!=1||out.grains.len()>=MAX_LIVE{return None;}
                let g=Grain{born,water:(meta>>8)as u8,energy:meta as u8};
                if !valid(g){return None;}out.grains.insert(p,g);
            }else if born!=0||husk==Husk::default(){return None;}
            if husk!=Husk::default(){out.husks.insert(p,husk);}
        }
        if out.totals().1%4!=0{return None;}
        Some(out)
    }
}

#[cfg(test)]
mod tests{
    use super::*;

    fn sample()->[Grain;4]{
        std::array::from_fn(|lane|Grain{born:96000,water:u8::from(lane<2),energy:19})
    }

    #[test]
    fn sparse_paid_packet_checkpoint_and_real_shell_storage(){
        for (width,height) in [(300,300),(450,450),(7,9)]{
            let cell=height+2;let p=(2,4);
            let mut b=Bank::default();let g=sample();assert!(b.insert_paid_packet(cell,width,height,g));
            assert_eq!((b.grains.len(),b.totals()),(4,(2,4)));
            let prior=b.clone();assert!(!b.insert_paid_packet(cell,width,height,g));assert_eq!(b,prior);
            assert!(!b.move_grain(p,(3,4),width,height));assert_eq!(b,prior);
            assert!(b.move_grain(p,(1,5),width,height));assert_eq!(b.totals(),(2,4));
            assert_eq!(b.finish_grain((1,5),2),None);assert_eq!(b.totals(),(2,4));
            assert_eq!(b.finish_grain((1,5),1),Some(g[0]));assert_eq!(b.totals(),(2,4));
            assert_eq!(b.finish_grain((3,4),0),Some(g[1]));assert_eq!(b.totals(),(1,4));
            let words=b.checkpoint(width,height).unwrap();let back=Bank::decode(&words,width,height).unwrap();assert_eq!(back,b);assert_eq!(back.checkpoint(width,height).unwrap(),words);
            assert!(Bank::decode(&words[1..],width,height).is_none());
            let mut bad=words.clone();bad[0]=(4*width*height)as u32;assert!(Bank::decode(&bad,width,height).is_none());
            let mut bad=words.clone();bad[5]=bad[0];assert!(Bank::decode(&bad,width,height).is_none());
            let mut bad=words.clone();bad[3]=bad[3].checked_add(1).unwrap();assert!(Bank::decode(&bad,width,height).is_none());
        }
    }

    #[test]
    fn absent_state_and_bad_grain_are_atomic(){
        let mut b=Bank::default();assert_eq!(b.checkpoint(300,300),Some(Vec::new()));assert_eq!(Bank::decode(&[],300,300),Some(b.clone()));
        let mut g=sample();g[3].water=2;let old=b.clone();assert!(!b.insert_paid_packet(0,300,300,g));assert_eq!(b,old);
        assert!(!b.insert_paid_packet(90000,300,300,sample()));assert_eq!(b,old);
        let one=[0,1<<16|19,0,0,0];assert!(Bank::decode(&one,300,300).is_none());
        assert!(Bank::decode(&[],0,0).is_none());
    }
    #[test]
    fn actual_archived_packet_materials_round_trip_sparse_collision_state(){
        use serde::Deserialize;
        #[derive(Deserialize)]
        struct Receipt{tick:u32,slot:usize,water:u8,energy:u8,child_water:[u8;4],child_energy:Option<[u8;4]>}
        #[derive(Deserialize)]
        struct Archive{r243:Vec<Receipt>,r261:Vec<Receipt>}
        let a:Archive=serde_json::from_str(include_str!("seed_packet_receipts.json")).unwrap();
        assert_eq!((a.r243.len(),a.r261.len()),(271,65));
        for row in a.r243.into_iter().chain(a.r261){
            let f=super::super::seed_packet_payment::funded_quarter_packet(row.water,0,row.energy,row.tick,row.slot).unwrap();
            assert_eq!(f.water,row.child_water);if let Some(e)=row.child_energy{assert_eq!(f.energy,e);}
            // The historic real payment specifies W/E and position, not
            // a storage checkpoint or a new physical birth. Do not invent
            // a stored grain temperature from the historic receipt.
            let g=std::array::from_fn(|lane|Grain{born:row.tick,water:f.water[lane],energy:f.energy[lane]});
            let mut b=Bank::default();assert!(b.insert_paid_packet(row.slot,450,450,g));
            assert_eq!(b.totals(),(u64::from(row.water-f.residual_water),4));
            assert_eq!(g.iter().map(|g|u16::from(g.energy)).sum::<u16>()+u16::from(f.unused_energy),u16::from(row.energy));
            let words=b.checkpoint(450,450).unwrap();assert_eq!(Bank::decode(&words,450,450),Some(b));
        }
    }

}
