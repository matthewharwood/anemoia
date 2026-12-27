// Relight the opaque scene, then gather the mist and sunbeams in front of it.
struct Air { eye: vec4f, forward: vec4f, right: vec4f, up: vec4f };
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var depth: texture_depth_2d;
@group(0) @binding(2) var smooth_sampler: sampler;
@group(0) @binding(3) var medium: texture_3d<f32>;
@group(0) @binding(4) var beams: texture_3d<f32>;
@group(0) @binding(5) var grade: texture_3d<f32>;
@group(0) @binding(6) var<uniform> air: Air;

fn square(x: f32) -> f32 { return x * x; }

// Caustics, pooled sunlight and tree shade where the view ray meets a surface.
fn relight(raw: vec3f, hit: vec3f) -> vec3f {
    let c = textureSampleLevel(grade, smooth_sampler, (raw / (1. + raw) * 32. + 0.5) / 33., 0.).rgb;
    let base = c / max(vec3f(0.015), 1. - c);
    // Project caustics in the direction of shafts across moss and leaves.
    let r = hit.x - 0.75 * hit.y;
    let k = hit.z + 0.5 * hit.y;
    let dapples = sin(4.2 * r + 1.6 * k + 0.32 * sin(3. * k)) + 0.5 * sin(8. * k - 5. * r) + 0.44 * sin(21. * r + 5. * k);
    let shaft = exp(-6. * square(r - 0.31 + 0.28 * (k + 3.)));
    let sun = (0.6 + 0.31 * dapples) * shaft + 0.35 * smoothstep(0.12, 1.75, dapples);
    let pool = smoothstep(0., 0.65, hit.y) * (1. - smoothstep(0., 4., abs(hit.y - 0.9)));
    let open = smoothstep(0.07, 0.62, hit.y);
    let clearing = exp(-0.29 * square(hit.x - 0.1) - 0.16 * square(hit.z + 4.));
    let gap = exp(-1.4 * square(hit.x - 0.02) - 0.48 * square(hit.z + 5.7));
    let shade = 1. - 0.795 * exp(-2.8 * square(hit.x - 1.52) - 1.7 * square(hit.z + 3.87));
    let penumbra = 1. - 0.64 * exp(-1.34 * square(hit.z + 1.01) - 1.8 * square(hit.x));
    let shadow = 1. - 0.7 * exp(-3.7 * square(hit.x - 1.09) - 2.5 * square(hit.z + 3.55)) * (1. - smoothstep(0.68, 1.04, hit.y));
    let tint = mix(vec3f(0.79, 0.88, 0.83), vec3f(1.03, 1.05, 0.89), smoothstep(0.75, 2.7, hit.y));
    let toe = mix(0.58, 1.14, smoothstep(0.065, 0.53, max(base.x, max(base.y, base.z))));
    return base * tint * penumbra * shade * shadow * toe * (1. + 1.18 * gap)
        * (0.415 + 0.58 * open + pool * (vec3f(0.22, 0.24, 0.22) + sun * vec3f(1.4, 1.1, 0.34) + clearing * vec3f(0.5, 0.61, 0.5)));
}

// Sunlit openings framed by the canopy, clipped against every foreground surface.
fn openings(dir: vec3f, dist: f32) -> vec3f {
    let reach = (air.eye.z + 13.8) / max(0.001, -dir.z);
    let p = air.eye.xy + dir.xy * reach;
    let fleck = sin(p.x * 4.9 + p.y * 3.1 + sin(p.y * 7.)) * sin(p.y * 7. - p.x + sin(p.x * 11.));
    let holes = 0.55 + 0.33 * fleck + 0.18 * sin(p.x * 21. + p.y * 18. + 3. * fleck);
    let sunlit = exp(-0.65 * square(p.x - 0.78 * p.y + 2.25) - 0.19 * square(p.y - 5.9));
    return vec3f(2.4, 1.86, 1.4) * sunlit * holes * smoothstep(reach - 2., reach, dist);
}

@fragment
fn fragment(@builtin(position) pixel: vec4f, @location(0) uv: vec2f) -> @location(0) vec4f {
    let at = vec2i(pixel.xy);
    let ray = air.forward.xyz + air.right.xyz * (uv.x * 2. - 1.) + air.up.xyz * (1. - uv.y * 2.);
    let dir = normalize(ray);
    let dist = min(32., air.forward.w / max(0.00001, textureLoad(depth, at, 0)) * length(ray));
    let sample_color = textureLoad(scene, at, 0);
    let raw = max(sample_color.rgb, vec3f(0.));
    // The wearer lives under the canopy. Do not apply the undergrowth's
    // chlorophyll correction to linen, skin, a living insect or cut glass.
    let visitor=air.up.w * (1. - smoothstep(0.4,0.65,sample_color.a));
    let surface = mix(relight(raw, air.eye.xyz + dir * dist),raw,0.738 * visitor);
    let beyond = air.up.w * smoothstep(0.22,0.96,air.forward.x)*smoothstep(0.2,1.35,air.eye.x);
    let outskirts = air.up.w * smoothstep(8.4,15.6,max(abs(air.eye.x),abs(air.eye.z)));

    // Half a metre resolves every beam. Distant rays spread 26 samples and let the noise dissolve.
    let steps = clamp(ceil(dist * 2.), 4., 26.);
    let stride = dist / steps;
    let noise = fract(52.982 * fract(dot(pixel.xy, vec2f(0.06711056, 0.00583715)) + air.eye.w * 0.13));
    let drift = 0.07 * sin(air.eye.w * 0.39);
    // Weight each source by the light that still reaches the eye, then color the sums once.
    var clear = 1.;
    var haze = vec3f(0.);
    var canopy = vec3f(0.);
    var sun = vec3f(0.);
    var low = 0.;
    var mist = 0.;
    for (var i = 0.; i < steps; i += 1.) {
        let d = stride * (i + noise);
        let p = air.eye.xyz + dir * d;
        let field = textureSampleLevel(medium, smooth_sampler, (p + vec3f(23. + drift, 2., 23.)) / vec3f(46., 16., 46.), 0.);
        let across = vec2f(p.x - 0.86 * p.y + 13., p.z + 0.55 * p.y + 14.5) / 16.;
        let beam = textureSampleLevel(beams, smooth_sampler, vec3f(across, 0.5), 0.).rgb;
        let fringe = outskirts * smoothstep(17.5,23.4,max(abs(p.x),abs(p.z)));
        let bank = fringe * exp(-0.405 * square(p.y-1.85));
        let density = 1. - 0.397*beyond*(1.-smoothstep(8.,12.,d)) + 2.61*fringe + 3.8*bank;
        let caught = clear * (1. - exp(-density * max(field.a, 0.805*fringe) * (0.004 + 0.198 * smoothstep(3., 11., d)) * stride));
        haze += caught * field.rgb;
        canopy += caught * smoothstep(1.4, 5.4, p.y) * field.rgb;
        sun += clear * beam * beam * (1.-fringe);
        low += (1.-beyond*0.986) * clear * exp(-2.2 * square(p.y - 0.69) - 0.32 * square(p.z + 7.));
        mist += (1.-beyond*0.78) * clear * exp(-1.55 * square(p.y - 0.85) - 0.7 * square(p.z + 5.5) - 1.5 * p.x * p.x);
        if (beyond>0.001) {
            let spine = p.z + 5.57 - 0.74 * (p.y-4.23) + 0.03*sin(p.z*7.+p.y*2.);
            let colors = 0.502 + 0.498*cos(vec3f(1.56,-0.53,-2.62)+spine*5.6);
            let window_light = exp(-0.46*square(p.x-7.25)-3.65*square(spine));
            sun += beyond*clear*(1.-fringe)*(0.118*window_light*colors*colors+
                vec3f(0.062,0.046,0.042)*exp(-0.6*square(p.x-6.2)-3.5*square(spine+1.75)));
        }
        clear -= caught;
    }
    let light = 2.7 * (haze * vec3f(1.04, 0.82, 1.08) + canopy * vec3f(0.86, 0.62, 0.65))
        + (1. - clear) * vec3f(0.11, 0.07, 0.41)
        + stride * (1.5 * sun + low * vec3f(0.152, 0.126, 0.25) + mist * vec3f(0.068, 0.053, 0.056));
    return vec4f(surface * clear + light + openings(dir, dist), 1.);
}
