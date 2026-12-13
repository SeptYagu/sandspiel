const assert=require("node:assert/strict");

module.exports=async page=>{
  for (const size of [300,450]) {
    const report=await page.evaluate(n=>{
      const u=window.u.constructor.new(n,n);
      try {
        u.set_undo_budget_mib(16);
        let peak=0;
        for(let round=0;round<5;round++) {
          for(let i=0;i<52;i++) {
            u.restore_simulation_ticks(i);
            u.paint(i+2,20,1,window.species.Wall);
            u.push_undo();
          }
          if(u.undo_depth()!==50) throw Error("lost sparse edits");
          peak=Math.max(peak,u.undo_history_bytes());
          for(let i=51;i>=2;i--) {
            if(!u.pop_undo()||u.simulation_ticks()!==i||
               u.species_at(i+2,20)!==window.species.Wall||u.species_at(i+3,20)!==0)
              throw Error("wrong checkpoint "+i);
          }
          if(u.undo_history_bytes()!==0||u.pop_undo()) throw Error("unreleased history");
          u.reset();
        }
        return {n,peak};
      } finally {u.free();}
    },size);
    const heat=await page.evaluate(n=>{
      const u=window.u.constructor.new(n,n);
      try{
        u.set_undo_budget_mib(16);
        const times=[];
        let peak=0;
        for(let i=0;i<52;i++){
          u.restore_simulation_ticks(i);
          const start=performance.now();
          u.push_undo();
          times.push(performance.now()-start);
          peak=Math.max(peak,u.undo_history_bytes());
          u.heat_brush(n/2,n/2,2*n,1);
        }
        const depth=u.undo_depth(),remaining=u.undo_history_bytes();
        let restored=0;
        for(let i=51;i>=52-depth;i--){
          if (!u.pop_undo() || u.simulation_ticks()!==i ||
            u.temperature_at(0,0)!==20+i || u.temperature_at(n-1,n-1)!==20+i ||
            u.temperature_at(n/2,n/2)!==20+i) throw Error("temperature drift at "+i);
          restored++;
        }
        if(u.pop_undo()||u.undo_history_bytes()!==0)throw Error("leaked history");
        times.sort((a,b)=>a-b);
        return {n,depth,peak,remaining,restored,median:+times[25].toFixed(2),p95:+times[49].toFixed(2)};
      }finally{u.free();}
    },size);
    console.log("UNDO_HEAT",heat);
    assert(heat.depth>=(size===300?50:30) && heat.depth<=50);
    assert.equal(heat.restored,heat.depth);
    assert(heat.remaining>0 && heat.peak<=16*1024*1024);
    const active=await page.evaluate(n=>{
      const u=window.u.constructor.new(n,n);
      try{
        u.set_undo_budget_mib(16);
        u.restore_simulation_random_state(16,0,0);
        u.confirm_calm_wind();
        u.paint(40,40,14,species.Water);
        u.paint(100,50,8,species.Seed);
        u.paint(40,28,6,species.Fire);
        const snapshots=[],times=[];
        function fingerprint(){
          return JSON.stringify([u.simulation_ticks(),...u.simulation_random_state(),
            ...u.weather_checkpoint(),...u.ecology_stats(),...u.spot_report(40,40),
            ...u.spot_report(100,50),u.temperature_at(n-1,n-1)]);
        }
        let peak=0;
        for(let i=0;i<50;i++){
          snapshots.push(fingerprint());
          const start=performance.now();
          u.push_undo();
          times.push(performance.now()-start);
          peak=Math.max(peak,u.undo_history_bytes());
          u.paint(130+(i%10)*12,20+Math.floor(i/10)*12,3,species.Wall);
          u.tick();
          u.tick();
        }
        const depth=u.undo_depth();
        for(let i=49;i>=50-depth;i--){
          if(!u.pop_undo() || fingerprint()!==snapshots[i])throw Error("live undo drift at "+i);
        }
        if(u.pop_undo()||u.undo_history_bytes()!==0)throw Error("unreleased live history");
        times.sort((a,b)=>a-b);
        return {n,depth,peak,median:+times[24].toFixed(2),p95:+times[47].toFixed(2)};
      }finally{u.free();}
    },size);
    console.log("UNDO_ACTIVE",active);
    assert(active.depth>=(size===300?50:30) && active.depth<=50);
    assert(active.peak>0 && active.peak<=16*1024*1024);
    console.log("UNDO_SPARSE",report);
    assert(report.peak>0 && report.peak<4*1024*1024);
  }
};
