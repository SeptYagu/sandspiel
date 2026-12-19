// Isolated new-world prototype. This module is deliberately not imported by the application.
const H = s => {
  let v=2166136261;
  for (const b of new TextEncoder().encode(s)) v=Math.imul(v^b,16777619);
  return v>>>0;
};
function stream(s){
  let q=H(s);
  return ()=>{let x=q=(q+0x6d2b79f5)>>>0;x=Math.imul(x^(x>>>15),x|1);x^=x+Math.imul(x^(x>>>7),x|61);return ((x^(x>>>14))>>>0)/4294967296;};
}
const shuffle=(xs,r)=>{for(let i=xs.length-1;i>0;--i){const j=Math.floor(r()*(i+1));[xs[i],xs[j]]=[xs[j],xs[i]];}return xs;};
export function makeBenches(n,seed,arm){
  if(![300,450].includes(n)||!['A','B','C'].includes(arm))throw RangeError('unsupported input');
  const g=stream(seed+'/skeleton'),s=stream(seed+'/resources');
  const range=(r,a,b)=>a+Math.floor(r()*(b-a+1)), frac=(a,b)=>Math.round(n*(a+(b-a)*g()));
  const level=frac(.55,.61),center=frac(.47,.53),half=frac(.063,.095),depth=frac(.02,.04),basin=[center-half,center+half];
  const stands=[[.17,.23],[.77,.83]].map(([a,b])=>({x:frac(a,b),y:level-frac(.019,.05),period:range(g,4,9),grade:range(g,-1,1),phase:range(g,0,2),thick:range(s,9,15),moist:range(s,4,7),fert:range(s,5,9)}));
  const hLocal=(p,r)=>p.y+p.grade*Math.floor((r+p.phase)/p.period);
  const p0=stands[0],p1=stands[1],controls=[
    [0,level-frac(.065,.11)],[p0.x-12,hLocal(p0,12)],[p0.x+12,hLocal(p0,12)],
    [basin[0],level],[center-Math.round(.24*half),level+depth],[center+Math.round(.24*half),level+depth],[basin[1],level],
    [p1.x-12,hLocal(p1,12)],[p1.x+12,hLocal(p1,12)],[n-1,level-frac(.07,.11)]
  ];
  const cells=new Uint8Array(n*n*4),heat=new Int16Array(n*n),heights=[];
  let seg=1;
  for(let x=0;x<n;x++){
    while(x>controls[seg][0])seg++;
    const [[a,b],[c,d]]=[controls[seg-1],controls[seg]];
    const p=stands.find(p=>Math.abs(x-p.x)<=12),r=p?Math.abs(x-p.x):null;
    const y0=p?hLocal(p,r):Math.round(b+(d-b)*(x-a)/(c-a));heights.push(y0);
    const wet=y0>level, thick=p?p.thick+Math.floor(r/5):range(s,7,16);
    const water=p?p.moist:wet?7:x>basin[0]-5&&x<basin[1]+5?5:range(s,1,4);
    const fert=p?p.fert:wet?6:range(s,2,6);
    const t=18+Math.floor((y0-level)/11);
    for(let y=0;y<n;y++){
      const j=x*n+y,i=j*4,dep=y-y0;heat[j]=t;
      if(y===n-1)cells[i]=1;
      else if(dep>=thick)cells[i]=13;
      else if(dep>=0){cells[i]=22;cells[i+1]=Math.max(1,fert-Number(dep>2));cells[i+2]=water;}
      else if(wet&&y>=level)cells[i]=3;
    }
  }
  // Geometry and hydrology are finished. Sow ordinary, identical seeds as the very last step.
  const suffix=seed.match(/^(.*)-(\d+)$/);
  if(!suffix)throw RangeError('registry seed');
  const number=Number(suffix[2]);
  for(const [i,p] of stands.entries()){
    const ord=shuffle([...Array(8).keys()],stream(seed+'/placement/reference/'+i));
    const side=((H(suffix[1]+'/pair/'+Math.floor((number-1)/2)+'/bank/'+i)&1)^((number-1)%2))?1:-1;
    const alternate=stream(seed+'/placement/alternate/'+i)()<.5?1:-1;
    const put=x=>{const off=4*(x*n+heights[x]-1);if(cells[off]!==0)throw Error('occupied founder');cells.set([19,30,0,0],off);};
    put(p.x);
    for(let k=0;k<8;k++){
      const sign=arm==='C'?-side:arm==='B'?((k%2?1:-1)*alternate):(ord[k]<4?1:-1);
      put(p.x+sign*(k+2));
    }
  }
  return {cells,heat}; // no planned sites, water ledger or heights supplied to the independent scanner
}
