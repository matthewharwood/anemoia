// Lantern Wood. Local to the First Light prototype, before the existing display pass.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ember: vec4<f32>;

fn noise_at(cell: vec3<f32>) -> f32 {
    let n = fract(cell * vec3(0.113, 0.139, 0.091));
    let r = n + dot(n, n.yzx + vec3(19.03));
    return fract((r.x + r.z) * r.y);
}

@fragment
fn fragment(v: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var p = pbr_input_from_standard_material(v, front);
    var colour = apply_pbr_lighting(p);
    if ember.z > 0.5 {
        colour = p.material.base_color;
    }
    let pos = v.world_position.xyz;
    let grain = noise_at(floor(pos * 17.0)) * 0.18 + noise_at(floor(pos * 6.5)) * 0.32;
    let coal = grain + clamp(pos.y * 0.2, 0.0, 0.5) - ember.y;
    if ember.y > 0.0 && coal < 0.0 { discard; }
    let rim = select(0.0, 1.0-smoothstep(0.0,0.14,coal), ember.y > 0.0);
    let fire = mix(vec3(4.3, 1.58, 0.33), vec3(0.79, 3.95, 2.6), ember.w);
    let lit = mix(colour.rgb,vec3(3.4,2.1,1.29),ember.x) + rim * fire;
    var result: FragmentOutput;
    result.color = main_pass_post_lighting_processing(p, vec4(lit,1.0));
    return result;
}
