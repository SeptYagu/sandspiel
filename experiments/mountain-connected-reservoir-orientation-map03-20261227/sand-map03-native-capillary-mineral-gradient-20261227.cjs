// New independent published-v330 physical controls: water transfer with an
// initial W gradient versus actual mineral transfer. Not an ecological field.
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto");
const file=process.env.SAND_V330_WASM||"sand-r390-r391-r392-evidence-20261227/public-v330/867aef13b9199a2a132b.module.wasm";
const bytes=fs.readFileSync(file);assert.equal(crypto.createHash("sha256").update(bytes).digest("hex"),"87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d");
const mod=new WebAssembly.Module(bytes),imports={};for(const {module,name,kind}of WebAssembly.Module.imports(mod)){assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error(name);};}
function fixture(orientation,sourceAtBottom,stock){
 const n=11,e=new WebAssembly.Instance(mod,imports).exports,u=e.universe_new(n,n),a=5*n+5,b=orientation==="vertical"?5*n+6:6*n+5,rich=sourceAtBottom?b:a,poor=sourceAtBottom?a:b,rows=[];
 try{
  const g=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);for(let i=0;i<n*n;i++)g.set([1,0,0,0],4*i);
  g.set([22,12,stock,0],4*rich);g.set([22,1,0,0],4*poor);
  e.universe_seed_initial_simulation(u,39194);e.universe_restore_simulation_ticks(u,0);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).fill(20);e.universe_flush_undos(u);
  let last=0;
  for(const t of [0,8,16,32,64,128,512,2048]){
   for(let k=last;k<t;k++)e.universe_tick(u);last=t;
   const grid=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);for(let i=0;i<n*n;i++)assert.equal(grid[4*i],i===a||i===b?22:1);
   const [p,l]=e.universe_ecology_stats(u);let census=Array.from(new Uint32Array(e.memory.buffer,p,l));e.__wbindgen_free(p,l*4,4);
   assert.deepEqual([census[25],census[26]],[stock,13]);
   rows.push([t,grid[4*rich+1],grid[4*poor+1],grid[4*rich+2],grid[4*poor+2],census[25],census[26]]);
  }return {orientation,richPosition:sourceAtBottom?"below":"above-or-left",stock,rows};
 }finally{e.__wbg_universe_free(u,0);}
}
for(const q of [["vertical",true,6],["vertical",false,6],["horizontal",false,6]])console.log(JSON.stringify(fixture(...q)));

