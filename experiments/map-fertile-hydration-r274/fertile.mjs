// A one-time finite allocation, no runtime hook or geometry changes.
// All four nearby physical surfaces keep the original chosen seed, Soil, W
// and temperature. A paired remote dose has exactly equal genuine N.
export function fertileSeedPockets(bed,size,S,mode){
  if(!['bed','near','remote'].includes(mode))throw RangeError('Unknown mineral allocation');
  const v={...bed,cells:bed.cells.slice(),ledger:{...bed.ledger}};
  const {cells,height,waterMask}=v;
  const seeds=[...height.keys()].filter(x=>!waterMask[x]&&cells[4*(x*size+height[x]-1)]===S.Seed);
  const pond=waterMask.some(Boolean);
  const dry=x=>x>=0&&x<size&&!waterMask[x];
  const dist=x=>seeds.length?Math.min(...seeds.map(z=>Math.abs(z-x))):size;
  const near=pond?[...height.keys()].filter(x=>dry(x)&&dist(x)<=1):[];
  const sites=x=>[0,1,2].map(y=>x*size+height[x]+y).filter(i=>i<(x+1)*size && cells[4*i]===S.Soil && cells[4*i+2]>0);
  const selected=near.flatMap(sites);let required=0,added=0;const paid=[];
  for(const i of selected)required+=Math.max(0,9-cells[4*i+1]);
  function pay(i){
    const j=4*i+1,before=cells[j],delta=Math.min(required-added,Math.max(0,9-before));
    if(delta){cells[j]+=delta;added+=delta;paid.push([i,before,cells[j]]);}
  }
  if(mode==='near')for(const i of selected)pay(i);
  if(mode==='remote'&&required){
    const order=[...height.keys()].filter(x=>dry(x)&&dist(x)>1).sort((x,y)=>dist(y)-dist(x)||x-y).flatMap(sites);
    for(const i of order){pay(i);if(added===required)break;}
  }
  if(mode!=='bed'&&added!==required)throw Error('Insufficient equally funded physically distinct remote sites');
  v.ledger.minerals+=added;
  return {world:v,added,required,paid,near,seeds};
}
