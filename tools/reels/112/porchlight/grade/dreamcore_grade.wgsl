// Dreamcore grade — Lightroom values from @alexandergrades reel,
// translated to display-space post-process math for Bevy.
// Run AFTER tonemapping, on sRGB display-referred color.
// blur_small / blur_large: blurred copies of the frame (texture / clarity).
// If no blur pass is available, pass the color itself and use Bevy Bloom.

const TEMP: f32 = -0.21;        // Temp -21
const TINT: f32 = -0.38;        // Tint -38
const HUE_SHIFT_DEG: f32 = -39.5; // Hue -39.5 -- A/B test, may be mask-local
const SATURATION: f32 = 1.31;   // Saturation +31
const CONTRAST: f32 = 0.90;     // Contrast -20

fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn rgb_to_hsl(c: vec3<f32>) -> vec3<f32> {
    let mx = max(c.r, max(c.g, c.b));
    let mn = min(c.r, min(c.g, c.b));
    let l = (mx + mn) * 0.5;
    let d = mx - mn;
    if (d < 1e-5) { return vec3<f32>(0.0, 0.0, l); }
    let s = select(d / (2.0 - mx - mn), d / (mx + mn), l < 0.5);
    var h: f32;
    if (mx == c.r)      { h = 60.0 * ((c.g - c.b) / d % 6.0); }
    else if (mx == c.g) { h = 60.0 * ((c.b - c.r) / d + 2.0); }
    else                { h = 60.0 * ((c.r - c.g) / d + 4.0); }
    if (h < 0.0) { h += 360.0; }
    return vec3<f32>(h, s, l);
}

fn hue_to_rgb(p: f32, q: f32, t_in: f32) -> f32 {
    var t = t_in;
    if (t < 0.0) { t += 1.0; }
    if (t > 1.0) { t -= 1.0; }
    if (t < 1.0 / 6.0) { return p + (q - p) * 6.0 * t; }
    if (t < 1.0 / 2.0) { return q; }
    if (t < 2.0 / 3.0) { return p + (q - p) * (2.0 / 3.0 - t) * 6.0; }
    return p;
}

fn hsl_to_rgb(hsl: vec3<f32>) -> vec3<f32> {
    let h = fract(hsl.x / 360.0);
    let s = clamp(hsl.y, 0.0, 1.0);
    let l = clamp(hsl.z, 0.0, 1.0);
    if (s < 1e-5) { return vec3<f32>(l); }
    let q = select(l * (1.0 + s), l + s - l * s, l < 0.5);
    let p = 2.0 * l - q;
    return vec3<f32>(
        hue_to_rgb(p, q, h + 1.0 / 3.0),
        hue_to_rgb(p, q, h),
        hue_to_rgb(p, q, h - 1.0 / 3.0),
    );
}

// Point curve through captured control points (estimated from graph).
fn point_curve(x: f32) -> f32 {
    let px = array<f32, 5>(0.02, 0.16, 0.46, 0.79, 0.99);
    let py = array<f32, 5>(0.04, 0.15, 0.47, 0.78, 0.97);
    if (x <= px[0]) { return py[0] * x / px[0]; }
    for (var i = 0; i < 4; i++) {
        if (x <= px[i + 1]) {
            let t = smoothstep(px[i], px[i + 1], x);
            return mix(py[i], py[i + 1], t);
        }
    }
    return mix(py[4], 1.0, (x - px[4]) / (1.0 - px[4]));
}

fn angular_weight(hue: f32, center: f32) -> f32 {
    var d = abs(hue - center) % 360.0;
    if (d > 180.0) { d = 360.0 - d; }
    // Cosine falloff, ~90 degree half-width so channels overlap like Lightroom.
    return max(0.0, cos(d * 3.14159265 / 180.0)) ;
}

fn color_mix(c: vec3<f32>) -> vec3<f32> {
    // centers:    R     O     Y     G    Aqua   B    Purple Magenta
    let centers = array<f32, 8>(0.0, 30.0, 60.0, 120.0, 180.0, 240.0, 270.0, 300.0);
    let d_hue   = array<f32, 8>(0.0, -3.0, -12.0, -18.0, -12.0, -10.0, 3.0, 0.0);
    let d_sat   = array<f32, 8>(-8.0, -8.0, 5.0, 20.0, -18.0, -25.0, -12.0, -10.0);
    let d_lum   = array<f32, 8>(12.0, 16.0, 21.0, 28.0, 21.0, 32.0, 16.0, 12.0);

    var hsl = rgb_to_hsl(c);
    var w_sum = 0.0;
    var hue_delta = 0.0;
    var sat_delta = 0.0;
    var lum_delta = 0.0;
    for (var i = 0; i < 8; i++) {
        let w = angular_weight(hsl.x, centers[i]);
        w_sum += w;
        hue_delta += w * d_hue[i];
        sat_delta += w * d_sat[i];
        lum_delta += w * d_lum[i];
    }
    if (w_sum > 1e-4) {
        hue_delta /= w_sum;
        sat_delta /= w_sum;
        lum_delta /= w_sum;
    }
    // Protect neutrals: HSL shifts should fade out on gray/white/black.
    let chroma_guard = smoothstep(0.02, 0.12, hsl.y);
    hsl.x += hue_delta * chroma_guard;
    hsl.y *= 1.0 + (sat_delta / 100.0) * chroma_guard;
    hsl.z += (lum_delta / 100.0) * 0.25 * chroma_guard;
    return hsl_to_rgb(hsl);
}

fn wheel_tint(c: vec3<f32>, hue_deg: f32, sat: f32, lum: f32, mask: f32) -> vec3<f32> {
    let tint = hsl_to_rgb(vec3<f32>(hue_deg, 1.0, 0.5));
    let strength = (sat / 100.0) * 0.5 * mask;
    var out = c + (tint - vec3<f32>(luminance(c))) * strength;
    out += vec3<f32>(mask * (lum / 100.0) * 0.10);
    return out;
}

fn dreamcore_grade(
    color_in: vec3<f32>,
    blur_small: vec3<f32>,
    blur_large: vec3<f32>,
    uv: vec2<f32>,
) -> vec3<f32> {
    var c = color_in;

    // Clarity -18 (large-radius local contrast down), Texture -8 (fine detail down)
    c = mix(blur_large, c, 0.82);
    c = mix(blur_small, c, 0.92);

    // White balance: Temp -21 (cooler), Tint -38 (greener)
    c *= vec3<f32>(1.0 + TEMP * 0.25, 1.0 - TINT * 0.15, 1.0 - TEMP * 0.25);

    // Tone: Highlights -30, Shadows +35, Whites +8, Blacks +22
    let l = luminance(c);
    let shadow_mask = (1.0 - l) * (1.0 - l);
    let highlight_mask = l * l;
    let white_mask = smoothstep(0.75, 1.0, l);
    let black_mask = 1.0 - smoothstep(0.0, 0.25, l);
    let dl = 0.25 * (0.35 * shadow_mask - 0.30 * highlight_mask)
           + 0.15 * (0.08 * white_mask + 0.22 * black_mask);
    c *= (l + dl) / max(l, 1e-4);

    // Contrast -20, then point curve (faded toe, lowered shoulder)
    c = (c - 0.5) * CONTRAST + 0.5;
    c = vec3<f32>(point_curve(c.r), point_curve(c.g), point_curve(c.b));

    // Global hue shift (A/B test) + Saturation +31
    var hsl = rgb_to_hsl(c);
    hsl.x += HUE_SHIFT_DEG;
    c = hsl_to_rgb(hsl);
    c = mix(vec3<f32>(luminance(c)), c, SATURATION);

    // HSL Color Mix (8 channels, luminance up everywhere = pastel)
    c = color_mix(c);

    // Color Grading wheels: violet shadows, yellow-green mids, pink highlights
    let l2 = luminance(c);
    c = wheel_tint(c, 268.0, 12.0, 6.0, (1.0 - l2) * (1.0 - l2));
    c = wheel_tint(c, 65.0, 6.0, 4.0, 1.0 - abs(2.0 * l2 - 1.0));
    c = wheel_tint(c, 346.0, 11.0, 7.0, l2 * l2);

    // Dehaze -8: add pale haze
    c = mix(c, vec3<f32>(0.784, 0.910, 0.973), 0.04); // #c8e8f8

    // Vignette +5: lighten edges (Lightroom positive = brighter corners)
    let d = distance(uv, vec2<f32>(0.5));
    c += vec3<f32>(smoothstep(0.45, 0.85, d) * 0.03);

    return clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
}
