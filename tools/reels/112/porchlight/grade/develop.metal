// Display-space video pass. Port of the supplied dreamcore_grade.wgsl.
// Modes 1,2 follow the literal HSL select for the two reference proofs.
// The release pass uses conventional HSL q and specified strength.
#include <metal_stdlib>
using namespace metal;
struct Setting {float hue,grade,green,aura; uint mode,index;};
inline float Y(float3 c){return dot(c,float3(.2126,.7152,.0722));}
inline float3 toHsl(float3 c) {
    float x=max(c.r,max(c.g,c.b)), n=min(c.r,min(c.g,c.b)), l=.5*(x+n), d=x-n;
    if(d<1.e-5)return float3(0,0,l);
    float s=l<.5?d/(x+n):d/(2.-x-n);
    float h=(x==c.r)?60.*fmod((c.g-c.b)/d,6.f):((x==c.g)?60.*((c.b-c.r)/d+2.):60.*((c.r-c.g)/d+4.));
    return float3(h<0?h+360:h,s,l);
}
inline float part(float p,float q,float t){
    t=fract(t); if(t<1./6.)return p+(q-p)*6.*t;
    if(t<.5)return q; if(t<2./3.)return p+(q-p)*(2./3.-t)*6.;return p;
}
inline float3 rgb(float3 hsl,bool literal){
    float h=fract(hsl.x/360.),s=saturate(hsl.y),l=saturate(hsl.z);
    if(s<1.e-5)return float3(l);
    float q=((l<.5)!=literal)?l*(1.+s):l+s-l*s;
    float p=2.*l-q;
    return float3(part(p,q,h+1./3.),part(p,q,h),part(p,q,h-1./3.));
}
inline float curve(float x){
    if(x<=.02)return x*2.;
    if(x<=.16)return mix(.04f,.15f,smoothstep(.02f,.16f,x));
    if(x<=.46)return mix(.15f,.47f,smoothstep(.16f,.46f,x));
    if(x<=.79)return mix(.47f,.78f,smoothstep(.46f,.79f,x));
    if(x<=.99)return mix(.78f,.97f,smoothstep(.79f,.99f,x));
    return .97+3.*(x-.99);
}
inline float3 colorMix(float3 c,bool literal){
    const float4 a[8]={float4(0,0,-8,12),float4(30,-3,-8,16),float4(60,-12,5,21),float4(120,-18,20,28),float4(180,-12,-18,21),float4(240,-10,-25,32),float4(270,3,-12,16),float4(300,0,-10,12)};
    float3 h=toHsl(c),sum=0;float sw=0;
    for(int i=0;i<8;i++){
        float w=max(0.f,cos((h.x-a[i].x)*.01745329251994f));
        sum+=a[i].yzw*w;sw+=w;
    }
    sum*=smoothstep(.02f,.12f,h.y)/max(sw,1.e-4f);
    h.x+=sum.x;h.y*=1.+.01*sum.y;h.z+=.0025*sum.z;
    return rgb(h,literal);
}
inline float3 wheel(float3 c,float hue,float sat,float lum,float m){
    float3 tint=rgb(float3(hue,1,.5),false);
    return c+(tint-Y(c))*(sat*.005*m)+m*lum*.001;
}
inline float3 grade(float3 c,float3 bs,float3 bl,float2 uv,float hue,bool literal){
    c=mix(bl,c,.82f);c=mix(bs,c,.92f);
    c*=float3(.9475,1.057,1.0525);
    float l=Y(c);
    float dl=.25*(.35*(1.-l)*(1.-l)-.30*l*l)+.15*(.08*smoothstep(.75f,1.f,l)+.22*(1.-smoothstep(0.f,.25f,l)));
    c*=(l+dl)/max(l,1.e-4f);
    c=(c-.5)*.90+.5;
    c=float3(curve(c.r),curve(c.g),curve(c.b));
    float3 h=toHsl(c);h.x+=hue;
    c=rgb(h,literal);c=mix(float3(Y(c)),c,1.31f);
    c=colorMix(c,literal);
    float l2=Y(c);
    c=wheel(c,268,12,6,(1.-l2)*(1.-l2));
    c=wheel(c,65,6,4,1.-abs(2.*l2-1.));
    c=wheel(c,346,11,7,l2*l2);
    c=mix(c,float3(.784,.910,.973),.04f);
    c+=smoothstep(.45f,.85f,distance(uv,float2(.5)))*.03;
    return saturate(c);
}
kernel void develop(texture2d<float,access::read> original [[texture(0)]],
                    texture2d<float,access::read> fine [[texture(1)]],
                    texture2d<float,access::read> large [[texture(2)]],
                    texture2d<float,access::write> output [[texture(3)]],
                    constant Setting& p [[buffer(0)]],uint2 xy [[thread_position_in_grid]]){
    float2 uv=(float2(xy)+.5)/float2(original.get_width(),original.get_height());
    float3 c=original.read(xy).rgb,bs=fine.read(xy).rgb,bl=large.read(xy).rgb;
    float3 graded=grade(c,bs,bl,uv,p.hue,p.mode==1);
    float3 result=mix(c,graded,p.grade);
    if(p.mode==0){
        float3 h=toHsl(result);
        // Isolate olives and grass by source hue and chroma. Leave copper,
        // amber eyespots, brass and the pink neck ring outside the key.
        float3 src=toHsl(c);
        float weight=smoothstep(30.f,56.f,src.x)*(1.-smoothstep(115.f,166.f,src.x))*smoothstep(.08f,.30f,src.y)*smoothstep(.05f,.19f,src.z);
        h.x+=p.green*weight;h.y*=1.+.085*weight;
        result=rgb(h,false);
        // Preserve a rose cast in lilac daylight. Keep local edge definition.
        float light=smoothstep(.45f,.89f,Y(bl));
        result+=float3(.022,-.009,.014)*p.aura*light;
        result+=(c-bs)*.075;
    }
    output.write(float4(saturate(result),1),xy);
}
