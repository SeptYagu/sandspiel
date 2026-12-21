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
