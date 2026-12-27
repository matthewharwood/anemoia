// Residual display transform. Coefficients fitted by tools/grade.py.
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(2) var<uniform> intensity: f32;

@fragment
fn fragment(@builtin(position) pixel: vec4f, @location(0) uv: vec2f) -> @location(0) vec4f {
    let linear = clamp(textureLoad(image,vec2i(pixel.xy),0).rgb, vec3f(0.),vec3f(1.));
    let display = select(1.055*pow(linear,vec3f(1./2.4))-0.055,12.92*linear,linear<vec3f(0.0031308));
    let r = display.x;
    let g = display.y;
    let b = display.z;
    let correction =
        r * vec3f(-0.0874967,0.1629829,-0.0000517) +
        g * vec3f(-0.0689114,-0.0064621,0.0599136) +
        b * vec3f(0.2070219,0.2882251,-0.1934213) +
        r*g * vec3f(-0.1677802,-0.0925200,-0.0887410) +
        r*b * vec3f(-0.0419802,-0.0869470,0.0495696) +
        g*b * vec3f(0.1352139,-0.0070111,-0.0730301) +
        r*r * vec3f(-0.0907318,-0.1134062,0.0810834) +
        g*g * vec3f(-0.0117749,-0.1605501,0.0494858) +
        b*b * vec3f(0.0621259,-0.0517410,0.1180503) +
        (g-r)*(g-r)*(g-b) * vec3f(0.0433909,-0.0617383,0.1483161) +
        g*g*g * vec3f(0.0585994,-0.0915152,0.0080200);
    // Keep the spectrum in the mist. A fit to mixed canopy blocks alone would mute it.
    let green = smoothstep(0.0,0.18,display.y - display.x);
    let adjusted = display + mix(0.43,0.85,green) * clamp(correction,vec3f(-0.067),vec3f(0.067));
    let luminance = dot(adjusted,vec3f(0.2126,0.7152,0.0722));
    let contrast = (adjusted-0.63)*0.086 + (adjusted-luminance)*mix(0.13,0.055,green);
    let rgb = saturate(mix(display,adjusted+contrast,intensity));
    return vec4f(select(pow((rgb+0.055)/1.055,vec3f(2.4)),rgb/12.92,rgb<vec3f(0.04045)),1.);
}
