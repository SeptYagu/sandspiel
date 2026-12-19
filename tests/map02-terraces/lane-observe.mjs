// Read-only classification of the existing opt-in release rule.
import assert from "node:assert/strict";
const species={0:"air",1:"wall",3:"water",9:"ice",11:"plant",13:"stone",19:"seed",20:"steam",21:"cloud",22:"soil",23:"organic"};
function kind(v){return species[v]??"other-"+v;}
export function lane(n,raw,temp,x,y){
  if(x<0||x>=n)return {reason:"outside-grid",qualifies:false,part:null};
  const p=x*n+y,entry=raw[p*4],cells=[];
  for(let dy=0;dy<=14&&y+dy<n;dy++){
    const k=p+dy;
    cells.push({dy,material:kind(raw[4*k]),kind:raw[4*k],ra:raw[4*k+1],rb:raw[4*k+2],
      clock:raw[4*k+3],temp:temp[k],landingAir:dy>0?temp[k-1]:null});
    if(raw[4*k]!==0)break;
  }
  const first=cells.find(z=>z.kind!==0),d=first?.dy??null;
  const chemistry=first?.kind===22?{
    dry:first.rb===0,barren:first.ra===0,frozen:first.temp<=0,
    outsideSeedTemp:first.landingAir===null||first.landingAir<3||first.landingAir>42
  }:null;
  const fits=!!first&&d>=2&&d<=6&&first.kind===22&&Object.values(chemistry).every(v=>!v);
  const reason=fits?"qualifies":
    entry!==0?"occupied-release":(!first||d>6)?"no-floor-within-six":
    first.kind!==22?"first-material-is-not-soil":d<2?"too-shallow":
    chemistry?.dry||chemistry?.barren?"empty-soil-reserves":chemistry?.frozen||chemistry?.outsideSeedTemp?"soil-or-air-temperature":"unresolved";
  return {reason,qualifies:fits,entry:kind(entry),first,chemistry};
}
export function parked(words,n){
  assert.equal(words.length%3,0);const rows=[];let before=-1;
  for(let i=0;i<words.length;i+=3){
    const p=words[i],lo=words[i+1],hi=words[i+2],species=lo&255,age=hi>>>16;
    assert.ok(p>before&&p<n*n&&p%n>0&&p%n<n-1);before=p;
    assert.ok((species===19&&age>0)||(species===23&&age===0));
    rows.push({p,x:Math.floor(p/n),y:p%n,species,ra:(lo>>>8)&255,rb:(lo>>>16)&255,clock:lo>>>24,
      temp:(hi<<16)>>16,age});
  }
  return rows;
}
if(process.argv.includes('--self-test')){
  const n=20,b=new Uint8Array(n*n*4),t=new Int16Array(n*n);t.fill(19);
  const p=7*n+5;
  assert.equal(lane(n,b,t,7,5).reason,"no-floor-within-six");
  b.set([22,3,2,0],4*(p+7));
  assert.equal(lane(n,b,t,7,5).reason,"no-floor-within-six");
  b.set([13,0,0,0],4*(p+3));
  assert.equal(lane(n,b,t,7,5).reason,"first-material-is-not-soil");
  b.set([22,3,0,0],4*(p+3));
  assert.equal(lane(n,b,t,7,5).reason,"empty-soil-reserves");
  b[4*(p+3)+2]=2;t[p+2]=2;
  assert.equal(lane(n,b,t,7,5).reason,"soil-or-air-temperature");
  t[p+2]=19;
  assert.equal(lane(n,b,t,7,5).reason,"qualifies");
  b[4*(p+1)]=22;
  assert.equal(lane(n,b,t,7,5).reason,"too-shallow");
  b[4*p]=11;
  assert.equal(lane(n,b,t,7,5).reason,"occupied-release");
  assert.deepEqual(parked([p,19|(30<<8)|(2<<16)|(7<<24),19|(9<<16)],n),
    [{p,x:7,y:5,species:19,ra:30,rb:2,clock:7,temp:19,age:9}]);
}
