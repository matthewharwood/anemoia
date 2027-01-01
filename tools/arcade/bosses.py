r"""The eight weather engines, after the giant plates of Anemoia book V.

Blender 5.3, no plugins. Example from the repository root
  blender --background --factory-startup --disable-autoexec --threads 4 \
    --python-exit-code 1 --python tools/arcade/bosses.py -- --stage --render --angles 1 2
Omit the indices for all eight. The --stage flag keeps the candidate GLBs in
output/anemoia-review/bosses. Run node tools/arcade/check.mjs --stage after
building all eight. Omitting --stage replaces the selected runtime models.

These are articulated scale models in an arena. Their original subjects are
book V entries 511, 521, 531, 541, 551, 561, 571 and 581 in atlas/features.csv.
The authored numbers are in right, forward, height order. In glTF they become
+X right, +Z forward, +Y up. All pivots have identity rotation in the bind pose.
The static Body root holds the Head pivot and the appendages relevant to each
species. Swing feet around X and tails around Y. Mirror wing rotations on Z.
The stag's Crown is a child of Head. L and R are screen sides viewed from +Z.
"""
import argparse
import hashlib
import json
import math
from math import sin, cos, pi, tau, sqrt
from pathlib import Path
import struct
import sys
import zlib

import bpy
import bmesh
import numpy as np
from mathutils import Vector as V
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[2]
LIBRARY = ROOT / "assets/arcade"
EVIDENCE = ROOT / "output/anemoia-review/bosses"
X, F, U = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))
SIDES = (-1, 1)
GOLD, DARK, SEA, IVORY, OXIDE, AMBER, LIGHT, JADE, BLUE, BLOOM = range(10)

# Linear PBR colours. Let the room supply the colour grade.
PALETTE = [
    ("Burnished gold", (.83, .445, .12), .78, .275),
    ("Night iron", (.024, .043, .057), .49, .33),
    ("Eau de nil", (.048, .343, .312), .41, .285),
    ("Milk enamel", (.91, .80, .587), .19, .285),
    ("Rose copper", (.56, .175, .066), .62, .325),
    ("Lantern glass", (.98, .33, .034), .13, .21, (1., .217, .009), 2.4),
    ("Pearl", (1., .966, .812), .04, .24, (1., .82, .51), 1.1),
    ("Orchard green", (.355, .518, .122), .36, .36),
    ("Pool blue", (.135, .369, .611), .3, .29),
    ("Hibiscus", (.732, .10, .124), .31, .29),
]


def materials():
    result = []
    for name, color, metal, rough, *glow in PALETTE:
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        mat.use_backface_culling = True
        shader = mat.node_tree.nodes["Principled BSDF"].inputs
        shader["Base Color"].default_value = (*color, 1)
        shader["Metallic"].default_value = metal
        shader["Roughness"].default_value = rough
        if glow:
            shader["Emission Color"].default_value = (*glow[0], 1)
            shader["Emission Strength"].default_value = glow[1]
        result.append(mat)
    return result


def part(name, center, parent="Body"):
    global group
    group = name
    assert name not in groups
    groups[name] = V(center), parent, [], [], []
    islands[name] = []


def use(name):
    global group
    group = name


def side(sign):
    return "L" if sign < 0 else "R"


def loft(rows, mat, close=False):
    """Stitch rings into one closed shell with optional contrasting inlays."""
    _, _, verts, faces, indices = groups[group]
    n, first = len(rows[0]), len(verts)
    islands[group].append((first, len(faces), len(rows), n, close))
    for row in rows:
        verts.extend(row)
    for i in range(len(rows) if close else len(rows) - 1):
        a, b = first + n * i, first + n * ((i + 1) % len(rows))
        for j in range(n):
            k = (j + 1) % n
            faces.append((a + j, b + j, b + k, a + k))
            indices.append(mat(i, j) if callable(mat) else mat)
    if not close:
        last = first + (len(rows) - 1) * n
        faces.extend([tuple(range(first, first + n)), tuple(reversed(range(last, last+n)))])
        indices.extend([mat(0, 0), mat(len(rows)-2, 0)] if callable(mat) else [mat, mat])


def pair(width):
    return width if isinstance(width, tuple) else (width, width)


def sweep(path, radii, mat, n=10, edge=None, loop=False):
    """Rotation-minimizing frames keep curved tubes and flattened vanes continuous."""
    points = list(map(V, path))
    if not isinstance(radii, list):
        radii = [radii] * len(points)
    assert len(radii) == len(points)
    rows = []
    for i, p in enumerate(points):
        before = points[i-1] if loop or i else p
        after = points[(i+1) % len(points)] if loop or i < len(points)-1 else p
        d = (after - before).normalized()
        if i == 0 and edge is None:
            edge = min((X, U, F), key=lambda a: abs(d.dot(a)))
        a = (edge - d * edge.dot(d)).normalized()
        b = d.cross(a)
        assert a.length > .99
        edge = a
        w, h = pair(radii[i])
        rows.append([p + a * (w*cos(tau*j/n)) + b * (h*sin(tau*j/n)) for j in range(n)])
    loft(rows, mat, loop)


def lathe(center, profile, mat, n=20, axis=U, edge=None, power=1.):
    """Stack (elevation, radius) pairs, including rounded square cross sections."""
    c, d = V(center), V(axis).normalized()
    a = V(edge or (X if abs(d.x) < .9 else F))
    a = (a - d * a.dot(d)).normalized()
    b = d.cross(a)
    def soft(v):
        return math.copysign(abs(v)**power, v)
    oval = [(soft(cos(tau*j/n)), soft(sin(tau*j/n))) for j in range(n)]
    rows = []
    for z, rad in profile:
        w, h = pair(rad)
        rows.append([c + d*z + a*(w*x) + b*(h*y) for x,y in oval])
    loft(rows, mat)


def orb(center, radius, mat, n=16, k=9, axis=U, edge=None):
    x, y, z = radius if isinstance(radius, tuple) else [radius]*3
    ts = [(i/k-.5) * (pi-.070) for i in range(k+1)]
    lathe(center, [(z*sin(t), (x*cos(t), y*cos(t))) for t in ts], mat, n, axis, edge)


def ring(center, axis, radius, wire, mat=GOLD, n=20, m=6, edge=None):
    c, d = V(center), V(axis).normalized()
    a = V(edge or (X if abs(d.x) < .9 else F))
    a = (a - d * a.dot(d)).normalized()
    b = d.cross(a)
    w, h = pair(radius)
    points = [c + a*(w*cos(i*tau/n)) + b*(h*sin(i*tau/n)) for i in range(n)]
    sweep(points, wire, mat, m, d, True)


def spline(pts, steps=3):
    pts = list(map(V, pts))
    path = []
    for j in range(len(pts)-1):
        a, b, c, d = pts[max(j-1,0)], pts[j], pts[j+1], pts[min(j+2,len(pts)-1)]
        for i in range(steps):
            t = i / steps
            path.append(b + .5*t*((c-a) + t*((2*a-5*b+4*c-d)+t*(-a+3*b-3*c+d))))
    return [*path, pts[-1]]


def vine(pts, widths, mat, n=8, steps=3, edge=None):
    path = spline(pts, steps)
    if isinstance(widths, list):
        radii = []
        for l, r in zip(widths, widths[1:]):
            radii += [tuple(a+(b-a)*i/steps for a,b in zip(pair(l),pair(r))) for i in range(steps)]
        widths = [*radii, widths[-1]]
    sweep(path, widths, mat, n, edge)


def lamp(c, normal, r, glass=AMBER, n=14):
    p, d = V(c), V(normal).normalized()
    lathe(p, [(-.38*r, .91*r), (0,r), (.18*r, .91*r), (.25*r,.84*r)], GOLD, n, d)
    orb(p + d*(.22*r), (.78*r,.78*r,.39*r), glass, n, 5, d)


def eye(center, normal, r, slit=False):
    c, d = V(center), V(normal).normalized()
    orb(c - .1*r*d, (1.35*r,1.35*r,.71*r), DARK, 22, 10, d)
    ring(c+.33*r*d, d, 1.06*r, .136*r, GOLD, 28)
    orb(c+.4*r*d, (r,r,.63*r), AMBER, 24, 10, d)
    gaze = (d + .29*F).normalized()
    orb(c+.4*r*d+.5*r*gaze, (.65*r, (.235 if slit else .50)*r, .23*r), DARK, 18, 8, gaze, U)
    orb(c+.4*r*d+.7*r*gaze+.34*r*U-.21*r*X, .153*r, LIGHT, 10, 6)


def pinion(c, normal, r, spokes=8):
    """A little radial enamel movement set into the larger case."""
    d, p = V(normal).normalized(), V(c)
    a = d.cross(U).normalized()
    b = d.cross(a)
    lathe(p, [(-.4*r,.91*r), (-.04*r,r), (.04*r,.98*r), (.105*r,.82*r)], DARK, 24, d)
    for ratio, thick in [(1, .066), (.69,.038)]:
        ring(p+.09*r*d, d, r*ratio, r*thick, GOLD)
    for j in range(spokes):
        t = tau*j/spokes
        v = a*cos(t)+b*sin(t)
        sweep([p+.14*r*d+v*s*r for s in (.29, .58, .85)],
              [(.048*r,.038*r),(.086*r,.048*r),(.036*r,.038*r)], GOLD, 5, v.cross(d))
    lamp(p+.14*r*d, d, .365*r)


def petal(points, w, mat, edge, spine=True, n=8):
    """An embossed, double-curved feather or leaf, with a raised central rib."""
    p = list(map(V, points))
    edge = V(edge).normalized()
    normal = (p[-1]-p[0]).cross(edge).normalized()
    if normal.z < -.01 or (abs(normal.z) < .01 and normal.y < 0):
        normal = -normal
    widths = [(.33*w,.23*w),(.86*w,.33*w),(w,.31*w),(.7*w,.215*w),(.036*w,.021*w)]
    sweep(p, widths, mat, n, edge)
    if spine:
        sweep([pt + normal*ab[1] for pt,ab in zip(p,widths)], [w*t for t in (.05,.077,.063,.045,.006)], GOLD, 5)


def blossom(c, r, mat=BLOOM):
    p = V(c)
    for i in range(5):
        a = tau * i/5
        d = V((cos(a), sin(a), 0))
        orb(p+d*.55*r, (.31*r, .19*r, .53*r), mat, 7, 4, d, d.cross(U))
    lamp(p+U*.10*r, U, .38*r, AMBER, 8)


def hoof(p, r, mat=SEA, toes=3):
    p = V(p)
    lathe(p, [(0,(.76*r,.93*r)),(.10*r,(.94*r,1.09*r)),(.36*r,(r,1.2*r)),(.78*r,(.89*r,.95*r)),(1.15*r,.48*r)],
          lambda i, j: GOLD if i==0 else mat, 16, power=.73)
    for j in range(toes):
        x = (j-(toes-1)/2)*1.51*r/toes
        orb(p+V((x,1.01*r - .19*abs(x), .3*r)), (.68*r/toes, .41*r,.29*r), GOLD, 9, 5)


def bristleback():
    # A fan of interlocking willow shields lifts over the creature's spine.
    orb((0,-.25,1.03), (1.17,1.21,.92), DARK, 30, 15)
    lathe((0,-.25,.89),[(-.75,(.343,.334)),(-.59,(.857,.821)),(-.37,(1.115,1.163)),
          (-.22,(1.19,1.231)),(-.167,(1.196,1.244)),(.13,(1.161,1.231)),(.331,(1.06,1.051))],
          lambda i,j: GOLD if i==3 else SEA,32)
    for j in range(7):
        pitch = -1.12 + .29*j
        count = 9 + j%2
        for k in range(count):
            angle = (k-.5*(count-1)) * 2.91/(count-1)
            points = []
            for f in (0, .24,.5,.76,1):
                t = pitch + .615*f
                a = angle*(1+.08*f)
                h = .835 + .325*f + .085*sin(pi*f)
                points.append((1.27*sin(a)*h*(.32+.68*cos(t)), -.19-1.21*sin(t)*h, .99+1.21*cos(a)*cos(t)*h))
            petal(points, .237, [SEA,SEA,JADE,SEA,OXIDE][(k+j*2)%5], V((cos(angle), 0,-sin(angle))))
    for s in SIDES:
        sweep([(s*.923,.365,.927),(s*1.419,.365,.927)], [.309,.226],DARK,18)
        pinion((s*1.451,.365,.927),(s,.105,0),.278)
        for i in range(3):
            x = .17+i*.268
            blossom((s*x,-.31 + .14*i,2.385-.325*x*x), .146-.009*i, BLOOM if i%2 else IVORY)
        for front in [True,False]:
            z = .56 if front else -.69
            x = s*(.804 if front else .925)
            part(("Fore" if front else "Hind")+side(s),(x,z,.723))
            orb((x,z,.509),(.277,.31,.41),DARK)
            ring((x,z,.39),U,.257,.064)
            hoof((x,z+.094,0),.31)
            use("Body")
    for j in range(-6,7):
        a = j*.224
        path = [(sin(a)*r,-.25-cos(a)*r,h) for r,h in [(1.02,1.48),(1.273,1.365),(1.394,1.183),
                (1.411,.952),(1.421,.728+.087*(j%2))]]
        petal(path,.197,[JADE,SEA,SEA,OXIDE][j%4], V((cos(a),sin(a),0)))
    pinion((0,-1.653,.874),(0,-1,-.157),.262)
    part("Head",(0,.62,1.13))
    lathe((0,1.04,1.08), [(-.58,(.53,.54)),(-.21,(.855,.74)),(.10,(.864,.69)),(.36,(.672,.515)),
          (.55,(.431,.389)),(.70,(.335,.26)),(.937,(.196,.161)),(1.04,(.126,.092))], IVORY, 32, F)
    for s in SIDES:
        v = V((s*.61,1.01,1.64))
        orb(v,(.278,.273,.127),GOLD,18,8,F)
        orb(v+.07*F,(.214,.205,.08),OXIDE,18,7,F)
        for j in range(3):
            x = .6 - .136*j
            petal([(s*(x-.068+.043*i),1.38-.10*i,1.38+.087*i+.068*j) for i in range(5)], .147, SEA, X)
        eye((s*.424,1.535,1.244),(s*.49,.868,.16),.139)
        vine([(s*.189,1.642,1.351),(s*.336,1.562,1.463),(s*.53,1.431,1.46),
              (s*.660,1.335,1.377)],[.014,.034,.027,.007],GOLD)
        for j in range(3):
            c = V((s*(.54-.047*j),1.446+.05*j,.981-.116*j))
            sweep([c,c+V((s*.288,.12,-.04)),c+V((s*.537,.038,-.081-.04*j))],[.016,.012,.003], GOLD,6)
            orb(c,.035,OXIDE,8,5)
    orb((0,2.065,1.117),(.222,.177,.164),DARK,22,11)
    for s in SIDES:
        ring((s*.081,2.23,1.127), F,.039,.0095,GOLD,12)
    petal([(0,1.832-.224*i,1.31+.219*i-.024*i*i) for i in range(5)],.218,SEA,X)
    lamp((0,1.48,1.571),(0,.65,.76),.105)




def cupola(p, r, mat=SEA):
    p = V(p)
    lathe(p, [(z*r,w*r) for z,w in [(0,1.12),(.14,1.1),(.21,.88),(.41,.76),
           (.66,.39),(.83,.21),(1.26,.08)]], lambda i, j: GOLD if i in (0,5) or j%6==0 else mat, 24)
    orb(p+1.26*r*U,.156*r,AMBER,10,5)


def terrace(height, radius, n, wall, roof):
    # Copper awnings over a colonnade, with a warm pane in each arch.
    c = V((0,-.245,height))
    w, d = radius
    t = w*.22
    lathe(c,[(-.24*t,(w,d)),(0,(w,d)),(wall,(.94*w,.94*d))],lambda i,j: GOLD if i==0 else DARK, 40)
    for i in range(n):
        theta = tau*i/n
        direction = V((sin(theta), cos(theta),0))
        edge = V((cos(theta), -sin(theta),0))
        base = c+V((sin(theta)*w,cos(theta)*d,0))
        width = pi*w/n * .62
        lathe(base,[(0,(width,.037)),(.52*wall,(width,.043)),(.68*wall,(.82*width,.04)),
               (.784*wall,(.52*width,.021)),(.81*wall,(.07*width,.009))],AMBER,10,edge=edge,power=.64)
        trim = base + .044*direction
        sweep([trim, trim+.84*wall*U],.014, GOLD,6)
        sweep([trim+.38*wall*U+edge*width, trim+.38*wall*U-edge*width],.014, GOLD,6)
        a = theta + pi/n
        pillar = c + V((sin(a)*w,cos(a)*d,0))
        lathe(pillar,[(0,.053),(.036,.057),(.066,.038),(.77*wall,.038),(.897*wall,.067),(wall,.081)],GOLD,8)
    # Make a separate pleat for each bay to catch the long grazing highlight.
    rows = []
    for z, width, fold in [(0,1.2,1),(.046,1.216,1),(.097,1.12,.72),(.194,.926,.37),(.243,.90,0)]:
        row = []
        for j in range(n*6):
            theta = tau*j/(n*6)
            rib = cos(pi*j/3)
            r = width+.023*fold*rib
            row.append(c + V((r*w*sin(theta), r*d*cos(theta),wall+z+.043*fold*rib)))
        rows.append(row)
    loft(rows,lambda i,j: GOLD if i==0 or j%6==0 else roof)
    ring(c+U*(wall+.233),U,(.908*w,.908*d),.021,GOLD,40)


def tortoise():
    orb((0,-.117,.838),(1.34,1.305,.514),DARK,28,13)
    lathe((0,-.192,.76),[(-.215,(.94,1.02)),(-.097,(1.28,1.34)),(.132,(1.44,1.37)),(.236,(1.399,1.325)),
                                  (.425,(1.016,1.049))],lambda i,j: GOLD if i==2 else SEA, 40)
    terrace(1.106,(1.249,1.28),20,.327,OXIDE)
    terrace(1.666,(.828,.792),14,.287,SEA)
    terrace(2.136,(.414,.433),9,.215,OXIDE)
    cupola((0,-.245,2.598),.444)
    for s in SIDES:
        for i in range(3):
            p = V((s*(1.09-.27*i),-.50-.194*i,1.532+.33*i))
            lathe(p,[(-.239,.114),(0,.104),(.37,.082),(.397,.104),(.479,.108),(.514,.082)],DARK,14)
            for h in (.037,.286,.409,.476):
                ring(p+h*U,U,.096,.016)
        for front in (True,False):
            z = .674 if front else -.987
            x = s*(1.007 if front else .945)
            part(("Fore" if front else "Hind")+side(s),(x,z,.923))
            c = V((x,z,0))
            lathe(c,[(0,.34),(.106,.395),(.216,.383),(.644,.298),(.814,.354),(1.011,.217)],
                  lambda i,j: GOLD if i in [1,3] else DARK,16,power=.48)
            for j in range(3):
                for k in range(5):
                    a = (k-2)*.685 + .232*(j%2)
                    d = V((s*sin(a), cos(a),0))
                    q = c + d*(.343-.017*j)+U*(.288+.174*j)
                    orb(q,(.151,.15,.068), SEA if j%2 else OXIDE, 10,6,d,U)
                    orb(q+d*.068+.033*U,.028,GOLD,8,4)
            for j in range(3):
                orb(c+V((.23*(j-1),.352,.112)),(.112,.159,.108),IVORY,12,7)
            pinion(c + V((s*.295,0,.844)),(s,.14,0),.245)
            use("Body")
    part("Head",(0,.859,1.09))
    lathe((0,1.383,1.036),[(-.66,.361),(-.34,.398),(-.07,(.54,.455)),(.18,(.53,.421)),
         (.361,(.42,.305)),(.538,(.25,.17)),(.616,(.164,.074))],SEA,28,F)
    for s in SIDES:
        eye((s*.382,1.687,1.148),(s*.614,.769,.178),.109)
        vine([(s*.182,1.884,1.244),(s*.341,1.74,1.347),(s*.481,1.513,1.371),
              (s*.461,1.272,1.344)], [.026,.061,.072,.013],GOLD)
        for j in range(3):
            orb((s*(.428+.025*j),1.564-.165*j,.944),(.064,.127,.119),OXIDE,12,7)
    orb((0,1.681,.88),(.381,.326,.118),IVORY)
    vine([(-.374,1.729,.913),(0,2.002,.956),(.374,1.729,.913)],.025,DARK)
    lamp((0,1.727,1.346),(0,.55,.84),.12)
    for j in range(3):
        ring((0,1.157-.135*j,1.05),F,.396-.015*j,.046,GOLD if j%2 else OXIDE)


def whale():
    # The classroom lights curve upwards along the ribs as the tail rises.
    hull = [(0,1.63,1.23), (0,1.21,1.18), (0,.609,1.185), (0,.069,1.186),
            (0,-.486,1.191), (0,-.879,1.245), (0,-1.274,1.381), (0,-1.54,1.55)]
    spans = [(.41,.21),(.923,.548),(1.099,.735),(1.02,.727),(.844,.60),
             (.631,.51),(.442,.42),(.301,.274)]
    vine(hull, spans, BLUE, 36, 3, X)
    for s in SIDES:
        for j in range(6):
            z = .537 - j*.288
            x = 1.111-.039*j-.0144*j*j
            d = V((s,-.094-.097*j,.074)).normalized()
            c = V((s*x,z,1.284+.037*j))
            lathe(c,[(-.184,(.172,.139)),(-.044,(.174,.135)),(.008,(.166,.127)),(.021,(.144,.112))],
                  DARK,16,d,U,.61)
            lathe(c,[(0,(.153,.12)),(.039,(.142,.102)),(.041,(.131,.089))],GOLD,16,d,U,.61)
            lathe(c,[(.039,(.124,.084)),(.056,(.12,.083))],AMBER,12,d,U,.54)
            sweep([c+.055*d-.124*U, c+.055*d+.124*U],.012,GOLD,6)
            sweep([c+.055*d-.09*F, c+.055*d+.09*F],.013,GOLD,6)
        for j in range(4):
            z = -1.28 + .374*j
            w = (1-(z/.97)**2*.247)*.85
            petal([(s*w*.56,z+.047,1.370+.13*j),(s*w*.65,z,1.656+.021*j),
                   (s*w*.5,z-.237,1.81),(s*w*.36,z-.435,1.838),(s*w*.23,z-.634,1.785)],
                  .152,SEA if j%2 else BLUE,X)
        vine([(s*1.091,.692,1.043),(s*1.042,.127,1.07),(s*.849,-.502,1.11),
             (s*.534,-1.029,1.209),(s*.314,-1.424,1.419)],.032,GOLD)
        pinion((s*1.073,.504,.966), (s,.033,0),.216)
        part("Wing"+side(s),(s*.91,.495,.983))
        for j in range(5):
            a = j*.163
            p = [(s*.88,.54,.893),(s*1.083,.566-a*.39,.706),(s*(1.491-a*.27),.431-a*.82,.409),
                 (s*(1.891-a*.456),.052-a,.226),(s*(2.012-a*.72),-.431-a*.813,.133+.21*a)]
            petal(p,.164-.011*j, SEA if j%2 else BLUE, F)
        use("Body")
    part("Head",(0,.782,1.14))
    lathe((0,1.236,1.232),[(-.721,(1.044,.709)),(-.464,(1.085,.728)),(-.225,(1.026,.669)),
          (.148,(.92,.555)),(.575,(.716,.375)),(.781,(.48,.257)),(.872,(.21,.151)),(.898,(.05,.058))],
          BLUE,36,F)
    # Ivory ventral pleats meet a continuous brass lip.
    for j in range(-9,10):
        u = j/9
        path = [(u*.81,-.142,.727+.211*u*u),(u*.957,.795,.423+.344*u*u),
                (u*.915,1.386,.431+.448*u*u),(u*.696,1.755,.649+.321*u*u),
                (u*.508,1.951,.882+.199*u*u),(u*.239,2.082,1.127+.05*u*u)]
        vine(path,[.04,.116,.10,.079,.052,.024],IVORY,8,3)
    for s in SIDES:
        vine([(0,2.131,1.158),(s*.476,2.026,1.121),(s*.723,1.786,1.033),
              (s*.934,1.355,.937),(s*1.043,.864,.81)],.039,DARK,9)
        vine([(0,2.14,1.199),(s*.478,2.035,1.166),(s*.731,1.788,1.075),
              (s*.948,1.357,.977),(s*1.047,.864,.843)],.019,GOLD,7)
        eye((s*.836,1.611,1.308),(s*.791,.614,.131),.132)
        vine([(s*.642,1.794,1.394),(s*.812,1.587,1.482),
              (s*.933,1.227,1.534),(s*1.002,.961,1.524)],[.011,.044,.041,.009],GOLD)
        for j in range(4):
            a = j*.18
            for k in range(3):
                p = (s*(.182+.103*k),1.823-a,1.626+.071*j-.043*k)
                orb(p, .041-.005*k, GOLD if (k+j)%3 else IVORY,9,6)
    lamp((0,1.802,1.592),(0,.685,.711),.139)
    part("Tail",(0,-1.27,1.37))
    vine([(0,-1.24,1.366),(0,-1.548,1.584),(0,-1.731,1.933),(0,-1.874,2.148)],
         [(.434,.374),(.322,.305),(.239,.217),(.352,.184)], BLUE,22,4,X)
    for j in range(3):
        ring((0,-1.49-.083*j,1.531+.137*j),(0,-.72,1), .331-j*.04,.021,GOLD)
    for s in SIDES:
        for j in range(5):
            a = j*.157
            petal([(0,-1.805,2.015),(s*.331,-1.62-a*.572,2.171),(s*.704,-1.53-a,2.295),
             (s*1.033,-1.777-a*.764,2.388),(s*(1.179-a*.435),-2.216-a*.432,2.647-.157*a)],
              .136,SEA if j%2 else BLUE,F)


def bell(p, r):
    q = V(p)
    lathe(q,[(r*z,r*w) for z,w in [(0,.969),(.11,1),(.196,.91),(.365,.67),
              (.913,.586),(1.228,.391),(1.317,.159)]], lambda i,j: OXIDE if i==1 else GOLD, 18)
    orb(q-.119*r*U,.327*r,AMBER,10,6)
    ring(q+.146*r*U,U,.956*r,.067*r,OXIDE,16)
    ring(q+.925*r*U,U,.555*r,.058*r)


def mileworm():
    # The arch of the sleeping road and its pitched, concentric brass joints.
    vine([(0,1.39,1.08),(.072,.534,1.06),(-.19,-.341,1.16),(-.169,-1.36,.74),(.1,-1.994,.538)],
         [.469,.495,.509,.366,.177],DARK,16,3)
    for j in range(6):
        v = j/5
        x, z, r = .19*cos(5*v+.85), .885-.54*j, .709-.233*v**1.88
        y = 1.036 +.235*sin(pi*1.36*v)-.258*v
        c = V((x,z,y))
        part(f"Segment{j+1}", c)
        lathe(c,[(-.422,.486*r),(-.355,.886*r),(-.226,.984*r),(-.149,1.041*r),(.031,1.115*r),
            (.147,1.08*r),(.255,.958*r),(.354,.823*r),(.416,.444*r)], lambda i,k: [DARK,GOLD,SEA,JADE,JADE,SEA,GOLD,DARK][i],
            30,F)
        for s in SIDES:
            p = c + V((s*r, 0,.16*r))
            axis = V((s,0,.16)).normalized()
            lathe(p,[(-.21*r,.362*r),(.105*r,.365*r),(.152*r,.321*r)],SEA,16,axis)
            lamp(p+.139*r*axis,axis,.266*r)
            ring(p+.137*r*axis,axis,.343*r,.025,GOLD,16)
            for k in range(4):
                theta = .65+.247*k
                d = V((s*cos(theta), 0,sin(theta)))
                orb(c+d*1.124*r,.043,IVORY if k%2 else GOLD,7,4)
            leg = V((x+s*.49,z+.12,.035))
            vine([c+X*(s*.61*r),leg+.414*U-.12*F,leg+.223*U],[.134,.14,.099],DARK,10,2)
            hoof(leg,.172,OXIDE,2)
        if j in (1,3):
            blossom(c+U*r*1.105,.166)
        use("Body")
    part("Head",(0,1.133,1.144))
    orb((0,1.415,1.213),(.719,.592,.759),SEA,26,13)
    orb((0,1.685,1.155),(.621,.429,.565),JADE,24,13)
    for s in SIDES:
        eye((s*.342,2.009,1.186),(s*.33,.943,.039),.176)
        for j in range(3):
            orb((s*(.354+.071*j),1.982-.054*j,.988-.037*j),.047,OXIDE,9,5)
        vine([(s*.319,1.422,1.799),(s*.417,1.65,2.246),(s*.715,1.793,2.526),
              (s*.945,1.916,2.455),(s*.991,1.982,2.305)],[.083,.052,.032,.024,.022], GOLD,10,5)
        ring((s*.985,1.982,2.279),F,.061,.019,GOLD,16)
        bell((s*.985,1.982,2.012),.166)
        for j in range(4):
            u = .157*j
            petal([(s*(.41-u*.32),1.6,1.55+u*.34),(s*(.597-u*.27),1.492,1.632+u*.41),
                 (s*(.778-u*.33),1.253,1.651+u*.55),(s*(.814-u*.433),1.074,1.654+u*.71),
                 (s*(.732-u*.411),.842,1.743+u*.792)],.122,SEA if j%2 else JADE,U)
    pinion((0,1.99,1.524),(0,.872,.499),.148)
    vine([(-.123,2.062,.984),(0,2.103,.936),(.123,2.062,.984)],[.011,.023,.011],DARK)
    for i in (-1,0,1):
        orb((.196*i,1.753,.621+.071*abs(i)),(.144,.147,.219), IVORY,12,7)


def heron():
    orb((0,-.23,1.86),(.573,.917,.52), DARK,26,13)
    orb((0,.159,1.87),(.497,.622,.532), SEA,24,13)
    for j in range(-4,5):
        a = j/4
        petal([(.265*a,-.693,1.971),(.354*a,-.928,1.949),(.392*a,-1.237,1.814),
               (.405*a,-1.546+.142*a*a,1.672),(.392*a,-1.947+.373*a*a,1.611)],
               .102, DARK if j%2 else SEA,X)
    # Long hooked neck and throat, spiralled brass sheathing at the collar.
    neck = [(0,.311,2.044),(0,.736,2.288),(0,.749,2.546),
            (0,.43,2.878),(0,.395,3.148),(0,.693,3.415)]
    vine(neck,[.361,.301,.231,.179,.163,.232],DARK,22,6,X)
    vine([(0,.701,1.93),(0,.979,2.276),(0,.941,2.55),(0,.588,2.879),(0,.523,3.07),(0,.685,3.29)],
         [(.264,.123),(.228,.107),(.135,.061),(.109,.043),(.057,.031),(.049,.031)],IVORY,16,6,X)
    for j in range(4):
        ring((0,.764-.04*j,2.435+.069*j),(0,-.491,.831),.261-.011*j,.019,GOLD,24)
    pinion((0,.812,1.838),(0,1,-.143),.185)
    for s in SIDES:
        for j in range(3):
            x = .14*j
            petal([(s*.146,.668,2.343),(s*(.19+x*.6),.766-x*.322,2.184),
                   (s*(.29+x*.718),.706-x*.593,1.961),(s*(.312+x*.612),.624-.93*x,1.708),
                   (s*(.28+x*.485),.534-x,1.485)],.108,SEA if j==1 else DARK,X)
        # Stilt legs, reverse knees and three widely splayed toes.
        z = .23*s
        hock = V((s*.379,-.257+z,.808))
        foot = V((s*.45,.286+z,.094))
        for a,b0 in [(V((s*.294,.057+z,1.716)),hock),(hock,foot)]:
            delta = b0-a
            sweep([a,a+delta*.18,a+delta*.82,b0],[.079,.057,.043,.061],DARK,12)
            for t in (.11,.78,.861):
                ring(a+delta*t,delta,.061 if t!=.11 else .074,.014,GOLD,12)
        orb(hock,.114,OXIDE,14,8)
        lamp(hock+X*s*.09,(s,0,0),.079)
        for j in range(-1,2):
            vine([foot, foot+V((.124*j,.115,-.026)),foot+V((.266*j,.397-.161*abs(j),-.057)),
                  foot+V((.336*j,.472-.174*abs(j),-.052))],[.059,.047,.028,.008],GOLD,8,2)
        sweep([foot,foot+V((.061*s,-.232,-.057))],[.046,.018],DARK,9)
        vine([(s*.346,-.021,1.628),(s*.332,-.095,1.445),(s*.37,-.149+z,.978)],
             [.174,.138,.079],DARK,12,3)
        for j in range(3):
            for k in (-1,1):
                x = .39 + .062*k
                vine([(s*x,-.12+z,1.194),(s*x,-.179+z,.969),(s*(x+.064*k),-.237+z,.827-.076*j)],
                     [.056,.081,.014],IVORY,7,2)
        # The train is carried in a sling, it does not run along the ground.
        for y in (-.638,.639):
            vine([(s*.375,.13,1.693),(s*.366,y*.524,1.214),(s*.243,y,.637),
                  (s*.20,y,.331)],[.038,.033,.022,.037],OXIDE,7,2)
        part("Wing"+side(s),(s*.355,.113,2.03))
        pinion((s*.55,.314,2.044),(s*.611,.777,.147),.212)
        for j in range(13):
            v = j/12

            # The trailing quills spread with the wind, edged in gold.
            p = [(s*(.459+.19*v),.167-.277*v,2.138-.12*v),
                 (s*(.83+.148*v),.257-.778*v,2.473-.45*v),
                 (s*(1.174+.164*v),.174-1.164*v,2.593-.66*v),
                 (s*(1.567-.034*v),.048-1.376*v,2.572-.948*v),
                 (s*(2.134-.643*v*v),-.137-1.748*v,2.794-1.366*v)]
            petal(p,.155-.041*v,DARK if j%3 else SEA,V((0,.85,.68)))
        for j in range(9):
            v = j/8
            p = [(s*.454,.266-.434*v,2.158),(s*.62,.31-.546*v,2.365),
                 (s*.884,.377-.812*v,2.55-.122*v), (s*1.108,.286-1.074*v,2.671-.398*v),
                 (s*(1.46-.34*v),.22-1.32*v,2.74-.76*v)]
            petal(p,.145, SEA if j%2 else DARK,V((0,1,.47)))
        use("Body")
    lathe((0,0,.522),[(-.216,(.255,.834)),(-.167,(.259,.838)),(.128,(.211,.821)),
          (.159,(.246,.848)),(.221,(.191,.775))],lambda i,j: [GOLD,OXIDE,GOLD,SEA][i],20,power=.23)
    for s in SIDES:
        for j in range(7):
            p = (s*.224,(j-3)*.204,.534)
            lathe(p,[(-.03,(.088,.079)),(.021,(.088,.079))],AMBER,12,X,U,.412)
        for y in (-.603,.596):
            orb((s*.174,y,.309),.08,DARK,10,7)
    lamp((0,.803,.544),F,.126)
    part("Head",(0,.521,3.312))
    orb((0,.747,3.459),(.286,.434,.235),DARK,24,14)
    for s in SIDES:
        eye((s*.231,.901,3.492),(s*.813,.531,.144),.082)
        for j in range(4):
            a = j*.075
            petal([(s*.132,1.048,3.545),(s*.216,.765,3.611),
                  (s*(.16+a),.428,3.672-a*.227),(s*(.21+a),.083,3.608-a*.428),
                  (s*(.17+a),-.312-.76*a,3.511-.837*a)],.073,SEA if j%2 else DARK,X)
        vine([(s*.079,1.167,3.504),(s*.221,.977,3.572),(s*.261,.604,3.584),
              (s*.162,.216,3.612)],[.006,.024,.019,.005],GOLD)
    for j in (-1,1):
        y = 3.414
        sweep([(0,.941,y+.057*j),(0,1.179,y+.052*j),(0,1.821,y+.019*j-.064),
               (0,2.14,y+.004*j-.128)],[(.186,.067),(.148,.059),(.054,.018),(.004,.005)],
              GOLD if j==1 else OXIDE,12,X)


def pagoda(top, r, inverted=False):
    def height(t):
        return V(top)+U*(-t if inverted else t)*r
    def wall(z, w, h):
        c = height(z)
        d = -U if inverted else U
        lathe(c,[(0,r*w),(.93*r*h,.97*r*w),(h*r,.84*r*w)],AMBER,12,d,power=.43)
        for j in range(12):
            a = tau*j/12
            loc = c + r*w*V(tuple(math.copysign(abs(t)**.429,t) for t in [cos(a),sin(a),0]))
            sweep([loc,loc+d*(h*r)],.061*r,GOLD if j%3 else DARK,5)
        lathe(c,[(h*r,w*r*1.43),((h+.12)*r,w*r*1.48),((h+.242)*r,w*r*1.027),
           ((h+.44)*r,w*r*.614)],lambda i,j: GOLD if i==0 else SEA,16,d,power=.53)
        for j in range(4):
            a = (j+.5)*tau/4
            v = V((cos(a),sin(a),0))
            vine([height(z+h+.364)+r*w*.946*v,height(z+h+.167)+r*w*1.499*v,
                 height(z+h+.28)+r*w*1.984*v],[.095*r,.064*r,.021*r],GOLD,6,2)
    d = -U if inverted else U
    lathe(height(0),[(0,.67*r),(.166*r,.919*r),(.273*r,.93*r)],DARK,12,d,power=.44)
    wall(.268,.742,.728)
    wall(1.35,.453,.541)
    lathe(height(2.291),[(0,.27*r),(.114*r,.227*r),(.61*r,.024*r)],GOLD,12,d)
    orb(height(2.726),.094*r,AMBER,9,5)


def manta():
    orb((0,.146,1.16),(.796,1.145,.467), DARK, 30,15)
    orb((0,.084,1.365),(.777,1.12,.316), SEA,28,14)
    for j in range(-5,6):
        a = j/5
        p = [(a*.547,.97,1.412),(a*.695,.567,1.508),(a*.571,.117,1.688-.176*a*a),
             (a*.32,-.796,1.533-.144*a*a),(a*.124,-1.683,1.263)]
        petal(p,.131, IVORY if j%2 else SEA, X)
    for s in SIDES:
        for j in range(3):
            a = j/3
            vine([(s*.321,.216-.366*a,.864),(s*(.74-.21*a),-.352-.321*a,.44+.03*a),
                  (s*(.65-.234*a),-1.144-.411*a,.314+.148*a),(s*.23,-1.846-.42*a,.717+.131*a),
                  (s*(.259+.482*a),-2.474-.216*a,.957+.146*a)],[.061,.042,.026,.019,.006],
                 GOLD if j==1 else SEA,7,4)
        part("Wing"+side(s),(s*.446,.086,1.258))
        # Each sheet has a gold leading edge, pleats and a curled tip.
        def point(t,v,top=True):
            x = .218 + 2.79*t
            w = (1-t)**.695
            z = (.026-.312*t+.132*sin(pi*t)) + w*(1.231*v-.27) + .188*sin(t*pi)*v
            ripple = (.049*cos(tau*v*4-.61*t)+.016*cos(tau*v*8))*w
            h = 1.23 + .333*sin(5.62*t) + 1.29*t**4 + (.185*v*v+.157*v)*w + .032*sin(2*pi*t)
            return V((s*x,z,h+ripple + (.022+.086*w)*(1 if top else -1)))
        rows=[]
        for i in range(26):
            t = .997*i/25
            rows.append([point(t,k/28-1) for k in range(57)]+[point(t,k/28-1,False) for k in range(56,-1,-1)])
        loft(rows,lambda i,j: GOLD if j in (56,113) else (SEA if j in (59,60,61,62,109,110,111) else IVORY))
        for j in range(9):
            v = j/4-1
            curve = [point(.997*i/20,v) for i in range(21)]
            sweep(curve,.032 if j in (0,8) else .014,GOLD,6)
        for j in range(8):
            c = point(.238+.069*j,.76)
            lamp(c,U,.066-.003*j,AMBER,12)
        home = point(.319,-.17)
        orb(home,(.503,.59,.182),SEA,18,8)
        pagoda(home+.104*U,.295)
        for j in range(5):
            a = j*1.361
            blossom(home+V((.34*cos(a),.44*sin(a),.134)),.107,BLOOM if j%2 else JADE)
        use("Body")
    part("Head",(0,.683,1.193))
    orb((0,1.005,1.258),(.808,.455,.321),IVORY,26,12)
    orb((0,1.086,1.331),(.756,.372,.326),SEA,26,13)
    for s in SIDES:
        eye((s*.572,1.347,1.428),(s*.588,.733,.344),.115)
        vine([(s*.423,1.254,1.177),(s*.818,1.629,1.138),(s*1.044,1.866,1.327),
            (s*1.204,1.957,1.667),(s*1.231,1.926,1.875)],
             [(.164,.129),(.158,.118),(.114,.073),(.076,.041),(.009,.008)],IVORY,14,4,X)
        vine([(s*.317,1.361,1.148),(s*.756,1.687,1.222),(s*.971,1.905,1.386),
            (s*1.181,1.975,1.691),(s*1.231,1.926,1.875)],[.038,.031,.025,.018,.004],GOLD,8,4)
        vine([(s*.195,1.448,1.363),(s*.372,1.38,1.531),(s*.586,1.203,1.57),
              (s*.717,.986,1.498)],[.014,.041,.032,.009],GOLD)
    pinion((0,1.304,1.583),(0,.552,.788),.167)
    vine([(-.343,1.429,1.164),(0,1.466,1.132),(.343,1.429,1.164)],[.061,.08,.061],DARK)


def stag():
    # Open joints and gold greaves distinguish the eaves stag's long legs.
    lathe((0,0,1.509),[(-1.109,.172),(-.982,.373),(-.743,.519),(-.31,(.438,.443)),
             (.087,(.431,.423)),(.464,(.481,.527)),(.683,(.419,.49)),(.777,.25)],IVORY,28,F)
    vine([(0,.36,1.639),(0,.61,1.94),(0,.783,2.29),(0,.96,2.48)],
         [(.461,.44),(.352,.411),(.283,.293),(.249,.211)],IVORY,22,5,X)
    petal([(0,-.838,1.614),(0,-1.04,1.681),(0,-1.149,1.798),(0,-1.207,1.952),(0,-1.172,2.074)],
         .173,SEA,X)
    for s in SIDES:
        for j in range(3):
            x=.16+j*.103
            v=j/3
            petal([(s*x,.551-.331*v,2.161),(s*(x+.116),.394-.39*v,2.13-.117*v),
                (s*(x+.135),.127-.442*v,2.083-.193*v),(s*(x+.125),-.272-.51*v,1.983-.189*v),
                (s*(x-.043),-.711-.52*v,1.953-.09*v)],.139,SEA if j%2 else IVORY,X)
        for j in range(6):
            q = .047*j
            petal([(s*.137,.837-q,2.515-q),(s*.227,.727-q,2.544-1.78*q),
                (s*.279,.506-1.46*q,2.412-1.88*q),(s*.3,.375-1.466*q,2.368-q*2.29),
                (s*.271,.267-2.084*q,2.395-q*2.67)],.09,SEA if j%2 else IVORY,U)
        for front in [True,False]:
            z = .581 if front else -.72
            x = .364*s
            a = V((x,z,1.488))
            k = V((x*1.12,z+(.021 if front else -.211),.77))
            heel = V((x*1.11,z+(.086 if front else .107),.205))
            part(("Fore" if front else "Hind")+side(s),a)
            orb(a,(.19,.23,.307),IVORY,16,8)
            pinion(a+X*s*.174,(s,0,0),.191)
            for start,end,r,m in [(a,k,.171,IVORY),(k,heel,.099,SEA)]:
                d = end-start
                sweep([start,start+.19*d,start+.4*d,start+.88*d,end],
                       [.75*r,r,.846*r,.57*r,.63*r],m,12)
                for t,ratio in [(.29,.95),(.369,.878),(.862,.60)]:
                    ring(start+t*d,d,ratio*r,.018,GOLD,12)
            orb(k,.118,DARK,14,8)
            lamp(k+(.085*s)*X,(s,0,0),.071)
            lathe((heel.x,heel.y+.062,0),[(0,(.11,.16)),(.067,(.121,.171)),(.168,(.094,.126)),
                 (.256,(.075,.092))],lambda i,j: GOLD if i==0 else DARK,14,power=.73)
            use("Body")
    for j in range(3):
        ring((0,.676-.044*j,2.09-.066*j),(0,.415,.89),(.371+.025*j,.425+.023*j),.031,GOLD if j%2 else SEA)
    pinion((0,1.076,1.913),(0,.881,-.359),.156)
    part("Head",(0,.846,2.437))
    vine([(0,.842,2.591),(0,1.092,2.684),(0,1.32,2.587),(0,1.576,2.438),(0,1.671,2.418)],
          [(.224,.233),(.348,.365),(.286,.281),(.194,.18),(.151,.127)],IVORY,22,4,X)
    orb((0,1.709,2.463),(.157,.104,.088),DARK)
    for s in SIDES:
        eye((s*.247,1.337,2.685),(s*.635,.674,.222),.089,True)
        vine([(s*.094,1.482,2.717),(s*.219,1.345,2.817),(s*.334,1.122,2.826)],
             [.011,.041,.022],GOLD)
        petal([(s*.182,1.033,2.791),(s*.312,.991,2.84),(s*.529,.976,2.905),
               (s*.691,.893,2.984),(s*.817,.835,3.137)], .13,IVORY,U)
    lamp((0,1.354,2.927),(0,.706,.707),.087)
    part("Crown",(0,1.029,2.82),"Head")
    for s in SIDES:
        def branch(points,widths,mat=GOLD):
            vine([(x*s,y,z) for x,y,z in points],widths,mat,9,5)
        branch([(.171,.982,2.788),(.231,.774,3.143),(.672,.641,3.41),(1.209,.662,3.578),
                (1.794,.577,3.715),(2.026,.311,3.982)],[.119,.111,.094,.079,.048,.008])
        branch([(.221,.791,3.107),(.376,.901,3.394),(.377,1.106,3.717),
                (.564,1.036,3.949)],[.081,.056,.038,.007],SEA)
        branch([(.373,1.051,3.617),(.218,1.242,3.779),(.183,1.218,4.043)],[.043,.029,.006])
        branch([(.759,.66,3.444),(.951,.427,3.842),(.941,.202,4.179)],[.073,.052,.006])
        branch([(.925,.454,3.791),(1.141,.522,3.969),(1.298,.392,4.149)],[.043,.027,.006],SEA)
        branch([(1.381,.642,3.61),(1.592,.791,3.81),(1.729,.731,4.153)],[.061,.049,.009])
        branch([(1.681,.596,3.7),(1.901,.868,3.674),(2.198,1.016,3.859)],[.038,.033,.006],SEA)
        for x,y,z,r in [(.913,.656,3.475,.178),(1.631,.61,3.661,.144)]:
            p = V((x*s,y,z))
            for j in range(3):
                ring(p-.05*j*U,F if j%2 else X,.037,.009,GOLD,10,5)
            pagoda(p-.14*U,r,True)
            blossom(p+.056*U,.104,BLOOM)


def cat():
    # Tortoiseshell panels, drawn as individual sunset segments in a smoke case.
    spine = [(0,-1.303,1.138),(0,-1.042,1.264),(0,-.641,1.303),(0,-.121,1.356),
             (0,.462,1.372),(0,.746,1.459),(0,.976,1.578)]
    widths = [(.241,.299),(.546,.452),(.526,.547),(.501,.525),(.589,.601),(.495,.523),(.338,.394)]
    vine(spine,widths,DARK,28,5,X)
    for j in range(7):
        z = -.86 + j*.222
        r = .54+.04*cos(2*pi*j/6)
        h = 1.296+.019*j
        for k in range(-3,4):
            a = k*.531 + .043*sin(j)
            path=[]
            for i in range(5):
                theta = a+.214*sin(.638*i+1.74*j)
                rad = r * (.83+.213*sin(pi*i/4)+i*.023)
                path.append((rad*sin(theta),z+.338-.152*i,h+rad*cos(theta)))
            mat = [DARK, SEA, OXIDE, DARK, GOLD, OXIDE, DARK, OXIDE][(j*4+k*3+j*k)%8]
            petal(path,.154,mat,V((cos(a),0,-sin(a))))
    for s in SIDES:
        for front in (True,False):
            z = (.637 if front else -.834)+s*.111
            top = V((s*.408,z,1.289))
            knee = V((s*.459,z+(-.098 if front else .197),.768))
            ankle = V((s*.482,z+(0 if front else -.148),.441))
            foot = V((s*.496,z+.091,.144))
            part(("Fore" if front else "Hind")+side(s),top)
            vine([top+.207*U,top,knee,ankle,foot],[.166,.259,.184,.119,.146],
                 OXIDE if s*(1 if front else -1)>0 else DARK,15,3)
            pinion(top+s*.243*X,(s,0,0),.209)
            lamp(knee+s*.175*X,(s,0,0),.102)
            for j in range(3):
                ring(ankle+(foot-ankle)*(.159+.23*j),foot-ankle,.137+j*.009,.029,
                     SEA if j==1 else GOLD,14)
            orb(foot,(.226,.278,.161),DARK,16,8)
            for j in range(-1,2):
                pos = foot+V((.116*j,.179-.052*abs(j),-.022))
                orb(pos,(.089,.144,.136),IVORY,12,7)
                sweep([pos+.107*F,pos+.18*F-.081*U],[.042,.005],GOLD,8)
            use("Body")
    ring((0,.801,1.465),(0,1,.376),.522,.082,SEA,28)
    ring((0,.821,1.461),(0,1,.376),.569,.023,GOLD,28)
    ring((0,1.007,.946),F,.086,.019)
    bell((0,1.053,.642),.194)

    part("Tail",(0,-1.133,1.283))
    curl = [(0,-1.145,1.288),(.276,-1.446,1.515),(.484,-1.695,1.911),
            (.496,-1.637,2.354),(.261,-1.537,2.675),(-.208,-1.51,2.747),
            (-.637,-1.448,2.621),(-.846,-1.419,2.384),(-.831,-1.32,2.123),(-.642,-1.39,2.072)]
    vine(curl,[.164,.194,.178,.154,.166,.143,.154,.141,.107,.026],DARK,16,5)
    path = spline(curl,5)
    for i in range(3,39,3):
        d = path[i+1]-path[i-1]
        r = .187-i*.00112
        ring(path[i],d,r,.021,GOLD,15)
        if i%2:
            sweep([path[i], path[i+1],path[i+2],path[i+3]],[r,r+.022,r+.019,r],
                  OXIDE if i%5 else SEA,15)
    orb((-.643,-1.39,2.072),.068,AMBER)
    part("Head",(0,.906,1.636))
    orb((0,1.172,1.782),(.682,.557,.642),DARK,28,14)
    orb((-.279,1.228,1.758),(.407,.499,.514),OXIDE,24,11)
    for s in SIDES:
        # Pinched triangular ears with raised bevels and recessed copper inlays.
        def ear_line(z,y,width,mat):
            pts = [(s*.392,y,2.05+z),(s*.46,y-.017,2.225+z),(s*.596,y-.03,2.497+z),
                   (s*.651,y-.095,2.714+z)]
            sweep(pts,[(.232*width,.148*width),(.204*width,.107*width),(.108*width,.067*width),(.007,.009)],
                  mat,12,X)
        ear_line(0,1.146,1.22,GOLD)
        ear_line(-.031,1.18,1.103,DARK)
        ear_line(-.061,1.237,.851,OXIDE)
        eye((s*.312,1.633,1.829),(s*.38,.927,.041),.164,True)
        orb((s*.132,1.674,1.539),(.209,.144,.158),IVORY,16,8)
        for j in range(3):
            base = V((s*.216,1.779,1.559-.049*j))
            orb(base,.026,DARK,8,5)
            vine([base,base+V((s*.334,.126,.025-.062*j)),
                  base+V((s*.874,.061,.104-.18*j))],[.014,.012,.003],GOLD,6,3)
        for j in range(3):
            pts = [(s*.416,1.431,1.859-.13*j),(s*.577,1.404,1.797-.136*j),
                   (s*.719,1.248,1.783-.157*j),(s*.807,1.03,1.78-.172*j),
                   (s*.912,.917,1.914-.235*j)]
            petal(pts,.113,SEA if j==0 else DARK,U)
        vine([(s*.154,1.712,1.973),(s*.289,1.656,2.074),(s*.47,1.549,2.094),
              (s*.579,1.422,2.16)],[.014,.039,.023,.009],GOLD)
        for j in range(3):
            a = j*.132
            p = [(s*(.062+a),1.42-1.13*a,2.04),(s*(.1+a),1.377-1.16*a,2.216-.17*a),
                 (s*(.128+a),1.241-1.243*a,2.363-.31*a),(s*(.106+a),.984-a,2.401-.32*a),
                 (s*(.167+a),.842-.744*a,2.305-.477*a)]
            petal(p,.099,OXIDE if j==1 else SEA,X)
    orb((0,1.802,1.644),(.104,.063,.059),DARK,14,8)
    pinion((0,1.652,2.136),(0,.795,.564),.139)

def b(p):
    return V((p[0], -p[1], p[2]))


def map_surface(mesh, patches):
    """Arc-length cylinders for each turned piece, with planar end caps."""
    uv = mesh.uv_layers.new(name="Atelier")
    coords = np.empty((len(mesh.loops),2), np.float32)
    tile = .576
    for start, face, count, n, closed in patches:
        points = [mesh.vertices[start+i].co for i in range(count*n)]
        length = max(sum((points[r+j]-points[r+(j+1)%n]).length for j in range(n))
                     for r in range(0,count*n,n))
        # Integer wraps on larger cylinders avoid an exposed texture seam.
        repeat = max(1,round(length/tile)) if length > .42 else length/tile
        distance = [0.]
        for i in range(count if closed else count-1):
            a, c = i*n, ((i+1)%count)*n
            advance = sum((points[a+j]-points[c+j]).length for j in range(n))/n
            distance.append(distance[-1]+advance/tile)
        if closed and distance[-1] > .74:
            distance = [v*round(distance[-1])/distance[-1] for v in distance]
        for i,(v0,v1) in enumerate(zip(distance,distance[1:])):
            for j in range(n):
                u0, u1 = j*repeat/n,(j+1)*repeat/n
                k = mesh.polygons[face].loop_start
                coords[k:k+4] = [(u0,v0),(u0,v1),(u1,v1),(u1,v0)]
                face += 1
        if not closed:
            for cap in (0,1):
                k = mesh.polygons[face+cap].loop_start
                for j in range(n):
                    a = tau*(n-1-j if cap else j)/n
                    coords[k+j] = (repeat*cos(a)/tau,repeat*sin(a)/tau)
    uv.data.foreach_set("uv", coords.ravel())


def ambient(parts):
    """Short range contact shade in bind space, bounded so moving joints stay legible."""
    positions, faces = [], []
    bpy.context.view_layer.update()
    for obj in parts.values():
        start = len(positions)
        positions.extend(obj.matrix_world @ v.co for v in obj.data.vertices)
        faces.extend([start+i for i in p.vertices] for p in obj.data.polygons)
    tree = BVHTree.FromPolygons(positions,faces)
    rays = []
    for i in range(16):
        angle = 2.39996323*i
        t = (i+.5)/16
        rays.append((sqrt(t)*cos(angle),sqrt(t)*sin(angle),sqrt(1-t)))
    for obj in parts.values():
        mesh = obj.data
        layer = mesh.color_attributes.new("Recess",'BYTE_COLOR','POINT')
        center = obj.matrix_world.translation
        for i,vert in enumerate(mesh.vertices):
            normal = vert.normal
            root = center+vert.co+normal*.0016
            a = normal.orthogonal().normalized()
            b0 = normal.cross(a)
            occlusion = 0.
            for x,y,z in rays:
                dist = tree.ray_cast(root,a*x+b0*y+normal*z,.123)[3]
                if dist is not None:
                    occlusion += 1.-dist/.123
            d = occlusion/16
            layer.data[i].color = (1.-.602*d,1.-.643*d,1.-.596*d,1.)
        mesh.color_attributes.active_color = layer


def png(rgb):
    """Pack a small RGB8 texture directly into the GLB, without sidecar files."""
    def chunk(kind,pay):
        return struct.pack(">I",len(pay))+kind+pay+struct.pack(">I",zlib.crc32(kind+pay))
    h,w = rgb.shape[:2]
    pixels = b"".join(b"\x00"+row.tobytes() for row in rgb)
    return (b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">2I5B",w,h,8,2,0,0,0))+
            chunk(b"IDAT",zlib.compress(pixels,9))+chunk(b"IEND",b""))


def patina():
    """Tileable watered enamel, hairline scratches, and rubbed-back casting pits."""
    size = 256
    rng = np.random.default_rng(511581)
    y,x = np.mgrid[0:size,0:size].astype(float)/size
    def noise(n):
        values = rng.standard_normal((n,n))
        def axis(t):
            whole = np.floor(t*n).astype(int)
            u = t*n-whole
            return whole%n, (whole+1)%n, u*u*(3.-2.*u)
        l,r,a = axis(x)
        t,b0,q = axis(y)
        return ((1.-a)*values[l,t]+a*values[r,t])*(1.-q)+((1.-a)*values[l,b0]+a*values[r,b0])*q
    clouds = .389*noise(4)+.271*noise(8)+.235*noise(16)+.19*noise(32)+.151*noise(64)
    grain = noise(256)
    pits = np.clip((noise(128)-1.14)*1.45,0,1)
    hairline = np.clip((np.cos(tau*(93*x+11*y+.311*clouds))-.67)*3,0,1)
    scratch = hairline*np.clip(noise(9),0,1)
    stain = np.clip(.311*clouds+.068*grain+.139*pits,0,1)
    gloss = np.clip(.55+.157*clouds+.082*grain+.27*pits+.21*scratch,.33,1.)
    shade = np.stack((.971-.47*stain,.976-.349*stain,.982-.26*stain),axis=-1)
    orm = np.stack((np.ones_like(gloss),gloss,1.-.58*stain),axis=-1)
    return [png(np.rint(255*tex).astype(np.uint8)) for tex in (shade,orm)]


def inlay(path):
    # Use a shared pair of material maps. Keep the enamel colour, roughness and
    # metallurgy authored per material. Leave the luminous details clear.
    blob = path.read_bytes()
    split = 20+struct.unpack_from('<I',blob,12)[0]
    doc = json.loads(blob[20:split])
    payload = bytearray(blob[split+8:])
    assert not doc.get("textures")
    doc["images"], doc["textures"] = [], []
    for name,data in zip(("Weathering","Surface"),patina()):
        doc["textures"].append({"source":len(doc["images"])})
        doc["images"].append({"name":name,"mimeType":"image/png","bufferView":len(doc["bufferViews"])})
        doc["bufferViews"].append({"buffer":0,"byteOffset":len(payload),"byteLength":len(data)})
        payload.extend(data)
        payload.extend(bytes(-len(payload)%4))
    for mat in doc["materials"]:
        if "emissiveFactor" in mat:
            continue
        pbr = mat["pbrMetallicRoughness"]
        pbr["baseColorTexture"] = {"index":0}
        pbr["metallicRoughnessTexture"] = {"index":1}
        pbr["roughnessFactor"] = min(1.,pbr["roughnessFactor"]*1.91)
    doc["buffers"][0]["byteLength"] = len(payload)
    text = json.dumps(doc,separators=(",",":")).encode()
    text += b" "*(-len(text)%4)
    path.write_bytes(struct.pack("<4sIII4s",b"glTF",2,28+len(text)+len(payload),len(text),b"JSON")
                     +text+struct.pack("<I4s",len(payload),b"BIN\x00")+payload)


def finish(family):
    all_verts = [v for _,_,vs,_,_ in groups.values() for v in vs]
    low = V(tuple(min(p[i] for p in all_verts) for i in range(3)))
    high = V(tuple(max(p[i] for p in all_verts) for i in range(3)))
    size = high-low
    origin = (low+high)/2
    origin.z = low.z
    scale = min(2.3/size.z, 3.99/max(size.x,size.y))
    parts = {}
    for name,(at,parent,verts,faces,mids) in groups.items():
        mesh = bpy.data.meshes.new(name)
        offset = at if name!="Body" else origin
        mesh.from_pydata([b(p-offset)*scale for p in verts], [], faces)
        used = sorted(set(mids))
        for i in used:
            mesh.materials.append(family[i])
        mesh.polygons.foreach_set("material_index", [used.index(m) for m in mids])
        mesh.polygons.foreach_set("use_smooth", [True]*len(mids))
        map_surface(mesh,islands[name])
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        bm.to_mesh(mesh)
        bm.free()
        mesh.update()
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        if name != "Body":
            obj.parent = parts[parent]
            obj.location = b(at - (origin if parent == "Body" else groups[parent][0]))*scale
        parts[name] = obj
    ambient(parts)
    return [round(a*scale,4) for a in (size.x,size.z,size.y)]


def clear():
    for obj in list(bpy.context.scene.objects):
        bpy.data.objects.remove(obj,do_unlink=True)
    for data in [bpy.data.meshes, bpy.data.materials, bpy.data.lights, bpy.data.cameras]:
        for entry in list(data):
            if not entry.users:
                data.remove(entry)


def proof(path, dims, views):
    scene = bpy.context.scene
    scene.render.engine = 'CYCLES'
    scene.cycles.samples = 8
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 3
    scene.render.resolution_x = scene.render.resolution_y = 720
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = 'PNG'
    scene.world.use_nodes = True
    scene.world.node_tree.nodes["Background"].inputs["Color"].default_value = (.44,.51,.66,1)
    scene.world.node_tree.nodes["Background"].inputs["Strength"].default_value = .52
    points = [obj.matrix_world @ vert.co for obj in scene.objects if obj.type == 'MESH'
              for vert in obj.data.vertices]
    bpy.ops.mesh.primitive_plane_add(size=300,location=(0,0,-.001))
    slate = bpy.data.materials.new("Backdrop")
    slate.use_nodes = True
    slate.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value=(.036,.067,.075,1)
    bpy.context.object.data.materials.append(slate)
    center = V((0,0,dims[1]*.48))
    def place(location):
        ob = bpy.context.object
        ob.location = V(location)
        ob.rotation_euler = (center-ob.location).to_track_quat('-Z','Y').to_euler()
        return ob
    for pos,r,color,energy in [((-4,-4,6), 5., (1,.87,.76), 680),((4,-2,3),2,(.48,.82,1),410),
                                ((0,3,4.4), 3.2,(1,.64,.34),760)]:
        bpy.ops.object.light_add(type="AREA")
        ob = place(pos)
        ob.data.size = r
        ob.data.color = color
        ob.data.energy = energy
    bpy.ops.object.camera_add()
    for suffix,angle,altitude in views:
        cam = place(center + V((sin(angle), -cos(angle),altitude))*18)
        scene.camera = cam
        cam.data.type = 'ORTHO'
        cam.data.clip_start = .001
        rotation = cam.rotation_euler.to_matrix()
        extents = [rotation.transposed() @ (p-center) for p in points]
        dx,dy = [(min(v[i] for v in extents),max(v[i] for v in extents)) for i in (0,1)]
        cam.location += rotation @ V((sum(dx)/2,sum(dy)/2,0))
        cam.data.ortho_scale = max(dx[1]-dx[0],dy[1]-dy[0])*1.173
        scene.render.filepath = str(path.with_name(path.stem+suffix+".png"))
        bpy.ops.render.render(write_still=True)


def build(index, fn, render):
    global groups, islands
    clear()
    groups, islands = {}, {}
    part("Body",(0,0,0))
    fn()
    dims = finish(materials())
    path = (EVIDENCE if options.stage else LIBRARY) / f"boss{index}.glb"
    bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLB', export_yup=True,
                              export_animations=False, export_cameras=False, export_lights=False,
                              export_vertex_color="ACTIVE")
    inlay(path)
    blob = path.read_bytes()
    data = json.loads(blob[20:20+struct.unpack_from('<I',blob,12)[0]])
    assert data['scene']==0 and 'cameras' not in data
    assert not any("uri" in x for x in data['buffers'])
    assert not any('compression' in ext for ext in data.get('extensionsUsed', []))
    primitives = [p for m in data["meshes"] for p in m["primitives"]]
    assert all("TEXCOORD_0" in p["attributes"] and "COLOR_0" in p["attributes"] for p in primitives)
    report = dict(file=path.name, plate=501+10*index, sha256=hashlib.sha256(blob).hexdigest(),
                  dimensions=dims, pivots=[node["name"] for node in data["nodes"]],
                  draws=len(primitives), triangles=sum(data["accessors"][p["indices"]]["count"]//3 for p in primitives))
    print("BOSS",report,flush=True)
    (EVIDENCE / f"boss{index}.json").write_text(json.dumps(report,indent=2)+"\n")
    if render:
        clear()
        bpy.ops.import_scene.gltf(filepath=str(path))
        views = [("",.596,.368)]
        if options.angles:
            views.extend([("-front",0,.114),("-top",0,4),("-rear",2.433,.326)])
        proof(EVIDENCE / f"boss{index}.png",dims,views)


if __name__ == "__main__":
    if not bpy.app.background:
        raise RuntimeError("Use a separate background instance of Blender")
    parser = argparse.ArgumentParser()
    parser.add_argument("--render",action="store_true")
    parser.add_argument("--stage",action="store_true",help="Export to ignored evidence path")
    parser.add_argument("--angles",action="store_true",help="Also render front, overhead and rear")
    parser.add_argument("indices",type=int,nargs="*")
    options = parser.parse_args(sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else [])
    recipes = [bristleback, tortoise, whale, mileworm, heron, manta, stag, cat]
    if any(i < 1 or i > len(recipes) for i in options.indices):
        parser.error("Choose stage numbers 1 through 8")
    LIBRARY.mkdir(parents=True,exist_ok=True)
    EVIDENCE.mkdir(parents=True,exist_ok=True)
    for i in options.indices or range(1,len(recipes)+1):
        build(i,recipes[i-1],options.render or options.angles)
