// Little-endian Uint16 birth stamps on the wire. IndexedDB keeps a typed
// array. Legacy saves omit the field; each existing organism then begins a
// new tracked cohort when the world is activated.
export function ageBytes(birth) {
  if (!(birth instanceof Uint16Array)) throw Error("Invalid birth checkpoint");
  const out=new Uint8Array(birth.length*2);
  for(let i=0;i<birth.length;i++) {
    out[i*2]=birth[i]&255;
    out[i*2+1]=birth[i]>>>8;
  }
  return out;
}
export function birthStamps(bytes, size) {
  if (!(bytes instanceof Uint8Array)||![300,450].includes(size)||bytes.length!==size*size*2)
    throw Error("Invalid birth checkpoint length");
  const out=new Uint16Array(size*size);
  for(let i=0;i<out.length;i++)out[i]=bytes[i*2]|bytes[i*2+1]<<8;
  return out;
}
