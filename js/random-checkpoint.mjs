// Portable Random checkpoint, separate from an older snapshot's untrusted
// mark byte. Only snapshots with a complete validated checkpoint can resume it.
export function validateRandomCheckpoint(value) {
  const u32 = n => Number.isInteger(n) && n >= 0 && n <= 0xffffffff;
  if (!Array.isArray(value) || value.length!==3 ||
      !u32(value[0]) || !u32(value[1]) || !Number.isInteger(value[2]) ||
      value[2]<0 || value[2]>254 || value[2]%2!==0) {
    throw new Error("Invalid simulation random checkpoint");
  }
  return value.slice();
}
