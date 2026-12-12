// Keep the CPU weather state separate from GPU fluid textures. Shape and
// units follow weather.rs's portable version 1 (16×16 coarse blocks).
const integer=(v,lo,hi)=>Number.isInteger(v)&&v>=lo&&v<=hi;
export function validateWeatherCheckpoint(value,size) {
  const n=Math.ceil(size/16)**2;
  if(![300,450].includes(size)||!Array.isArray(value)||value.length!==4+n*6||
     value[0]!==1||!integer(value[1],0,size*size*8)||!integer(value[2],0,value[1])||
     !integer(value[3],0,size*size))throw new Error("Invalid weather checkpoint");
  for(let i=4;i<value.length;i+=6) {
    if(!integer(value[i],0,100)||!integer(value[i+1],0,100)||
       !integer(value[i+2],-80,80)||!integer(value[i+3],-80,80)||
       !integer(value[i+4],0,256)||!integer(value[i+5],0,16))throw new Error("Invalid weather block");
  }
  return value.slice();
}
