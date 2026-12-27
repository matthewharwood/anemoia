"""Rebuild the grove mesh kit with Blender 5.1.2 in background mode.

    /Applications/Blender.app/Contents/MacOS/Blender -b -t 4 --factory-startup -P tools/trees.py

The working scene uses Z up, +Y forward. glTF converts that to Bevy's -Z forward.
"""
from pathlib import Path
from math import cos, exp, pi, sin, sqrt, tau
from random import Random

import bpy
from mathutils import Vector as V

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "trees"
OUT.mkdir(exist_ok=True, parents=True)
(ROOT / "art").mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
UP = V((0, 0, 1))
rng = Random()
rnd = rng.uniform


def direction(angle):
    return V((cos(angle), sin(angle), 0))


def clamp(v):
    return max(0, min(1, v))


class Surface:
    def __init__(self):
        self.verts, self.uv, self.faces, self.colors = [], [], [], []

    def point(self, v, uv, rgb):
        self.verts.append(tuple(v))
        self.uv.append(uv)
        self.colors.append((*rgb, 1.0))
        return len(self.verts) - 1

    def ring(self, n, prev):
        """Bridge a stack of (n + 1)-point rings with duplicated UV seams."""
        at = len(self.verts) - n - 1
        if prev:
            for j in range(at, at + n):
                self.faces.append((j - n - 1, j - n, j + 1, j))

    def tube(self, points, radii, sides=6, moss=0.35, channel=1.0):
        tangent = (points[1] - points[0]).normalized()
        a = tangent.orthogonal().normalized()
        d = 0
        for i, (p, r) in enumerate(zip(points, radii)):
            tangent = (points[min(len(points)-1, i+1)] - points[max(i-1, 0)]).normalized()
            b = tangent.cross(a).normalized()
            a = b.cross(tangent).normalized()
            d += (points[i] - points[max(i-1, 0)]).length
            for j in range(sides+1):
                theta = tau*j/sides
                norm = a*cos(theta) + b*sin(theta)
                if channel > 1:
                    # Longitudinal scalloping, occluded troughs, top-lit moss ridges.
                    band = sin(3*theta+1.45*d) + 0.4*cos(5*theta-2.27*d)
                    pos = p + r*norm*(1+0.065*band)
                    pos.z += norm.z*r*(channel-1)
                    uv = (j/sides * 1.4, d*0.33)
                    ao = clamp(0.61 + 0.4*norm.z + 0.17*band)
                    cover = clamp(moss + 0.28*norm.z + 0.07*band)
                else:
                    pos = p + r*norm
                    uv = (j/sides * max(0.15, 4*radii[0]), d*0.8)
                    ao = 0.84 + 0.12*norm.z
                    cover = clamp(moss + norm.z*0.26)
                self.point(pos, uv, (ao,cover,0.6))
            self.ring(sides, i > 0)

    def export(self, name, offset):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.verts, [], self.faces)
        mesh.update()
        mesh.polygons.foreach_set("use_smooth", [True]*len(mesh.polygons))
        layer = mesh.uv_layers.new(name="Growth")
        layer.data.foreach_set("uv", [i for loop in mesh.loops for i in self.uv[loop.vertex_index]])
        color = mesh.color_attributes.new(name="Canopy", type="FLOAT_COLOR", domain="POINT")
        color.data.foreach_set("color", [i for c in self.colors for i in c])
        mesh.color_attributes.active_color = color
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.export_scene.gltf(filepath=str(OUT/(name+".glb")),
            export_format='GLB', use_selection=True, export_yup=True,
            export_animations=False, export_materials='NONE',
            export_vertex_color='ACTIVE', export_active_vertex_color_when_no_material=True)
        obj.location.x = offset
        print(name, "vertices", len(mesh.vertices), "triangles", len(mesh.loop_triangles), flush=True)


def leaf(pos, axis, width, scale, detail=False):
    along = axis.normalized()
    perp = along.cross(UP + V((rnd(-0.45,0.45),rnd(-0.45,0.45),0))).normalized()
    normal = perp.cross(along)
    green = scale * rnd(0.75, 1.15)
    tint = V((rnd(0.055,0.18),rnd(0.23,0.48),rnd(0.019,0.091))) * green
    base = leaves.point(pos, (0.5,0), tint*0.43)
    if not detail:
        mid = pos + 0.47*axis + 0.28*normal*width
        l = leaves.point(mid + perp*width, (0,0.5), tint*0.8)
        r = leaves.point(mid - perp*width, (1,0.5), tint)
        tip = leaves.point(pos + axis, (0.5,1), tint*1.28)
        leaves.faces.extend([(base,l,r), (l,tip,r)])
        return
    prev = None
    for t in [0.13,0.32,0.51,0.69,0.86]:
        w = width * sin(t*pi)**0.72 * (1.3 - t*0.67)
        center = pos + axis*t + normal*(sin(t*pi)*width*0.68)
        s = leaves.point(center + perp*w + normal*w*0.18, (0,t), tint*0.82)
        c = leaves.point(center, (0.5,t), tint*1.16)
        e = leaves.point(center - perp*w + normal*w*0.28, (1,t), tint*0.78)
        if prev is None:
            leaves.faces.extend([(base,s,c),(base,c,e)])
        else:
            l,m,r = prev
            leaves.faces.extend([(l,s,c,m),(m,c,e,r)])
        prev = (s,c,e)
    tip = leaves.point(pos + axis, (0.5,1), tint*1.27)
    leaves.faces.extend([(s,tip,c),(c,tip,e)])


def sprig(start, span, count, size, detailed=False):
    drift = direction(rnd(0,tau))*span.length*0.08
    path = [start + span*t + (drift+UP*span.length*0.1)*sin(pi*t)
            for t in (j/6 for j in range(7))]
    wood.tube(path, [size * 0.065 * (1 - i/6.5) for i in range(7)], 4)
    side = span.cross(UP).normalized()
    for i in range(count):
        t = rnd(0.12,0.98)
        j = int(6*t)
        base = path[j].lerp(path[j+1],t*6-j)
        sign = (-1)**i
        l = size*rnd(0.63,1.2)
        axis = (span.normalized()*rnd(0.16,0.82) + side*rnd(0.37,0.98)*sign
                + UP*rnd(-0.88,0.32)).normalized()
        leaf(base,axis*l,l*rnd(0.18,0.33),rnd(0.61,1.08),detailed)


def root_angle(i, h):
    return tau*i/8 + sin(i*37.8 + phase)*0.12 + sin(i*16.1 + h*1.82)*0.08


def bole(hero, far):
    # Buttresses form a continuous radial surface, so the base widens
    # into the soil without detached intersections or a circular skirt.
    n = 168 if hero else (16 if far else 64)
    heights = ([-0.91, -0.25] + [i*0.04 for i in range(27)] +
               [1.20+0.15*i for i in range(25)] + [5.1+0.43*i for i in range(33)])
    if not hero:
        heights = [-0.9, 0, 0.45, 1.0, 2.1, 4, 8, 12, 16, 19] if far else heights[::3]
    rootlengths = [rnd(0.52,1.48) for i in range(8)]
    for k, h in enumerate(heights):
        low = max(0,h)
        center = direction(phase)*0.032*low + direction(phase+1.8)*0.095*sin(low*0.6)
        for j in range(n+1):
            a = tau*j/n
            delta = 0.07*sin(low*1.1 + a*4 + phase)
            ridges = 0.033*sin(a*11+delta*7)+0.018*cos(23*a+low*0.41+phase)
            grain = 0.014*sin(a*39+delta*11+phase) + 0.009*cos(a*67+delta*19+low)
            r = 0.94 + ridges + grain + 0.06*sin(a*4+phase+delta)
            r *= 1 - clamp((low-2.1)/17)*0.77
            buttress = 0
            for i, length in enumerate(rootlengths):
                distance = 2-2*cos(a-root_angle(i,low))
                buttress += length*exp(-distance*19)
            r += 0.29*exp(-low*1.48) + buttress*(1.12*exp(-low*1.5) + 0.14*exp(-low*0.58))
            p = center + direction(a)*r + UP*h
            # Masks for the bark material follow the root hollows and the rain line.
            ao = clamp(0.65 + ridges*3 + grain*3 + buttress*0.33 -
                       0.58*exp(-low*0.51)*clamp(1.0 - 1.5*buttress))
            mask = 0.24 + 0.26*exp(-low*0.56) + 0.12*sin(a*6+low*1.6+phase)
            mask += 0.1*cos(3.2*low-11*a) + 0.08*sin(13*a+5.8*low) + ridges*2
            wood.point(p,(a*5/tau, h*0.65 + 0.055*sin(3*a+phase)),(ao,clamp(mask),0.55))
            if hero and 0<h<4 and mask>0.57 and rng.random()<0.10:
                for _ in range(8):
                    axis = direction(a)*rnd(0.018,0.064) + UP*rnd(0.012,0.079)
                    leaf(p + direction(a+pi/2)*rnd(-0.027,0.027),axis,0.006,rnd(0.48,0.72))
        wood.ring(n, k > 0)
    if far:
        return
    for i in range(8):
        a = root_angle(i,0)
        extent = min(3.2,rootlengths[i]+rnd(1.55,1.95))
        radii, points = [], []
        count = 26 if hero else 10
        for j in range(count+1):
            t = j/count
            v = direction(a + 0.13*sin(t*4.5+i*1.94) + 0.036*cos(13*t+i))
            z = (1.44+0.18*cos(i*2.95))*exp(-t*4.7) + 0.12 + 0.067*sin(t*12+i) - 0.57*t**5
            # Embed the first ring deep inside the trunk, then expose the elbow.
            distance = 0.79 + (extent - 0.79)*t**1.16 - 0.36*exp(-t*14)
            points.append(v*distance + UP*z)
            radii.append(((1-t)**0.93*0.31+0.016)*(1 - 0.65*exp(-t*13)))
        wood.tube(points,radii,18 if hero else 9,0.35,1.69)
        if hero:
            base = points[count//2]
            tip = direction(a + rnd(-0.48,0.48))*extent - UP*0.29
            wood.tube([base.lerp(tip,j/12) + UP*(0.11*sin(j*0.55)) for j in range(13)],
                      [0.112*(1-j/13) for j in range(13)],9,0.39,1.3)
            # Rope-like tributaries between the buttresses.
            cord = []
            for j in range(25):
                t = j/24
                angle = a + 0.33 + 0.11*sin(t*9+i) + 0.03*cos(t*25+i)
                distance = 0.98 + 2.13*t**1.3 - 0.38*exp(-t*16)
                z = 1.57*exp(-3.8*t) + 0.16 + 0.053*sin(t*19+i) - 0.63*t**5
                cord.append(direction(angle)*distance + UP*z)
            wood.tube(cord,[0.146*(1-j/26)**0.81 for j in range(25)],10,0.33,1.22)


# Trunks from assets/cards/grove.json as index, X, Z and scale. The east trunk has moved
# slightly since its model was built. Remove secondary branches intercepting the diagonal
# sunbeam above the wet fern.
SUN = {
    "east":    (1,  2.79,-7.1,1.05),
    "sunrise": (5,  7.4,-3.5,0.85),
    "spire":   (6,  9.55,-11.7,1.18),
    "rim":     (22,13.4,-6.4,0.70),
    "glen":    (28,13.3,-14.3,0.94),
}

def sunbreak(pos):
    if name not in SUN:
        return False
    idx,x,z,r = SUN[name]
    yaw = idx*2.39996 if idx>1 else 0
    altitude = pos.z*max(r,0.85)-0.29
    px = x+r*(pos.x*cos(yaw) - pos.y*sin(yaw)) - 0.75*altitude
    pz = z-r*(pos.x*sin(yaw) + pos.y*cos(yaw)) + 0.5*altitude
    t = clamp((1.6*px - 2.95*(pz+1.2))/11.2625)
    return (px-1.6*t)**2 + (pz+1.2+2.95*t)**2 < 1.64**2


def crown(hero, far):
    for i in range(6 if far else 11):
        a = i*2.396+phase
        radial = direction(a)
        side = direction(a+pi/2)
        h = 7.8+i*0.72+rnd(-0.55,0.5)
        span = rnd(3.65,5.49)
        limb = [radial*(0.27+t*span)+UP*(h+2.5*t+0.63*sin(3.3*t))+
                side*0.34*sin(7*t+phase) for t in (i/8 for i in range(9))]
        wood.tube(limb,[0.29*(1-j/8.3)**1.5 for j in range(9)],4 if far else 8)
        for j in range(3 if far else 7):
            pos = limb[rng.randint(3,8)]
            arm = (side*(-1)**j*rnd(1.05,2.28)+UP*rnd(-0.9,1.65)+radial*rnd(0.31,1.37))
            elbow = pos + arm*0.51 + UP*0.18
            if sunbreak(pos) or sunbreak(elbow) or sunbreak(pos+arm):
                continue
            wood.tube([pos,elbow,pos+arm],[0.068,0.042,0.009],4)
            count = 1 if far else 5
            for k in range(count):
                base = elbow.lerp(pos+arm,(k+1)/count)
                shoot = radial*rnd(-0.92,0.92) + side*rnd(-0.65,0.65) + UP*rnd(-0.26,0.46)
                if not far:
                    wood.tube([base,base+shoot],[0.013,0.004],3)
                for q in range(10 if far else 8):
                    petiole = elbow.lerp(pos+arm,q/9) if far else base + shoot*(q+1)/8
                    length = rnd(0.36,0.94) if far else rnd(0.19,0.56)
                    leaf(petiole,(direction(rnd(0,tau))+UP*rnd(-0.6,0.4))*length,length*0.39,rnd(0.47,1.02))


def hanging(start, length, leafy):
    arc = 0.079 if name=="islet" else 0.025
    points = [start - UP*(j/18)*length +
              direction(j*0.71+phase)*0.019*sin(j*0.84) +
              direction(phase+start.x*5)*arc*sin(j*0.29) for j in range(19)]
    wood.tube(points, [0.010*(1-j/19)**0.72 for j in range(19)],4,0.52)
    if leafy:
        for j in range(1,18):
            for _ in range(3):
                leaf(points[j], direction(rnd(0,tau))*rnd(0.03,0.061) - UP*rnd(0.04,0.16),0.018,0.64)


def shoots(hero):
    for i in range(18 if hero else 6):
        a = rnd(0,tau)
        h = rnd(0.58,5.8)
        start = direction(a)*0.85 + UP*h
        sprig(start,direction(a)*rnd(0.4,0.91)+UP*rnd(0.04,0.35),14,0.14,hero)
    if hero:
        # Distinctive broken sapling overhanging the right buttress.
        branch = [V((-0.63,-0.19,1.32)),V((-1.03,-0.21,1.83)),
                  V((-1.13,-0.31,2.54)),V((-1.31,-0.33,3.22)),
                  V((-1.61,-0.25,3.62)),V((-1.98,-0.41,3.89))]
        wood.tube(branch,[0.081,0.071,0.042,0.022,0.014,0.005],7)
        for _ in range(9):
            node = rng.choice(branch[2:])
            sprig(node,direction(rnd(0,tau))*rnd(0.22,0.51)+UP*rnd(-0.18,0.24),9,0.079,True)
        hanging(branch[-2],0.65,True)
        hanging(branch[2],1.72,False)


def islet():
    # Deliberately asymmetric, soft shelf with a pointed pendant underside.
    n = 80
    runners = []
    for k in range(41):
        t = k/40
        z = -0.77 + 1.48*t
        for j in range(n+1):
            a = tau*j/n
            r = (0.005 + sin(pi*t)**0.63)*(0.64 + 0.39*t)
            r *= 1+0.073*cos(4*a+3*t)+0.028*sin(9*a-2*t)+0.023*cos(18*a+t*11)
            p = direction(a)*r + UP*(z+0.14*cos(a)*sin(t*pi)+0.06*sin(3*a+phase)*sin(t*pi))
            p.x += 0.10*z
            p.y *= 0.82
            wood.point(p,(a*4/tau,z*1.24),(0.45+0.54*t,clamp(1.8*t),0.57))
            if k in (6,12,16) and rng.random()<0.11:
                runners.append((p,a))
            if k >= 22 and rng.random()<0.34:
                for _ in range(4):
                    leaf(p,direction(a)*rnd(0.015,0.057) + UP*rnd(0.01,0.089),0.015,rnd(0.65,1.17))
        wood.ring(n,k>0)
    # Finish the shell before adding pendant geometry so rings stay contiguous.
    for p,a in runners:
        hanging(p,rnd(0.36,1.81),rng.random()<0.26)
        if rng.random()<0.37:
            sprig(p,direction(a)*0.14 - UP*rnd(0.14,0.55),7,0.071)


def bough():
    # Near-lens leaves at the opening, carried by a thin hanging runner.
    limb = [V((3.3,-1.8,6.5)), V((2.5,-0.8,7.2)), V((1.8,-0.2,7.8)),
            V((0.92,0.18,7.84)), V((0.26,0.65,7.92))]
    wood.tube(limb,[0.21,0.14,0.11,0.046,0.018],8)
    start = V((0.245,0.65,1.785))
    hanging(limb[-1],6.135,False)
    sprig(start,V((-0.15,0.018,-0.15)),8,0.056,True)
    sprig(start,V((-0.093,0.008,-0.206)),7,0.051,True)
    sprig(start,V((-0.022,0.018,-0.22)),11,0.091,True)
    sprig(start,V((0.052,0.10,-0.23)),12,0.11,True)
    sprig(start,V((0.008,-0.024,-0.15)),8,0.072,True)
    for base in limb[1:]:
        for _ in range(4):
            sprig(base,direction(rnd(0,tau))*rnd(0.5,1.8)+UP*rnd(-0.7,0.75),20,0.26)


for index, name in enumerate(["west","east","cedar","distant","islet","bough","sunrise","spire","rim","glen"]):
    rng.seed(7429+index)
    phase = rnd(0,tau)
    wood, leaves = Surface(), Surface()
    if name=="islet":
        islet()
    elif name=="bough":
        bough()
    else:
        bole(index<2,index==3)
        crown(index<2,index==3)
        if index!=3:
            shoots(index<2)
    wood.export(name+"_wood",index*11)
    leaves.export(name+"_leaves",index*11)

bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(ROOT/"art"/"trees.blend"), compress=True)
