varying vec3 pWorld,nWorld;
varying vec2 coord;
uniform float clock;
uniform samplerCube trees;
void main(){
 vec3 n=normalize(nWorld),v=normalize(cameraPosition-pWorld);
 vec3 r=reflect(-v,n);
 float f=pow(clamp(1.-abs(dot(v,n)),0.,1.),2.13);
 float rose=.5+.5*sin(coord.x*6.2832*3.+.19*clock);
 float glint=pow(max(dot(r,normalize(vec3(.9,.7,.3))),0.),76.);
 float line=abs(sin(coord.y*3.14159*4.+.046*sin(37.*coord.x)));
 float edge=1.-smoothstep(.01,.13,line);
 vec3 canopy=textureCube(trees,r).rgb;
 vec3 refractColor=textureCube(trees,refract(-v,gl_FrontFacing?n:-n,.72)).rgb;
 float shine=smoothstep(.19,1.72,max(canopy.r,canopy.b));
 vec3 film=mix(vec3(.321,.049,.251),vec3(.516,.094,.511),rose)+.119*cos(vec3(2.,3.,4.)+13.*dot(v,n));
 vec3 bright=mix(canopy,refractColor,.17)*vec3(.882,.556,.775);
 float caustic=.5+.5*sin(6.27*coord.x*11.+15.*coord.y+.227*clock);
 float high=pow(caustic,9.)*smoothstep(.32,.52,f)+pow(shine,3.);
 vec3 col=film+bright*.365+vec3(1.84,.967,1.72)*(.608*f+.273*edge+glint+.169*shine)+high*vec3(1.77,.875,1.54);
 gl_FragColor=vec4(col, min(.838,.033+.287*f+.81*glint+.112*shine+.12*edge+.214*high));
}
