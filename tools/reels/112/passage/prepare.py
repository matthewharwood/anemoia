"""Make a film-only capture build of the original game in an empty temp directory.
The source tree and original 15-second replay stay unchanged.
"""
from pathlib import Path
import shutil,sys
here=Path(__file__).resolve().parent
root=here.parents[3]
d=Path(sys.argv[1]).absolute()
d.mkdir(parents=True,exist_ok=True)
if any(d.iterdir()):
    raise SystemExit("Use a new empty scratch directory")
else:
    for folder in ('src','assets'):shutil.copytree(root/folder,d/folder)
    for f in ('Cargo.toml','Cargo.lock'):shutil.copy2(root/f,d/f)
assert not d.samefile(root)
p=(root/'src/player.rs').read_text()
p=p.replace('let keys = include_str!("../assets/camera.csv")','let script = std::fs::read_to_string("path.csv").unwrap();\n        let keys = script').replace('if t > 15. {','if t > 46. {')
(d/'src/player.rs').write_text(p)
v=(root/'src/validation.rs').read_text()
v=v.replace('const LENGTH: usize = 360;', '''const LENGTH: usize = 1080;
fn film(key: &str, fallback: usize)->usize {
    std::env::var(key).ok().and_then(|s|s.parse().ok()).unwrap_or(fallback)
}''')
v=v.replace('f.min(LENGTH - 1)','(film("START",336)+f*film("STEP",1)).min(LENGTH - 1)')
v=v.replace('        LENGTH\n    };','        film("COUNT",744)\n    };')
v=v.replace('Mode::Movie => Some(format!("movie-{f:03}")),','Mode::Movie => Some(format!("pass-{:04}",film("START",336)+f*film("STEP",1))),')
v=v.replace("self.mode == Mode::Panel\n", "matches!(self.mode, Mode::Panel | Mode::Movie)\n")
v=v.replace('save(Screenshot::primary_window(), name);','save(Screenshot::image(panel.as_ref().unwrap().0.clone()),name);')
(d/'src/validation.rs').write_text(v)
camera=(root/'src/camera.rs').read_text().replace('3456, 2234','720, 1280')
(d/'src/camera.rs').write_text(camera)
(d/'path.csv').write_text((root/'assets/camera.csv').read_text().strip()+'\n'+(here/'camera-extension.csv').read_text())
# Shape a small second branch of the path in the film copy only.
ferns=(root/'src/grove/fern.rs').read_text().replace('    Ferns {\n        lamina:', '''    spots.extend_from_slice(&[(3.92,-4.71,0.83),(4.31,-6.73,0.87),(5.46,-6.87,0.75),(6.38,-4.15,0.98)]);
    Ferns {
        lamina:''')
(d/'src/grove/fern.rs').write_text(ferns)
terrain=(root/'src/grove/terrain.rs').read_text().replace('    (x - path(z)).abs()', '''    let cross = (z+5.87-0.106*(x-2.11)-0.045*(x*4.3).sin()).abs();
    let crossing = cubic((x-2.63)/1.56)*cubic((8.14-x)/1.04);
    let walk = 0.07 + cross*0.42 + 0.16*cubic((cross-0.56)*2.4);
    let straight = (x - path(z)).abs()''').replace('+ 0.4 * cubic((z.abs() - 7.) / 4.)','+ 0.4 * cubic((z.abs() - 7.) / 4.);\n    straight.min(walk + (1.-crossing)*3.4)')
(d/'src/grove/terrain.rs').write_text(terrain)
# Continue the grove's prismatic air into the second glade. Keep the pink
# low fog backlit at tree depth, and allow the closer greens to read.
air=(root/'assets/shaders/air.wgsl').read_text().replace('    var clear = 1.;','''    let beyond = smoothstep(0.22, 0.96, air.forward.x) * smoothstep(0.2, 1.35, air.eye.x);
    var clear = 1.;''').replace('low += clear *','low += (1.-beyond*0.986)*clear *').replace('mist += clear *','mist += (1.-beyond*0.78)*clear *').replace('        clear -= caught;', '''        let spine = p.z+5.57 - 0.74*(p.y-4.23) + 0.03*sin(p.z*7.0+p.y*2.0);
        let colors = 0.502 + 0.498*cos(vec3f(1.56,-0.53,-2.62)+spine*5.6);
        let window = exp(-0.46*square(p.x-7.25)-3.65*square(spine));
        sun += beyond*clear*(0.17*window*colors*colors + vec3f(0.062,0.046,0.042)*exp(-0.6*square(p.x-6.2)-3.5*square(spine+1.75)));
        clear -= caught;''')
(d/'assets/shaders/air.wgsl').write_text(air)

# Render a second, aligned depth pass for the foreground trunk and individual blades.
depth=air.replace('    return vec4f(surface * clear + light + openings(dir, dist), 1.);','''    let plane = clamp((8.0-dist/length(ray))/7.,0.,1.);
    let scene = select(pow((plane+0.055)/1.055,2.4),plane/12.92,plane<0.04045);
    return vec4f(vec3f(scene),1.);''')
(d/'assets/shaders/depth.wgsl').write_text(depth)
(d/'assets/shaders/grove.wgsl').write_text(air)
camera=camera.replace('Tonemapping::TonyMcMapface,','if std::env::var_os("DEPTH").is_some(){Tonemapping::None}else{Tonemapping::TonyMcMapface},').replace('intensity: 0.083,','intensity: if std::env::var_os("DEPTH").is_some(){0.0}else{0.083},')
(d/'src/camera.rs').write_text(camera)
