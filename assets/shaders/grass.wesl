import bevy_pbr::render::{mesh_functions, view_transformations::position_world_to_clip};
@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, VertexOutput, decompress_vertex};
@else
import bevy_pbr::render::forward_io::{Vertex, VertexOutput, decompress_vertex};

struct GrassFrame {
    current: vec4<f32>,
    previous: vec4<f32>,
    map: vec4<f32>,
    soles: array<vec4<f32>,6>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var height_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var height_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<storage, read> groom: GrassFrame;

fn sweep(root: vec2<f32>, player: vec4<f32>) -> vec3<f32> {
    let wave = sin(dot(root, vec2(2.2,1.4)) - player.w * 1.23);
    let ripple = sin(dot(root, vec2(-4.1,5.2)) + player.w*2.15);
    let wind = vec3(wave * 0.012, -0.001, ripple * 0.0065);
    let delta = root - player.xz;
    let pressure = 1.0-smoothstep(0.06,0.49,length(delta));
    return wind + pressure * vec3(delta.x * 0.52, -0.122, delta.y * 0.52);
}

fn sole_offset(p:vec3<f32>,sole:vec4<f32>)->vec3<f32>{
    let ahead=vec2(sin(sole.w),-cos(sole.w));
    let d=p-sole.xyz;
    let q=d.xz-ahead*clamp(dot(ahead,d.xz),-0.033,0.164);
    return vec3(q.x,d.y,q.y);
}
fn underfoot(p:vec3<f32>,root:vec2<f32>,h:f32,t:f32)->vec3<f32>{
    var out=p;
    let delta=root-groom.soles[0].xz;
    if dot(delta,delta)<1.21{
        var pressed=0.;
        for(var i=0;i<2;i+=1){
            let d=sole_offset(vec3(root.x,h,root.y),groom.soles[i]);
            let cover=(1.-smoothstep(0.054,0.136,length(d.xz)))*(1.-smoothstep(0.018,0.123,-d.y));
            pressed=max(pressed,cover);
            out+=vec3(d.x,0.,d.z)*cover*0.47*t;
            let tip=sole_offset(out,groom.soles[i]);
            pressed=max(pressed,(1.-smoothstep(0.034,0.069,length(tip.xz)))*(1.-smoothstep(0.055,0.149,tip.y)));
        }
        out.y=mix(out.y,min(h+0.003*t,out.y),pressed);
    }
    if abs(root.x-groom.soles[2].x)<3.25 && abs(root.y-groom.soles[2].z)<3.12{
        for(var i=2;i<6;i+=1){
            let d=root-groom.soles[i].xz;
            let pressure=(1.-smoothstep(0.015,0.147,groom.soles[i].y-h))*(1.-smoothstep(0.06,0.198,length(d*vec2(0.82,1.24))));
            out+=vec3(d.x*0.71,-0.119,d.y*0.71)*t*t*pressure;
        }
    }
    return out;
}

@vertex
fn vertex(raw: Vertex) -> VertexOutput {
    let v = decompress_vertex(raw, raw.instance_index);
    let world = mesh_functions::get_world_from_local(raw.instance_index);
    let root = world[3].xz + v.position.xz;
    let address = ((root + groom.map.xy) * groom.map.z + vec2(0.5)) / groom.map.w;
    let field = textureSampleLevel(height_map,height_sampler,address,0.0);
    let slope = field.gb * 2.0 - vec2(1.0);
    let t = v.color.a;
    let flank = dot(slope,slope);
    let scale = field.a * (1.0 - 0.19 * smoothstep(0.40, 0.80, flank));
    let groomed = slope * 0.218 * t * (0.64 + 0.36*t);
    let offset = (v.uv + groomed) * scale;
    let elevation = field.r * 2.0 - 0.25;
    let drop = 0.234 * t * t * flank;
    let apex = elevation + (v.position.y-drop)*scale - (1.0-scale)*0.005;
    let rest = vec3(root.x + offset.x, apex, root.y + offset.y);
    let flex = t * t * scale;
    var out: VertexOutput;
    out.world_position = vec4(underfoot(rest + flex * sweep(root,groom.current),root,elevation,t), 1.0);
    out.position = position_world_to_clip(out.world_position.xyz);
    @if(PREPASS_PIPELINE && MOTION_VECTOR_PREPASS)
    out.previous_world_position = vec4(underfoot(rest + flex * sweep(root,groom.previous),root,elevation,t), 1.0);
    @if(!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS)
    out.world_normal = normalize(vec3(slope.x*0.75+v.uv.x*1.95,0.92,slope.y*0.75+v.uv.y*1.95));
    out.uv = v.uv;
    let sunlight = sin(4.93*root.x - root.y + 1.6*sin(root.x+root.y));
    let hue = vec3(1.0+sunlight*0.30, 1.0+sunlight*0.113, 1.0-sunlight*0.21);
    let crown = 1.0-0.37*flank + dot(slope,vec2(0.15,-0.28));
    let lift = 1.0 + 0.85 * (1.0-smoothstep(0.25,0.57,scale));
    var value = v.color.rgb * hue * (0.71+0.57*scale)*crown*lift;
    if (v.color.r>0.8) {
        // Tip dew scintillates as the viewer crosses each drop's highlight.
        let phase = 0.41*groom.current.w + dot(groom.current.xz,vec2(1.47,1.86));
        let glint = cos(dot(root,vec2(72.54,-57.84))+phase);
        value *= 0.43+3.8*smoothstep(0.73,1.0,glint);
    }
    out.color = vec4(value, 1.);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = raw.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(raw.instance_index,world[3]);
    return out;
}
