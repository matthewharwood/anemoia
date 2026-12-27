// Two thin curved interfaces. Use the scene's own light probe for the
// reflection. Refract the already integrated forest, keeping depth‑tested
// fingers and the wings within the real vessel.
uniform samplerCube sky;
uniform sampler2D forest;
uniform vec2 pixel;
varying vec3 hit,normalW,local;
varying float depth;
float sat(float x){return clamp(x,0.,1.);}
void main(){
  vec2 uv=gl_FragCoord.xy*pixel;
  vec4 under=texture2D(forest,uv);
  if(under.a<depth-.00036)discard;
  vec3 n=normalize(normalW),e=normalize(cameraPosition-hit);
  float facing=sat(dot(n,e));
  float f=.04+.96*pow(1.-facing,3.6);
  vec3 r=reflect(-e,n);
  vec3 a=min(vec3(2.15),textureCube(sky,r).rgb);
  vec3 c=min(vec3(2.1),textureCube(sky,refract(-e,n,.665)).rgb);
  float highlight=pow(sat(dot(r,normalize(vec3(.35,.71,-.32)))),85.);
  float glint=pow(sat(dot(r,normalize(vec3(.85,.22,.65)))),253.);
  float strip=pow(sat(dot(normalize(r.xz),normalize(vec2(.78,.569)))),66.);
  float top=smoothstep(.066,.076,local.y);
  float bottom=1.-smoothstep(-.076,-.069,local.y);
  float bevel=top+bottom;
  float shine=smoothstep(.09,1.98,a.g+a.r*.27);
  vec3 sparkle=vec3(2.25,1.854,1.58)*(highlight+glint+strip*.15);
  float line=pow(1.-abs(facing),1.66);
  vec2 slope=mat3(viewMatrix)[0].xy*n.x+mat3(viewMatrix)[1].xy*n.y+mat3(viewMatrix)[2].xy*n.z;
  vec2 offset=slope*(.0013+.0047*line+.0027*bevel+abs(n.y)*.0016)*vec2(pixel.x/pixel.y,1.)/max(.15,depth);
  vec2 image=uv-offset;
  vec4 transmitted=texture2D(forest,image);
  // The surrounding trees sit beyond the focal plane. A small aperture
  // softens only those distant samples. Keep the insect and hand sharp.
  float defocus=smoothstep(.24,1.84,transmitted.a-depth);
  vec2 d=vec2(pixel.x/pixel.y,1.)*.00168*defocus;
  vec3 canopy=texture2D(forest,image+d).rgb+texture2D(forest,image-d).rgb+
    texture2D(forest,image+vec2(d.x,-d.y)).rgb+texture2D(forest,image+vec2(-d.x,d.y)).rgb;
  transmitted.rgb=mix(transmitted.rgb,canopy*.25,.79*defocus);
  vec3 through=mix(under.rgb,transmitted.rgb,smoothstep(0.,.031,transmitted.a-depth));
  // At grazing angles the far glass wall is seen through the near one.
  // Trace a thicker foot and a thin double return around the rolled lip.
  float inner=length(local.xz);
  float flank=1.-smoothstep(.22,.667,facing);
  float seam=smoothstep(.116,.274,facing)*(1.-smoothstep(.274,.356,facing));
  float foot=1.-smoothstep(-.0731,-.066,local.y);
  float lip=1.-smoothstep(.0002,.0009,abs(local.y-.07395));
  float fold=1.-smoothstep(.0001,.0011,abs(local.y+.0722));
  float ring=1.-smoothstep(.00015,.0012,abs(inner-.0351));
  float echo=smoothstep(.034,.040,local.y)*(1.-smoothstep(.042,.05,local.y));
  float caustic=.42*lip+.59*fold+.36*foot*ring;
  float tint=clamp(.042+.18*flank+.32*seam+.23*bevel+.19*foot+.087*echo,0.,.83);
  vec3 color=mix(through,vec3(.099,.057,.034),tint);
  // Slim broken highlights are reflections of the high canopy and its
  // gaps, evaluated in world space so they travel with the curved jar.
  float bark=dot(r.xz,vec2(.848,-.53));
  float grove=sin(34.*bark+r.y*1.7)+.27*sin(69.*bark-.93*r.y);
  float panes=smoothstep(.861,1.04,grove)*(.16+.84*smoothstep(-.36,.236,r.y));
  float needle=smoothstep(.991,1.,dot(normalize(r.xz+.0001),normalize(vec2(-.64,.81))));
  float door=pow(sat(dot(r,normalize(vec3(-.75,.29,-.55)))),152.);
  float star=pow(sat(dot(r,normalize(vec3(.257,.161,.93)))),716.);
  float overhang=.6+.4*smoothstep(-.39,.25,r.y);
  color*=1.-.088*(1.-smoothstep(-.55,.35,grove))*overhang;
  color+=mix(a,c,.12)*vec3(.117,.101,.094)*(.64+2.72*f);
  float rim=smoothstep(.068,.076,local.y)*(1.-smoothstep(.75,.995,abs(n.y)))+
    (1.-smoothstep(-.073,-.068,local.y))*(.26+.74*abs(n.y));
  float sand=smoothstep(-.076,-.075,local.y)*(1.-smoothstep(-.068,-.064,local.y));
  vec3 warmth=vec3(1.155,.829,.667);
  color+=warmth*(1.68*pow(1.-facing,5.6)+.127*line+.121*bevel+.041*shine+.22*rim+.036*sand+caustic)+sparkle*.76;
  color+=vec3(.76,.61,.47)*(panes*(.055+.26*flank)+needle*.311*overhang+door*.49+star*.63);
  color+=vec3(.61,.42,.335)*smoothstep(.944,.995,abs(n.y))*(.076+.437*ring);
  color+=vec3(.93,.79,.51)*smoothstep(.061,.065,local.y)*(1.-smoothstep(.065,.0657,local.y))*.279;
  color+=vec3(.47,.655,.737)*.322*pow(sat(dot(r,normalize(vec3(-.54,.31,-.39)))),64.);
  color+=vec3(.84,.961,1.)*pow(sat(dot(normalize(r.xz),vec2(-.81,.5864))),142.)*.19;
  // The turned foot catches an inverted reflection of the amber collar.
  // The inner bevel gives a narrow dark line next to the returning light.
  float heel=exp(-pow(abs(local.y+.07455)*744.,2.));
  float cord=exp(-pow(abs(local.y+.0701)*1260.,2.));
  float collar=exp(-pow(abs(local.y-.0711)*1054.,2.));
  float sun=pow(sat(dot(r,normalize(vec3(.73,.58,-.389)))),90.);
  float halo=pow(sat(dot(r,normalize(vec3(.73,.58,-.389)))),427.);
  float scratch=sin(5174.*local.x+31.*sin(1053.*local.y))*cos(4217.*local.y+29.*cos(1204.*local.x));
  float highlightBand=.85+sin(71.*r.x+38.*r.z)*.138;
  color*=1.-.48*heel-.25*collar-.32*seam;
  color+=vec3(.92,.688,.432)*(.066+.934*sat(1.-abs(n.y)))*
    (cord*.66+1.12*sun+halo*6.86+needle*.11)*highlightBand;
  color+=vec3(1.,.76,.63)*smoothstep(.991,1.,scratch)*(.048+panes*.25);
  gl_FragColor=vec4(color,depth);
}
