pub(super) fn fast<const DEPTH:bool>(u:&mut Universe) {
    use Species::*;
    u.marks.clear();
    let (w,h)=(u.width as usize,u.height as usize);
    let tick=u.simulation_ticks;
    let sun=daylight(tick);
    let season=season_at(tick);
    for x in 0..w{
        let mut column=Sunlight::new(sun);
        let mut y=0;
        // An exact Q16 zero cannot grow under any current material, even an
        // out-of-range but finite test-only Water transmission coefficient.
        while y<h && column.0!=0 {
            let i=x*h+y;
            let s=u.cells[i].species;
            let light=column.percent();
            if r119_cell::<DEPTH>(u,x,y,w,h,light,sun,season,&mut column,s){
                column.shade(u.cells[i].species,u);
            }
            y+=1;
        }
        for y in y..h{
            let s=u.cells[x*h+y].species;
            if matches!(s,Steam|Cloud|Water|Plant|Seed|Fungus|TreeSeed|TreeRoot|TreeStem|TreeLeaf){
                r119_cell::<DEPTH>(u,x,y,w,h,0,sun,season,&mut column,s);
            }
        }
    }
    u.marks.clear();
}
