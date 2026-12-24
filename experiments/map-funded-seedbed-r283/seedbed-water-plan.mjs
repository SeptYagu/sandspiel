const invariant=(b,m='seedbed water accounting')=>{if(!b)throw RangeError(m);};
export function prioritizeSeedbedsFromReference(ref,source,size,S,offset=0){
 const w={...ref,cells:ref.cells.slice(),ledger:{...ref.ledger}},target=[];
 const cells=w.cells;
 // Actual germination uses exactly one W from an existing warm fertile soil bed.
 // Restore the existing remote deep-soil *extra* toward real seedbeds, not original pore water.
 // One unit to all qualifying beds before a second unit; stable geometry order, no outcome selection.
 let available=0;const donorIds=new Set();
 for(const [i,old,newValue]of source){
  invariant(!donorIds.has(i)&&cells[i*4]===S.Soil&&cells[i*4+2]===newValue&&old<newValue&&newValue<=6);
  invariant(i%size>=w.height[Math.floor(i/size)]+4&&!w.waterMask[Math.floor(i/size)]);donorIds.add(i);available+=newValue-old;
 }
 for(let i=0;i<size*size;i++){
  if(cells[i*4]!==S.Seed||i%size+1>=size)continue;const j=i+1,k=j*4;
  if(cells[k]!==S.Soil||cells[k+1]===0||cells[k+2]===0||w.heat[j]+offset<=0||cells[k+2]>=5)continue;
  invariant(!donorIds.has(j));
  target.push({i:j,before:cells[k+2],after:cells[k+2]});
 }
 let spent=0;
 // Equal priority across the actual existing seedbeds. No seed moved or created.
 while(spent<available){
  let used=0;for(const q of target){if(spent===available)break;if(q.after>=5)continue;q.after++;spent++;used++;}
  if(!used)break;
 }
 const receipts=[];let left=spent;
 for(const [i,old,newValue]of [...source].reverse()){
  if(!left)break;const take=Math.min(left,newValue-old);cells[i*4+2]-=take;left-=take;receipts.push([i,newValue,newValue-take,old]);
 }
 invariant(left===0);
 let got=0;for(const q of target){const k=q.i*4+2;cells[k]=q.after;got+=q.after-q.before;}
 invariant(got===spent&&receipts.reduce((a,r)=>a+r[1]-r[2],0)===spent);
 return {opening:w,draftRecipe:'finite-balanced-basins-seedbed-v0',
  metrics:{originalRemoteBurden:available,waterTransferred:spent,donorReceipts:receipts,seedbedReceipts:target.filter(q=>q.after>q.before).map(q=>[q.i,q.before,q.after])}};
}
