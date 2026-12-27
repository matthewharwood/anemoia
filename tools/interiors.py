"""Build the two authored interiors and four reusable instruments in Blender.

Coordinates here are in Bevy metres, X east, Y up, -Z forward. Each object in
the blend file represents one material batch. The exported layers share origins
so the game can switch celestial instruments or remove the viewing glass.
"""
import bpy
import bmesh
import numpy as np
from math import pi, sin, cos, tau, sqrt
from random import Random
from collections import defaultdict
from pathlib import Path
from mathutils import Vector as V, Matrix

root = Path(__file__).resolve().parents[1]
out = root / "assets" / "cards"
out.mkdir(exist_ok=True, parents=True)
rng = Random(390261)
bpy.ops.wm.read_factory_settings(use_empty=True)
X, Y, Z = V((1,0,0)), V((0,1,0)), V((0,0,1))
batches = {}
materials = {}
# Physically scaled, seamless surface grain. Pack the procedural maps in the
# editable .blend so re-export has no external texture dependency.
def finish(name, rgb, rough=.47, metal=0, emission=0, grain=None):
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes = material.node_tree
    shader = nodes.nodes.get('Principled BSDF')
    shader.inputs["Base Color"].default_value = (*rgb, 1)
    shader.inputs["Roughness"].default_value = rough
    shader.inputs["Metallic"].default_value = metal
    if emission:
        shader.inputs["Emission Color"].default_value = (*rgb,1)
        # Bevy imports glTF emission independently of the exposure of local lights.
        strength = emission * .024
        if name.startswith("Twilight strip"):
            strength = emission * .0065
            shader.inputs["Base Color"].default_value = (0,0,0,1)
        if name.startswith("Sky "):
            strength = emission * .0012
            shader.inputs["Base Color"].default_value = (0,0,0,1)
        if name=="Passage" or name=="Glacial":
            strength = emission * .006
        shader.inputs["Emission Strength"].default_value = strength
    if grain is not None:
        n=512
        y,x=np.mgrid[:n,:n]*tau/n
        seed=np.random.default_rng(241+len(materials))
        fine=seed.normal(0,1,(n,n))
        turbulent=np.zeros_like(fine)
        for f in [1,2,4,8,16,32,64,128]:
            v=seed.uniform(0,tau)
            turbulent+=np.sin((x*f+y*round(f*.53))*cos(pi)+v + np.sin(y*max(1,f//4)+v))*f**(-.42)
        if grain=='wood':
            lines=np.cos(y*31+2*np.cos(x*3)+2.4*turbulent)
            field=0.86+0.17*lines+.18*turbulent+.055*fine-.18*(lines<-.85)
        elif grain=='stone':
            field=.94+.085*turbulent+.06*fine-.22*np.exp(-12*np.abs(turbulent+.5*np.cos(y*4)))
        elif grain=='linen':
            field=.81+.095*(np.sin(x*135)+np.cos(y*136))+.07*turbulent+.05*fine
        else:
            field=.89+.07*turbulent+.09*fine
        val=np.ones((n,n,4),dtype=np.float32)
        val[:,:,:3]=np.clip(field[:,:,None]*np.array(rgb),0,1)
        image=bpy.data.images.new(name+" grain",n,n)
        image.pixels.foreach_set(val.ravel())
        image.pack()
        texture=nodes.nodes.new("ShaderNodeTexImage")
        texture.image=image
        nodes.links.new(texture.outputs[0],shader.inputs["Base Color"])
        texture.location=(-500,200)
    materials[name]=material
    return name

wood=finish("Rosewood",(.255,.079,.039),.37,grain="wood")
oak=finish("Tiger oak",(.48,.21,.081),.41,grain="wood")
dark=finish("Lacquer",(.038,.023,.032),.29,grain="wood")
green=finish("Verdigris",(.042,.157,.148),.47,grain="stone")
tile=finish("Deep ocean",(.023,.072,.084),.28,grain="stone")
ivory=finish("Limestone",(.64,.53,.376),.59,grain="stone")
chalk=finish("Lunar marble",(.61,.685,.8),.29,grain="stone")
slate=finish("Twilight",(.081,.128,.218),.29,grain="stone")
gold=finish("Brushed brass",(.94,.56,.173),.30,.76,grain="metal")
copper=finish("Oxidised bronze",(.32,.14,.059),.42,.67,grain="metal")
bronze=finish("Blackened metal",(.063,.053,.071),.39,.75)
silver=finish("Nickel",(.84,.9,1.),.25,.89)
glass=finish("Jade",(.032,.32,.269),.145,.35)
page=finish("Vellum",(.84,.628,.397),.8,grain="linen")
velvet=finish("Wine mohair",(.37,.032,.05),.89,grain="linen")
linen=finish("Runner gold",(.78,.414,.122),.8,grain="linen")
leaf=finish("Myrtle",(.056,.242,.104),.42)
tips=finish("Laurel",(.22,.4,.106),.37)
lamp=finish("Butter opal",(1.,.526,.145),.23,0,119)
candle=finish("Candle",(1.,.779,.388),.24,0,340)
pearl=finish("Pearl",(.57,.91,1.),.12,0,155)
aqua=finish("Iris",(.15,.9,.75),.14,0,77)
filament=finish("Filament",(.98,.57,.165),.15,0,44)
aurora=finish("Noctilucent",(.49,.46,1.),.16,0,52)
star=finish("Starlight",(.69,.79,1.),.18,0,260)
portal=finish("Passage",(1.,.69,.22),.21,0,2900)
blue=finish("Glacial",(.41,.87,1.),.21,0,2300)
moonwhite=finish("Selenite",(.51,.88,1.),.22,0,114)
sunwhite=finish("Sunfire",(1.,.457,.093),.3,0,216)
bookcolors=[finish("Leather"+str(i),c,.6) for i,c in enumerate([
    (.20,.037,.012),(.178,.062,.109),(.052,.099,.181),(.068,.172,.129),
    (.37,.152,.076),(.431,.285,.122),(.111,.027,.04)])]

def geo(mat, vertices, faces, smooth=False, bevel=False):
    vs,fs,shading=batches.setdefault((mat,bevel),([],[],[]))
    n=len(vs)
    vs.extend((v[0],-v[2],v[1]) for v in vertices)
    fs.extend(tuple(n+i for i in f) for f in faces)
    shading.extend([smooth]*len(faces))

def box(mat,c,size,angle=0,bevel=True,tilt=0):
    rot=Matrix.Rotation(angle,3,'Y') @ Matrix.Rotation(tilt,3,'Z')
    dx,dy,dz=(x*.5 for x in size)
    pts=[V(c)+rot@V((x*dx,y*dy,z*dz)) for x,y,z in [
        (-1,-1,1),(1,-1,1),(1,1,1),(-1,1,1),
        (-1,-1,-1),(1,-1,-1),(1,1,-1),(-1,1,-1)]]
    geo(mat,pts,[(0,1,2,3),(5,4,7,6),(4,0,3,7),(1,5,6,2),(3,2,6,7),(4,5,1,0)],
        bevel=bevel and min(size)>.025)

def basis(axis):
    w=V(axis).normalized()
    u=w.cross(X if abs(w.x)<.95 else Y).normalized()
    return u,w.cross(u),w

def rod(mat,a,b,r,n=12,top=None):
    a,b=V(a),V(b)
    u,v,_=basis(b-a)
    points=[p+rad*(u*cos(tau*i/n)+v*sin(tau*i/n)) for p,rad in [(a,r),(b,top if top is not None else r)] for i in range(n)]
    faces=[(i,(i+1)%n,(i+1)%n+n,i+n) for i in range(n)]
    geo(mat,points,faces,True)
    geo(mat,points,[tuple(reversed(range(n))),tuple(range(n,2*n))])

def disk(mat,c,r,h,n=48,top=None,axis=Y):
    a=V(axis).normalized()*h*.5
    rod(mat,V(c)-a,V(c)+a,r,n,top)

def ball(mat,c,r,n=16,scale=(1.,1.,1.)):
    k=n//2
    vertices=[]
    for j in range(k+1):
        a=pi*(j/k-.5)
        for i in range(n):
            b=tau*i/n
            x,y,z=(sin(b)*cos(a),sin(a),cos(b)*cos(a))
            vertices.append(V(c)+V((x*scale[0],y*scale[1],z*scale[2]))*r)
    geo(mat,vertices,[(i+j*n,(i+1)%n+j*n,(i+1)%n+(j+1)*n,i+(j+1)*n)
                       for i in range(n) for j in range(k)],True)

def ring(mat,c,r,t,normal=Y,n=64,k=8,rise=1.):
    u,v,w=basis(normal)
    # With Z normal the first axis is Y, so rise stretches the vertical.
    points=[]
    for i in range(n):
        a=tau*i/n
        d=cos(a)*u+sin(a)*v
        for j in range(k):
            b=tau*j/k
            points.append(V(c)+r*(cos(a)*u*rise+sin(a)*v)+t*(cos(b)*d+sin(b)*w))
    geo(mat,points,[(i*k+j,((i+1)%n)*k+j,((i+1)%n)*k+(j+1)%k,i*k+(j+1)%k)
                     for i in range(n) for j in range(k)],True)

def line(mat,points,r,n=8):
    for a,b in zip(points,points[1:]):rod(mat,a,b,r,n)

def arch(mat,x,y,z,r,t):
    line(mat,[(x+r*cos(pi*i/40),y+r*sin(pi*i/40),z) for i in range(41)],t)
    for f in [-1,1]:rod(mat,(x+r*f,0,z),(x+r*f,y,z),t)

def ray(mat,c,a,r0,r1,t,vertical=True):
    d=V((sin(a),cos(a),0)) if vertical else V((sin(a),0,cos(a)))
    rod(mat,V(c)+d*r0,V(c)+d*r1,t,6)

def compass(c,r,mat=gold,vertical=True,units=60):
    axis=Z if vertical else Y
    for m,w in [(.82,.009),(.86,.006),(1,.016)]:
        ring(mat,c,r*m,r*w,axis,96,6)
    for i in range(units):
        ray(mat,c,tau*i/units,r*.88,r*(.99 if i%5==0 else .94),r*(.008 if i%5==0 else .004),vertical)

def release(name):
    bpy.ops.object.select_all(action='DESELECT')
    group=bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(group)
    count=0
    for (mat,bevel),(vs,fs,shading) in batches.items():
        mesh=bpy.data.meshes.new(name+" - "+mat)
        mesh.from_pydata(vs,[],fs)
        mesh.materials.append(materials[mat])
        mesh.polygons.foreach_set('use_smooth',shading)
        if bevel:
            bm=bmesh.new()
            bm.from_mesh(mesh)
            bmesh.ops.bevel(bm,geom=bm.edges[:]+bm.verts[:],offset=.005,segments=2,affect='EDGES',profile=.5)
            bm.to_mesh(mesh)
            bm.free()
        if materials[mat].node_tree.nodes.get("Image Texture"):
            uv=mesh.uv_layers.new()
            for p in mesh.polygons:
                v=p.normal
                dim=(0,1) if abs(v.z)>.65 else ((0,2) if abs(v.y)>abs(v.x) else (1,2))
                for j in p.loop_indices:
                    co=mesh.vertices[mesh.loops[j].vertex_index].co
                    uv.data[j].uv=(co[dim[0]]*.69,co[dim[1]]*.69)
        mesh.update()
        obj=bpy.data.objects.new(mesh.name,mesh)
        group.objects.link(obj)
        obj.select_set(True)
        count+=len(mesh.polygons)
    bpy.ops.export_scene.gltf(filepath=str(out/(name+'.glb')),export_format='GLB',use_selection=True,export_yup=True,
                              export_cameras=False,export_lights=False,export_animations=False)
    # Arrange source collections in a row without changing their exported local coordinates.
    for obj in group.objects:obj.location.x+=len(bpy.data.collections)*60
    print('EXPORTED',name,count,flush=True)
    batches.clear()


def passage():
    # A light broken into two elliptical halves with a pendant iris.
    c=V((0,1.43,0))
    for r,t,m in [(.91,.032,gold),(.87,.011,portal),(.96,.006,blue)]:
        ring(m,c,r,t,Z,112,10,1.59)
    for i in range(80):
        a=tau*i/80
        d=V((sin(a),1.59*cos(a),0))
        rod(gold,c+d*.96,c+d*(1.075 if i%5==0 else .986),.009,6)
        if i%5==0:ball(blue,c+d*1.077,.021,10)
    for f in [-1,1]:
        line(gold,[(f*.78,.0,0),(f*.78,.48,0),(f*.55,.72,0)],.025)
        for y,r in [(.13,.21),(.29,.16),(.395,.11)]:
            disk(bronze,(f*.78,y,0),r,.11,12,r*.79)
            disk(portal,(f*.78,y+.06,0),r*.85,.018,12)
    rod(gold,(0,2.8,0),(0,2.46,0),.014)
    ring(portal,(0,2.39,0),.105,.011,Z)
    ball(blue,(0,2.39,0),.048)
    for i in range(88):
        a=rng.uniform(0,tau)
        r=rng.uniform(.68,.89)
        ball(blue if i%3 else portal,(r*sin(a),1.4+r*cos(a)*1.51,rng.uniform(-.21,.21)),rng.uniform(.003,.014),6)
    release('portal')

def lens():
    for y,r,m in [(.013,.21,bronze),(.035,.187,gold),(.049,.174,green),(.063,.128,copper)]:
        disk(m,(0,y,0),r,.024,48)
    rod(gold,(0,.06,0),(0,.205,0),.04,24,.021)
    c=(0,.338,0)
    for r,t,m in [(.16,.016,gold),(.143,.007,filament),(.128,.003,aqua)]:
        ring(m,c,r,t,Z)
    for a in [-1,1]:
        ball(gold,(a*.165,.337,0),.027)
        rod(gold,(a*.122,.07,0),(a*.165,.337,0),.009)
    ball(glass,c,.13,40,(1,1,.37))
    ball(aqua,(0,.338,.037),.078,28,(1,1,.27))
    disk(tile,(0,.338,.055),.043,.011,32,axis=Z)
    ball(pearl,(.021,.362,.064),.012,14)
    for i in range(24): ray(gold,(0,.338,.04),i*tau/24,.091,.121,.002)
    release('lens')

def planets():
    # The aphelion and perihelion layers have the same local pivot.
    for is_sun in [False,True]:
        if is_sun:
            ball(sunwhite,(0,0,0),.51,48)
            for i in range(32):
                a=tau*i/32
                d=V((cos(a),sin(a),0))
                e=V((-sin(a),cos(a),0))
                end=d*(1.29 if i%2==0 else .92)
                pts=[d*.53,d*.72+e*.058,end,d*.72-e*.058,d*.78+Z*.12,d*.78-Z*.12]
                geo(gold,pts,[(j,(j+1)%4,4) for j in range(4)]+[((j+1)%4,j,5) for j in range(4)])
                ball(candle,end,.019,8)
            for r,t in [(.61,.012),(.69,.007),(1.05,.008),(1.36,.006)]:
                ring(filament,(0,0,0),r,t,Z,n=120)
            for i in range(5):
                a=pi*i/5
                ring(gold,(0,0,0),1.35,.018,(.79*sin(a),.79*cos(a),.47),112)
        else:
            ball(slate,(0,0,0),.565,44)
            # Curved inlay following a waxing moon, with a visible depth from all directions.
            for i in range(48):
                a,b=[pi*(j/48-.5) for j in [i,i+1]]
                make=lambda t,k:V((-.573*cos(t)*k,.573*sin(t),.575*cos(t)*sqrt(1-k*k)))
                for j in range(9):
                    k=.48+.52*j/9
                    l=.48+.52*(j+1)/9
                    geo(moonwhite,[make(a,k),make(a,l),make(b,l),make(b,k)],[(0,3,2,1)])
            ring(pearl,(0,0,0),.576,.009,Z,n=112)
            for i in range(9):
                a=tau*i/9
                ball(star,(.32*cos(a),.32*sin(a),.47),.014,10)
            for r,n,m in [(1.0,(.2,.7,.5),gold),(1.07,(-.82,.18,.37),silver),(1.2,(.25,-.42,.74),gold)]:
                ring(m,(0,0,0),r,.017,n,112)
                u,v,_=basis(n)
                ball(pearl,u*r,.061)
                ball(bronze,-v*r,.084)
                ring(gold,-v*r,.127,.007,n)
        for i in range(120):
            a=rng.uniform(0,tau)
            r=rng.uniform(.9,2.3)
            ball(filament if is_sun else star,(r*sin(a),rng.uniform(-1.2,2.6),r*cos(a)),rng.uniform(.0025,.011),6)
        release('sun' if is_sun else 'moon')

def pot(x,y,z,scale=1.):
    v=V((x,y,z))
    r=scale
    disk(green,v+Y*.19*r,.175*r,.36*r,20,.253*r)
    ring(gold,v+Y*.359*r,.251*r,.012*r)
    disk(tile,v+Y*.368*r,.237*r,.019*r)
    for i in range(17):
        a=i*2.39996
        d=V((sin(a),0,cos(a)))
        e=d.cross(Y)
        h=rng.uniform(.36,1.08)
        k=rng.uniform(.32,.75)
        at=lambda f:v+r*(d*(.018+k*f)+Y*(.36+h*(sin(f*1.89)-.28*f*f)))
        line(green,[at(j/8) for j in range(9)],.006*r,5)
        for j in range(2,12):
            t=j/12
            c=at(t)
            w=rng.uniform(.095,.184)*sin(pi*t)
            for f in [-1,1]:
                tip=c+r*(e*f*w+d*.075-Y*.006)
                geo(leaf if i%4 else tips,[c,tip,at(t+.11),c+(tip-c)*.5+Y*.025],
                    [(0,1,3),(1,2,3),(2,0,3),(3,1,0),(3,2,1),(3,0,2)])

def lantern(x,y,z,r=.31):
    for s in [-1,1]:
        disk(bronze,(x,y+s*r*.89,z),r*.78,r*.115)
        ring(gold,(x,y+s*r*.9,z),r*.79,r*.06)
    ball(lamp,(x,y,z),r,24,(.78,1.06,.78))
    for i in range(8):
        a=tau*i/8
        dx,dz=r*.783*cos(a),r*.783*sin(a)
        rod(gold,(x+dx,y-.9*r,z+dz),(x+dx,y+.9*r,z+dz),.016)
    ball(gold,(x,y-1.12*r,z),r*.17)

def book(x,y,z,width,height,depth,m,side=1):
    box(m,(x,y+height*.5,z),(depth,height,width),bevel=False)
    for j in [.065,.094,.76,.92]:
        box(gold,(x+side*depth*.502,y+height*j,z),(.006,.007,width*.94),bevel=False)
    if width>.072:
        box(copper,(x+side*depth*.506,y+height*.52,z),(.008,.08,width*.73),bevel=False)

def library(f):
    x=f*4.62
    for i in range(4):
        z=(i-1.5)*2.22
        box(dark,(f*4.95,2.29,z),(.16,4.58,2.22))
        for a in [-1,1]:
            box(wood,(x,2.25,z+1.07*a),(.77,4.5,.115))
            box(gold,(f*4.215,2.25,z+1.07*a),(.026,4.5,.028))
        for h in [.09,.75,1.31,1.87,2.43,2.99,3.55,4.11,4.33]:
            box(wood,(x,h,z),(.82,.08,2.24))
            box(copper,(f*4.20,h,z),(.025,.021,2.16))
        for j in range(2):
            box(wood,(f*4.27,.421,z+(j-.5)),(.074,.53,.95))
            box(dark,(f*4.23,.421,z+(j-.5)),(.03,.39,.79))
            ball(gold,(f*4.178,.425,z+(j-.5)),.036)
        for j in range(6):
            h=.791+j*.56
            k=-.991
            while k<.88:
                w=rng.uniform(.052,.131)
                if k+w>.997:break
                book(f*rng.uniform(4.57,4.645),h,z+k+w*.5,w,rng.uniform(.24,.47),rng.uniform(.27,.48),rng.choice(bookcolors),-f)
                k+=w+rng.uniform(.003,.017)
        if i in [0,2]:
            lantern(f*4.038,2.268,z+1.072,.23)

def carpet():
    box(velvet,(0,.011,1.96),(3.34,.016,3.43),bevel=False)
    for a in [-1,1]:
        for k,w in [(1.42,.019),(1.47,.009),(1.56,.052),(1.622,.008)]:
            box(linen,(k*a,.02,1.96),(w,.003,3.25),bevel=False)
            box(linen,(0,.021,1.96+k*a),(3.25,.003,w),bevel=False)
        for i in range(32):
            x=(i-15.5)*.096
            box(linen,(x,.024,1.96+1.515*a),(.041,.002,.041),pi*.25,False)
            box(linen,(1.515*a,.024,1.96+x),(.041,.002,.041),pi*.25,False)
        for i in range(100):
            x=(i-49.5)*.032
            box(page,(x,.008,1.96+1.753*a),(.012,.007,.103),rng.uniform(-.05,.05),False)
    compass((0,.025,1.96),1.11,linen,False,48)
    for i in range(12):
        a=tau*i/12
        d=V((sin(a),0,cos(a)))
        p=d.cross(Y)
        c=V((0,.026,1.96))
        line(linen,[c+d*.19,c+d*.45+p*.073,c+d*(.83 if i%3==0 else .63),c+d*.45-p*.073,c+d*.19],.007,5)

def desk():
    x,z=-.5,-.8
    for y,r,t,m in [(.825,2.88,.12,wood),(.883,3.04,.021,gold),(.908,3.09,.046,oak)]:
        box(m,(x,y,z),(r,t,1.34))
    box(green,(x,.936,z),(1.98,.008,1.02))
    box(page,(x,.942,z),(1.01,.006,.72),-.17)
    compass((x,.948,z),.311,copper,False,40)
    for s in [-1,1]:
        v=x+s*1.079
        box(wood,(v,.45,z),(.664,.733,1.13))
        for a in [-1,1]:
            for i in range(3):
                y=.214+i*.228
                box(oak,(v,y,z+a*.574),(.587,.2,.045))
                box(wood,(v,y,z+a*.598),(.484,.147,.019))
                ball(gold,(v,y,z+a*.65),.03)
            for j in [-1,1]:
                disk(dark,(v+j*.278,.405,z+a*.558),.056,.78,12)
                for y in [.068,.703,.762]:
                    disk(gold,(v+j*.278,y,z+a*.558),.071,.026,12)
        box(wood,(v,.086,z),(.74,.104,1.22))
    for j in range(4):
        y=.974+j*.083
        a=-.15+j*.139
        box(page,(.646,y,-1.08),(.469,.072,.327),a)
        for d in [-1,1]:
            box(bookcolors[j],(.646,y+.036*d,-1.08),(.483,.008,.34),a)
    x,z=-1.62,-.97
    disk(copper,(x,.973,z),.18,.077,32,.112)
    rod(gold,(x,1,z),(x,1.52,z),.023)
    lantern(x,1.574,z,.178)
    for h,r in [(1.77,.14),(1.806,.09),(1.84,.045)]:
        disk(gold,(x,h,z),r,.04,24,r*.71)
    for i in range(4):
        q=.4+i*.153
        disk(copper,(q,.98,-.467),.048,.097,14)
        ball(aqua if i%2 else glass,(q,1.047,-.467),.044,14)
    pot(-1.68,.94,-.42,.38)


def lensmaker():
    # Rosewood boards, ceiling coffers and inset wainscoting.
    box(bronze,(0,-.09,0),(10.24,.17,10.24))
    box(green,(0,5.44,0),(10.24,.21,10.24))
    for i in range(32):
        for k in range(5):
            box(oak if rng.random()<.21 else wood,(-4.96+.32*i,-.04,-5.13+2.64*k+(i%2)*1.32),(.317,.078,2.634),bevel=False)
    for i in range(7):
        p=i*1.65-4.95
        for a in [0.,pi*.5]:
            box(wood,(p*cos(a),5.175,p*sin(a)),(.185,.29,10.1),a)
            box(gold,(p*cos(a),5.021,p*sin(a)),(.068,.018,10.1),a)
    for side in [-1,1]:
        library(side)
        z=side*5.0
        for h,w,t,m in [(.15,.3,.32,dark),(.82,.036,.22,copper),(1.04,.165,.31,wood),
                        (1.16,.043,.29,gold),(4.7,.11,.22,copper),(4.93,.31,.33,wood)]:
            box(m,(0,h,z),(10.05,w,t))
        for i in range(11):
            x=(i-5)*.9
            box(wood,(x,.51,z),(.9,1.05,.19))
            box(dark,(x,.56,z-.105*side),(.78,.65,.034))
            box(green,(x,.56,z-.13*side),(.695,.561,.036))
    box(green,(0,2.7,5.047),(10.1,5.4,.167))
    for i in range(7):
        x=(i-3)*1.28
        box(dark,(x,2.86,4.927),(1.18,3.29,.078))
        box(green,(x,2.86,4.878),(1.11,3.2,.044))
        box(copper,(x,2.86,4.843),(.019,3.12,.011))
        ring(gold,(x,2.65,4.79),.3,.015,Z,n=48,rise=1.55)
    # Brass chronometer above the settee.
    disk(wood,(0,2.96,4.66),1.28,.27,80,axis=Z)
    disk(tile,(0,2.96,4.51),1.15,.1,80,axis=Z)
    compass((0,2.96,4.446),1.195)
    ray(gold,(0,2.96,4.379),-.46,0,.85,.021)
    ray(gold,(0,2.96,4.376),1.3,0,.69,.026)
    ball(filament,(0,2.96,4.356),.075)
    for x in [-3.,3.]:
        lantern(x,2.63,4.45)
    for x in [-3.82,-1.6]:
        for z in [3.94,4.55]:
            rod(gold,(x,.04,z),(x,.42,z),.045,12,.065)
    box(wood,(-2.7,.34,4.28),(2.56,.18,.85))
    box(velvet,(-2.7,.526,4.28),(2.5,.24,.85))
    box(velvet,(-2.7,.836,4.69),(2.67,.87,.17))
    for i in range(11):ball(gold,(-3.85+i*.227,1.,4.588),.022)
    # Three tall street windows and a clerestory. Arched ribs in silhouette.
    box(tile,(0,5.05,-5),(10.1,.73,.3))
    box(green,(3.4,2.65,-5),(3.4,5.3,.24))
    for x in [-4.81,-2.61,-.41,1.79]:
        box(dark,(x,2.88,-5),(.28,3.8,.49))
        box(gold,(x,2.86,-4.741),(.036,3.76,.038))
        for h in [1.25,3.84,4.51]:box(oak,(x,h,-5),(.36,.135,.57))
    for x in [-3.71,-1.51,.69]:
        arch(wood,x,3.67,-4.941,.968,.064)
        arch(gold,x,3.67,-4.873,.939,.017)
        for k in [-1,0,1]:
            rod(copper,(x+.476*k,1.2,-4.985),(x+.476*k,4.71,-4.985),.023)
        for h in [1.41,2.22,3.5,3.64]:
            box(copper,(x,h,-4.958),(1.98,.032,.06))
        ring(gold,(x,3.65,-4.816),.43,.02,Z)
        ring(copper,(x,3.65,-4.818),.37,.012,Z)
        for i in range(12):
            ray(gold,(x,3.65,-4.83),tau*i/12,.43,.89,.011)
    # Street depth is real. Windows show the layered skyline from any viewpoint.
    for i in range(36):
        t=i/35
        c=(.98-.8*t,.445-.28*t,.319+.45*t)
        m=finish("Twilight strip %02d"%i,c,.45,0,102-65*t)
        box(m,(0,-6+i*.88,-32),(95,.889,.1),bevel=False)
    disk(candle,(-8,10,-29),1.7,.13,80,axis=Z)
    for j in range(3):
        for i in range(19):
            x=(i-9)*2.6+rng.uniform(-.26,.26)
            z=-22+j*5
            h=rng.uniform(2,8.2)-j*1.8
            box(slate,(x,h-6,z),(2.52,12,2.31))
            box(bronze,(x,h,z),(2.63,.21,2.42))
            if i%4==0:
                disk(tile,(x,h+1.16,z),1.33,2.33,8,.08)
                rod(bronze,(x,h,z),(x,h+3.15,z),.042)
                ball(lamp,(x,h+3.15,z),.082)
            for a in [-1,0,1]:
                for k in range(8):
                    if rng.random()>.54:
                        box(filament if k%4 else aurora,(x+a*.69,h-.68-k*.783,z+1.166),(.261,.43,.04),bevel=False)
    # A glowing threshold next to the windows.
    x=2.92
    for r,m,t,z in [(1.14,wood,.17,-4.68),(1.04,gold,.054,-4.48),(.951,aqua,.017,-4.506)]:
        arch(m,x,2.45,z,r,t)
    box(tile,(x,1.24,-4.71),(1.92,2.6,.12))
    disk(tile,(x,2.45,-4.71),.962,.118,80,axis=Z)
    for i in range(11):
        a=(i-5)*.163
        h=2.39+sqrt(.88**2-a*a)
        box(glass,(x+a,h*.5,-4.623),(.142,h,.04))
    ring(gold,(x,1.7,-4.519),.681,.024,Z,rise=1.686)
    ring(aqua,(x,1.7,-4.509),.629,.013,Z,rise=1.686)
    box(aqua,(x,1.63,-4.484),(.026,3.26,.03))
    ring(gold,(x,1.66,-4.473),.186,.026,Z)
    ball(pearl,(x,1.66,-4.45),.082)
    for s in [-1,1]:
        pot(x+s*1.1,.03,-4.16,.75)
        for z in [-2.86,2.86]:
            rod(copper,(s*2.333,5.28,z),(s*2.333,3.41,z),.021)
            lantern(s*2.333,3.33,z,.35)
    pot(-3.66,.04,-3.89,1.74)
    pot(3.56,.05,3.8,1.42)
    desk()
    carpet()
    release("lensmaker")

def orrery():
    # Inlaid marble zodiac with three rings of radial paving stones.
    disk(slate,(0,-.175,0),8.65,.31,88)
    for j,(a,b,count) in enumerate([(0.1,1.7,32),(1.711,3.24,48),(3.251,4.78,64),(4.791,6.11,80),(6.121,8.3,80)]):
        for k in range(count):
            start=k*tau/count+.001
            stop=(k+1)*tau/count-.001
            verts=[(r*sin(t),-.003,r*cos(t)) for r,t in [(a,start),(b,start),(b,stop),(a,stop)]]
            geo(tile if (j+k)%3 else slate,verts,[(0,3,2,1)])
    for r in [1.68,1.82,3.21,3.28,4.75,4.82,6.12,6.48]:
        ring(gold,(0,.003,0),r,.012,Y,128,6)
    for i in range(96):
        a=i*tau/96
        ray(gold,(0,.001,0),a,3.34,3.62 if i%4 else 3.86,.01,False)
        if not i%4:
            d=V((sin(a),0,cos(a)))
            ball(aqua,4.12*d,.06,10,(1,.26,1))
            for r in [.129,.22]:
                ring(gold,4.12*d,r,.012,Y,16)
            for s in [-1,1]:
                rod(gold,d*4.46,d*4.67+s*d.cross(Y)*.104,.01)
    for i in range(16):
        a=i*tau/16
        d=V((sin(a),0,cos(a)))
        t=V((cos(a),0,-sin(a)))
        p=d*6.48
        if i!=0:
            for h,r,q,m in [(.16,.596,.31,slate),(.37,.517,.11,gold),(.54,.461,.225,chalk),(.71,.394,.09,gold),
                            (3.21,.358,4.9,chalk),(5.66,.423,.137,gold),(5.86,.537,.32,chalk),(6.09,.603,.156,gold)]:
                disk(m,p+Y*h,r,q,24)
            for j in range(14):
                b=tau*j/14
                u=V((sin(b),0,cos(b)))
                rod(ivory,p+u*.361+Y*.81,p+u*.361+Y*5.52,.032,7)
            for h in [1.,1.07,4.96,5.32]:
                ring(gold,p+Y*h,.406,.021,Y,32)
            if i%2:
                for j in range(5):
                    c=p-d*.56+t*((j-2)*.157)
                    rod(gold,c+Y*4.37,c+Y*5.94,.013)
                    ball(pearl,c+Y*(4.37-.14*cos(j*pi*.5)),.052,10,(1,2,1))
        if i not in [0,15]:
            b=a+pi/16
            p2=V((sin(b),0,cos(b)))*6.45
            box(slate,p2+Y*.194,(2.64,.372,.59),b)
            box(gold,p2+Y*.401,(2.64,.043,.613),b)
            for j in [-1,0,1]:
                u=p2+t*j*.482
                rod(copper,u+Y*.41,u+Y*.944,.026)
            box(gold,p2+Y*.923,(2.61,.052,.075),b)
        if i%2==0:
            p3=d*4.66
            for j in range(3):
                top=p3+t*(j-1)*.197
                bottom=top+Y*(4.69+.69*sin(a*3+j))
                rod(gold,bottom,top+Y*7.41,.009)
                ball(aurora if j!=1 else pearl,bottom,.096,14,(.61,1.88,.61))
    for r,t,m,y in [(6.45,.41,slate,6.25),(6.28,.09,gold,6.02),(6.8,.15,gold,6.631),(5.85,.02,filament,6.24),
                    (3.48,.076,gold,7.18),(3.29,.021,aurora,7.12)]:
        ring(m,(0,y,0),r,t,Y,128)
    for i in range(32):
        d=V((sin(tau*i/32),0,cos(tau*i/32)))
        line(gold,[d*6.49+Y*6.13,d*5.9+Y*6.84,d*3.42+Y*7.22],.03,7)
    # Deep, graduated night sky beyond the cloister.
    for i in range(40):
        t=i/39.
        m=finish('Sky %02d'%i,(.149-.145*t,.231-.215*t,.77-.665*t),.55,0,42-28*t)
        n=80
        coords=[(38*sin(a*tau/n),y,38*cos(a*tau/n)) for a in range(n) for y in [-6+1.39*i,-4.59+1.39*i]]
        geo(m,coords,[(2*j,2*j+1,(2*j+3)%(2*n),(2*j+2)%(2*n)) for j in range(n)])
    disk(slate,(0,48,0),42,.14,64)
    for i in range(1200):
        a=rng.uniform(0,tau)
        q=rng.uniform(-.11,1.54)
        pos=V((sin(a)*cos(q),sin(q),cos(a)*cos(q)))*31
        ball(star if i%3 else lamp,pos,rng.uniform(.008,.042),6)
    for i in range(37):
        a=tau*i/37
        d=V((sin(a),0,cos(a)))
        r=rng.uniform(12,27)
        h=rng.uniform(-1,4)
        disk(slate,d*r+Y*(h-6),rng.uniform(.8,1.27),12,7)
        disk(bronze,d*r+Y*(h+.63),1.26,1.27,7,.11)
        ball(lamp,d*r+Y*(h+1.37),.066)
    for h,r,q,m in [(.08,1.493,.17,slate),(.189,1.33,.05,gold),(.254,1.286,.09,chalk),(.326,1.179,.051,bronze),
                    (.42,1.128,.14,slate),(.504,1.204,.039,gold),(.568,1.25,.085,chalk),(.626,1.22,.041,tile)]:
        disk(m,(0,h,0),r,q,96)
    compass((0,.655,0),1.22,gold,False,96)
    for r in [.36,.41,.63,.69]:
        ring(aqua,(0,.661,0),r,.006,Y,96)
    for i in range(12):
        a=i*tau/12
        d=V((sin(a),0,cos(a)))
        u=d*1.27
        disk(gold,u+Y*.58,.043,.467,16,.026)
        ball(aurora,u+Y*.835,.055)
    # Return gate.
    for r,t,m in [(1.48,.163,slate),(1.38,.048,gold),(1.285,.023,aqua)]:
        arch(m,0,2.31,5.98,r,t)
    box(tile,(0,1.19,6.124),(2.67,2.43,.12))
    disk(tile,(0,2.27,6.126),1.344,.115,80,axis=Z)
    ring(pearl,(0,1.67,6.),.82,.016,Z,rise=1.65)
    compass((0,1.67,5.977),.424,gold)
    ball(aqua,(0,1.67,5.944),.114)
    release('orrery')

if __name__=='__main__':
    passage()
    lens()
    planets()
    lensmaker()
    orrery()
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(root/'art'/'interiors.blend'),compress=True)
