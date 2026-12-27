// Same actual whole-physics fixtures as the native test, using only existing
// public WASM exports and the exact built engine, not a JS physical emulator.
const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex'),path=process.argv[2],native=process.argv[3],arm=process.argv[4];
assert(['off','root','second'].includes(arm));const bin=fs.readFileSync(path),want=process.env.EXPECT_WASM_SHA;
assert(/^[0-9a-f]{64}$/.test(want||''));assert.equal(sha(bin),want);
const mod=new WebAssembly.Module(bin),imports={};for(const {module,name,kind}of WebAssembly.Module.imports(mod)){assert.equal(kind,'function');(imports[module]??={})[name]=()=>{throw Error(name)}}
const e=new WebAssembly.Instance(mod,imports).exports,n=9;
function vec(u,name,signed=false){const [p,l]=e['universe_'+name](u);try{return Array.from(new (signed?Int32Array:Uint32Array)(e.memory.buffer,p,l))}finally{e.__wbindgen_free(p,l*4,4)}}
const nativeRows=new Map();for(const line of fs.readFileSync(native,'utf8').split('\n'))if(line.includes('ACTUAL_PUBLIC_ROOT ')){const x=JSON.parse(line.split('ACTUAL_PUBLIC_ROOT ',2)[1]);const key=x.case+':'+x.seed;assert(!nativeRows.has(key));nativeRows.set(key,x);}
assert.equal(nativeRows.size,9*16);
function snap(u,i,j){
 const grid=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);
 const read=k=>Array.from(grid.slice(4*k,4*k+4));
 const cellHash=sha(Buffer.from(grid)),birthHash=sha(Buffer.from(new Uint8Array(e.memory.buffer,e.universe_birth_stamps(u),2*n*n)));
 const tempHash=sha(Buffer.from(new Uint8Array(e.memory.buffer,e.universe_temperatures(u),2*n*n)));
 const windHash=sha(Buffer.from(new Uint8Array(e.memory.buffer,e.universe_winds(u),4*n*n)));
 const burnHash=sha(Buffer.from(new Uint8Array(e.memory.buffer,e.universe_burns(u),4*n*n)));
 return {tick:e.universe_simulation_ticks(u),root:read(i),donor:read(j),cellsSha:cellHash,birthSha:birthHash,temperatureSha:tempHash,windSha:windHash,burnSha:burnHash,
 stats:vec(u,'ecology_stats'),rng:vec(u,'simulation_random_state'),weather:vec(u,'weather_checkpoint',true),water:vec(u,'ecology_water_ledger'),minerals:vec(u,'ecology_mineral_ledger'),
 seed:vec(u,'grass_seed_birth_observation'),germ:vec(u,'grass_germination_observation'),animalBirth:vec(u,'animal_birth_observation'),animalDeath:vec(u,'animal_death_observation'),shared:vec(u,'shared_bed_checkpoint'),arrivals:vec(u,'natural_colony_arrivals')};
}
for(let c=0;c<9;c++)for(let seed=1;seed<=16;seed++){
 const u=e.universe_new(n,n),i=4*n+4,j=c===2||c===8?5*n+4:c===7?i-1:i+1;
 try {
  const grid=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);for(let k=0;k<n*n;k++)grid.set([1,0,0,0],4*k);
  new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).fill(20);
  const rn=c===1?0:c===3?2:1,rw=c===4?0:3;
  grid.set([11,95,16*rn+rw,0],4*i);
  if(j!==i+1)grid.set([22,0,0,0],4*(i+1));
  const dn=c===6?0:c===8?1:3,dw=c===5?0:2;
  grid.set([23,16*dn+dw,32,0],4*j);
  if(c===8)grid.set([19,30,1,0],4*(j-1));
  e.universe_seed_initial_simulation(u,seed);e.universe_restore_simulation_ticks(u,5376);e.universe_flush_undos(u);
  const stock=vec(u,'ecology_stats').slice(25,27),snaps=[snap(u,i,j)];let elapsed=0;
  for(const stop of [8,16,32]){while(elapsed<stop){e.universe_tick(u);elapsed++}const s=snap(u,i,j);assert.deepEqual(s.stats.slice(25,27),stock);snaps.push(s);}
  const row={case:c,seed,rootSite:i,donorSite:j,stock,snaps};
  assert.deepEqual(row,nativeRows.get(c+':'+seed),'actual native vs WASM '+arm+' '+c+':'+seed);
  console.log(JSON.stringify(row));
 }finally{e.__wbg_universe_free(u,0)}
}
