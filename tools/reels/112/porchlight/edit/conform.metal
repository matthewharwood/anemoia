#include <metal_stdlib>
using namespace metal;
struct Timing{int shot;int frame;};
kernel void joinFilm(texture2d<float,access::sample> A [[texture(0)]],
                     texture2d<float,access::sample> B [[texture(1)]],
                     texture2d<float,access::sample> AF [[texture(2)]],
                     texture2d<float,access::sample> BF [[texture(3)]],
                     texture2d<float,access::write> out [[texture(4)]],
                     texture2d<float,access::sample> raw [[texture(5)]],
                     constant Timing& t [[buffer(0)]],uint2 xy [[thread_position_in_grid]]) {
    constexpr sampler loc(coord::normalized,address::clamp_to_edge,filter::linear);
    float2 size=float2(768,1344);
    float2 uv=(float2(xy)+.5f)/size;
    float f=float(t.frame);
    float3 c=raw.sample(loc,uv).rgb;
    if(t.shot==1) {
        // The fifth frame changes white balance and shadow density. Carry the
        // incoming low frequency colour into this exposure, then let it settle.
        float3 delta=AF.sample(loc,uv).rgb-BF.sample(loc,uv).rgb;
        float3 avg=float3(.033,.055,.079);
        float3 offset=clamp(mix(avg,delta,.93f),-.095f,.21f);
        float roll=1.-smoothstep(5.f,46.f,f);
        c+=mix(avg,offset,pow(roll,2.f))*roll;
    }
    if(t.shot==3){
        // A 16-frame optical refocus when the wings stop moving. Register on
        // the lens-facing brass lip, keeping it readable through the pull.
        float u=smoothstep(73.f,89.f,f);
        float wing=smoothstep(.63f,.81f,1.f-uv.y);
        float2 origin=float2(.418,.505);
        float2 adj=(uv-origin)*float2(.088,.066)+float2(-.002,-.003);
        float2 mov=mix(adj,float2(.039,-.023),wing);
        float2 pa=(uv-mov*u);float2 pb=uv+mov*(1.-u);
        float focus=4.f*u*(1.f-u);
        float amount=focus*(1.-.67*smoothstep(.41f,.56f,uv.y));
        float3 a=mix(A.sample(loc,pa).rgb,AF.sample(loc,pa).rgb,amount);
        float3 b=mix(B.sample(loc,pb).rgb,BF.sample(loc,pb).rgb,amount);
        c=mix(a,b,smoothstep(.12f,.88f,u));
    }
    if(t.shot==4){
        // The impact is the centre of the changing refraction. Keep the
        // wingbeat in real time and soften only the glass and the far trees.
        float2 d=(uv-float2(.485,.198))*float2(1,1.75);
        float r=length(d);
        float u=smoothstep(88.f,103.f,f);
        float2 shift=(uv-float2(.486,.50))*float2(.013,.025)+float2(.001,0);
        float2 pa=uv-shift*u,pb=uv+shift*(1.-u);
        float mixu=smoothstep(90.5f,96.f,f-1.3f*r);
        float k=4.*u*(1.-u);
        float3 a=mix(A.sample(loc,pa).rgb,AF.sample(loc,pa).rgb,.38f*k);
        float3 b=mix(B.sample(loc,pb).rgb,BF.sample(loc,pb).rgb,.38f*k);
        float3 both=mix(a,b,mixu);
        float wing=1.-smoothstep(.155f,.255f,length((uv-float2(.508,.473))*float2(1.,1.75)));
        c=mix(both,c,wing);
        float pulse=exp(-pow(abs(f-94.f)/2.6f,2.f));
        c+=float3(.102,.093,.11)*pulse*exp(-2.8*r);
    }
    out.write(float4(saturate(c),1),xy);
}
