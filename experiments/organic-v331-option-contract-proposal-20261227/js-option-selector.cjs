// The ordinary original command (no fourth argument) retains the exact old
// default contract. An explicit research/opt-in mode selects only its already
// independently measured new cumulative physical end hashes. All resource,
// early prefix, brush, undo, fixture and 104 native parity checks below remain.
const organicMode=process.argv[4];
if(organicMode!==undefined){
  assert(["root","second"].includes(organicMode),"unknown explicit Organic replay contract");
  const measured=require("./organic-root-replay-pins.json");
  assert.equal(measured.schema,1);
  assert.equal(measured.sourceCandidateTree,"4b880c6688b60e2bc7978a9e19c02879269ebaaa");
  const selected=measured.arms[organicMode].cases;
  assert.equal(selected.length,cases.length);
  for(let i=0;i<cases.length;i++){
    const [x,y,d,t,oldEnd]=cases[i], p=selected[i];
    assert.deepEqual([p.width,p.height,p.day,p.steps],[x,y,d,t]);
    assert.equal(p.openPrefix,previous[x].prefix);
    assert.equal(p.openLedger,previous[x].ledger);
    assert.match(p.openEnd,/^[a-f0-9]{64}$/);
    assert.notEqual(p.openEnd,oldEnd);
    cases[i][4]=p.openEnd;
  }
}
