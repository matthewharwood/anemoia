precision highp sampler3D;
uniform sampler3D tony;
uniform sampler2D frame;
uniform vec2 texel;
uniform float intensity,focus,blur,quality,maxDepth,maxDiameter,bloomIntensity;
varying vec2 vUV;
vec3 gradeDisplay(vec3 display){
 #include <native_grade>
 return clamp(mix(display,adjusted+contrast,intensity),0.,1.);
}
void main(){
 vec4 s=textureLod(frame,vUV,0.);
 vec3 color=s.rgb;
 float radius=.454*min(maxDiameter,abs(1.-focus/min(maxDepth,s.a))*blur);
 if(radius>.62&&quality>.2){
    vec2 disc=vec2(.31,.11);
    vec3 total=vec3(0.);
    for(int i=0;i<10;i++){
       vec2 sampleAt=vUV+disc*sqrt(float(i)+.5)*texel*radius;
       vec4 sampleVal=textureLod(frame,sampleAt,max(0.,log2(radius*.555)));
       total+=sampleVal.rgb;
       disc=mat2(-.73737,.67549,-.67549,-.73737)*disc;
    }
    color=mix(color,total*.1,.956*smoothstep(.54,1.58,radius));
 }
 vec3 bloom=textureLod(frame,vUV,2.).rgb*.16+textureLod(frame,vUV,4.).rgb*.28+
            textureLod(frame,vUV,5.).rgb*.32+textureLod(frame,vUV,6.).rgb*.24;
 color=mix(color,bloom,bloomIntensity);
 vec3 stimulus=max(vec3(0.),color);
 vec3 linear=texture(tony,(stimulus/(1.+stimulus)*47.+.5)/48.).rgb;
 vec3 display=mix(1.055*pow(linear,vec3(1./2.4))-.055,12.92*linear,lessThan(linear,vec3(.0031308)));
 vec3 rgb=gradeDisplay(display);
 float grain=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))-.5;
 gl_FragColor=vec4(rgb+grain/255.,1.);
}
