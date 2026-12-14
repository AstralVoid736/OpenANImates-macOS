"""Blender background authoring entry point. All dimensions in metres, Y up, positive Z toward the door.
blender -b --factory-startup --python-exit-code 1 --python tools/apartment/model.py
"""
from collections import defaultdict
from math import cos, sin, tau, pi, sqrt, exp, ceil
from pathlib import Path
import random
import sys

import bpy
import bmesh
from mathutils import Vector as V, Matrix

HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE))
sys.dont_write_bytecode=True
DEST = HERE.parents[1] / "src/desktop/game/assets"
rng = random.Random(589)
bpy.ops.wm.read_factory_settings(use_empty=True)
groups = defaultdict(lambda: ([], [], [], []))
bevel_normals = defaultdict(dict)
group = "Room"

# Each object is a rigid assembly or one deforming sheet. The engine animates them independently.
def part(name):
    global group
    group = name

def geometry(vertices, faces, mat, uv=None, smooth=False, grain=None):
    points, polygons, tags, coords = groups[group]
    first = len(points)
    points.extend((x,-z,y) for x,y,z in vertices)
    for face in faces:
        polygons.append(tuple(first+i for i in face))
        tags.append((mat, smooth))
        if uv is not None:
            coords.extend((uv[i][0],1-uv[i][1]) for i in face)
        else:
            a,b,c = (V(vertices[i]) for i in face[:3])
            normal = (b-a).cross(c-a)
            omit = max(range(3),key=lambda i: abs(normal[i]))
            u,v = [(2,1),(0,2),(0,1)][omit]
            if grain is not None and grain[0] == v:
                u,v = v,u
            for i in face:
                p = vertices[i]
                if mat.startswith("pages."):
                    coords.append((p[2]*500.,p[1]*18.))
                elif grain is not None:
                    coords.append((p[u]*.69+grain[1],p[v]*1.63+grain[2]))
                else:
                    coords.append((p[u]*.72, p[v]*1.45))

def box(pos, size, mat, bevel=0, rot=None, segments=3):
    x,y,z = [d*.5 for d in size]
    pts = [(a*x,b*y,c*z) for c in (-1,1) for b in (-1,1) for a in (-1,1)]
    faces = [(0,2,3,1),(4,5,7,6),(0,1,5,4),(2,6,7,3),(0,4,6,2),(1,3,7,5)]
    if bevel:
        # Solve the normals against the rounded box, keeping the large flat
        # panels flat and the highlight continuous around a milled corner.
        radius=min(bevel,min(size)*.49)
        if radius>=.016: segments=max(segments,5)
        elif radius>=.009: segments=max(segments,4)
        elif radius<.0017: segments=1
        elif radius<.004: segments=min(segments,2)
        bm = bmesh.new()
        verts = [bm.verts.new(p) for p in pts]
        for face in faces:
            bm.faces.new([verts[i] for i in face])
        bmesh.ops.bevel(bm,geom=list(bm.edges),offset=radius,
                        segments=segments,affect='EDGES',profile=.5)
        bm.verts.index_update()
        pts = [v.co.copy() for v in bm.verts]
        faces = [[v.index for v in f.verts] for f in bm.faces]
        bm.free()
    center = V(pos)
    verts=[center + (rot @ V(p) if rot is not None else V(p)) for p in pts]
    grain=None
    if mat.startswith(("wood.","walnut.")):
        grain=(max(range(3),key=lambda k:size[k]),sin(center.y*41+center.z*7)*.47,
               sin(center.x*17+center.y*31+center.z*23)*.46)
    # Subdivide just the large flat receivers. Density comes from the scale
    # of the occluders, not the length of an ornament's bevel.
    remaining=[]
    for face in faces:
        if len(face)==4 and group not in ("Stage","Track"):
            a,b,c,d=(verts[k] for k in face)
            wide,tall=(b-a).length,(d-a).length
            if min(wide,tall)>.046 and wide*tall>.018 and (a+c-b-d).length<.00005:
                step=.085
                base=group.partition("@")[0]
                if base in ("Shell","Rug","HallShell","BedroomFloor","HallFloor","Roof","BathShell","BathFloor","EntryShell","EntryFloor"):
                    step=.185 if mat.startswith("plaster.") else .115
                    if base in ("HallFloor","Roof"): step=.165
                if base=="Desk" and abs(a.y-.78)<.0001 and abs(c.y-.78)<.0001: step=.029
                if group=="DeskShared" and mat.startswith("fabric."): step=.038
                mid=(a+c)*.5
                if (group in ("Shell","BedroomFloor") and (mid.y<-.01 or mid.y>3.001 or abs(mid.x)>2.98 or abs(mid.z)>2.98)):
                    remaining.append(face)
                    continue
                nu,nv=ceil(wide/step),ceil(tall/step)
                panels=[a+(b-a)*(i/nu)+(d-a)*(j/nv) for j in range(nv+1) for i in range(nu+1)]
                tiles=[(q,q+1,q+nu+2,q+nu+1) for j in range(nv) for q in range(j*(nu+1),j*(nu+1)+nu)]
                geometry(panels,tiles,mat,grain=grain)
                continue
        remaining.append(face)
    if not remaining: return
    if bevel:
        base=len(groups[group][0])
        bounds=(x-radius,y-radius,z-radius)
        for i,p in enumerate(pts):
            n=V([v-max(-half,min(v,half)) for v,half in zip(p,bounds)]).normalized()
            if rot is not None: n=rot@n
            bevel_normals[group][base+i]=(n.x,-n.z,n.y)
    geometry(verts,remaining,mat,smooth=bool(bevel),grain=grain)

def quad(pts,mat):
    geometry(pts,[(0,1,2,3)],mat,[(0,0),(1,0),(1,1),(0,1)])

def illustration(pts,cell,aspect=1.):
    # Interior print, cropped to the actual proportions of its cover.
    u,v=.25+.5*(cell%2),.25+.5*(cell//2)
    w,h=.239*min(1.,aspect),.239*min(1.,1./aspect)
    geometry(pts,[(3,2,1,0)],"print.ffffff",[(u-w,v-h),(u+w,v-h),(u+w,v+h),(u-w,v+h)])

# Convert Blender's built-in vector letters once, then stamp them onto the
# actual cap, spine or face plate. No installed system font or UI overlays.
letters={}
def legend(text,center,right,up,width,height,mat):
    if text not in letters:
        font=bpy.data.curves.new("Typeset","FONT")
        font.body=text
        font.resolution_u=3
        font.fill_mode="FRONT"
        block=bpy.data.objects.new("Typeset",font)
        bpy.context.collection.objects.link(block)
        bpy.context.view_layer.update()
        obj=block.evaluated_get(bpy.context.evaluated_depsgraph_get())
        mesh=obj.to_mesh()
        mesh.calc_loop_triangles()
        vs=[v.co.xy.copy() for v in mesh.vertices]
        fs=[tuple(t.vertices) for t in mesh.loop_triangles]
        if vs and fs:
            low=V((min(p.x for p in vs),min(p.y for p in vs)))
            high=V((max(p.x for p in vs),max(p.y for p in vs)))
            letters[text]=([p-(low+high)*.5 for p in vs],fs,high-low)
        obj.to_mesh_clear()
        bpy.data.objects.remove(block,do_unlink=True)
        bpy.data.curves.remove(font)
    if text in letters:
        pts,faces,span=letters[text]
        scale=min(width/max(span.x,.001),height/max(span.y,.001))
        u,v=V(right)*scale,V(up)*scale
        geometry([V(center)+u*p.x+v*p.y for p in pts],faces,mat)

def cap_text(text,center,w,h,mat):
    legend(text,center,(1,0,0),(0,0,-1),w,h,mat)

def face_text(text,center,w,h,mat):
    legend(text,center,(1,0,0),(0,1,0),w,h,mat)

def grid(n,m,fn,mat,invert=False,smooth=True):
    uv = [(i/n,j/m) for j in range(m+1) for i in range(n+1)]
    pts = [fn(u,v) for u,v in uv]
    faces = []
    for j in range(m):
        for i in range(n):
            a = i + (n+1)*j
            face = (a,a+1,a+n+2,a+n+1)
            faces.append(face[::-1] if invert else face)
    geometry(pts,faces,mat,uv,smooth)

def tube(path,rad,mat,n=10):
    path = list(map(V,path))
    normal = None
    pts,uv,faces = [],[],[]
    for i,p in enumerate(path):
        axis = (path[min(len(path)-1,i+1)]-path[max(0,i-1)]).normalized()
        if normal is None:
            normal = axis.orthogonal().normalized()
        side = axis.cross(normal).normalized()
        normal = side.cross(axis).normalized()
        r = rad if isinstance(rad,(float,int)) else rad[i]
        for j in range(n):
            pts.append(p+r*(normal*cos(tau*j/n)+side*sin(tau*j/n)))
            uv.append((i/(len(path)-1),j/n))
            if i:
                a = (i-1)*n+j
                b = (i-1)*n+(j+1)%n
                faces.append((a,b,b+n,a+n))
    faces.extend([tuple(reversed(range(n))),tuple(range(len(pts)-n,len(pts)))])
    geometry(pts,faces,mat,uv,True)

def arc(points,r,mat,n=10,steps=14):
    a,b,c,d = map(V,points)
    tube([a*(1-t)**3+3*b*t*(1-t)**2+3*c*t*t*(1-t)+d*t**3
          for t in (i/steps for i in range(steps+1))],r,mat,n)

def lathe(at,profile,mat,n=32):
    def point(u,v):
        h,r = profile[round(v*(len(profile)-1))]
        return V(at)+V((r*cos(u*tau),h,r*sin(u*tau)))
    grid(n,len(profile)-1,point,mat,True)

def signed_pow(x,p): return abs(x)**p*(1 if x>=0 else -1)

# Careful contact profiles. Heights and semiaxes are in metres.
def vessel(x,z,rows,mat,exponent=.64,segments=72):
    def point(u,v):
        row=rows[round(v*(len(rows)-1))]
        y,w,d=row[:3]
        dz=row[3] if len(row)>3 else 0
        dx=row[4] if len(row)>4 else 0
        return (x+dx+w*signed_pow(cos(tau*u),exponent),y,z+dz+d*signed_pow(sin(tau*u),exponent))
    grid(segments,len(rows)-1,point,mat,True)

def welt(x,y,z,w,d,r,mat,e=.64):
    tube([(x+w*signed_pow(cos(tau*i/96),e),y,z+d*signed_pow(sin(tau*i/96),e))
          for i in range(97)],r,mat,8)

def ring(at,r,rad,mat,n=36):
    tube([V(at)+V((r*cos(i*tau/n),0,r*sin(i*tau/n))) for i in range(n+1)],rad,mat,7)

def bulb(center,r,mat,n=18,m=10,rot=None):
    def point(u,v):
        a,b = u*tau,(v-.5)*3.137
        p = V((r[0]*cos(a)*cos(b),r[1]*sin(b),r[2]*sin(a)*cos(b)))
        return V(center)+(rot @ p if rot is not None else p)
    grid(n,m,point,mat,True)

def shade(x,y,z,rx,rz):
    quad([(x-rx,y,z-rz),(x+rx,y,z-rz),(x+rx,y,z+rz),(x-rx,y,z+rz)],"shadow.513346")

def R(axis,a): return Matrix.Rotation(a,3,axis)

ink = "solid.282840"
ivory = "solid.fff2d6"
gold = "metal.e6ac5a"
blue = "solid.465b78"
walnut = "walnut.976249"
ash = "wood.eec292"
petrol = "solid.215569"
rose = "solid.e77971"
aqua = "solid.64bcb5"
cream = "ceramic.fff6df"
black = "metal.24283b"
silver = "metal.abc2cc"
teal = "fabric.387b83"
stitch = "solid.efca8a"

# The scripts share the same metre-space construction helpers, palettes and mesh accumulator.
for script in ("workstation","tower","upholstery","architecture","theatre","hands","lounge","props","lighting","chess",
               "hall","sofa","kitchen","bathroom","finishes"):
    source = HERE / (script+".py")
    exec(compile(source.read_text(),str(source),"exec"))

from bake import Occlusion
ambient = Occlusion(groups)
mats = {}
for name,(verts,faces,tags,uvs) in groups.items():
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts,[],faces)
    mesh.update()
    slots = {}
    for polygon,(tag,sm) in zip(mesh.polygons,tags):
        if tag not in mats:
            mat = bpy.data.materials.new(tag)
            rgb = bytes.fromhex(tag.split(".")[1])
            mat.diffuse_color = [pow(c/255,2.2) for c in rgb]+[1.]
            mats[tag] = mat
        if tag not in slots:
            slots[tag] = len(mesh.materials)
            mesh.materials.append(mats[tag])
        polygon.material_index = slots[tag]
        polygon.use_smooth = sm
    if name in bevel_normals:
        normals=bevel_normals[name]
        mesh.normals_split_custom_set_from_vertices([normals.get(i,(0.,0.,0.)) for i in range(len(verts))])
    uv = mesh.uv_layers.new(name="UVMap")
    uv.data.foreach_set("uv",[x for p in uvs for x in p])
    ambient.write(mesh)
    obj = bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    print(name,len(verts),"verts",len(faces),"faces",len(slots),"materials")
DEST.mkdir(parents=True, exist_ok=True)
bpy.ops.export_scene.gltf(filepath=str(DEST/"studio.glb"),export_format='GLB',export_animations=False,
                          export_texcoords=True,export_normals=True,export_materials='EXPORT',
                          export_cameras=False,export_lights=False,export_yup=True)
