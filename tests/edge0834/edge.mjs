// E1 isolated, opt-in design. Simulation source and gameplay are untouched.
const SOIL=22, SEED=19, WATER=3, EMPTY=0;
const idx=(n,x,y)=>4*(x*n+y);
const cell=(a,n,x,y)=>a[idx(n,x,y)];
const hasSoil=(a,n,x,y)=>{const i=idx(n,x,y);return a[i]===SOIL&&a[i+1]>=2&&a[i+2]>=2;};
export function scan(a,n){
 const h=new Int16Array(n).fill(-1),wet=new Set(),seeds=new Map();
 for(let x=0;x<n;x++)for(let y=0;y<n;y++){
   const k=cell(a,n,x,y);
   if(k===WATER)wet.add(x);
   else if(k===SEED){if(seeds.has(x))throw Error("multiple founder seeds in one column");seeds.set(x,y);}
   else if(k!==EMPTY&&h[x]===-1)h[x]=y;
 }
 return {h,wet,seeds};
}
const bare=(a,n,h,x)=>x>0&&x<n-1&&h[x]>2&&cell(a,n,x,h[x])===SOIL&&cell(a,n,x,h[x]-1)===EMPTY&&cell(a,n,x,h[x]-2)===EMPTY;
export function qualified(a,n,h,wet,seeds){
 const out=new Set();
 for(const [x,y] of seeds){
   if(wet.has(x)||h[x]!==y+1)continue;
   for(const d of [-1,1]){
     let prev=h[x],ok=true;
     for(let j=1;j<=4;j++){const i=x+j*d,v=h[i];
       if(i<1||i>=n-1||seeds.has(i)||wet.has(i)||!bare(a,n,h,i)||!hasSoil(a,n,i,v)||v<prev||v>prev+1||v-h[x]>2){ok=false;break;}
       prev=v;
     }
     if(ok)out.add(x+":"+d);
   }
 }
 return out;
}
export function optIn(cells,n){
 let a=cells.slice();const init=scan(a,n),seeds=init.seeds,wet=init.wet,used=new Set(),bands=new Set(),events=[],fail={};
 let h=init.h,q=qualified(a,n,h,wet,seeds);
 for(const x of seeds.keys())for(let j=-4;j<=4;j++)bands.add(x+j);
 const reject=k=>{fail[k]=(fail[k]||0)+1;};
 for(const x of seeds.keys())for(const d of [-1,1]){
   const label=x+":"+d;
   if(q.has(label))continue;
   if(wet.has(x)||h[x]!==seeds.get(x)+1){reject("founder support");continue;}
   const dest=h[x]+1, changes=new Map(),recv=[],cut=[],fill=[]; let reason=null;
   for(let j=1;j<=4;j++){const t=x+j*d;
     if(t<1||t>=n-1||wet.has(t)||seeds.has(t)||used.has(t)||!bare(a,n,h,t)){reason="source occupied, liquid, boundary or used";break;}
     if(dest<h[t]||dest-h[t]>2||!hasSoil(a,n,t,dest)){reason="source height or mineral";break;}
     recv.push(t);changes.set(t,dest);
     for(let z=h[t];z<dest;z++){if(cell(a,n,t,z)!==SOIL){reason="removal not soil";break;}cut.push([t,z]);}
     if(reason)break;
   }
   if(reason){reject(reason);continue;}if(!cut.length){reject("no relocations");continue;}
   const slope=(j,k)=>Math.abs((changes.get(j)??h[j])-(changes.get(k)??h[k]))<=Math.max(2,Math.abs(h[j]-h[k]));
   if(recv.some(t=>!slope(t,t-1)||!slope(t,t+1))){reject("new receiving grade");continue;}
   for(let j=1;j<=24&&fill.length<cut.length;j++){
     const t=x-j*d; if(t<=0||t>=n-1||seeds.has(t)||wet.has(t))break;
     if(j<8||bands.has(t)||used.has(t)||!bare(a,n,h,t))continue;
     changes.set(t,h[t]-1);
     if(!slope(t,t-1)||!slope(t,t+1)){changes.delete(t);continue;}
     fill.push([t,h[t]-1]);
   }
   if(fill.length!==cut.length){reject("insufficient legal deposits");continue;}
   const b=a.slice(),hh=h.slice();
   for(let j=0;j<cut.length;j++){
     const u=idx(n,...cut[j]),v=idx(n,...fill[j]);
     if(b[u]!==SOIL||b[v]!==EMPTY)throw Error("relocation precondition");
     const tmp=b.slice(u,u+4);b.copyWithin(u,v,v+4);b.set(tmp,v);
   }
   for(const [i,z] of changes)hh[i]=z;
   const next=qualified(b,n,hh,wet,seeds);
   if(!next.has(label)||[...q].some(v=>!next.has(v))){reject("new side absent or lost side");continue;}
   for(const i of changes.keys())used.add(i);
   a=b;h=hh;q=next;events.push({x,d,cut,deposit:fill});
 }
 return {cells:a,height:h,events,fail};
}
