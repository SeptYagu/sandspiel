const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict'),{EventEmitter}=require('node:events'),crypto=require('node:crypto'),path=require('node:path');
const d=__dirname,b=fs.readFileSync(path.join(d,'exact-locked-wasm-pack-plugin.js'));const webpack=fs.readFileSync(path.join(d,'source-repair/webpack.config.js'),'utf8');
const extra=/extraArgs: "([^"]+)"/.exec(webpack)[1];assert.equal(extra,'--target bundler -- --locked');
const calls=[],passthrough={
 child_process:{spawn(bin,args,opts){calls.push({bin,args:Array.from(args),cwd:opts.cwd});const q=new EventEmitter;q.stdout=new EventEmitter;q.stderr=new EventEmitter;queueMicrotask(()=>q.emit('close',0));return q}},
 path,'command-exists':{sync(){return true}},chalk:{bold:{red:x=>x,blue:x=>x}},watchpack:class{}
};
const context={module:{exports:{}},require(n){assert(Object.prototype.hasOwnProperty.call(passthrough,n));return passthrough[n]},console:{log(){}}};
vm.runInNewContext(b.toString('utf8'),context);
(async()=>{const P=context.module.exports;
 for(const debug of [false,true]){
  const p=new P({crateDirectory:'/exact-fixture/crate',extraArgs:extra});p.isDebug=debug;
  await p._compile();
 }
 assert.deepEqual(calls,[{bin:'wasm-pack',args:['--verbose','build','--target','bundler','--','--locked'],cwd:'/exact-fixture/crate'},{bin:'wasm-pack',args:['--verbose','build','--debug','--target','bundler','--','--locked'],cwd:'/exact-fixture/crate'}]);
 console.log(JSON.stringify({scope:'Original exact locked npm module code actually executed, child-process spawn captured only; no cargo build or validity claim beyond arguments. Real GitHub full validation remains pending.',pluginBytes:b.length,pluginSHA256:crypto.createHash('sha256').update(b).digest('hex'),extraArgs:extra,actualCapturedCalls:calls},null,2));
})().catch(e=>{console.error(e);process.exitCode=1});
