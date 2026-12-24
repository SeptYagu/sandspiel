
impl Kernel {
    // This is a route selector, not a new germination opportunity. The chosen historical
    // route still performs its original random draw, actual identity changes and payments.
    pub(super) fn r240_solo_ready(&self,u:&Universe,p:Pos,g:Grain)->bool {
        if p.1%2!=1 || self.grains.get(&p)!=Some(&g) {return false;}
        let i=Self::grid(u,p);let h=u.height as usize;
        let Some(j)=Self::direct_soil(u,i) else{return false;};
        u.cells[i].species==Species::Empty && u.cells[j].ra>0 && u.cells[j].rb>0 &&
        self.physical_count(u,i)==1 && !u.shared_bed.r240_claim_at(i) &&
        (botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i]) &&
        !Self::unsafe_at(u,i) && crate::sprout::cover_blocker(u,i,i%h)==0
    }
    pub(super) fn r240_choose(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool {
        let ready=self.r240_solo_ready(u,p,g);
        if !ready {return self.begin_micro(u,p,g);}
        let i=Self::grid(u,p);let b=i+1;let n=u.cells[b].ra;let w=u.cells[b].rb;
        let funded=self.r240_whole_first;
        let done=if funded {self.settle(u,p,g)}else{self.begin_micro(u,p,g)};
        if done {
            let id=if funded {self.settled.last().unwrap().1 as u32}else{self.micro_roots.last().unwrap()[1]};
            self.r240_contacts.push([u.simulation_ticks,g.id as u32,id,i as u32,b as u32,
              u32::from(n),u32::from(u.cells[b].ra),u32::from(w),u32::from(u.cells[b].rb),u32::from(funded),g.owner as u32]);
        }
        done
    }
}
