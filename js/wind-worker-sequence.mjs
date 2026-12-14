// Worker command order is observable: reset and present are barriers.
// Only a completed packet may leave the worker; do not publish n+1 first.
export function windWorkerSequence({overlap,start,deliver,lose}){
  const waiting=[],reading=[];
  let failed=false;
  function fail(error){
    if(failed)return;
    failed=true;
    waiting.length=reading.length=0;
    lose(error);
  }
  function pump(){
    if(failed)return;
    try{
      while(reading[0]?.ready)deliver(reading.shift());
      while(waiting.length){
        const next=waiting[0],prev=reading[0];
        const both=!!prev;
        if(both && !(overlap && reading.length===1 && prev.safe && next.type==="step" &&
          next.generation===prev.data.generation && next.step===prev.data.step+1))return;
        if(both)prev.overwritten=true;
        const todo={data:waiting.shift(),safe:false,overwritten:false,overlapping:both,ready:false};
        const capture=start(todo);
        if(!capture)continue;
        reading.push(todo);
        capture.then(()=>{
          if(failed)return;
          todo.ready=true;
          pump();
        },fail);
      }
    }catch(error){fail(error);}
  }
  return data=>{
    if(failed)return;
    waiting.push(data);
    if(waiting.length>64)fail(Error("Wind commands arrived faster than safe readback"));
    else pump();
  };
}
