import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var moss: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var moss_s: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var wood: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var wood_s: sampler;

@fragment
fn fragment(v: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var p = pbr_input_from_standard_material(v, front);
    // The sculpt exports local cavity, colonization and spring growth in COLOR_0.
    let bark = textureSample(wood, wood_s, v.uv).rgb;
    let growth_noise = textureSample(moss, moss_s, v.uv * 0.4).g;
    let velvet = textureSample(moss, moss_s, v.uv * vec2(1.7,2.3)).rgb;
    let cover = smoothstep(0.34,0.64,v.color.g + 0.38 * (growth_noise - 0.24) + 0.14 * velvet.g);
    let base = mix(bark * vec3(0.99,1.39,0.94), velvet * vec3(1.1,1.38,0.70), cover);
    let relief = dot(base, vec3(0.25,0.65,0.1));
    let pos = v.world_position.xyz;
    let u = dpdx(pos);
    let w = dpdy(pos);
    let a = cross(w, p.N);
    let b = cross(p.N, u);
    let surface_area = dot(u, a);
    let grad = a * dpdx(relief) + b * dpdy(relief);
    p.N = normalize(p.N - 0.004 * sign(surface_area) * grad / max(abs(surface_area), 0.00000001));
    let ridge = 0.92 + 0.38 * clamp(v.world_normal.y, -1.0, 1.0);
    p.material.base_color = vec4(base * v.color.r * ridge * (0.84 + v.color.b * 0.42),1.);
    p.material.perceptual_roughness = mix(0.72,0.96,cover);
    var result: FragmentOutput;
    result.color = main_pass_post_lighting_processing(p, apply_pbr_lighting(p));
    return result;
}
