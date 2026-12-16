#version 300 es
precision highp float;
precision highp int;
precision mediump sampler2D;
// The full-field opt-in worker retains the original algebra order and rounds
// both pressure and divergence to the same half type at the MRT write.
uniform sampler2D uVelocity,uBurns,uPreviousPressure;
uniform float value;
uniform int uCols;
layout(location=0) out highp vec4 evenPressure;
layout(location=1) out highp vec4 oddPressure;
layout(location=2) out highp vec4 evenDiv;
layout(location=3) out highp vec4 oddDiv;
float pressureAt(ivec2 p){
    float burn=texelFetch(uBurns,p,0).z;
    burn*=512.;
    burn*=burn;
    return value*(texelFetch(uPreviousPressure,p,0).r+burn);
}
float divergenceAt(ivec2 p){
    ivec2 last=textureSize(uVelocity,0)-1;
    vec2 q=texelFetch(uVelocity,p,0).xy;
    float L=p.x==0?-q.x:texelFetch(uVelocity,p-ivec2(1,0),0).x;
    float R=p.x==last.x?-q.x:texelFetch(uVelocity,p+ivec2(1,0),0).x;
    float T=p.y==last.y?-q.y:texelFetch(uVelocity,p+ivec2(0,1),0).y;
    float B=p.y==0?-q.y:texelFetch(uVelocity,p-ivec2(0,1),0).y;
    return .5*(R-L+T-B);
}
vec4 pTile(ivec2 p){
    return vec4(pressureAt(p),pressureAt(p+ivec2(1,0)),pressureAt(p+ivec2(0,1)),pressureAt(p+1));
}
vec4 dTile(ivec2 p){
    return vec4(divergenceAt(p),divergenceAt(p+ivec2(1,0)),divergenceAt(p+ivec2(0,1)),divergenceAt(p+1));
}
void main(){
    ivec2 p=ivec2(gl_FragCoord.xy)*ivec2(4,2);
    ivec2 other=p+ivec2(p.x+2<uCols*2?2:0,0);
    evenPressure=pTile(p);
    oddPressure=pTile(other);
    evenDiv=dTile(p);
    oddDiv=dTile(other);
}
