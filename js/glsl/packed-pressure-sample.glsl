uniform sampler2D uEvenPressure;
uniform sampler2D uOddPressure;
uniform ivec2 uPressureSize;
// Each 4x2 pair contains an even and odd RGBA 2x2 tile. The
// missing odd tile at a right edge is never sampled by a real cell.
float packedAt(ivec2 c){
    c=clamp(c,ivec2(0),uPressureSize-1);
    ivec2 pair=c/ivec2(4,2);
    vec4 q=(c.x&2)==0?texelFetch(uEvenPressure,pair,0):texelFetch(uOddPressure,pair,0);
    return q[(c.x&1)+2*(c.y&1)];
}
