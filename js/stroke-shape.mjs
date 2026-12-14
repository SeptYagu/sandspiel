// The caller commits these integer cell centers as one edit, on pointer-up.
// Pointer coordinates are converted by the existing camera hit test first.
export function shapeCells(kind,start,end,width,height) {
  const inWorld=p=>p && Number.isFinite(p.x) && Number.isFinite(p.y) &&
    p.x>=0 && p.y>=0 && p.x<width && p.y<height;
  if(!inWorld(start) || !inWorld(end) || !["line","rectangle"].includes(kind))return [];
  let x=Math.floor(start.x), y=Math.floor(start.y);
  let x1=Math.floor(end.x), y1=Math.floor(end.y);
  const cells=[];
  if(kind==="rectangle"){
    const left=Math.min(x,x1), right=Math.max(x,x1);
    const top=Math.min(y,y1), bottom=Math.max(y,y1);
    for(let row=top;row<=bottom;row++){
      if(row===top || row===bottom){
        for(let col=left;col<=right;col++)cells.push([col,row]);
      }else{
        cells.push([left,row]);
        if(left!==right)cells.push([right,row]);
      }
    }
    return cells;
  }
  // Keep ties consistent even when users drag the same line in reverse.
  if(x>x1 || (x===x1 && y>y1)){[x,x1]=[x1,x];[y,y1]=[y1,y];}
  const dx=x1-x, dy=-Math.abs(y1-y), sy=y<y1?1:-1;
  let bias=dx+dy;
  for(;;){
    cells.push([x,y]);
    if(x===x1 && y===y1)break;
    const twice=bias*2;
    if(twice>=dy){bias+=dy;x++;}
    if(twice<=dx){bias+=dx;y+=sy;}
  }
  return cells;
}
