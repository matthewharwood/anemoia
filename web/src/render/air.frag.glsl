precision highp sampler3D;
uniform sampler3D medium,beams,grade;
uniform sampler2D sceneColor,sceneDepth;
uniform mat3 rays;
uniform vec3 eye;
uniform float near,far,time,quality;
uniform vec2 texel;
varying vec2 vUV;
#include <native_relight>

float eyeZ(vec2 uv){
 float depth=texture2D(sceneDepth,uv).r;
 return near*far/(far-depth*(far-near));
}
// Short range screen-space occlusion preserves the crinkles of the original
// ground even in shade. Depth discontinuities do not blacken distant mist.
float contact(float depth,vec2 uv){
 float ao=0.;
 // Keep the occlusion radius tied to the sensor when the drawing
 // buffer changes size. The far samples subtend a smaller angle.
 vec2 offset=vec2(1.2,1.8)*clamp(1./(1280.*texel.y),.64,1.85)*mix(1.21,.62,smoothstep(.73,6.8,depth));
 for(int i=0;i<8;i++){
    vec2 sampleUv=uv+texel*offset;
    float diff=depth-eyeZ(sampleUv);
    ao+=smoothstep(.004,.085,diff)*(1.-smoothstep(.12,.45,diff));
    offset=mat2(-.877,.839,-.839,-.877)*offset;
 }
 return 1.-.063*ao;
}
void main(){
 vec3 ray=rays*vec3(vUV*2.-1.,1.);
 float depth=eyeZ(vUV);
 vec3 dir=normalize(ray);
 float dist=min(32.,depth*length(ray));
 vec4 sampleColor=texture2D(sceneColor,vUV);
 vec3 raw=max(sampleColor.rgb,vec3(0.));
 if(depth<10.) raw*=contact(depth,vUV);
 vec3 hit=eye+dir*dist;
 vec3 surface=relight(raw,hit);
 // The baked understorey relight assumes chlorophyll. Preserve the same
 // atmosphere and final display transform, but keep the visitor's
 // diffuse response under the key, rim and ambient lights.
 float visitor=1.-smoothstep(.4,.65,sampleColor.a);
 surface=mix(surface,raw,.738*visitor);
 // A view across the fork looks along the old mist band instead of across it.
 // Lift the second glade exactly as in the camera extension of Through the Grove.
 float beyond=smoothstep(.22,.96,rays[2].x)*smoothstep(.2,1.35,eye.x);
 float outskirts=smoothstep(8.4,15.6,max(abs(eye.x),abs(eye.z)));
 float steps=clamp(ceil(dist*(1.05+quality*.95)),4.,13.+quality*13.);
 float stride=dist/steps;
 float noise=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))+time*.13));
 float drift=.07*sin(time*.39);
 float clear=1.;
 vec3 haze=vec3(0.),canopy=vec3(0.),sun=vec3(0.);
 float low=0.,mist=0.;
 for(int i=0;i<26;i++){
    if(float(i)>=steps)break;
    float d=stride*(float(i)+noise);
    vec3 p=eye+dir*d;
    vec4 field=textureLod(medium,(p+vec3(23.+drift,2.,23.))/vec3(46.,16.,46.),0.);
    vec2 across=vec2(p.x-.86*p.y+13.,p.z+.55*p.y+14.5)/16.;
    vec3 beam=textureLod(beams,vec3(across,.5),0.).rgb;
    // The baked field stops at 23 m. Continue its last samples into
    // a thicker bank so the forest floor never ends in open sky.
    float fringe=outskirts*smoothstep(17.5,23.4,max(abs(p.x),abs(p.z)));
    float bankVapor=fringe*exp(-.405*square(p.y-1.85));
    float density=1.-.397*beyond*(1.-smoothstep(8.,12.,d))+2.61*fringe+3.8*bankVapor;
    field.a=max(field.a,.805*fringe);
    float caught=clear*(1.-exp(-density*field.a*(.004+.198*smoothstep(3.,11.,d))*stride));
    haze+=caught*field.rgb;
    canopy+=caught*smoothstep(1.4,5.4,p.y)*field.rgb;
    sun+=clear*beam*beam*(1.-fringe);
    low+=(1.-beyond*.986)*clear*exp(-2.2*square(p.y-.69)-.32*square(p.z+7.));
    mist+=(1.-beyond*.78)*clear*exp(-1.55*square(p.y-.85)-.7*square(p.z+5.5)-1.5*p.x*p.x);
    if(beyond>.001){
       float spine=p.z+5.57-.74*(p.y-4.23)+.03*sin(p.z*7.+p.y*2.);
       vec3 colors=.502+.498*cos(vec3(1.56,-.53,-2.62)+spine*5.6);
       float windowLight=exp(-.46*square(p.x-7.25)-3.65*square(spine));
       sun+=beyond*clear*(1.-fringe)*(.118*windowLight*colors*colors+vec3(.062,.046,.042)*exp(-.6*square(p.x-6.2)-3.5*square(spine+1.75)));
    }
    clear-=caught;
 }
 vec3 light=2.7*(haze*vec3(1.04,.82,1.08)+canopy*vec3(.86,.62,.65))
      +(1.-clear)*vec3(.11,.07,.41)+stride*(1.5*sun+low*vec3(.152,.126,.25)+mist*vec3(.068,.053,.056));
 vec3 sky=dir.z<-.001&&eye.z>-13.8?openings(dir,dist):vec3(0.);
 gl_FragColor=vec4(surface*clear+light+sky,depth);
}
