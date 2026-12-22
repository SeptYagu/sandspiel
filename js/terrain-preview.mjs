// A presentation of the real opening grid, not another terrain generator.
export function terrainPreviewRgba(size,cells,species) {
  if (![300,450].includes(size) || !cells || cells.length!==size*size*4)
    throw new RangeError("Unsupported opening cells");
  const colors=new Map([
    [species.Empty,[27,41,56]], [species.Wall,[132,139,147]],
    [species.Water,[60,153,222]], [species.Stone,[70,77,87]],
    [species.Sand,[220,194,117]], [species.Seed,[229,244,101]],
    [species.Soil,[151,110,79]],
  ]);
  const out=new Uint8ClampedArray(cells.length);
  for (let y=0;y<size;y++) for (let x=0;x<size;x++){
    const i=4*(x*size+y), k=4*(y*size+x), type=cells[i];
    const rgb=colors.get(type);
    if (!rgb) throw new RangeError("Unknown opening material");
    const moisture=type===species.Soil?cells[i+2]:0;
    out[k]=rgb[0]-9*moisture;
    out[k+1]=rgb[1]-6*moisture;
    out[k+2]=rgb[2]-4*moisture;
    out[k+3]=255;
  }
  return out;
}

/** Opening-only geometry of the real material/temperature bytes.
 * This is not a habitat simulation or a germination forecast.
 */
export function terrainPreviewSites(size,cells,heat,species) {
  const area=size*size;
  if (![300,450].includes(size) || cells?.length!==4*area || heat?.length!==area)
    throw new RangeError("Unsupported opening geometry");
  const sites=[];
  let liquid=0;
  for (let i=0;i<area;i++) {
    const k=i*4,type=cells[k],y=i%size;
    if (type===species.Water) liquid++;
    if (type===species.Seed && y>0 && y+1<size && cells[k-4]===species.Empty &&
        cells[k+4]===species.Soil && cells[k+5]>0 && cells[k+6]>0 && heat[i+1]>0) {
      sites.push(i);
    }
  }
  let waterBodies=0,largestWaterBody=0;
  if (liquid>0) {
    const seen=new Uint8Array(area),queue=new Uint32Array(liquid);
    for (let start=0;start<area;start++) {
      if (seen[start] || cells[start*4]!==species.Water) continue;
      waterBodies++;
      let head=0,tail=1;
      queue[0]=start;seen[start]=1;
      const add=i=>{
        if (!seen[i] && cells[i*4]===species.Water) {
          seen[i]=1;queue[tail++]=i;
        }
      };
      while (head<tail) {
        const i=queue[head++],y=i%size;
        if (y>0) add(i-1);
        if (y+1<size) add(i+1);
        if (i>=size) add(i-size);
        if (i+size<area) add(i+size);
      }
      largestWaterBody=Math.max(largestWaterBody,tail);
    }
  }
  return {waterBodies,largestWaterBody,sites};
}
