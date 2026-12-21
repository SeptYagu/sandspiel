import assert from 'node:assert/strict';
import { makeCloudSync, CloudSaveError } from './cloud-sync.mjs';
const records = new Map(), links = new Map();
let bankedLocal=null,localReads=0,linkReads=0,remoteReads=0;
const local = {
  readLocal: async id => {
    localReads++;
    if(id===bankedLocal)throw new Error('this local world cannot be serialized for upload');
    return records.get(id) || null;
  },
  getLink: async id => { linkReads++;return links.get(id) || null; },
  setLink: async (id,v) => links.set(id,v),
  importLocal: async (d,{asCopy,expectedLocalRevision}) => {
    assert.equal(expectedLocalRevision,asCopy?null:records.get(d.id)?.localRevision??null);
    const r={...d,id:asCopy?d.id+'-copy':d.id,localRevision:1};
    records.set(r.id,r);
    return r;
  },
};
let net = true, remote = null, next = 0;
const api = {
  read: async () => {remoteReads++;return remote;},
  write: async (id,p) => {
    if (!net) throw new TypeError('offline simulation');
    if (p.expectedRevision !== next) throw new CloudSaveError(409,'version_conflict');
    remote={snapshot:p.snapshot,revision:++next};
    return {revision:next};
  },
};
const sync = makeCloudSync(api,local);
records.set('a',{id:'a',name:'世界一',localRevision:1,snapshot:{ticks:10}});
assert.equal((await sync.syncChanged('a')).status,'not_linked');
assert.equal((await sync.uploadExisting('a')).status,'saved');
assert.equal((await sync.syncChanged('a')).status,'unchanged');
records.get('a').localRevision=2;
records.get('a').snapshot={ticks:11};
net=false;
await assert.rejects(sync.syncChanged('a'));
assert.equal(links.get('a').localRevision,1);
net=true;
assert.equal((await sync.syncChanged('a')).status,'saved');
assert.equal(remote.snapshot.ticks,11);
records.get('a').localRevision=3;
records.get('a').snapshot={ticks:12};
remote={snapshot:{ticks:50},revision:++next};
assert.equal((await sync.syncChanged('a')).status,'conflict');
const meta={id:'a',name:'世界一',revision:next};
assert.equal((await sync.pull(meta)).status,'conflict');
assert.equal((await sync.pull(meta,{asCopy:true})).status,'copied');
assert.equal(records.get('a').snapshot.ticks,12);
assert.equal(records.get('a-copy').snapshot.ticks,50);
records.delete('a');links.delete('a');
assert.equal((await sync.pull(meta)).status,'restored');
assert.equal(records.get('a').snapshot.ticks,50);
assert.equal((await sync.syncChanged('a')).status,'unchanged');
console.log('opt-in upload, offline retry, two-version conflict copy and new-device restore: pass');


// The case deliberately has a real local revision/link and a codec refusal
// on its local serialization path; copy must use neither local reader.
bankedLocal='a';
const lastReads=remoteReads;
await assert.rejects(sync.pull(meta),/cannot be serialized/);
await assert.rejects(sync.uploadExisting('a'),/cannot be serialized/);
assert.equal(remoteReads,lastReads);
const beforeCopy={record:records.get('a'),link:links.get('a'),localReads,linkReads,remoteReads};
assert.equal((await sync.pull(meta,{asCopy:true})).status,'copied');
assert.equal(localReads,beforeCopy.localReads);
assert.equal(linkReads,beforeCopy.linkReads);
assert.equal(remoteReads,beforeCopy.remoteReads+1);
assert.equal(records.get('a'),beforeCopy.record);
assert.equal(links.get('a'),beforeCopy.link);
assert.equal(records.get('a-copy').snapshot.ticks,50);
assert.equal(links.has('a-copy'),false);
console.log('CLOUD_BANK_COPY_UNIT independent copy needs no source serialization or cloud linkage');
