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
    console.log("UNDO_SPARSE",report);
    assert(report.peak>0 && report.peak<4*1024*1024);
  }
};
