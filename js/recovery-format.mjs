// Historic journals did not declare a format. Infer only those old formats;
// an explicit unknown version may use incompatible cell/clock registers.
export function recoveryFormat(declared,hasHeat,committedFormat){
  const format=declared===undefined ? (hasHeat?2:1) : declared;
  if(!Number.isInteger(format) || format<1 || format>5)
    throw Error("Unsupported recovery snapshot format");
  if((format>=2 || committedFormat>=2) && !hasHeat)
    throw Error("Recovery snapshot missing thermal state");
  return format;
}
