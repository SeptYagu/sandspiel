import fs from 'node:fs';import {createHash} from 'node:crypto';import assert from 'node:assert/strict';
export const ids=[1,5,9,13];export const selected=s=>ids.includes(Number(s.split('-').at(-1)));
export const hash=b=>createHash('sha256').update(b).digest('hex');
export const folder=(n,seed,arm)=>'native-cases/'+n+'-'+Number(seed.split('-').at(-1))+'-'+arm;
export function dump(w,N,seed,arm,sim,expect,total){
  if(!selected(seed))return;
  const dir=folder(N,seed,arm);fs.mkdirSync(dir,{recursive:true});
  const view=v=>Buffer.from(v.buffer,v.byteOffset,v.byteLength);
  const [c,t,h]=[w.cells,w.heat,w.height].map(view);const hsh=hash(Buffer.concat([c,t,h]));assert.equal(hsh,expect);
  const counts={}, ledger={liquid:0,soilCells:0,soilWater:0,minerals:0,seeds:0};
  for(let i=0;i<c.length;i+=4){const s=c[i];counts[s]=(counts[s]||0)+1;
   if(s===19)ledger.seeds++;if(s===3)ledger.liquid++;if(s===22){ledger.soilCells++;ledger.soilWater+=c[i+2];ledger.minerals+=c[i+1];}}
  for(const k of Object.keys(ledger))assert.equal(ledger[k],total[k],k);
  const obj={n:N,seed,arm,sim,ledger,counts,cells:hash(c),heat:hash(t),height:hash(h),triple:hsh};
  for(const [name,buf] of [['cells',c],['heat',t],['height',h]])fs.writeFileSync(dir+'/'+name,buf);
  fs.writeFileSync(dir+'/meta.json',JSON.stringify(obj));
}
