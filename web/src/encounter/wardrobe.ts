import * as T from 'three'
import glass from './glass.frag.glsl?raw'
import { Shop, surface } from './workshop.ts'
import type { StopData } from './assets.ts'
import type { Side, Pose } from '../game/track.ts'

/** The cross-polarized detail texture is anchored in bind space before
 * skinning. Original tangent-space normals carry through facial movement. */
export function skin(
  mesh: T.SkinnedMesh<T.BufferGeometry, T.MeshStandardMaterial>,
  face: T.Texture,
  side: Side,
  height: number,
  data: StopData,
) {
  const u = {
    grain: { value: data.grain },
    pores: { value: data.pores },
    detail: { value: face },
    speech: { value: new T.Vector2() },
    blink: { value: 0 },
    gaze: { value: new T.Vector2() },
  }
  const m = mesh.material
  m.roughness = 1
  m.metalness = 0.28
  m.envMapIntensity = 0.22
  m.normalScale.setScalar(0.81)
  const eyes = side < 0 ? 'vec2(.523,.328)' : 'vec2(.499,.419)'
  const lip = side < 0 ? 'vec2(.524,.502)' : 'vec2(.497,.596)'
  const offset = side < 0 ? '.004' : '.001'
  m.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, u)
    shader.vertexShader =
      'varying vec3 rest; varying vec3 facing; uniform vec2 speech;\n' +
      shader.vertexShader.replace(
        '#include <begin_vertex>',
        `
      #include <begin_vertex>
      rest=position/${height.toFixed(4)};
      facing=normal;
      vec2 v=vec2(.5+rest.x*5.,(1.-rest.y)*5.)-${lip};
      float jaw=smoothstep(-.015,.028,v.y)*(1.-smoothstep(.062,.144,abs(v.x)))*
        smoothstep(.014,.051,rest.z)*(1.-smoothstep(.094,.212,v.y));
      transformed.y-=jaw*speech.x*.0081;
      transformed.z-=jaw*speech.x*.0024;
      transformed.x-=v.x*jaw*speech.y*.014;

    `,
      )
    shader.fragmentShader =
      'varying vec3 rest; varying vec3 facing; uniform sampler2D detail,grain,pores; uniform float blink;uniform vec2 gaze,speech;\n' +
      shader.fragmentShader
        .replace(
          '#include <map_fragment>',
          `
       #include <map_fragment>
       vec2 fuv=vec2(.5+rest.x*5.,(1.-rest.y)*5.);
       vec3 skinColor=diffuseColor.rgb;
       vec2 v=vec2((rest.x-${offset})/.046,(rest.y-${side < 0 ? '.92' : '.903'})/.057);
       float mask=(1.-smoothstep(.8,1.09,length(v)))*smoothstep(.02,.4,facing.z)*smoothstep(.022,.043,rest.z);
       vec2 eyeCenter=${eyes};
       eyeCenter.x+=sign(fuv.x-eyeCenter.x)*.091;
       vec2 eye=fuv-eyeCenter;
       float socket=1.-smoothstep(.75,1.18,length(eye/vec2(.046,.021)));
       // A lid moves down from above the iris. Preserve the lower lash line.
       fuv-=gaze*.024*socket;
       vec3 scan=texture2D(detail,fuv).rgb;
       if(socket>.0){
          float lid=(1.-smoothstep(-.025,-.019,eye.y-.045*blink))*socket*blink;
          vec3 closed=texture2D(detail,vec2(fuv.x,eyeCenter.y-.026+.28*eye.y)).rgb;
          closed*=1.-.63*exp(-pow(abs(eye.y+.02-.036*blink)*530.,2.));
          scan=mix(scan,closed,lid);
       }
       // Displace the lower lip with the mandible. The aperture also
       // narrows on consonants. No audio signal is applied to the eyes.
       vec2 lip=fuv-${lip};
       float roundness=1.-smoothstep(.022,.074,abs(lip.x)*(1.+.37*speech.y));
       float apertureY=speech.x*.012*roundness;
       float opening=(1.-smoothstep(.0,.0034,abs(lip.y-.001-.0023*speech.x)-apertureY))
         *smoothstep(.02,.23,speech.x)*roundness;
       vec3 mouth=mix(vec3(.026,.008,.011),vec3(.38,.245,.173),
         (1.-smoothstep(.0001,.0028,abs(lip.y+.0037)))*.69*speech.x);
       scan=mix(scan,mouth,opening);
       skinColor=mix(skinColor,scan,mask);
       float olive=smoothstep(-.01,.058,skinColor.g-skinColor.b)*smoothstep(-.065,.062,skinColor.g-.45*skinColor.r);
       float visibleSkin=max(smoothstep(.739,.77,rest.y),step(.12,abs(rest.x))*smoothstep(.452,.472,rest.y));
       vec3 tinted=skinColor*vec3(.773,.79,.869);
       vec3 dye=skinColor*vec3(.84,.808,1.46);
       float bodice=smoothstep(.54,.592,rest.y)*(1.-smoothstep(.735,.763,rest.y))*(1.-smoothstep(.084,.105,abs(rest.x)));
       dye*=mix(vec3(1.),${side > 0 ? 'vec3(1.175,.8,1.304)' : 'vec3(.81,.919,1.17)'},bodice);
       float skinRegion=clamp(olive*visibleSkin,0.,1.);
       // Bind-space triplanar grain remains fixed during elbow and shoulder motion.
       vec3 weights=pow(abs(facing),vec3(4.));
       weights/=max(.001,dot(weights,vec3(1.)));
       vec3 p=rest*10.16;
       float pore=dot(weights,vec3(texture2D(pores,p.zy).g,texture2D(pores,p.xz).g,texture2D(pores,p.xy).g))-.435;
       p=rest*5.69;
       float hide=dot(weights,vec3(texture2D(grain,p.zy).r,texture2D(grain,p.xz).r,texture2D(grain,p.xy).r))-.27;
       float relief=mix(hide*.785,pore*.57,skinRegion);
       vec3 cloth=dye*(1.+hide*1.16);
       float palm=smoothstep(.207,.246,abs(rest.x))*(1.-smoothstep(.552,.62,rest.y));
       tinted*=mix(vec3(1.),vec3(.54,.723,.556),palm)*(1.+pore*.854);
       tinted+=vec3(.017,.002,.007)*smoothstep(.012,.09,-pore);
       diffuseColor.rgb=mix(cloth,tinted,skinRegion);
       float iris=length((eye-gaze*.024)/vec2(.017,.014));
       float catchlight=(1.-smoothstep(.002,.0056,length(eye-gaze*.024+vec2(.006,.003))))*(1.-blink);
       float reflection=(.092*catchlight+.018*exp(-abs(iris-.79)*9.))*socket*mask*(1.-blink);
    `,
        )
        .replace(
          '#include <roughnessmap_fragment>',
          `
        #include <roughnessmap_fragment>
        roughnessFactor=clamp(max(roughnessFactor,mix(.46,.651,skinRegion))-.65*relief+.05*socket*mask,.22,.94);
    `,
        )
        .replace(
          '#include <normal_fragment_maps>',
          `
        #include <normal_fragment_maps>
        // Keep small detail on skin. The scanned hair normal contains abrupt
        // slopes, so use the unperturbed surface for broad rim lighting.
        normal=normalize(mix(nonPerturbedNormal,normal,.856-.536*mask));
        vec3 px=dFdx(-vViewPosition),py=dFdy(-vViewPosition);
        vec3 bx=cross(py,normal),by=cross(normal,px);
        float area=dot(px,bx);
        float strength=mix(.00059,.00031,skinRegion);
        vec3 change=sign(area)*(dFdx(relief)*bx+dFdy(relief)*by);
        normal=normalize(normal-strength*change/max(abs(area),1e-8));
    `,
        )
        .replace(
          '#include <opaque_fragment>',
          `
        vec3 viewRay=normalize(vViewPosition);
        vec3 smoothN=normalize(mix(nonPerturbedNormal,normal,.36-.251*mask));
        float slope=1.-clamp(dot(smoothN,viewRay),0.,1.);
        float glancing=pow(slope,3.);
        vec3 wn=inverseTransformDirection(smoothN,viewMatrix);
        float sunSide=smoothstep(-.38,.96,dot(wn,normalize(vec3(.62,.78,-.22))));
        outgoingLight=outgoingLight*vec3(.958,.887,1.151)+vec3(.01,.006,.022);
        outgoingLight+=diffuseColor.rgb*vec3(.158,.162,.295)*(.45+.68*skinRegion);
        float hairEdge=smoothstep(.818,.922,rest.y)*(1.-mask)*(1.-.91*skinRegion);
        vec3 warmth=vec3(1.38,.56,.976)*(.067+1.12*sunSide);
        float cuticle=pow(slope,1.91);
        outgoingLight+=warmth*(.52*glancing+cuticle*(.12+.631*hairEdge))*(1.-.789*mask);
        float velvet=smoothstep(.81,.89,rest.y)*(1.-smoothstep(.945,.992,rest.y));
        vec3 faceWrap=diffuseColor.rgb*vec3(1.19,1.135,1.526);
        outgoingLight=mix(outgoingLight,faceWrap,.37*mask+.077*velvet);
        // Tone down the scanned eyelid normal before adding a corneal glint.
        float aperture=socket*mask*(1.-blink);
        outgoingLight=mix(outgoingLight,diffuseColor.rgb*vec3(1.29,1.236,1.56),.826*aperture);
        outgoingLight+=vec3(2.38,1.83,1.93)*reflection;
        outgoingLight+=skinRegion*mask*diffuseColor.rgb*vec3(.134,.118,.129);
        #include <opaque_fragment>
    `,
        )
  }
  m.customProgramCacheKey = () => (side === 1 ? 'Nella-portrait' : 'Venn-portrait')
  return u
}

// Bias cut silk. Two longitudinal edges trail a travelling wave with different
// phases, and a central spine gives the strip a fold when it catches the sun.
function ribbon(i: number, map: T.Texture) {
  const n = 34
  const g = new T.PlaneGeometry(1, 1, 2, n)
  const m = surface(i === 0 ? 0xffe7fe : 0xffbbde, 0.42, 0, map)
  m.emissive.setRGB(0.216, 0.059, 0.132)
  m.metalness = 0.13
  const mesh = new T.Mesh(g, m)
  mesh.frustumCulled = false
  mesh.name = 'Rose · tail ' + (i + 1)
  mesh.position.set(0.081, 0.134, 0.061)
  const pos = g.getAttribute('position') as T.BufferAttribute
  pos.setUsage(T.DynamicDrawUsage)
  const update = (time: number, speed: number) => {
    for (let j = 0; j <= n; j++) {
      const s = j / n,
        phase = -time * 3.12 + s * 9.78 + i * 1.46
      const twist = Math.sin(phase * 0.95) * 1.223 + 0.63 * i
      const w = (0.014 + 0.009 * Math.sin(s * 3)) * (1 - 0.62 * s ** 6)
      const y =
        s * (0.028 - i * 0.051) + 0.032 * Math.sin(phase) * Math.sqrt(s) + 0.014 * Math.sin(time * 1.12) * s
      for (let k = 0; k < 3; k++) {
        const d = w * (k - 1)
        pos.setXYZ(
          j * 3 + k,
          (0.286 - i * 0.029) * s - 0.047 * s * s - 0.014 * (k === 1 ? 1 : 0) * s ** 10,
          y + d * Math.cos(twist),
          -0.019 -
            0.073 * s -
            0.128 * speed * s +
            0.026 * s * Math.cos(phase) +
            d * Math.sin(twist) +
            (k === 1 ? 0.008 : 0),
        )
      }
    }
    pos.needsUpdate = true
    g.computeVertexNormals()
  }
  return { mesh, update }
}

export function dress(
  bones: Record<string, T.Bone>,
  side: Side,
  height: number,
  data: StopData,
  sky: T.Texture,
) {
  const gold = surface(0xffe7cd, 0.36, 0.64, data.brass)
  const wood = surface(0xb1736a, 0.57, 0, data.oak)
  const shop = new Shop()
  if (side === -1) {
    // A door handle, in place of a sword hilt. The matching key is in her ear.
    shop.box(wood, [0.117, 0.602, 0.058], [0, -0.216, 0], 0.019)
    shop.box(gold, [0.099, 0.267, 0.015], [0, -0.06, 0.031], 0.012)
    shop.box(wood, [0.081, 0.246, 0.015], [0, -0.06, 0.038], 0.009)
    shop.rod(gold, [0, 0.012, 0.025], [0, 0.012, 0.054], 0.038, 0.035, 24)
    shop.rod(gold, [0, 0.012, 0.045], [0, 0.012, 0.095], 0.017)
    shop.bead(gold, [0, 0.012, 0.105], [0.051, 0.051, 0.046])
    shop.wheel(gold, [0, 0.012, 0.113], 0.05, 0.004)
    shop.wheel(gold, [0, -0.088, 0.054], 0.014, 0.004)
    shop.box(gold, [0.013, 0.027, 0.012], [0, -0.107, 0.054], 0.005)
    for (const x of [-0.031, 0.031])
      for (const y of [-0.148, 0.043]) shop.bead(gold, [x, y, 0.052], [0.006, 0.006, 0.005])
    const key = shop.finish('The door that was carried')
    key.position.set(-0.155, 0.211 * height, -0.178)
    key.scale.setScalar(0.765)
    key.rotation.set(-0.07, -0.39, 0.212)
    bones.Chest.add(key)
    const earring = new Shop()
    earring.bead(gold, [0, 0, 0], [0.0046, 0.0046, 0.0046])
    earring.wheel(gold, [0, -0.009, 0.001], 0.007, 0.0016, [0.02, -0.27, 0.1])
    earring.wheel(gold, [0, -0.019, 0.001], 0.0053, 0.00137, [0.02, 0.98, 0.03])
    earring.rod(gold, [0, -0.023, 0], [0, -0.055, 0], 0.00173)
    earring.wheel(gold, [0, -0.028, 0], 0.00265, 0.001, [Math.PI * 0.5, 0, 0])
    for (const [y, l] of [
      [-0.045, 0.009],
      [-0.052, 0.007],
    ])
      earring.box(gold, [l, 0.004, 0.004], [-l * 0.5, y, 0], 0.0007)
    const pendant = earring.finish('Spare key')
    pendant.position.set(-0.099, 0.046, 0.009)
    bones.Head.add(pendant)
    return (t: number, p: Pose) => {
      key.rotation.z = 0.212 + 0.008 * Math.sin(t * 1.27) + 0.026 * p.sway
      pendant.rotation.set(
        0.034 + 0.056 * Math.sin(2.2 * t) - 0.3 * p.swing - 0.172 * p.leaning,
        -0.36 - 0.24 * Math.sin(t * 1.61),
        0.058 + 0.092 * Math.cos(t * 2.68) + 0.245 * p.sway - 0.154 * p.heelBeat,
      )
    }
  }
  const clock = { value: 0 }
  const collarMat = new T.ShaderMaterial({
    uniforms: { clock, trees: { value: sky } },
    transparent: true,
    depthWrite: false,
    side: T.DoubleSide,
    vertexShader: `
      varying vec3 pWorld,nWorld;
      varying vec2 coord;
      void main(){
        pWorld=(modelMatrix*vec4(position,1.)).xyz;
        nWorld=normalize(mat3(modelMatrix)*normal);
        coord=uv;
        gl_Position=projectionMatrix*viewMatrix*vec4(pWorld,1.);
      }`,
    fragmentShader: glass,
  })
  const collar = new T.Group()
  collar.name = 'Pink glass · a captured ripple'
  collar.scale.set(0.757, 0.883, 0.757)
  const profile = [
    [0.163, -0.044],
    [0.18, -0.042],
    [0.209, -0.021],
    [0.243, 0.009],
    [0.265, 0.038],
    [0.268, 0.046],
    [0.262, 0.054],
    [0.25, 0.054],
    [0.239, 0.045],
    [0.22, 0.029],
    [0.194, 0.012],
    [0.177, 0.005],
    [0.161, -0.009],
    [0.157, -0.03],
    [0.163, -0.044],
  ]
  const bowl = new T.Mesh(
    new T.LatheGeometry(
      profile.map(([x, y]) => new T.Vector2(x, y)),
      104,
    ),
    collarMat,
  )
  bowl.renderOrder = 7
  collar.add(bowl)
  const highlight = new T.MeshBasicMaterial({
    color: new T.Color(2.69, 0.922, 1.83),
    transparent: true,
    opacity: 0.322,
    depthWrite: false,
  })
  for (const [r, y] of [
    [0.264, 0.051],
    [0.164, -0.042],
  ]) {
    const edge = new T.Mesh(new T.TorusGeometry(r, 0.002, 6, 104), highlight)
    edge.rotation.x = Math.PI / 2
    edge.position.y = y
    edge.renderOrder = 8
    collar.add(edge)
  }
  // An anchor follows the collar while the same moth flies in from the fork.
  const visitor = new T.Object3D()
  visitor.name = 'Landing'
  visitor.position.set(0.232, 0.046, 0.115)
  collar.add(visitor)
  bones.Neck.add(collar)
  const tails = [ribbon(0, data.silk), ribbon(1, data.silk)]
  for (const a of tails) bones.Head.add(a.mesh)
  return (now: number, p: Pose) => {
    clock.value = now
    for (const a of tails) a.update(now, p.speed)
    collar.position.set(0, 0.046 + 0.01 * Math.sin(now * 1.23) - 0.014 * p.heelBeat, 0.027)
    collar.rotation.set(
      0.305 + 0.045 * Math.sin(now * 1.86) + 0.065 * p.sway,
      0.04 * Math.cos(now * 0.89),
      0.18 + 0.021 * Math.sin(now * 0.78),
    )
    visitor.rotation.y = 0.438 + 0.16 * Math.sin(now * 0.56)
  }
}
