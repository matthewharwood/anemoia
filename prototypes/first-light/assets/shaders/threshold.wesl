// A lantern spark opens in a field of fireflies. The middle of the passage is fully opaque.
import bevy_pbr::render::forward_io::VertexOutput;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> gate: vec4<f32>;
fn grain(point:vec2<f32>)->f32{
    let h=fract(point.xyx*vec3(0.1351,0.1021,0.131));
    let n=h+dot(h,h.yzx+vec3(23.11));
    return fract((n.x+n.y)*n.z);
}
fn mist(uv:vec2<f32>)->f32{
    let a=floor(uv);
    let t=smoothstep(vec2(0.),vec2(1.),fract(uv));
    return mix(mix(grain(a),grain(a+vec2(1.,0.)),t.x),mix(grain(a+vec2(0.,1.)),grain(a+vec2(1.,1.)),t.x),t.y);
}
@fragment
fn fragment(v: VertexOutput) -> @location(0) vec4<f32> {
    let uv=(v.uv-vec2(0.5))*vec2(gate.y,1.0);
    let centre=length(uv)/length(vec2(0.5*gate.y,0.5));
    let noise=0.24*mist(uv*7.+vec2(0.,gate.z*0.8))+0.12*mist(uv*33.)+0.09*grain(floor(uv*172.));
    let field=0.55*(1.0-centre)+noise;
    let depth=gate.x*1.18 - field - 0.06;
    let rim=1.0-smoothstep(0.0,0.077,abs(depth));
    let dark=mix(vec3(0.011,0.012,0.042),vec3(0.032,0.117,0.126),noise*1.85);
    let sprite=grain(floor(uv*47.0));
    let spark=select(0.0,1.-smoothstep(0.0,0.19,length(fract(uv*47.0)-0.5)),sprite>0.962);
    let gold=vec3(2.95,1.34,0.37);
    let core = length(uv);
    let lamp = exp(-core * 23.) * 0.72 + exp(-core * 91.);
    let tint=dark+gold*(spark*0.5+lamp*gate.x+rim*0.86);
    return vec4(tint,smoothstep(-0.057,0.04,depth));
}
