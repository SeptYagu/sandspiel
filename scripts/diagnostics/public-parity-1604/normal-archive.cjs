'use strict';
const fs=require('node:fs'), assert=require('node:assert/strict'),crypto=require('node:crypto');
const bytes=fs.readFileSync(process.argv[2]);
assert.equal(crypto.createHash('sha256').update(bytes).digest('hex'),'427c459ce48eed5063d35858b99366e505d39c06fcaeb324c8978922aedd3c5f');
const mod=new WebAssembly.Module(bytes), imports={};
for(const {module:m,name,kind} of WebAssembly.Module.imports(mod)){assert.equal(kind,'function');(imports[m]??={})[name]=()=>{throw Error('unexpected import '+name);};}
const w=new WebAssembly.Instance(mod,imports).exports;
function vec(name,u){let [p,n]=w['universe_'+name](u);let out=Array.from(new Uint32Array(w.memory.buffer,p,n));w.__wbindgen_free(p,4*n,4);return out;}
function restore(u,data){let p=w.__wbindgen_malloc(data.length*4,4);new Uint32Array(w.memory.buffer,p,data.length).set(data);return w.universe_restore_shared_bed_checkpoint(u,p,data.length);}
// A preregistered source-vs-archive test: exact-canonicalize and retain the first field difference.
const dir=process.env.PROOF; const names=['header','cells','temperatures','births','winds','burns','rng','weather','shared-bed','ecology','water-ledger','animal-births','animal-deaths'];
const src=(h,i)=>fs.readFileSync(dir+'/'+h+'-'+String(i).padStart(6,'0')+'.bin');
function parse(b){let cursor=0,ret=[];for(let i=0;i<names.length;i++){const n=b.readUInt32LE(cursor);cursor+=4;assert.ok(cursor+n<=b.length);ret.push(b.subarray(cursor,cursor+n));cursor+=n;}assert.equal(cursor,b.length);return ret;}
function words(a){const b=Buffer.alloc(a.length*4);a.forEach((v,i)=>b.writeUInt32LE(v>>>0,i*4));return b;}
function binary(name,u,n){const p=w['universe_'+name](u);return Buffer.from(new Uint8Array(w.memory.buffer,p,n));}
function snapshot(u,n){return [words([w.universe_width(u),w.universe_height(u),w.universe_simulation_ticks(u)]),...[
['cells',4],['temperatures',2],['birth_stamps',2],['winds',4],['burns',4]].map(([name,k])=>binary(name,u,n*k)),
...['simulation_random_state','weather_checkpoint','shared_bed_checkpoint','ecology_stats','ecology_water_ledger','animal_birth_observation','animal_death_observation'].map(name=>words(vec(name,u)))];}
const results=[];
for(const [habitat,width,height] of [['mixed',40,26],['forest',64,64]]){
 const pristine=parse(src(habitat,0)),u=w.universe_new(width,height);
 w.universe_seed_initial_simulation(u,1151);w.universe_restore_simulation_ticks(u,0);
 // Only the pristine world geometry/tissue values are copied; no references from later ticks are ever injected.
 for(const [i,name] of [[1,'cells'],[2,'temperatures'],[3,'birth_stamps']]){
  const p=w['universe_'+name](u);new Uint8Array(w.memory.buffer,p,pristine[i].length).set(pristine[i]);
 }
 let firstDifference=null,count=0,matches=0,digest=crypto.createHash('sha256'),sampledBank=0;
 for(let t=0;t<=76800;t+=1200){
  if(t)for(let k=0;k<1200;k++)w.universe_tick(u);
  const fields=snapshot(u,width*height),expect=parse(src(habitat,t));count++;
  if(t&&fields[8].length)sampledBank++;
  let diffs=[];
  for(let i=0;i<names.length;i++){
   const actual=fields[i],expected=expect[i];digest.update(words([actual.length]));digest.update(actual);
   if(!actual.equals(expected)){let offset=0;while(offset<Math.min(expected.length,actual.length)&&expected[offset]===actual[offset])offset++;
   diffs.push({field:names[i],wasmLength:actual.length,nativeLength:expected.length,offset,wasm:actual.subarray(offset,offset+12).toString('hex'),native:expected.subarray(offset,offset+12).toString('hex')});}
  }
  if(!diffs.length)matches++;else if(firstDifference===null)firstDifference={t,diffs};
 }
 w.__wbg_universe_free(u,0);
 results.push({habitat,count,matches,firstDifference,sampledBank,wasmCanonicalHistorySHA256:digest.digest('hex')});
}
fs.writeFileSync(dir+'/normal-world-parity.json',JSON.stringify(results,null,2));
console.log('NORMAL_ARCHIVE',JSON.stringify(results));
assert.ok(results.every(x=>x.matches===65),'actual official-binary divergence (data retained); not parity');

// Stage 3: verify all four native controls as well as the two normal archived WASM worlds.
require('node:child_process').execFileSync('python3',[require('node:path').join(__dirname,'first-meal','report.py')],{stdio:'inherit'});

// Follow-on at the end of the isolated parity workflow; ship no solver changes.
require('node:child_process').execFileSync('python3',[require('node:path').join(__dirname,'one-legal','run.py')],{stdio:'inherit'});
