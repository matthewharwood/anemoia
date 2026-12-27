// Sample a copy of the current, still-linear cabin. The visitor can step to
// the side while the lens opens. Both the reflection and the view into the
// cabin are recomputed from the active camera on that frame.
uniform float time,extent,peel,sheen;
uniform sampler2D interior;
uniform samplerCube canopy;
uniform vec2 viewport;
uniform mat3 basis;
varying vec2 disc;
varying vec3 ray;
varying vec2 scaleUV;
void main(){
  vec2 uv=gl_FragCoord.xy/viewport;
  float r=length(disc);
  float a=atan(disc.y,disc.x);
  float wave=24.*r-10.2*time+sin(5.*a+.7*time)*.38*r;
  float echo=39.*length(disc+vec2(.21,.24))-time*14.;
  float tide=sin(wave)*(.023+.035*r)+.016*cos(echo);
  float edge=disc.y+1.12-2.3*peel+.051*sin(10.*disc.x+4.*time)+tide;
  if(edge<0.)discard;
  float rolling=exp(-25.*edge)*smoothstep(.007,.22,peel);
  vec2 ripple=disc*(.72+.41*r*r+tide*1.3)+.014*vec2(sin(echo),cos(echo));
  ripple.y-=rolling*.72;
  vec3 n=normalize(vec3(ripple,max(.056,1.-.79*r*r)));
  vec3 v=normalize(ray);
  vec3 reflected=reflect(-v,n);
  vec3 trees=textureCube(canopy,basis*reflected).rgb;
  vec2 slope=(mat3(viewMatrix)*(basis*vec3(ripple,0.))).xy;
  float meniscus=smoothstep(.875,1.,r);
  vec2 d=scaleUV*slope*(.034+(.218+tide)*sheen+.075*meniscus+.072*rolling);
  // The edges split the colours by a fraction of a bead of water.
  vec2 split=d*(.021+.037*r*r);
  vec3 through=vec3(texture2D(interior,uv-d+split).r,texture2D(interior,uv-d).g,texture2D(interior,uv-d-split).b);
  float fresnel=.052+.94*pow(1.-clamp(abs(dot(n,v)),0.,1.),2.6);
  vec3 horizon=mix(vec3(.242,.126,.235),vec3(.802,.57,.86),smoothstep(-.32,.74,reflected.y));
  vec3 reflection=.36*horizon+.76*trees*vec3(1.18,.84,1.26);
  vec3 col=mix(through*vec3(1.,.929,1.12),reflection,min(.984,fresnel+.076+.129*sheen));
  float key=max(dot(normalize(vec3(-.195,.685,.757)),reflected),0.);
  float pinch=max(dot(normalize(vec3(.626,-.472,.63)),reflected),0.);
  col+=vec3(1.56,1.24,1.57)*(pow(key,26.)*.72+pow(key,235.)*4.+pow(pinch,213.)*1.3);
  float thread=pow(.5+.5*cos(wave+.23*sin(echo)),11.);
  float bead=pow(.5+.5*cos(116.*r+2.4*cos(21.*a)-3.*time),10.);
  col+=vec3(1.,.61,.57)*(.105*thread*sheen+meniscus*(.31+.6*bead));
  col+=vec3(2.8,1.34,.685)*rolling*(.54+bead);
  gl_FragColor=vec4(col,smoothstep(.014,.15,extent)*smoothstep(0.,.022,edge));
}
