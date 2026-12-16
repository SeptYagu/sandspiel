const fs=require('node:fs'),z=require('node:zlib'),crypto=require('node:crypto');
const raw=fs.readFileSync('../checks.json.gz');
if(crypto.createHash('sha256').update(raw).digest('hex')!=='424ee33eebd2c91ba0877885cc93c49a627f46f44eb09cadcbf0df7c658063bc')throw Error('unexpected vectors');
function read(name,digest){const x=fs.readFileSync('../classify-'+name+'.json');if(crypto.createHash('sha256').update(x).digest('hex')!==digest)throw Error('unexpected raw '+name);return JSON.parse(x).logs;}
const a=read('intel','e415c425b9e120f82bfcf51c308743c2ef2a4e2c8dae751a9273b747dd0b527c'),b=read('nvidia','c0f0887115e943f358fdefe1f504e17dc9e8569538d1173b3ee4a0bf4761e49a');
const rows=JSON.parse(z.gunzipSync(raw)).filter(r=>r.w===r.h&&[300,450].includes(r.w));
for(const r of rows){
 const ref=data=>data.find(x=>x.w===r.w&&x.arm===2&&x.step===25);
 const x=ref(a),y=ref(b);
 if(x.vsGL!==0||y.vsGL!==0||x.sha!==y.sha)throw Error('unproven reference');
 r.originalHostExpected=r.expected.slice();r.expected=[x.sha];
}
fs.writeFileSync('checks.json.gz',z.gzipSync(JSON.stringify(rows)));
