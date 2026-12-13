// Rectangles use the GL axes (texel x = world y), exclusive upper edges.
// No threshold on speed or pressure: even one non-zero half-float matters.
// A missing certificate always falls back to solving the whole field.
export function pressureDomain(width, height, iterations) {
  const full = [0, 0, width, height];
  let previous = full;
  let priorArea = full;
  let cooldown = 0;
  let stamp = null;

  function union(a, b) {
    if (!a || !b) return a || b;
    return [Math.min(a[0], b[0]), Math.min(a[1], b[1]),
            Math.max(a[2], b[2]), Math.max(a[3], b[3])];
  }
  function expand(rect, pad) {
    if (!rect) return null;
    return [Math.max(0, rect[0]-pad), Math.max(0, rect[1]-pad),
            Math.min(width, rect[2]+pad), Math.min(height, rect[3]+pad)];
  }
  // Saving a small strip does not repay scanning the field and switching
  // shaders. Dense solves use the original programs and recheck periodically.
  function clip(rect) {
    if (!rect) return null;
    const w=rect[2]-rect[0], h=rect[3]-rect[1];
    return w*h < width*height*0.75 ? [rect[0],rect[1],w,h] : null;
  }
  function support(data, box, compact) {
    // Only the worker's compact read starts at byte zero with a
    // shortened stride. Convert support back to world texture coordinates
    // and never inspect the stale particle bytes beyond its last pixel.
    const start=box ? box[1] : 0;
    const stop=box ? start+box[3] : height;
    let left=width, right=-1, top=height, bottom=-1;
    const x0=compact ? box[0] : 0, x1=compact ? x0+box[2] : width;
    for (let y=start, i=compact ? 0 : start*width; y<stop; y++) {
      let first=width, last=-1;
      for (let x=x0; x<x1; x++, i++) {
        if (data[4*i+3]) {
          data[4*i+3]=0;
          if (x<first) first=x;
          last=x;
        }
      }
      if (last<0) continue;
      left=Math.min(left,first);
      right=Math.max(right,last);
      if (y<top) top=y;
      bottom=y;
    }
    return right<0 ? null : [left,top,right+1,bottom+1];
  }

  return {
    reset() {
      stamp = null;
      previous = priorArea = full;
      cooldown = 0;
    },
    // The readback occurs before projection. A pressure difference can
    // affect a neighbouring velocity. Include the actual injection too,
    // even when its pressure was zero, allowing for linear sampling.
    receive(winds, source, box, compact=false) {
      if (!source || !source.probe) return;
      const raw = support(winds,box,compact);
      if (source===stamp) previous=expand(union(raw,source.burns),1);
    },
    // While the last readback is travelling, the last solve rectangle
    // already encloses every possible non-zero texel and source. Use that
    // conservative bound only for advection and uploads. The final solve
    // still uses the measured field once it arrives.
    preview(burns, gesture) {
      if (gesture || priorArea===full) return null;
      const inputs=union(expand(priorArea,5),expand(burns,1));
      return clip(expand(inputs,iterations+2));
    },
    begin(burns, gesture) {
      if (cooldown>0) {
        cooldown--;
        return stamp={probe:false,scissor:null,work:null};
      }
      // The source producer knows the bounds at write time. Snapshot the
      // four words now, before the next simulation step reuses that memory.
      const injection=burns ? [burns[0],burns[1],burns[2],burns[3]] : null;
      // Outside existing velocity, zero velocity samples the same cell.
      // Allow one texel for linear filtering, then curl, vorticity and
      // divergence each reach one neighbour. Each Jacobi pass reaches
      // exactly one more. A brush splat is Gaussian and has global support.
      const inputs=union(expand(previous,4),expand(injection,1));
      const rect=gesture ? full : expand(inputs,iterations);
      const scissor=clip(rect);
      // Overwrite both last step's footprint and the new one when the
      // field contracts. Cover the pressure gradient and its filter fringe.
      const work=scissor && clip(expand(union(rect,priorArea),2));
      priorArea=scissor ? rect : full;
      // Distinguish unknown support (must probe now) from a confirmed
      // broad footprint. After seven full steps probe on the eighth.
      const probe=!rect || !!scissor || previous===full;
      if (!probe) cooldown=6;
      // Never reuse old evidence if a capture is missed or discarded.
      previous=full;
      stamp={probe,burns:injection,scissor,work};
      return stamp;
    },
  };
}
