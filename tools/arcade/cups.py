"""A place laid for two. Blender 5.3, from the repository root.

blender --background --factory-startup --disable-autoexec --threads 2 --python-exit-code 1 --python tools/arcade/cups.py -- --stage --render

Without --stage the destination is assets/arcade/cups.glb. GlTF metres, Y up,
camera on -X. The triple ring refers to the rain calls in atlas 325 and 425.
These are the porcelain cups left at the table, separate from the tin rain cup.
The neutral materials leave the display transform to each renderer.
"""
import argparse
import hashlib
import json
from math import cos, sin, pi, tau
from pathlib import Path
import struct
import sys

import bmesh
import bpy
from mathutils import Vector as V
import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import bosses as kit
from bosses import X, F, U, lathe, loft, orb, petal, sweep, vine

EVIDENCE = kit.ROOT / "output/anemoia-review/cups"
GILT, BISQUE, PAINT, WOOD, RAIN, SPARK, MOSS, RED = range(8)
PALETTE = [
    ("Brushed gold", (.925,.496,.101), .68,.245),
    ("Bone china", (.995,.91,.76), .035,.205),
    ("Under the glaze", (1.,1.,1.), .04,.215),
    ("Wild cherry", (1.,1.,1.), .0,.795),
    ("Summer rain", (.037,.481,.486), .22,.135, (.014,.221,.18), .58),
    ("Sun flecks", (.99,.936,.66), .04,.17, (.99,.832,.47), 1.17),
    ("Wood sorrel", (.23,.485,.045), .0,.6),
    ("Fly agaric", (.824,.073,.045), .0,.37)
]
TABLE = .554


def porcelain(rose):
    """Paint a repeating, slightly irregular bird-and-branch border on the cup."""
    w, h = 1024, 256
    img = np.zeros((h,w,3),float)
    blue = (36,78,104)
    teal = (33,125,118)
    pale = (254,240,205)
    coral = (230,74,50)
    gold = (214,145,54)
    ink = (77,49,45)
    ground = (249,214,185) if rose else (196,234,224)
    img[:] = ground
    y,x = np.mgrid[:h,:w]
    img *= (.98 + .021*np.cos(tau*(x*17/w + y/345)))[:,:,None]
    for j, color in [(43,coral if rose else blue),(184,gold)]:
        d = np.abs(y-j+8*np.cos(x*tau*16/w))
        img[d<6] = color
        img[(d>11)&(d<14)] = gold

    def spot(cx,cy,a,b,angle,color):
        # Soft edges on the underside of the transparent glaze.
        extent = int(max(a,b))+2
        patch = np.s_[max(0,int(cy)-extent):int(cy)+extent,max(0,int(cx)-extent):int(cx)+extent]
        s,t = x[patch]-cx,y[patch]-cy
        u = s*cos(angle)+t*sin(angle)
        v = t*cos(angle)-s*sin(angle)
        r = np.sqrt((u/a)**2+(v/b)**2)
        wet = np.clip((1-r)*min(a,b)+.45,0.,1.)[:,:,None]
        img[patch] += wet*(color-img[patch])

    def sprig(cx):
        for side in (-1,1):
            for j in range(42):
                f = j/41
                spot(cx+side*107*f,158-70*f*f,3,2,0,teal)
            for k,(u,v) in enumerate([(48,142),(66,129),(85,111),(108,84)]):
                spot(cx+side*(u+7),v+6,14,5,-side*.144,teal)
                spot(cx+side*(u-6),v-5,12,5,side*1.14,blue if k%2 else gold)
            for j in range(5):
                angle = tau*j/5
                spot(cx+side*76+8*cos(angle),77+8*sin(angle),9,6,angle,coral)
            spot(cx+side*76,77,5,5,0,pale)
            spot(cx+side*56,70,3,3,0,gold)
        # Finch facing its neighbour, tail feather, two flight feathers and bib.
        sign = 1 if rose else -1
        spot(cx-38*sign,126,25,7,.46*sign,blue)
        spot(cx-35*sign,132,23,6,.14*sign,teal)
        spot(cx,125,34,28,-.26*sign,blue if rose else coral)
        spot(cx+24*sign,103,19,21,-.3*sign,blue if rose else coral)
        spot(cx+19*sign,128,11,21,.61*sign,pale)
        spot(cx-15*sign,118,25,14,-.36*sign,teal if rose else blue)
        spot(cx-14*sign,116,17,3,-.37*sign,gold)
        spot(cx+30*sign,97,5,5,0,ink)
        spot(cx+31*sign,96,2,2,0,pale)
        spot(cx+47*sign,104,8,3,0,gold)
    for i in range(4):
        sprig(i*256+128)
    return img


def paint():
    """The two glazes share one texture sheet with bark and the saw cut."""
    rng = np.random.default_rng(425)
    y,x = np.mgrid[:512,:512]/512
    grain = rng.standard_normal(x.shape)
    fibres = x + .011*np.sin(7*y + 13*x) + .021*np.sin(4*y - 7*x) + .0018*np.sin(33*y+35*x)
    cracks = np.maximum(0.,np.cos(tau*(20*fibres+.19*np.cos(53*x+3*y))))**4
    bark = .86+.126*np.cos(tau*37*fibres)+.074*np.sin(tau*78*fibres)
    bark += .051*grain-.318*cracks+.101*np.cos(8*x+4*y)
    # The tree's heart is offset. The rings wander around two old knots.
    r = np.hypot(x-.457,y-.491)
    r += .005*np.sin(42*x+7*y)+.006*np.cos(41*y+6*x)+.014*np.cos(23*r)
    grain_cut = .98+.039*grain+.061*np.cos(tau*21*r)-.178*np.maximum(0.,np.sin(tau*19*r))**7
    wood = np.hstack((bark[:,:,None]*(145,75,51),grain_cut[:,:,None]*(225,162,103)))
    img = np.vstack((porcelain(False),porcelain(True),wood))
    return kit.png(np.rint(np.clip(img,0,255)).astype(np.uint8))


def stump():
    # The natural flare at the foot runs into low ridges at the saw cut.
    n = 72
    rows = []
    profile = [(0,1.04),(.048,1.013),(.164,.92),(.32,.85),(.46,.882),
               (.514,.9),(.537,.881),(TABLE,.841),(TABLE,.761)]
    for z,size in profile:
        row = []
        for j in range(n):
            a = tau*j/n
            theta = a+.053*sin(z*9.1+4*a)+.021*sin(a*3)
            r = size*(1+.057*cos(theta*7)+.036*sin(theta*13)+.033*sin(theta*21))
            row.append(V((.382*r*cos(a), .254*r*sin(a), z)))
        rows.append(row)
    loft(rows, WOOD)
    # Thin leaves and three mushrooms climbing the shadowed side of the stump.
    for j,(x,y,z,r) in enumerate([(-.236,.166,.337,.051),(-.213,.17,.257,.034),
                                  (-.263,.127,.219,.042)]):
        p = V((x,y,z))
        d = V((-.73,.66,.125)).normalized()
        vine([p-.046*d,p+.023*d,p+.037*d+.03*U],[r*.175,r*.26,r*.166],BISQUE,7)
        q = p+.037*d+.025*U
        lathe(q,[(-.12*r,.5*r),(-.04*r,r),(.15*r,.98*r),(.44*r,.72*r),(.6*r,.27*r)],
              lambda i,k: BISQUE if i==0 else RED,14)
        for k in range(5):
            a = tau*k/5+j
            orb(q+V((cos(a)*.67,sin(a)*.67,.44))*r,(r*.134,r*.134,r*.069),BISQUE,6,3)
    for j,(x,y,z) in enumerate([(.218,.211,.121),(.27,.165,.187),(-.258,.168,.125),
                                (-.186,-.202,.14),(-.25,-.165,.172)]):
        p = V((x,y,z))
        a = 1. if j<2 else (2.36 if j==2 else -2.36)
        for k in (-1,0,1):
            d = V((cos(a+k*.86),sin(a+k*.86),.53))
            t = .084+.017*cos(j-k)
            petal([p+d*u*t+U*(v*t) for u,v in [(0,0),(.18,.39),(.35,.65),(.52,.79),(.716,.726)]],
                  t*.283,MOSS,d.cross(U),False,6)


def cup(side):
    rose = side>0
    p = V((side*.156, .017 if rose else -.021, TABLE))
    # Different feet, shoulders and rolled lips. Start with a flat contact patch,
    # follow the outside of the vessel, turn over the rim and back down inside.
    if rose:
        profile = [(0,.075),(.005,.083),(.017,.083),(.024,.072),(.033,.073),(.045,.088),
                   (.071,.109),(.104,.122),(.137,.125),(.169,.126),(.19,.132),
                   (.204,.142),(.213,.141),(.216,.136),(.212,.13),(.202,.126),(.186,.12),
                   (.106,.109),(.07,.092),(.049,.071)]
        handle = [(.123,.167),(.168,.177),(.196,.156),(.197,.119),
                  (.179,.084),(.145,.073),(.109,.092)]
        water, radius = .195,.124
    else:
        profile = [(0,.071),(.004,.079),(.013,.078),(.023,.061),(.03,.067),(.038,.094),
                   (.055,.117),(.081,.133),(.111,.141),(.139,.141),(.159,.139),
                   (.177,.143),(.184,.147),(.19,.14),(.188,.134),(.177,.131),(.157,.127),
                   (.112,.129),(.07,.108),(.046,.074)]
        handle = [(.133,.147),(.174,.166),(.207,.159),(.218,.129),
                  (.205,.097),(.176,.079),(.128,.074)]
        water,radius = .17,.131
    # Angular origin places a finch in the centre of each visible cup.
    start = len(kit.islands["Teatime"])
    lathe(p,profile,lambda i,j: GILT if i in (1,4,11,12,13,15) else
          PAINT if 5<=i<=10 else BISQUE,48,edge=V((cos(pi/4),sin(pi/4),0)))
    cups[start] = (rose,profile)
    d = V((side,.176 if rose else -.124,0)).normalized()
    edge = U.cross(d)
    pts = [p+d*r+U*h for r,h in handle]
    vine(pts,[(a,.012) for a in (.022,.02,.019,.016,.017,.015,.021)],BISQUE,10,3,edge)
    for k in (-1,1):
        vine([x+edge*k*r for x,r in zip(pts,(.02,.019,.018,.015,.016,.014,.02))],
             .0033,GILT,6,3,edge)
    for point in [pts[0],pts[-1]]:
        orb(point,(.021,.025,.017),GILT,12,5)
    # A shallow meniscus all the way to the lip, three spreading wavelets
    # and two glints on the far edge. The glints lie on the surface.
    c = p+U*water
    lathe(c,[(-.008,radius*.99),(.003,radius),(.001,radius*.94),
             (0,radius*.885),(0,radius*.76)],RAIN,44)
    for j,r in enumerate([.027,.056,.088]):
        path = [c+V((r*cos(a),r*sin(a),.0012)) for a in [i*tau/36 for i in range(36)]]
        sweep(path, .0024 if j==2 else .002, SPARK, 5,U,True)
    for sign,r in [(1,.022),(-1,.012)]:
        q = c+V((sign*.04,-.054 if sign==1 else -.029,.004))
        for v in (F,X):
            sweep([q+v*r*t for t in (-1,-.22,0,.22,1)],
                  [r*f for f in (.018,.124,.233,.124,.018)],SPARK,5)


def glaze_uv(mesh):
    uv = mesh.uv_layers.new(name="Teatime")
    coords = np.full((len(mesh.loops),2),.5,np.float32)
    for index,(first,face,nrows,n,closed) in enumerate(kit.islands["Teatime"]):
        if index in cups:
            rose,profile = cups[index]
            def project(i,j):
                h = (profile[i][0]-profile[5][0])/(profile[11][0]-profile[5][0])
                return j/n, 1.-(.25*rose+.233-.216*h)
        elif index==0:
            def project(i,j):
                x,y,z = verts[first+i*n+j%n]
                return (.75+x*.581,.25+y*.874) if row>=6 else (.019+.461*j/n,.02+z*.836)
        else:
            continue
        for row in range(nrows-1):
            for j in range(n):
                k = mesh.polygons[face].loop_start
                coords[k:k+4] = [project(row,j),project(row+1,j),project(row+1,j+1),project(row,j+1)]
                face += 1
        if index==0:
            for cap in (0,1):
                k = mesh.polygons[face+cap].loop_start
                for j in range(n):
                    coords[k+j] = project(nrows-1 if cap else 0,n-1-j if cap else j)
    uv.data.foreach_set("uv",coords.ravel())


def export(path):
    mesh = bpy.data.meshes.new("Tea for two")
    mesh.from_pydata([(-y,-x,z) for x,y,z in verts],[],faces)
    kit.PALETTE = PALETTE
    for mat in kit.materials():
        mesh.materials.append(mat)
    mesh.polygons.foreach_set("use_smooth",[True]*len(faces))
    mesh.polygons.foreach_set("material_index",indices)
    glaze_uv(mesh)
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    ob = bpy.data.objects.new("Teatime",mesh)
    bpy.context.collection.objects.link(ob)
    kit.ambient({"Teatime":ob})
    tex = bpy.data.images.new("Finches and cherry wood", width=1024, height=1024)
    atlas = paint()
    tex.pack(data=atlas,data_len=len(atlas))
    tex.source = "FILE"
    tex.filepath_raw = "//Finches.png"
    for slot in (WOOD,PAINT):
        tree = mesh.materials[slot].node_tree
        node = tree.nodes.new("ShaderNodeTexImage")
        node.image = tex
        tree.links.new(node.outputs[0],tree.nodes["Principled BSDF"].inputs["Base Color"])
    bpy.ops.export_scene.gltf(filepath=str(path),export_format='GLB',export_yup=True,
                              export_animations=False,export_cameras=False,export_lights=False,
                              export_vertex_color="ACTIVE")
    blob = path.read_bytes()
    doc = json.loads(blob[20:20+struct.unpack_from("<I",blob,12)[0]])
    assert doc["scene"]==0 and len(doc["images"])==1 and "cameras" not in doc
    assert not any("uri" in item for item in doc["images"]+doc["buffers"])
    primitives = doc["meshes"][0]["primitives"]
    bounds = [doc["accessors"][p["attributes"]["POSITION"]] for p in primitives]
    lo = [min(a["min"][j] for a in bounds) for j in range(3)]
    hi = [max(a["max"][j] for a in bounds) for j in range(3)]
    assert lo[1]==0 and abs(hi[1]-.77)<.001
    assert max(abs(lo[0]),hi[0])<=.30 and max(abs(lo[2]),hi[2])<=.45
    report = dict(file=path.name,sha256=hashlib.sha256(blob).hexdigest(),bytes=len(blob),
                  low=lo,high=hi,draws=len(primitives),atlas_motifs=[325,425],
                  triangles=sum(doc["accessors"][p["indices"]]["count"]//3 for p in primitives))
    print("TEA",report,flush=True)
    (EVIDENCE/"cups.json").write_text(json.dumps(report,indent=2)+"\n")


if __name__=="__main__":
    if not bpy.app.background:
        raise RuntimeError("Use a separate background instance of Blender")
    parser = argparse.ArgumentParser()
    parser.add_argument("--render",action="store_true")
    parser.add_argument("--stage",action="store_true")
    args = parser.parse_args(sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else [])
    EVIDENCE.mkdir(exist_ok=True,parents=True)
    path = (EVIDENCE if args.stage else kit.LIBRARY)/"cups.glb"
    kit.clear()
    kit.groups,kit.islands,cups = {},{},{}
    kit.part("Teatime",(0,0,0))
    _,_,verts,faces,indices = kit.groups["Teatime"]
    stump()
    cup(-1)
    cup(1)
    export(path)
    if args.render:
        kit.clear()
        bpy.ops.import_scene.gltf(filepath=str(path))
        kit.proof(EVIDENCE/"cups.png",(.6,.77,.9),[("",-pi/2,.44),("-top",-pi/2,2.4)])
