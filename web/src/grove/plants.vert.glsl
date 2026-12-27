// Geometry comes from Bevy. Keep the field sampling and bend profile in
// assets/shaders/grass.wesl, including the small prismatic drops on some tips.
uniform float time;
uniform sampler2D field;
uniform float brush;
uniform vec3 groom;
uniform vec3 boots[4];
uniform vec4 soles[2];
// A capsule from the heel to the ball of the foot, in the direction
// each foot was planted. Turning the camera never turns a footprint.
vec3 soleOffset(vec3 p,vec4 foot){
 vec2 dir=vec2(sin(foot.w),-cos(foot.w));
 vec3 d=p-foot.xyz;
 d.xz-=clamp(dot(dir,d.xz),-.033,.164)*dir;
 return d;
}
uniform float density;
varying vec3 vP,vN;
varying vec2 vUV;
varying vec4 vTint;
varying float vFade;
#ifdef GRASS
attribute vec3 tile;
vec3 press(vec2 root,vec3 player){
 vec2 delta=root-player.xz;
 float pressure=1.-smoothstep(.06,.49,length(delta));
 return pressure*vec3(delta.x*.52,-.122,delta.y*.52);
}
vec3 bootPress(vec3 root,vec3 boot){
 vec2 d=root.xz-boot.xz;
 // The long axis follows the aisle. Pressure follows the boot, not the pelvis.
 float loading=(1.-smoothstep(.015,.147,boot.y-root.y))*(1.-smoothstep(.06,.198,length(d*vec2(.82,1.24))));
 return loading*vec3(.71*d.x,-.173,.71*d.y);
}
#endif
void main(){
 vUV=uv;vTint=color;vFade=1.;
 #ifdef GRASS
 vec2 root=tile.xy+position.xz;
 vec4 grass=texture2D(field,((root+vec2(22.))*21.+vec2(.5))/925.);
 vec2 slope=grass.gb*2.-1.;
 float t=color.a;
 float flank=dot(slope,slope);
 float scale=grass.a*(1.-.19*smoothstep(.4,.8,flank));
 vec2 groomed=slope*.218*t*(.64+.36*t);
 vec2 offset=(uv*(color.r>.8?1.:density)+groomed)*scale;
 float elevation=grass.r*2.-.25;
 float drop=.234*t*t*flank;
 float apex=elevation+(position.y-drop)*scale-(1.-scale)*.005;
 vec3 rest=vec3(root.x+offset.x,apex,root.y+offset.y);
 float wave=sin(dot(root,vec2(2.2,1.4))-time*1.23);
 float ripple=sin(dot(root,vec2(-4.1,5.2))+time*2.15);
 vec3 wind=vec3(wave*.012,-.001,ripple*.0065);
 if(abs(root.x-boots[0].x)<3.25&&abs(root.y-boots[0].z)<3.12){
    vec3 soil=vec3(root.x,elevation,root.y);
    for(int i=0;i<4;i++)wind+=bootPress(soil,boots[i]);
 }
 vP=rest+t*t*scale*(wind+press(root,groom));
 if(dot(root-cameraPosition.xz,root-cameraPosition.xz)<1.21){
   float under=0.;
   for(int i=0;i<2;i++){
     vec3 d=soleOffset(vec3(root.x,elevation,root.y),soles[i]);
     float coverage=(1.-smoothstep(.054,.136,length(d.xz)))*(1.-smoothstep(.018,.123,-d.y));
     under=max(under,coverage);
     vP.xz+=coverage*d.xz*.47*t;
     vec3 tip=soleOffset(vP,soles[i]);
     under=max(under,(1.-smoothstep(.034,.069,length(tip.xz)))*(1.-smoothstep(.055,.149,tip.y)));
   }
   vP.y=mix(vP.y,min(elevation+.003*t,vP.y),under);
 }
 vN=normalize(vec3(slope.x*.75+uv.x*1.95,.92,slope.y*.75+uv.y*1.95));
 float sunlight=sin(4.93*root.x-root.y+1.6*sin(root.x+root.y));
 vec3 hue=vec3(1.+sunlight*.30,1.+sunlight*.113,1.-sunlight*.21);
 float crown=1.-.37*flank+dot(slope,vec2(.15,-.28));
 float lift=1.+.85*(1.-smoothstep(.25,.57,scale));
 vTint=vec4(color.rgb*hue*(.71+.57*scale)*crown*lift,1.);
 if(color.r>.8){
    float phase=.41*time+dot(groom.xz,vec2(1.47,1.86));
    float glint=cos(dot(root,vec2(72.54,-57.84))+phase);
    vTint.rgb*=.43+3.8*smoothstep(.73,1.,glint);
 }
 vFade=tile.z;
 #else
 mat4 model=modelMatrix;
 #ifdef USE_INSTANCING
 model=model*instanceMatrix;
 #endif
 vec3 pos=position,norm=normal;
 #ifdef HERO
 float flex=max(0.,-pos.x);
 pos.y-=.137*brush*flex*flex;
 vec3 bent=normalize(normal-vec3(.274*flex*normal.y,0.,0.));
 norm=mix(normal,bent,brush);
 #endif
 vP=(model*vec4(pos,1.)).xyz;
 vN=normalize(mat3(model)*norm);
 #if defined(CROWN) || (defined(FERN) && !defined(HERO))
 float phase=model[3].x*1.6-model[3].z;
 float a=(sin(1.53*time+phase)+.32*sin(3.17*time+phase*2.3))*.013;
 mat2 turn=mat2(cos(a),sin(a),-sin(a),cos(a));
 vP.xy=model[3].xy+turn*(vP.xy-model[3].xy);
 vN.xy=turn*vN.xy;
 vec2 delta=model[3].xz-cameraPosition.xz;
 float bend=1.-smoothstep(.09,.54,length(delta));
 vP.xz+=max(0.,pos.y)*.7*delta*bend;
 vP.y-=.108*bend*max(0.,pos.y);
 #elif defined(CANOPY) || defined(SORREL)
 float phase=model[3].x+model[3].z+time*.83;
 #ifdef CANOPY
 // Sway in branch space before yaw and non-uniform instance scaling.
 float a=.0026*sin(phase)+.0011*sin(phase*2.7);
 mat2 swing=mat2(cos(a),sin(a),-sin(a),cos(a));
 pos.xy=swing*pos.xy;norm.xy=swing*norm.xy;
 vP=(model*vec4(pos,1.)).xyz;
 vN=normalize(mat3(model)*norm);
 #else
 vec2 delta=vP.xz-cameraPosition.xz;
 vec2 wind=vec2(.024*sin(phase+pos.y*1.7),.012*sin(1.7*phase));
 float bend=1.-smoothstep(.08,.58,length(delta));
 vP.xz+=max(0.,pos.y)*(wind+.7*delta*bend);
 vP.y-=.145*bend*max(0.,pos.y);
 if(dot(delta,delta)<1.18){
   for(int i=0;i<2;i++){
     vec3 d=soleOffset(vP,soles[i]);
     float load=(1.-smoothstep(.069,.142,length(d.xz)))*(1.-smoothstep(.14,.32,abs(d.y)));
     vP.y-=load*max(0.,d.y+.043);
     vP.xz+=load*d.xz*.57;
   }
 }
 #endif
 #endif
 #endif
 gl_Position=projectionMatrix*viewMatrix*vec4(vP,1.);
}
