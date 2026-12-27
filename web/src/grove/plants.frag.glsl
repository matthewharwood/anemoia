precision highp sampler3D;
uniform sampler3D bounce;
uniform sampler2D bark,moss,lamina,transmission,leaf;
uniform vec3 ambient;
uniform vec3 passengerA,passengerB;
uniform vec3 boots[4];
uniform vec4 soles[2];
// A capsule from the heel to the ball of the foot, in the direction
// each foot was planted. Turning the camera never turns a footprint.
vec3 soleOffset(vec3 p,vec4 foot){
 vec2 dir=vec2(sin(foot.w),-cos(foot.w));
 vec3 d=p-foot.xyz;
 d.xz-=clamp(dot(dir,d.xz),-.028,.143)*dir;
 return d;
}
uniform highp sampler2DShadow localShadow;
uniform mat4 localVP;
uniform float localShade;
uniform vec3 landing;
uniform vec3 track;
uniform float exposure;
uniform float openDoor;
uniform sampler2D shade;
uniform mat4 shadowVP;
uniform float shadeOn;
varying vec3 vP,vN;
varying vec2 vUV;
varying vec4 vTint;
varying float vFade;
const vec3 sunlight=vec3(.557086,.742781,-.371391);
vec3 indirect(vec3 p,vec3 n){
 vec3 a=clamp((p+vec3(20.,1.,20.))/vec3(40.,16.,40.),vec3(.0125,.03125,.0125),vec3(.9875,.96875,.9875));
 vec3 q=n*n;
 a.y*=.5;a.z/=3.;
 vec3 signOff=step(n,vec3(0.))*.5;
 return texture(bounce,a+vec3(0.,signOff.x,0.)).rgb*q.x+
 texture(bounce,a+vec3(0.,signOff.y,1./3.)).rgb*q.y+
 texture(bounce,a+vec3(0.,signOff.z,2./3.)).rgb*q.z;
}
float visibility(vec3 p,vec3 n){
 if(shadeOn<.5)return 1.;
 vec3 s=(shadowVP*vec4(p+n*.009,1.)).xyz*.5+.5;
 if(max(abs(s.x-.5),abs(s.y-.5))>.499||s.z>1.)return 1.;
 vec2 px=vec2(.72,-.72)/vec2(textureSize(shade,0));
 vec4 a=vec4(texture2D(shade,s.xy+px.xx).r,texture2D(shade,s.xy+px.xy).r,
             texture2D(shade,s.xy+px.yx).r,texture2D(shade,s.xy+px.yy).r);
 return dot(smoothstep(s.z-.00065,s.z-.00018,a),vec4(.25));
}
float footprint(vec3 position){
 vec3 d=vP-position;
 return exp(-dot(d.xz,d.xz)*7.-abs(d.y)*2.5);
}
float castShade(){
 vec3 q=(localVP*vec4(vP+vec3(0.,.022,0.),1.)).xyz;
 if(any(lessThan(q,vec3(.01)))||any(greaterThan(q,vec3(.99))))return 1.;
 vec2 taps=vec2(.00115,-.00138);
 float occluded=texture(localShadow,q+vec3(taps.xy,0.))+texture(localShadow,q+vec3(taps.yx,0.))
   +texture(localShadow,q+vec3(taps.xx,0.))+texture(localShadow,q+vec3(taps.yy,0.));
 float fade=1.-smoothstep(.41,.489,max(abs(q.x-.5),abs(q.y-.5)));
 return 1.-.46*(1.-occluded*.25)*fade;
}
void main(){
 #ifdef GRASS
 if(vFade<1.&&fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))>vFade)discard;
 #endif
 vec3 n=normalize(vN);
 vec3 tint=vTint.rgb;
 float transmissionFactor=0.;
 vec3 emit=vec3(0.);
 float spec=.03;
 float roughness=.9;
 #ifdef GLINT
 gl_FragColor=vec4(tint,1.);return;
 #endif
 #ifdef WOOD
 vec3 wood=texture2D(bark,vUV).rgb;
 float noise=texture2D(moss,vUV*.4).g;
 vec3 velvet=texture2D(moss,vUV*vec2(1.7,2.3)).rgb;
 float cover=smoothstep(.34,.64,tint.g+.38*(noise-.24)+.14*velvet.g);
 vec3 albedo=mix(wood*vec3(.99,1.39,.94),velvet*vec3(1.1,1.38,.7),cover);
 float relief=dot(albedo,vec3(.25,.65,.1));
 vec3 u=dFdx(vP),w=dFdy(vP),a=cross(w,n),b=cross(n,u);
 float area=dot(u,a);
 vec3 grad=a*dFdx(relief)+b*dFdy(relief);
 n=normalize(n-.004*sign(area)*grad/max(abs(area),1e-8));
 float ridge=.92+.38*clamp(vN.y,-1.,1.);
 tint=albedo*tint.r*ridge*(.84+tint.b*.42);
 roughness=mix(.72,.96,cover);
 #elif defined(GROUND)
 tint*=texture2D(moss,vUV).rgb;
 #elif defined(GRASS)
 emit=vec3(.001,.009,.002);
 roughness=.69;
 #elif defined(FERN)
 if(!gl_FrontFacing)n=-n;
 tint*=texture2D(lamina,vUV).rgb;
 transmissionFactor=.17;roughness=.41;spec=.085;
 emit=vec3(.004,.021,.005);
 #ifdef WET
 emit=vec3(.039,.123,.045)*texture2D(transmission,vUV).rgb;
 #endif
 #elif defined(CANOPY)
 if(!gl_FrontFacing)n=-n;
 transmissionFactor=.24;
 #elif defined(SORREL)
 tint*=texture2D(leaf,vUV).rgb;roughness=.48;
 #elif defined(DEW)
 roughness=.095;spec=.75;
 #endif
 float incidence=dot(n,sunlight);
 float sun=(max(0.,incidence)*(1.-transmissionFactor)+max(0.,-incidence)*transmissionFactor)*visibility(vP,n);
 vec3 gi=indirect(vP,n)*3072.;
 vec3 viewDir=normalize(cameraPosition-vP);
 float gloss=pow(max(dot(n,normalize(sunlight+viewDir)),0.),mix(128.,5.,roughness));
 // Bevy EnvBRDFApprox(diffuse, F_AB(1, NoV)) has a constant diffuse factor.
 vec3 reflected=(.4524*ambient+gi+sun*vec3(3246.,2890.,2368.))*exposure;
 #if defined(GROUND)
 reflected*=mix(.37,.74,smoothstep(.05,.68,tint.y))*vec3(.878,1.087,.818);
 #elif defined(GRASS)
 // Reduce the diffuse pedestal at the base, hold the bright tips.
 reflected*=mix(.318,.821,smoothstep(.065,.672,tint.y))*vec3(.984,1.065,.993);
 #elif defined(SORREL)
 reflected*=vec3(1.19,.951,1.148);
 emit+=vec3(.016,.001,.008);
 #elif defined(HERO)
 reflected*=vec3(1.108,.981,1.212);
 emit+=vec3(.021,.002,.012);
 #elif defined(CROWN)
 reflected*=vec3(.922,.835,1.161);
 #elif defined(FERN)
 reflected*=vec3(.893,.773,.957);
 #elif defined(WOOD)
 reflected*=vec3(.921,.819,.876);
 #endif
 vec3 col=tint*reflected+spec*(.06+sun*gloss/(.02+roughness))+emit;
 #if defined(GROUND) || defined(GRASS) || defined(SORREL) || defined(FERN)
 vec2 off=vP.xz-landing.xz;
 float contact=1.-.82*exp(-.028*pow(dot(off,off),2.));
 // A broad occlusion penumbra from the underside of the mantle.
 vec2 base=off*vec2(.359,.286);
 contact*=.26+.74*smoothstep(.905,1.226,dot(base,base));
 if(dot(off,off)<116.){
   if(localShade>.5)contact*=castShade();
   float under=0.;
   for(int i=0;i<4;i++){
      vec3 b=vP-boots[i];
      under=max(under,exp(-51.*b.x*b.x-113.*b.z*b.z-14.*abs(b.y)));
   }
   contact*=1.-.82*under;
 }
 if(distance(vP.xz,cameraPosition.xz)<1.04){
   float pressed=0.;
   for(int i=0;i<2;i++){
     vec3 d=soleOffset(vP,soles[i]);
     float q=dot(d.xz,d.xz);
     pressed=max(pressed,(.66*exp(-237.*q)+.34*exp(-59.*q))*exp(-abs(d.y)*13.));
   }
   contact*=1.-.83*pressed;
 }
 col*=contact*(1.-.42*max(footprint(passengerA),footprint(passengerB)));
 vec3 door=vP-track;
 col+=openDoor*vec3(1.7,.59,.14)*exp(-dot(door,door)*.5)*(.16+tint);
 #endif
 gl_FragColor=vec4(col,1.);
}
