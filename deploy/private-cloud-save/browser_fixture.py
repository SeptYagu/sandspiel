"""Local-only browser integration test; do not put this file on the device."""
import json
from pathlib import Path
import tempfile
from service import Handler, make_server, digest

HERE=Path(__file__).resolve().parent
PAGE="""<!doctype html><meta charset="utf-8"><main></main><script type=module>
import {mountCloudPanel} from '/cloud-panel.mjs';
const records=new Map(), links=new Map();
const exports={};
if(location.search.includes("first")){
 const chars=n=>'A'.repeat(n);
 records.set('test-world',{
   id:'test-world', name:'测试湿地', localRevision:1,
   snapshot:{format:5, size:300, cells:chars(480000), heat:chars(240000),ticks:150,history:[]},
 });
}
const adapter={
 currentId:()=>records.keys().next().value,
 readLocal:async id=>records.get(id),
 getLink:async id=>links.get(id),
 setLink:async(id,r)=>links.set(id,r),
 pendingIds:async()=>[],
 importLocal:async (payload,{asCopy})=>{
   const record={...payload,id:asCopy?payload.id+'-copy':payload.id,localRevision:1};
   records.set(record.id,record);return record;
 },
 openLocal:async id=>{document.body.dataset.loaded=records.get(id)?.snapshot.ticks||''},
};
mountCloudPanel(document.querySelector('main'),adapter);
</script>""".encode()
normal=Handler.do_GET
def browser_get(self):
    path=self.path.split('?')[0]
    if path not in ("/","/cloud-panel.mjs","/cloud-sync.mjs"):
        return normal(self)
    if path=="/":
        raw=PAGE;mime="text/html; charset=utf-8"
    else:
        raw=(HERE/path[1:]).read_bytes();mime="application/javascript; charset=utf-8"
    self.send_response(200);self.send_header("Content-Type",mime)
    self.send_header("Content-Length",str(len(raw)));self.end_headers();self.wfile.write(raw)

if __name__=='__main__':
    Handler.do_GET=browser_get
    with tempfile.TemporaryDirectory() as target:
        d=Path(target)
        salt=b"isolated browser test"
        (d/"password.json").write_text(json.dumps({"salt":salt.hex(),"digest":digest("demo login for isolated test",salt).hex()}))
        with make_server(d,"http://localhost:18792",18792) as server:
            print("Fixture ready",flush=True)
            server.serve_forever()
