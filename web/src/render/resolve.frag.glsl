// Temporal antialiasing with neighbourhood clipping and reprojection.
uniform sampler2D present,history;
uniform mat4 previousVP;
uniform mat3 rays;
uniform vec3 eye;
uniform vec2 texel;
uniform float carry;
varying vec2 vUV;
void main(){
 vec4 cur=texture2D(present,vUV);
 vec3 ray=rays*vec3(vUV*2.-1.,1.);
 vec4 prev=previousVP*vec4(eye+ray*cur.a,1.);
 vec2 uv=prev.xy/max(.001,prev.w)*.5+.5;
 vec4 hist=texture2D(history,uv);
 vec3 lo=cur.rgb,hi=lo;
 for(int i=0;i<4;i++){
   vec2 tap=i==0?vec2(1.,0.):i==1?vec2(0.,1.):i==2?vec2(-1.,0.):vec2(0.,-1.);
   vec3 p=texture2D(present,vUV+texel*tap).rgb;
   lo=min(lo,p);hi=max(hi,p);
 }
 vec3 radius=(hi-lo)*.09+.014;
 float k=carry*(1.-smoothstep(.012,.13,abs(hist.w-prev.w)/max(.15,prev.w)));
 if(max(abs(uv.x-.5),abs(uv.y-.5))>.5)k=0.;
 gl_FragColor=vec4(mix(cur.rgb,clamp(hist.rgb,lo-radius,hi+radius),k),cur.a);
}
