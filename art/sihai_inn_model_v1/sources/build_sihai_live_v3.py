"""Editable Sihai Inn candidate, executed by root through isolated direct Blender CLI.

Authoring only: no game data, collision, navigation or gameplay authority is created.
This file deliberately performs no render. Root renders/inspects the saved scene
in a separate invocation. The concept supplies appearance direction only; no image
pixels are sampled. All maps and geometry below are authored mathematically here.
Blender MCP transport is blocked as separately evidenced; this is direct CLI.
"""
from pathlib import Path
from math import sin, cos, pi, exp, sqrt
import hashlib
import json
import shutil
import struct
import zlib

import bpy
from mathutils import Vector, Matrix


ORIGINAL_ROOT = Path(r"E:/Jianghu/design_review/sihai_runtime_model_20261019_v1")
ROOT = Path(r"E:/Jianghu/design_review/sihai_live_inn_20261019_v1/model")
BLEND_PATH = ROOT / "sihai_inn_live_v1.blend"
GLB_PATH = ROOT / "sihai_inn_live_v1.glb"
BINDING_PATH = ORIGINAL_ROOT / "source_binding.json"
SCENE_NAME = "JH_Sihai_Model_Study_v1"
BINDING_SHA256 = "92275303c02e2e645847b6b9714c935f28bbaecdba904bdc6e7b2f7b336271cb"
FLOOR_Z = {"floor_1": 0.0, "floor_2": 3.4}
COLLECTIONS = {}
MATERIALS = {}
MESHES = []
SOURCE_OBSTACLES = []
EXPORT_OBJECTS = []
TEXTURE_RECEIPTS = []
SEMANTIC_RECEIPTS = []
SEMANTICS_PATH = ROOT.parent / "art_audit" / "furniture_semantics_v1.json"
SEMANTICS = {}
SEMANTICS_SHA256 = '43b1f9518adc5cdd47c4cb3b54b63902749da477e1452265cb06ced735e96882'
AUTHORED_BASE_PIXELS = {}


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def collection(name):
    coll = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(coll)
    COLLECTIONS[name] = coll
    return coll


def srgb_to_linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + .055) / 1.055) ** 2.4


def color(hex_value):
    s = hex_value.lstrip("#")
    return tuple(srgb_to_linear(int(s[i:i+2], 16) / 255) for i in (0, 2, 4)) + (1,)


def hash01(x, y, seed=0):
    n = ((x * 73856093) ^ (y * 19349663) ^ (seed * 83492791)) & 0xffffffff
    n = ((n ^ (n >> 13)) * 1274126177) & 0xffffffff
    return (n & 65535) / 65535.0


def texture_signal(kind, x, y, n):
    u, v = x / n, y / n
    noise = hash01(x, y, 17)
    broad = sin(2 * pi * u) * sin(2 * pi * v)
    if kind == "wood":
        warped = u * 42 + 1.15 * sin(2*pi*v) + .22*sin(2*pi*v*7)
        fiber = sin(2*pi*warped)
        fine = sin(2*pi*(u*103 + .4*sin(2*pi*v*3)))
        return .52 + .075*fiber + .022*fine + .018*(noise-.5) + .018*broad
    if kind == "slate":
        veins = sin(2*pi*(u*4+v*11+.23*sin(2*pi*u*2)))
        return .5 + .035*veins + .035*(noise-.5) + .022*broad
    if kind == "plaster":
        grain = (hash01(x//5, y//5, 41)-.5)
        return .61 + .035*grain + .014*(noise-.5) + .020*broad
    if kind == "stone":
        seam = min(u % .25, .25-u % .25, v % .5, .5-v % .5)
        return .5 + .035*(noise-.5) + .045*(hash01(x//12,y//10,6)-.5) - (.055 if seam < .006 else 0)
    return .5 + .08*(noise-.5)


def write_encoded_png(path,width,height,pixels):
    """Write explicit encoded 8-bit channel values; no implicit Blender save transform."""
    def chunk(kind,data):
        return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data)&0xffffffff)
    rows=bytearray()
    for y in range(height):
        rows.append(0)
        start=y*width*4
        for value in pixels[start:start+width*4]:
            rows.append(round(max(0,min(1,value))*255))
    header=struct.pack(">IIBBBBB",width,height,8,6,0,0,0)
    path.write_bytes(b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",header)+chunk(b"IDAT",zlib.compress(bytes(rows),6))+chunk(b"IEND",b""))


def image_map(kind, suffix, base_rgb, size=256):
    pixels=[]
    for y in range(size):
        for x in range(size):
            t = texture_signal(kind, x, y, size)
            if suffix == "basecolor":
                # Values below are explicitly encoded sRGB samples in the PNG.
                # Blender then decodes the loaded sRGB texture exactly once.
                rgb = [max(.012,min(.95,channel*(.78+.40*t))) for channel in base_rgb]
            elif suffix == "roughness":
                rough = (.66 if kind == "slate" else .79) + .12*(t-.5)
                rgb = [rough, rough, rough]
            else:
                dx = texture_signal(kind, (x+1)%size, y, size)-texture_signal(kind, (x-1)%size, y, size)
                dy = texture_signal(kind, x, (y+1)%size, size)-texture_signal(kind, x, (y-1)%size, size)
                strength = .42 if kind == "wood" else .25
                normal = Vector((-dx*strength, -dy*strength, 1)).normalized()
                rgb = [(normal.x+1)/2, (normal.y+1)/2, (normal.z+1)/2]
            pixels.extend((*rgb, 1.0))
    path = ROOT / "maps" / (kind + "_" + suffix + ".png")
    write_encoded_png(path,size,size,pixels)
    image=bpy.data.images.load(str(path),check_existing=False)
    image.name="JH_"+kind+"_"+suffix
    image.colorspace_settings.name="sRGB" if suffix=="basecolor" else "Non-Color"
    image.pack()
    if suffix=="basecolor":
        AUTHORED_BASE_PIXELS[image.name]=pixels
    TEXTURE_RECEIPTS.append({"path": str(path), "sha256": digest(path), "kind": suffix, "size": [size,size]})
    return image


def tinted_base_image(source_image, name, tint):
    """Bake a small color factor into real pixels so Blender and GLB agree."""
    width,height=source_image.size
    pixels=list(AUTHORED_BASE_PIXELS[source_image.name])
    for i in range(0,len(pixels),4):
        for channel in range(3):
            pixels[i+channel]=min(1.0,pixels[i+channel]*tint[channel])
    path=ROOT/"maps"/(name+".png")
    write_encoded_png(path,width,height,pixels)
    image=bpy.data.images.load(str(path),check_existing=False)
    image.name="JH_"+name
    image.colorspace_settings.name="sRGB"
    image.pack()
    TEXTURE_RECEIPTS.append({"path":str(path),"sha256":digest(path),"kind":"basecolor_tint_baked","size":[width,height],"encoded_srgb_tint":list(tint)})
    return image


def pbr(name, hex_value, roughness=.75, texture_kind=None, metallic=0, emission=0):
    mat = bpy.data.materials.new("JH_" + name)
    mat.use_nodes = True
    mat.diffuse_color = color(hex_value)
    nodes, links = mat.node_tree.nodes, mat.node_tree.links
    principled = nodes.get("Principled BSDF")
    principled.inputs["Base Color"].default_value = color(hex_value)
    principled.inputs["Roughness"].default_value = roughness
    principled.inputs["Metallic"].default_value = metallic
    if emission:
        principled.inputs["Emission Color"].default_value = color(hex_value)
        principled.inputs["Emission Strength"].default_value = emission
    if texture_kind:
        maps = MATERIALS["maps_" + texture_kind]
        for suffix, socket in (("basecolor", "Base Color"), ("roughness", "Roughness")):
            tex = nodes.new("ShaderNodeTexImage")
            tex.image = maps[suffix]
            tex.label = "Portable authored " + suffix
            tex.extension = "REPEAT"
            links.new(tex.outputs["Color"], principled.inputs[socket])
        tex = nodes.new("ShaderNodeTexImage")
        tex.image = maps["normal"]
        tex.extension = "REPEAT"
        normal = nodes.new("ShaderNodeNormalMap")
        normal.inputs["Strength"].default_value = .35
        links.new(tex.outputs["Color"], normal.inputs["Color"])
        links.new(normal.outputs["Normal"], principled.inputs["Normal"])
    MATERIALS[name] = mat
    return mat


class MeshBatch:
    """Mesh primitives, explicit face UVs and transforms; no expensive mesh operators."""
    def __init__(self, name, coll, material, bevel=0):
        self.name, self.coll, self.material, self.bevel = name, coll, material, bevel
        self.verts, self.faces, self.uvs = [], [], []

    def face(self, points, uv=None):
        start = len(self.verts)
        self.verts.extend([tuple(p) for p in points])
        self.faces.append(tuple(range(start,start+len(points))))
        if uv is None:
            # Stable planar box/polygon projection; UVs remain real mesh data in GLB.
            normal = (Vector(points[1])-Vector(points[0])).cross(Vector(points[2])-Vector(points[0]))
            axis = max(range(3), key=lambda i: abs(normal[i]))
            axes = [i for i in range(3) if i != axis]
            uv = [(p[axes[0]]*.65,p[axes[1]]*.65) for p in points]
        self.uvs.append(uv)

    def box(self, center, dims, matrix=None):
        cx,cy,cz = center
        sx,sy,sz = [a/2 for a in dims]
        pts = [Vector((cx+x*sx,cy+y*sy,cz+z*sz)) for x,y,z in
               ((-1,-1,-1),(1,-1,-1),(1,1,-1),(-1,1,-1),(-1,-1,1),(1,-1,1),(1,1,1),(-1,1,1))]
        if matrix is not None:
            pts = [matrix @ p for p in pts]
        for idx in ((0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)):
            self.face([pts[i] for i in idx])

    def beam(self, a, b, width, depth=None):
        a,b = Vector(a),Vector(b)
        direction = b-a
        transform = Matrix.Translation((a+b)/2) @ direction.to_track_quat("Z","Y").to_matrix().to_4x4()
        self.box((0,0,0),(width,depth or width,direction.length),transform)

    def cylinder(self, center, radius, height, sides=12, top_radius=None):
        x,y,z = center
        top_radius = radius if top_radius is None else top_radius
        ring0 = [(x+radius*cos(2*pi*i/sides),y+radius*sin(2*pi*i/sides),z-height/2) for i in range(sides)]
        ring1 = [(x+top_radius*cos(2*pi*i/sides),y+top_radius*sin(2*pi*i/sides),z+height/2) for i in range(sides)]
        for i in range(sides):
            j=(i+1)%sides
            self.face((ring0[i],ring0[j],ring1[j],ring1[i]),((i/sides,0),(j/sides,0),(j/sides,1),(i/sides,1)))
        self.face(ring0[::-1])
        self.face(ring1)

    def lathe(self, center, profile, sides=20):
        x,y,z=center
        for (r0,h0),(r1,h1) in zip(profile,profile[1:]):
            for i in range(sides):
                j=(i+1)%sides
                self.face(((x+r0*cos(2*pi*i/sides),y+r0*sin(2*pi*i/sides),z+h0),
                           (x+r0*cos(2*pi*j/sides),y+r0*sin(2*pi*j/sides),z+h0),
                           (x+r1*cos(2*pi*j/sides),y+r1*sin(2*pi*j/sides),z+h1),
                           (x+r1*cos(2*pi*i/sides),y+r1*sin(2*pi*i/sides),z+h1)),
                          ((i/sides,h0),(j/sides,h0),(j/sides,h1),(i/sides,h1)))

    def finish(self):
        if not self.faces:
            return None
        mesh=bpy.data.meshes.new(self.name+"_Mesh")
        mesh.from_pydata(self.verts,[],self.faces)
        mesh.materials.append(self.material)
        mesh.update()
        layer=mesh.uv_layers.new(name="UVMap")
        for poly,uv in zip(mesh.polygons,self.uvs):
            for idx,coord in zip(poly.loop_indices,uv):
                layer.data[idx].uv=coord
        obj=bpy.data.objects.new(self.name,mesh)
        self.coll.objects.link(obj)
        obj["jh_asset_role"]="presentation_mesh"
        obj["jh_procedural_authoring"]="build_sihai_live_v1.py; no concept pixels sampled"
        if self.bevel:
            mod=obj.modifiers.new("Small worn edges","BEVEL")
            mod.width=self.bevel
            mod.segments=2
            mod.limit_method="ANGLE"
            mod.angle_limit=.72
        MESHES.append(obj)
        EXPORT_OBJECTS.append(obj)
        return obj


def marker(name, cell, floor="floor_1", **props):
    obj=bpy.data.objects.new(name,None)
    COLLECTIONS["10_Source_Anchors_NO_COLLISION"].objects.link(obj)
    obj.location=(cell[0]-10+.5,-(cell[1]-36+.5),FLOOR_Z[floor])
    obj.empty_display_type="CIRCLE"
    obj.empty_display_size=.36
    obj["jh_source_cell_x"],obj["jh_source_cell_y"]=cell
    obj["jh_source_floor_id"]=floor
    obj["jh_site_id"]="qinghe.sihai_inn"
    obj["jh_has_collision_authority"]=False
    for key,value in props.items():
        obj["jh_"+key]=value
    EXPORT_OBJECTS.append(obj)
    return obj


def register_obstacle(name, floor, cell, dims, z0=0):
    # All body-height elements must be restricted to their authored solid cell.
    SOURCE_OBSTACLES.append({"name":name,"floor":floor,"cell":list(cell),"xy_size":list(dims[:2]),"bottom_above_floor":z0,"top_above_floor":z0+dims[2]})


def roof_height(y, north=True, canopy=False):
    if canopy:
        t=max(0,min(1,(1.30-y)/1.80))
        return 3.35+.80*(t**1.5)+.19*exp(-t*14)
    distance=(y+7.5) if north else (-7.5-y)
    t=1-max(0,min(1,distance/8.85))
    return 6.87+2.63*(t**1.65)+.25*exp(-t*16)


def corner_lift(x):
    d=abs(x-7.5)/8.7
    return .32*(max(0,(d-.76)/.24)**2)


def make_roof(coll, prefix, canopy=False):
    # Each tile is a solid curved clay shell, not a texture on a plane.
    batches=[MeshBatch(prefix+"_ClayVariant_"+str(i),coll,MATERIALS["slate_"+str(i)]) for i in range(3)]
    under=MeshBatch(prefix+"_TimberRoofDeck",coll,MATERIALS["wood_dark"])
    trim=MeshBatch(prefix+"_EaveFasciaAndRidge",coll,MATERIALS["wood"])
    ncol=58
    xmin,xmax=-1.05,16.05
    rows=8 if canopy else 20
    slopes=[True] if canopy else [True,False]
    for north in slopes:
        outer=1.3 if canopy else (1.35 if north else -16.35)
        inner=-.5 if canopy else -7.5
        for row in range(rows):
            a=row/rows
            b=min(1,(row+1.17)/rows)
            ya=outer+(inner-outer)*a
            yb=outer+(inner-outer)*b
            for col in range(ncol):
                center=xmin+(col+.5)*(xmax-xmin)/ncol
                half=(xmax-xmin)/ncol*.485
                batch=batches[(col*17+row*5+(0 if north else 2))%3]
                # Three transverse strips give tapered, visibly rounded tiles.
                for segment in range(3):
                    sy0=ya+(yb-ya)*segment/3
                    sy1=ya+(yb-ya)*(segment+1)/3
                    for arc in range(7):
                        p0,p1=pi*arc/7,pi*(arc+1)/7
                        points=[]
                        for yy,pp in ((sy0,p0),(sy0,p1),(sy1,p1),(sy1,p0)):
                            xx=center-half*cos(pp)
                            rel=(yy-ya)/(yb-ya)
                            lip=.045*((1-rel)**2)
                            zz=roof_height(yy,north,canopy)+corner_lift(xx)+.080*sin(pp)+.014+lip
                            points.append((xx,yy,zz))
                        if north:
                            points=points[::-1]
                        batch.face(points,((0,0),(1,0),(1,1),(0,1)))
                    # Closed eave/overlap end caps expose actual ceramic thickness.
                    if segment==0:
                        for arc in range(7):
                            p0,p1=pi*arc/7,pi*(arc+1)/7
                            pts=[]
                            for pp,dz in ((p0,-.055),(p1,-.055),(p1,0),(p0,0)):
                                xx=center-half*cos(pp)
                                zz=roof_height(sy0,north,canopy)+corner_lift(xx)+.080*sin(pp)+.059+dz
                                pts.append((xx,sy0,zz))
                            batch.face(pts)
                # Underside closes each tile shell as a longitudinal curved slab.
                xx0,xx1=center-half,center+half
                batch.face(((xx0,ya,roof_height(ya,north,canopy)+corner_lift(xx0)-.026),
                            (xx0,yb,roof_height(yb,north,canopy)+corner_lift(xx0)-.026),
                            (xx1,yb,roof_height(yb,north,canopy)+corner_lift(xx1)-.026),
                            (xx1,ya,roof_height(ya,north,canopy)+corner_lift(xx1)-.026)))
        # Roof decking polygon strips follow the actual curved roof contour.
        for seg in range(20):
            ya=outer+(inner-outer)*seg/20
            yb=outer+(inner-outer)*(seg+1)/20
            under.face(((xmin,ya,roof_height(ya,north,canopy)-.085),(xmax,ya,roof_height(ya,north,canopy)-.085),
                        (xmax,yb,roof_height(yb,north,canopy)-.085),(xmin,yb,roof_height(yb,north,canopy)-.085)))
        for col in range(32):
            x=xmin+(col+.5)*(xmax-xmin)/32
            # A single outer-to-ridge chord crosses above this convex roof
            # profile. Follow the actual curve below the clay surface instead.
            for piece in range(20):
                y0=outer+(inner-outer)*piece/20
                y1=outer+(inner-outer)*(piece+1)/20
                trim.beam((x,y0,roof_height(y0,north,canopy)-.22),
                          (x,y1,roof_height(y1,north,canopy)-.22),.13,.15)
        # Individual rafter tails below the overhanging eave.
        for col in range(48):
            x=xmin+(col+.5)*(xmax-xmin)/48
            tail=outer+(.13 if north else -.13)
            trim.beam((x,tail,roof_height(outer,north,canopy)-.25),(x,outer+(-.65 if north else .65),roof_height(outer,north,canopy)-.20),.09,.115)
    for x in (-.95,15.95):
        for north in slopes:
            outer=1.3 if canopy else (1.35 if north else -16.35)
            inner=-.5 if canopy else -7.5
            for j in range(24):
                ya=outer+(inner-outer)*j/24
                yb=outer+(inner-outer)*(j+1)/24
                trim.beam((x,ya,roof_height(ya,north,canopy)+corner_lift(x)),(x,yb,roof_height(yb,north,canopy)+corner_lift(x)),.16,.18)
    if not canopy:
        ridge=batches[0]
        # Ridge cap as repeated barrel tiles and modest curved end finials.
        for j in range(58):
            x=-1.1+j*17.2/58
            ridge.box((x,-7.5,9.58),(.31,.38,.16))
        for end in (-1,1):
            x=7.5+end*8.65
            for j in range(8):
                ridge.box((x+end*j*.038,-7.5,9.65+j*.065),(.2,.25,.12))
        # Closed gable walls have real thickness and sit wholly above floor2
        # actor headroom. They follow the roof profile rather than exposing an
        # empty attic void on the east/west sides in the inspection camera.
        gable=MeshBatch(prefix+"_ClosedPlasterGables",coll,MATERIALS["plaster"],.01)
        edge=MeshBatch(prefix+"_GableTimberFrames",coll,MATERIALS["wood_dark"],.012)
        profile=[(-14.5,6.72),(-.5,6.72)]
        for i in range(29):
            y=-.5-i*.5
            profile.append((y,roof_height(y,y>=-7.5,False)-.15))
        for x in (.5,14.5):
            xa,xb=x-.11,x+.11
            gable.face([(xa,y,z) for y,z in profile][::-1])
            gable.face([(xb,y,z) for y,z in profile])
            for i,(y,z) in enumerate(profile):
                yb,zb=profile[(i+1)%len(profile)]
                gable.face(((xa,y,z),(xb,y,z),(xb,yb,zb),(xa,yb,zb)))
            edge.box((x,-7.5,6.83),(.28,14.15,.20))
            edge.beam((x,-7.5,6.85),(x,-7.5,9.26),.19)
            for ya,yb in ((-.5,-7.5),(-7.5,-14.5)):
                for j in range(14):
                    y0=ya+(yb-ya)*j/14
                    y1=ya+(yb-ya)*(j+1)/14
                    edge.beam((x,y0,roof_height(y0,y0>=-7.5)-.11),(x,y1,roof_height(y1,y1>=-7.5)-.11),.17)
        gable.finish()
        edge.finish()
    for batch in batches:
        obj=batch.finish()
        obj["jh_detail"]="Individual curved roof tile rows with ceramic thickness, authored portable textures"
    under.finish()
    trim.finish()


def make_floor(floor, coll):
    z=FLOOR_Z[floor]
    stone=MeshBatch("Sihai_"+floor+"_FoundationSlab",coll,MATERIALS["stone"],.018)
    stone.box((7.5,-7.5,z-.15),(15,15,.24))
    stone.finish()
    material=MATERIALS["wood" if floor=="floor_2" else "stone"]
    boards=MeshBatch("Sihai_"+floor+"_HandLaidFloor",coll,material,.004)
    if floor=="floor_2":
        # Narrow staggered planks replace the giant square checkerboard. Entire
        # floor remains below the presentation body-volume bottom of .12m.
        for iy in range(45):
            x=-1.25 if iy%2 else 0
            while x<15:
                end=min(15,x+2.5)
                start=max(0,x)
                if end>start:
                    boards.box(((start+end)/2,-(iy+.5)/3,z-.018),(end-start-.012,.322,.035))
                x+=2.5
    else:
        for iy in range(20):
            x=-.75 if iy%2 else 0
            while x<15:
                end=min(15,x+1.5)
                start=max(0,x)
                if end>start:
                    boards.box(((start+end)/2,-(iy+.5)*.75,z-.018),(end-start-.012,.738,.035))
                x+=1.5
    boards.finish()
    # Muted flat woven strips are visual wear/floor dressing only, <= .025m.
    rug=MeshBatch("Sihai_"+floor+"_LowWovenMats",coll,MATERIALS["linen"])
    for sx,sy,w,h in (((11,38,5,1),(11,43,4,1)) if floor=="floor_1" else ((11,39,5,1),(11,44,4,1))):
        rug.box((sx-10+w/2,-(sy-36+h/2),z+.012),(w-.12,h-.18,.018))
    rug.finish()


def make_boundary_floor(binding, floor, wall_colls, ceiling_coll):
    z=FLOOR_Z[floor]
    mats={"plaster":MATERIALS["plaster"],"stone":MATERIALS["stone"],"wood":MATERIALS["wood"]}
    batches={}
    for label,target_coll in wall_colls.items():
        batches[label]={k:MeshBatch("Sihai_"+floor+"_"+label+"_"+k,target_coll,m,.012 if k!="wood" else .008) for k,m in mats.items()}
        batches[label]["lattice"]=MeshBatch("Sihai_"+floor+"_"+label+"_RecessedWindowLattice",target_coll,MATERIALS["wood_dark"],.004)
        batches[label]["paper"]=MeshBatch("Sihai_"+floor+"_"+label+"_WindowPaper",target_coll,MATERIALS["paper"])
    solids=set(map(tuple,binding["inn"]["floor_data"][floor]["derived_solid_cells_row_major"]))
    for sx,sy in sorted(solids):
        ix,iy=sx-10,sy-36
        if ix not in (0,14) and iy not in (0,14):
            continue
        north=iy==0
        side="North" if north else "South" if iy==14 else "West" if ix==0 else "East"
        b=batches[side]
        x,y=ix+.5,-iy-.5
        is_y_wall=iy in (0,14)
        dims=(.985,.30,2.98) if is_y_wall else (.30,.985,2.98)
        # Windows have real depth, sills, lintels and lattice. Geometry is entirely
        # inside the source solid boundary cell; it never opens a new legal route.
        window = (is_y_wall and ix in (2,3,4,10,11,12)) or (not is_y_wall and iy in (3,4,9,10))
        baseh=.83 if floor=="floor_1" else .70
        winh=1.52
        if window:
            b["plaster"].box((x,y,z+baseh/2),(dims[0],dims[1],baseh))
            toph=3.08-baseh-winh
            b["plaster"].box((x,y,z+baseh+winh+toph/2),(dims[0],dims[1],toph))
            if is_y_wall:
                b["wood"].box((x,y,z+baseh+.02),(1.0,.46,.10))
                b["wood"].box((x,y,z+baseh+winh),(.99,.42,.12))
                for dx in (-.43,.43):
                    b["wood"].box((x+dx,y,z+baseh+winh/2),(.09,.37,winh))
                # Window backing is thin real mesh; luminous interior is optional art.
                b["paper"].box((x,y-.025 if north else y+.025,z+baseh+winh/2),(.77,.018,winh-.12))
                for dx in (-.30,-.15,0,.15,.30):
                    b["lattice"].box((x+dx,y+.11 if north else y-.11,z+baseh+winh/2),(.035,.045,winh-.10))
                for dz in (.25,.63,1.0,1.32):
                    b["lattice"].box((x,y+.11 if north else y-.11,z+baseh+dz),(.83,.045,.035))
            else:
                b["wood"].box((x,y,z+baseh+.02),(.46,1.0,.10))
                b["wood"].box((x,y,z+baseh+winh),(.42,.99,.12))
                for dy in (-.43,.43):
                    b["wood"].box((x,y+dy,z+baseh+winh/2),(.37,.09,winh))
                b["paper"].box((x+.025,y,z+baseh+winh/2),(.018,.77,winh-.12))
                for dy in (-.30,-.15,0,.15,.30):
                    b["lattice"].box((x+.11,y+dy,z+baseh+winh/2),(.045,.035,winh-.1))
                for dz in (.25,.63,1.0,1.32):
                    b["lattice"].box((x+.11,y,z+baseh+dz),(.045,.83,.035))
        else:
            b["plaster"].box((x,y,z+1.54),dims)
        # Low stone masonry is never allowed to close the actual one-cell door.
        sd=(.985,.37,.38) if is_y_wall else (.37,.985,.38)
        b["stone"].box((x,y,z+.19),sd)
        # Regular timber posts break the facade into architectural bays.
        if (is_y_wall and ix in (0,1,5,6,8,9,13,14)) or (not is_y_wall and iy%3==0):
            b["wood"].box((x,y,z+1.61),(.23,.28,3.15))
            b["stone"].box((x,y,z+.19),(.38,.38,.38))
            for zz,dx,dy in ((2.73,.42,.45),(2.85,.60,.48),(2.97,.78,.51)):
                b["wood"].box((x,y,z+zz),(dx,dy,.105))

        # Joinery and a continuous dark wainscot are restricted to these exact
        # authored boundary solids. The north open doorway remains untouched.
        if is_y_wall:
            b["wood"].box((x,y,z+.61),(.985,.335,.11))
            b["wood"].box((x,y,z+2.96),(.985,.355,.16))
            b["wood"].box((x,y,z+.44),(.985,.325,.30))
            for dx in (-.44,.44):
                b["wood"].box((x+dx,y,z+1.72),(.055,.355,2.40))
        else:
            b["wood"].box((x,y,z+.61),(.335,.985,.11))
            b["wood"].box((x,y,z+2.96),(.355,.985,.16))
            b["wood"].box((x,y,z+.44),(.325,.985,.30))
            for dy in (-.44,.44):
                b["wood"].box((x,y+dy,z+1.72),(.355,.055,2.40))
        register_obstacle("boundary",floor,(sx,sy),(.985,.985,3.1))
    for b in batches.values():
        for batch in b.values():
            batch.finish()
    # All spanning beams have body headroom and are above the source floor.
    timber=MeshBatch("Sihai_"+floor+"_StructuralBeamsAboveHeadroom",ceiling_coll,MATERIALS["wood_dark"],.015)
    for y in (-.5,-7.5,-14.5):
        timber.box((7.5,y,z+3.13),(14.35,.27,.24))
    for x in (.5,7.5,14.5):
        timber.box((x,-7.5,z+3.13),(.24,14.35,.24))
    timber.finish()
    # One-meter clear north door is authoritative. No illustrative central stair.
    if floor=="floor_1":
        door=MeshBatch("Sihai_NorthDoor_OneSourceCell_Clear",wall_colls["North"],MATERIALS["wood_dark"],.012)
        door.box((7.5,-.5,2.78),(1.05,.34,.22))
        door.finish()


def make_partitions_and_furniture(binding, floor, coll):
    z=FLOOR_Z[floor]
    data=binding["inn"]["floor_data"][floor]
    wall=MeshBatch("Sihai_"+floor+"_AuthoredPartitions",coll,MATERIALS["plaster"],.015)
    trim=MeshBatch("Sihai_"+floor+"_PartitionTimber",coll,MATERIALS["wood"],.01)
    for sx,sy,w,h in data["source_partition_rects_cells"]:
        x=sx-10+.5
        y=-(sy-36+h/2)
        wall.box((x,y,z+1.28),(.26,h-.035,2.55))
        trim.box((x,y,z+2.58),(.35,h,.15))
        for iy in range(h):
            cell=(sx,sy+iy)
            register_obstacle("authored_partition",floor,cell,(.35,.985,2.65))
            if iy in (0,h-1):
                trim.box((x,-(sy+iy-36+.5),z+1.31),(.33,.20,2.62))

    # Dark partition rails and inset joinery share the exact authored solid cells.
    for sx,sy,w,h in data["source_partition_rects_cells"]:
        x=sx-10+.5
        for iy in range(h):
            y=-(sy+iy-36+.5)
            for zz in (.18,.62,1.90,2.48):
                trim.box((x,y,z+zz),(.31,.985,.065))
            for yy in (-.40,.40):
                trim.box((x,y+yy,z+1.33),(.31,.05,2.37))
    wall.finish()
    trim.finish()

    for i,furnishing in enumerate(data["source_furnishings"]):
        sx,sy=furnishing["cell"]
        art=furnishing["art"]
        key=floor+":"+str(sx)+","+str(sy)
        semantic=SEMANTICS[key]
        if semantic["art_id"]!=art:
            raise RuntimeError("Semantic audit source ID mismatch: "+key)
        role=semantic["model_role"]
        x,y=sx-10+.5,-(sy-36+.5)
        name="Sihai_"+floor+"_SourceFurniture_%02d_Art%d_%s"%(i,art,role)
        wood=MeshBatch(name+"_Wood",coll,MATERIALS["wood"],.009)
        dark=MeshBatch(name+"_Details",coll,MATERIALS["wood_dark"],.004)
        metal=MeshBatch(name+"_Iron",coll,MATERIALS["iron"],.002)
        ceramic=MeshBatch(name+"_Ceramic",coll,MATERIALS["ceramic"])
        cloth=MeshBatch(name+"_Linen",coll,MATERIALS["paper"],.006)
        stone=MeshBatch(name+"_Masonry",coll,MATERIALS["stone"],.006)
        bedding={16:"bed_red",19:"bed_blue",20:"bed_green",21:"bed_green",23:"bed_gold"}
        fabric=MeshBatch(name+"_WovenCover",coll,MATERIALS[bedding.get(art,"linen")],.004)
        def legs(h=.66,wide=.30):
            for xx in (-wide,wide):
                for yy in (-.27,.27):
                    wood.box((x+xx,y+yy,z+h/2),(.075,.075,h))

        if role in ("l_counter","corner_counter"):
            # The source atlas shows the L shape; both arms stay in the same
            # original source solid cell rather than inventing a longer counter.
            for cx,cy,dx,dy in ((x,y-.23,.87,.39),(x-.24,y,.39,.86)):
                wood.box((cx,cy,z+.41),(dx,dy,.77))
                wood.box((cx,cy,z+.82),(dx+.035,dy+.035,.09))
                dark.box((cx,cy+.02,z+.13),(dx+.01,dy+.01,.075))
            for xx in (-.33,-.11,.12,.34):
                dark.box((x+xx,y-.025,z+.44),(.025,.018,.56))
            cloth.box((x+.18,y-.23,z+.88),(.23,.22,.018))
            dark.box((x-.24,y+.18,z+.88),(.18,.19,.035))
        elif role in ("round_table","round_stool"):
            h=.76 if role=="round_table" else .45
            legs(h-.05,.24)
            wood.cylinder((x,y,z+h),.43,.09,32)
            if role=="round_table":
                ceramic.cylinder((x,y,z+h+.05),.36,.018,32)
                ceramic.lathe((x+.10,y,z+h+.065),[(.02,0),(.12,.025),(.13,.06),(.11,.08)],16)
        elif role=="bed":
            legs(.32,.33)
            wood.box((x,y,z+.30),(.86,.88,.13))
            cloth.box((x,y,z+.41),(.77,.76,.12))
            cloth.box((x,y-.25,z+.51),(.55,.19,.10))
            wood.box((x,y-.42,z+.65),(.88,.07,.66))
            for xx in (-.40,.40):
                wood.box((x+xx,y-.40,z+.63),(.075,.075,.86))
            fabric.box((x,y+.13,z+.487),(.76,.42,.025))
            for xx in (-.31,.31):
                dark.box((x+xx,y+.13,z+.503),(.012,.40,.012))
        elif role in ("table","dining_table","desk","counter"):
            legs(.72,.32)
            wood.box((x,y,z+.76),(.88,.82,.10))
            for xx in (-.30,.30):
                wood.box((x+xx,y,z+.30),(.045,.61,.045))
            if role=="counter":
                dark.box((x,y+.35,z+.40),(.79,.045,.61))
                for xx in (-.30,0,.30):
                    wood.box((x+xx,y+.38,z+.40),(.055,.035,.62))
                cloth.box((x-.19,y,z+.825),(.28,.31,.035))
                for zz in (.85,.90):
                    wood.box((x+.19,y-.08,z+zz),(.27,.32,.035))
            elif role=="desk":
                cloth.box((x-.10,y,z+.825),(.40,.42,.018))
                dark.box((x+.23,y,z+.83),(.12,.23,.045))
                dark.beam((x+.21,y+.14,z+.83),(x+.07,y+.10,z+.85),.015)
            else:
                ceramic.lathe((x+.12,y+.04,z+.82),[(.02,0),(.14,.025),(.15,.065),(.13,.09)],16)
                for xx in (-.23,.24):
                    ceramic.lathe((x+xx,y-.18,z+.82),[(.065,0),(.08,.07),(.07,.11)],12)
                wood.box((x-.23,y+.11,z+.83),(.026,.30,.018))
        elif role in ("stool","bench","chair"):
            legs(.41,.26)
            wood.box((x,y,z+.46),(.76,.57,.10))
            if role=="chair":
                for xx in (-.32,.32):
                    wood.box((x+xx,y-.25,z+.69),(.07,.07,.65))
                for zz in (.77,.93):
                    wood.box((x,y-.25,z+zz),(.70,.07,.08))
            for xx in (-.26,.26):
                dark.box((x+xx,y,z+.18),(.045,.48,.045))
        elif role in ("cabinet","wardrobe","chest","cupboard","drawer_chest"):
            if role=="drawer_chest":
                wood.box((x,y,z+.51),(.82,.71,.96))
                for zz in (.23,.52,.81):
                    dark.box((x,y+.367,z+zz),(.72,.025,.25))
                    wood.box((x,y+.389,z+zz),(.67,.018,.20))
                    metal.box((x,y+.41,z+zz),(.11,.025,.026))
                for zz in (.05,1.02):
                    wood.box((x,y,z+zz),(.88,.77,.065))
            else:
                high=1.42 if role in ("wardrobe","cupboard") else .90 if role=="cabinet" else .55
                wood.box((x,y,z+high/2+.05),(.80,.70,high))
                dark.box((x,y+.36,z+high/2+.06),(.70,.018,high-.12))
                for xx in (-.18,.18):
                    wood.box((x+xx,y+.385,z+high/2+.06),(.32,.025,high-.18))
                    metal.box((x+xx*.35,y+.41,z+high*.58),(.025,.025,.075))
                for zz in (.07,high+.08):
                    wood.box((x,y,z+zz),(.87,.76,.08))
                if role=="chest":
                    for xx in (-.28,.28):
                        metal.box((x+xx,y+.395,z+.32),(.05,.025,.47))
        elif role in ("shelf","bookshelf","vessel_shelf","empty_shelf","stocked_shelf"):
            high=1.45
            dark.box((x,y-.29,z+high/2),(.80,.055,high))
            for xx in (-.36,.36):
                wood.box((x+xx,y,z+high/2),(.075,.64,high))
            for zz in (.09,.55,1.01,1.45):
                wood.box((x,y,z+zz),(.82,.68,.06))
            for level in (() if role=="empty_shelf" else (.59,1.05)):
                for idx,xx in enumerate((-.21,.17)):
                    if role=="bookshelf":
                        for k in range(3):
                            cloth.box((x+xx,y+.03,z+level+.035+k*.055),(.24,.33,.045))
                    else:
                        ceramic.lathe((x+xx,y+.03,z+level),[(.08,0),(.13,.12),(.10,.24),(.065,.28)],14)
        elif role in ("barrel","barrels","jar","urn"):
            if role in ("jar","urn"):
                ceramic.lathe((x,y,z),[(.18,.02),(.29,.15),(.31,.41),(.22,.61),(.17,.65)],24)
                wood.cylinder((x,y,z+.67),.18,.035,20)
            else:
                for off,r,h in ((-.16,.24,.78),(.24,.145,.54)):
                    wood.lathe((x+off,y,z),[(r*.85,.04),(r,.20),(r*1.04,h*.52),(r*.88,h)],20)
                    wood.cylinder((x+off,y,z+h),r*.89,.035,20)
                    for zz in (.14,h-.12):
                        metal.lathe((x+off,y,z+zz),[(r*1.025,0),(r*1.025,.035)],20)
        elif role in ("stove","hearth","cooking_stove","steaming_stove","brick_hearth"):
            stone.box((x,y,z+.34),(.84,.78,.64))
            dark.box((x,y+.397,z+.23),(.35,.025,.26))
            stone.box((x,y,z+.69),(.89,.84,.08))
            metal.cylinder((x-.12,y,z+.74),.22,.045,24)

            if role=="steaming_stove" or art==59:
                for zz in (.79,.91,1.03):
                    wood.lathe((x-.10,y,z+zz),[(.20,0),(.23,.02),(.23,.105),(.20,.12)],24)
                    dark.lathe((x-.10,y,z+zz+.02),[(.232,0),(.232,.018)],24)
                wood.lathe((x-.10,y,z+1.15),[(.23,0),(.21,.055),(.08,.12),(.035,.14)],24)
            elif role=="brick_hearth" or art==60:
                stone.box((x,y-.32,z+.88),(.86,.15,.98))
                metal.cylinder((x-.12,y,z+.79),.25,.045,24)
                for xx in (-.29,-.04,.21):
                    dark.box((x+xx,y+.395,z+.42),(.17,.018,.018))
            else:
                metal.lathe((x-.12,y,z+.765),[(.12,0),(.22,.10),(.23,.19),(.20,.22)],24)
            wood.box((x+.27,y+.03,z+.76),(.05,.40,.035))
        elif role in ("screen","room_screen"):
            for xx in (-.36,0,.36):
                wood.box((x+xx,y,z+.91),(.055,.12,1.79))
                wood.box((x+xx,y,z+.05),(.20,.54,.08))
            for panel,xx in enumerate((-.265,0,.265)):
                yy=y+(.045 if panel%2 else -.045)
                cloth.box((x+xx,yy,z+.97),(.245,.035,1.42))
                # Restrained authored ink-like mountain strokes, not copied pixels.
                for k in range(3):
                    a=(x+xx-.10,yy+.023,z+.52+k*.15)
                    b=(x+xx+.005,yy+.023,z+.78+k*.14)
                    c=(x+xx+.10,yy+.023,z+.60+k*.10)
                    dark.beam(a,b,.009)
                    dark.beam(b,c,.009)
            for zz in (.27,1.68):
                wood.box((x,y,z+zz),(.82,.14,.075))
        elif role in ("crate","basket","sack","storage"):
            if role=="basket":
                wood.lathe((x,y,z),[(.23,.03),(.32,.42),(.34,.49)],20)
                for zz in (.10,.20,.30,.40,.49):
                    dark.lathe((x,y,z+zz),[(.25+zz*.18,0),(.25+zz*.18,.022)],20)
            elif role=="sack":
                cloth.lathe((x,y,z),[(.18,0),(.31,.18),(.27,.46),(.10,.61),(.12,.65)],20)
            else:
                wood.box((x,y,z+.28),(.78,.70,.52))
                for xx in (-.30,.30):
                    dark.box((x+xx,y+.36,z+.29),(.055,.025,.51))
                for zz in (.04,.55):
                    dark.box((x,y+.36,z+zz),(.80,.025,.045))
        else:
            raise RuntimeError("Unimplemented audited furniture role: "+role+" for "+key)
        for batch in (wood,dark,metal,ceramic,cloth,stone,fabric):
            obj=batch.finish()
            if obj:
                obj["jh_source_floor_id"]=floor
                obj["jh_source_art_id"]=art
                obj["jh_source_cell_x"],obj["jh_source_cell_y"]=sx,sy
                obj["jh_art_interpretation"]=role
                obj["jh_semantic_evidence"]=str(SEMANTICS_PATH)
                obj["jh_semantic_confidence"]=semantic.get("confidence","visual_inference")
        SEMANTIC_RECEIPTS.append({"key":key,"source_art_id":art,"model_role":role,"evidence":semantic})
        register_obstacle(name,floor,(sx,sy),(.92,.92,1.90))


def make_facade_details():
    coll=COLLECTIONS["06_Facade_Details_North_Cutaway"]
    wood=MeshBatch("Sihai_Exterior_SignAndCarvedBrackets",coll,MATERIALS["wood_dark"],.013)
    gilt=MeshBatch("Sihai_Exterior_GiltInlay",coll,MATERIALS["gold"],.005)
    wood.box((7.5,1.45,3.05),(4.35,.25,.67))
    for zz in (2.72,3.38):
        gilt.box((7.5,1.60,zz),(4.40,.035,.045))
    for x in (5.30,9.70):
        gilt.box((x,1.60,3.05),(.045,.035,.69))
    # Real brackets sit in north boundary solid cells (except the clear door).
    for x in (.5,1.5,5.5,6.5,8.5,9.5,13.5,14.5):
        for level,width in ((2.40,.32),(2.53,.52),(2.66,.72)):
            wood.box((x,-.12,level),(width,.52,.12))
        wood.beam((x,-.47,2.15),(x,.19,2.74),.14)
    # Horizontal second floor sill and railing modules remain inside the solid
    # north boundary band; these are windows, never an invented balcony walkway.
    for x in (2.5,3.5,4.5,10.5,11.5,12.5):
        for zz in (3.84,4.17):
            wood.box((x,-.24,zz),(.98,.075,.07))
        for off in (-.37,-.19,0,.19,.37):
            wood.box((x+off,-.24,4.0),(.042,.055,.34))
    wood.finish()
    gilt.finish()
    # Use the project's redistributable SIL OFL Chinese font, never an embedded
    # commercial Windows font. Preserve its existing licence and raw hash.
    font_dir=Path(r"E:/Jianghu/worktrees/sihai-live-model-20261019/godot/assets/fonts")
    font_path=font_dir/"fusion-pixel-12px-monospaced-zh_hans.ttf"
    license_path=font_dir/"OFL.txt"
    if not font_path.is_file() or not license_path.is_file():
        raise RuntimeError("The existing project OFL Chinese font and licence are required")
    provenance=ROOT/"provenance"
    provenance.mkdir(exist_ok=True)
    shutil.copyfile(license_path,provenance/"fusion_pixel_OFL.txt")
    (provenance/"font_source.json").write_text(json.dumps({"font":str(font_path),"font_sha256":digest(font_path),"license":str(license_path),"license_sha256":digest(license_path),"embedding":"Packed in editable blend; converted sign geometry in GLB","license_copy":str(provenance/"fusion_pixel_OFL.txt")},ensure_ascii=False,indent=2),encoding="utf-8")
    font=bpy.data.fonts.load(str(font_path))
    font.pack()
    curve=bpy.data.curves.new("Sihai_Sign_EditableChineseText","FONT")
    curve.body="四海客栈"
    curve.font=font
    curve.align_x="CENTER"
    curve.align_y="CENTER"
    curve.size=.52
    curve.space_character=1.32
    curve.extrude=.012
    curve.bevel_depth=.0025
    obj=bpy.data.objects.new("Sihai_Sign_四海客栈",curve)
    coll.objects.link(obj)
    obj.location=(7.5,1.61,3.05)
    # North inspection camera sees the facade from +Y with world -X as screen
    # right; this orientation gives an outward +Y normal and readable text.
    obj.rotation_euler=(pi/2,0,pi)
    curve.materials.append(MATERIALS["gold"])
    # Convert only this newly-created text. Selection is explicit.
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active=obj
    bpy.ops.object.convert(target="MESH")
    obj=bpy.context.view_layer.objects.active
    obj["jh_label"]="四海客栈"
    obj["jh_font_source"]=str(font_path)
    obj["jh_font_note"]="Existing project Fusion Pixel Chinese font under SIL OFL; licence and raw hashes preserved in provenance/"
    MESHES.append(obj)
    EXPORT_OBJECTS.append(obj)
    # Two geometrically ribbed warm lanterns. Hanging positions are source-solid
    # north facade cells; the one-cell door has no obstruction.
    paper=MeshBatch("Sihai_TwoLanterns_PaperBodies",coll,MATERIALS["lantern"])
    ribs=MeshBatch("Sihai_TwoLanterns_RibsAndTassels",coll,MATERIALS["wood_dark"])
    metal=MeshBatch("Sihai_TwoLanterns_MetalCaps",coll,MATERIALS["gold"])
    for x in (6.5,8.5):
        y=-.5
        paper.lathe((x,y,1.82),[(.1,-.36),(.22,-.25),(.27,0),(.22,.25),(.1,.36)],24)
        for i in range(12):
            a=2*pi*i/12
            for (rr0,h0),(rr1,h1) in zip(((.1,-.36),(.22,-.25),(.27,0),(.22,.25)),((.22,-.25),(.27,0),(.22,.25),(.1,.36))):
                ribs.beam((x+rr0*cos(a),y+rr0*sin(a),1.82+h0),(x+rr1*cos(a),y+rr1*sin(a),1.82+h1),.013)
        for zz in (1.44,2.20):
            metal.cylinder((x,y,zz),.12,.05,20)
        ribs.beam((x,y,2.23),(x,y,2.49),.025)
        ribs.beam((x,y,1.42),(x,y,1.12),.035)
    paper.finish()
    ribs.finish()
    metal.finish()


def make_source_markers(binding):
    marker("Door_North",[17,36],role="source_door",source_id="qinghe.sihai_inn")
    marker("ANCHOR_ExteriorArrival",[17,35],role="source_exterior_arrival",source_site="street")
    for floor in FLOOR_Z:
        marker("Stair_Floor1" if floor=="floor_1" else "Stair_Floor2",[23,48],floor,role="source_same_cell_floor_portal",physical_run="UNAUTHORED_REQUIRES_DESIGN")
    marker("Rest_Floor2",[12,38],"floor_2",role="source_open_rest_anchor")
    for name,cell in (("HomeLiang",[14,39]),("HomeSong",[13,41]),("HomeGuest",[13,45])):
        marker("ANCHOR_"+name,cell,"floor_2",role="source_open_home_anchor")
    for name,cell in (("WorkHost",[13,42]),("WorkKitchen",[20,46])):
        marker("ANCHOR_"+name,cell,"floor_1",role="source_open_work_anchor")
    for floor in FLOOR_Z:
        for cell in binding["inn"]["floor_data"][floor]["derived_standable_cells_row_major"]:
            marker("CELL_"+floor+"_%d_%d"%tuple(cell),cell,floor,role="source_walkable_cell",walkable=True)


def make_export_hierarchy():
    """Every facade and overhead assembly has an explicit cutaway owner."""
    root=bpy.data.objects.new("JH_Sihai_ModelRoot",None)
    COLLECTIONS["10_Source_Anchors_NO_COLLISION"].objects.link(root)
    root["jh_site_id"]="qinghe.sihai_inn"
    root["jh_source_binding_sha256"]=BINDING_SHA256
    root["jh_presentation_only"]=True
    root["jh_floor_1_height_m"]=0.0
    root["jh_floor_2_height_m"]=3.4
    root["jh_source_cell_meters"]=1.0
    EXPORT_OBJECTS.append(root)
    groups={}
    for name in ("Roof","Floor1","Floor2","NorthWalls1","SouthWalls1","EastWalls1","WestWalls1",
                 "NorthWalls2","SouthWalls2","EastWalls2","WestWalls2","Ceiling1","Ceiling2","SourceAnchors"):
        obj=bpy.data.objects.new(name,None)
        COLLECTIONS["10_Source_Anchors_NO_COLLISION"].objects.link(obj)
        obj.parent=root
        EXPORT_OBJECTS.append(obj)
        groups[name]=obj
    mapping={"Roof":["01_Roof_Main","02_Roof_NorthCanopy"]}
    for n in ("1","2"):
        mapping["Floor"+n]=["03_Floor_1" if n=="1" else "04_Floor_2","08_FurnitureAndPartitions_Floor"+n]
        mapping["Ceiling"+n]=["07_Ceiling_Floor"+n]
        for side in ("North","South","East","West"):
            mapping[side+"Walls"+n]=["05_Walls_Floor"+n+"_"+side]
    mapping["NorthWalls1"].append("06_Facade_Details_North_Cutaway")
    grouped=set()
    for name,coll_names in mapping.items():
        for coll_name in coll_names:
            for obj in list(COLLECTIONS[coll_name].objects):
                obj.parent=groups[name]
                grouped.add(obj)
    for obj in EXPORT_OBJECTS:
        if obj is root or obj in groups.values() or obj in grouped:
            continue
        obj.parent=groups["SourceAnchors"]
    return root


def make_preview_stage():
    """Non-export lighting and neutral scale stage, not synthetic game terrain."""
    coll=COLLECTIONS["90_NONEXPORT_LightingAndStage"]
    ground=MeshBatch("STAGE_ONLY_NeutralGround",coll,MATERIALS["stage"],.03)
    ground.box((7.5,-7.5,-.37),(100,100,.2))
    obj=ground.finish()
    EXPORT_OBJECTS.remove(obj)
    MESHES.remove(obj)
    obj["jh_asset_role"]="nonexport_preview_stage"
    for name,loc,energy,size,hexcol in (
        ("Key_WarmNorthwest",(-5,10,20),3800,11,"FFF0D5"),
        ("Fill_NorthEast",(24,5,12),2400,10,"D6E5EE"),
        ("Rim_South",(7,-21,17),3500,9,"FFE2B0"),
    ):
        data=bpy.data.lights.new(name,"AREA")
        data.energy=energy
        data.shape="DISK"
        data.size=size
        data.color=color(hexcol)[:3]
        light=bpy.data.objects.new(name,data)
        coll.objects.link(light)
        light.location=loc
        light.rotation_euler=(Vector((7.5,-7.5,3.8))-light.location).to_track_quat("-Z","Y").to_euler()
    for name,pos,target,scale in (
        ("CAM_Exterior_North_Inspection",(7.5,25,20.15),(7.5,-7.5,5.0),34.0),
        ("CAM_Floor1_Cutaway_North",(7.5,14,25),(7.5,-7.5,.8),22.5),
        ("CAM_Floor1_Cutaway_South",(7.5,-28,22),(7.5,-7.5,.65),22.5),
        ("CAM_Floor2_Cutaway_South",(7.5,-28,25.4),(7.5,-7.5,4.05),22.5),
        ("CAM_Floor2_Cutaway_North",(7.5,14,28),(7.5,-7.5,4.2),22.5),
        ("CAM_Exterior_Inspect_Oblique",(27,20,20),(7.5,-7.5,5.0),34.0),
        ("CAM_Exterior_South_GameplayCardinal",(7.5,-36,18.3),(7.5,-7.5,5.0),34.0),
    ):
        data=bpy.data.cameras.new(name)
        data.type="ORTHO"
        data.ortho_scale=scale
        data.lens=50
        data.clip_end=250
        camera=bpy.data.objects.new(name,data)
        coll.objects.link(camera)
        camera.location=pos
        camera.rotation_euler=(Vector(target)-camera.location).to_track_quat("-Z","Y").to_euler()
    scene=bpy.context.scene
    sun_data=bpy.data.lights.new("Sun_NeutralDaylight","SUN")
    sun_data.energy=1.4
    sun_data.angle=.18
    sun_data.color=(1.0,.97,.92)
    sun=bpy.data.objects.new("Sun_NeutralDaylight",sun_data)
    coll.objects.link(sun)
    sun.rotation_euler=(.42,-.38,-.42)
    scene.camera=bpy.data.objects["CAM_Exterior_South_GameplayCardinal"]
    scene.render.engine="CYCLES"
    scene.cycles.device="CPU"
    scene.cycles.samples=32
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1600
    scene.render.resolution_y=900
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format="PNG"
    scene.render.film_transparent=False
    scene.world=bpy.data.worlds.new("Sihai_NeutralDaylight")
    scene.world.use_nodes=True
    bg=scene.world.node_tree.nodes.get("Background")
    bg.inputs["Color"].default_value=(.32,.39,.45,1)
    bg.inputs["Strength"].default_value=.70
    scene.view_settings.view_transform="AgX"
    scene.view_settings.look="AgX - Medium High Contrast"
    scene.render.filepath=str(ROOT/"renders"/"exterior_north_v4.png")


def verify_source_occupation(binding):
    findings=[]
    for item in SOURCE_OBSTACLES:
        solids=set(map(tuple,binding["inn"]["floor_data"][item["floor"]]["derived_solid_cells_row_major"]))
        if tuple(item["cell"]) not in solids:
            findings.append("Obstacle assigned to source walkable: "+item["name"]+str(item["cell"]))
        if max(item["xy_size"])>1.000001:
            findings.append("Obstacle exceeds its source cell: "+item["name"])
    if findings:
        raise RuntimeError("Source occupancy authoring check failed: "+json.dumps(findings))
    return {"status":"PASS_AUTHORING_METADATA_ONLY","obstacle_records":len(SOURCE_OBSTACLES),"new_walkable_body_obstructions":0,
            "limit":"Checks authored occupied-cell metadata and maximum footprint sizes; runtime nav/collision and an evaluated-mesh clearance audit are separate gates.",
            "stairs":"No physical stair run invented; exact source east-back floor portal markers only.",
            "clear_open_anchors":[[12,38],[14,39],[13,41],[13,45],[13,42],[20,46]],
            "source_standable_counts":{"floor_1":145,"floor_2":152}}


def main():
    if Path(bpy.data.filepath).resolve()!=BLEND_PATH.resolve():
        raise RuntimeError("Refusing to author anything except the explicitly bootstrapped study blend: "+bpy.data.filepath)
    if digest(BINDING_PATH)!=BINDING_SHA256:
        raise RuntimeError("Source binding changed; inspect it before updating the construction script pin")
    binding=json.loads(BINDING_PATH.read_text(encoding="utf-8-sig"))
    global SEMANTICS
    if digest(SEMANTICS_PATH)!=SEMANTICS_SHA256:
        raise RuntimeError("Pinned independently reviewed furniture audit changed")
    semantic_document=json.loads(SEMANTICS_PATH.read_text(encoding="utf-8-sig"))
    SEMANTICS={row["floor_id"]+":"+str(row["cell"][0])+","+str(row["cell"][1]):row for row in semantic_document["furnishings"]}
    expected_keys={floor+":"+str(row["cell"][0])+","+str(row["cell"][1]) for floor in FLOOR_Z for row in binding["inn"]["floor_data"][floor]["source_furnishings"]}
    if set(SEMANTICS)!=expected_keys or len(SEMANTICS)!=25:
        raise RuntimeError("Require exact 25-cell audited source semantics before building")
    scene=bpy.context.scene
    if scene.name!=SCENE_NAME:
        raise RuntimeError("Refusing to modify a different scene: "+scene.name)
    if len(scene.objects):
        raise RuntimeError("Build v1 requires its new empty bootstrapped scene; preserve prior work and use another version for revisions")
    # Bootstrap left the separate factory Scene in the new file. Remove only
    # that known new factory scene and its stock three objects, never user data.
    removed_factory=[]
    for other in list(bpy.data.scenes):
        if other is scene:
            continue
        if other.name!="Scene" or set(obj.name for obj in other.objects)!={"Cube","Camera","Light"}:
            raise RuntimeError("Unexpected non-study scene; refuse removal: "+other.name)
        for obj in list(other.objects):
            removed_factory.append(obj.name)
            bpy.data.objects.remove(obj,do_unlink=True)
        bpy.data.scenes.remove(other)
    (ROOT/"maps").mkdir(exist_ok=True)
    (ROOT/"renders").mkdir(exist_ok=True)
    names=["01_Roof_Main","02_Roof_NorthCanopy","03_Floor_1","04_Floor_2",
           "06_Facade_Details_North_Cutaway","08_FurnitureAndPartitions_Floor1","08_FurnitureAndPartitions_Floor2",
           "10_Source_Anchors_NO_COLLISION","90_NONEXPORT_LightingAndStage"]
    for n in ("1","2"):
        names.append("07_Ceiling_Floor"+n)
        names.extend("05_Walls_Floor"+n+"_"+side for side in ("North","South","East","West"))
    for name in names:
        collection(name)
    for kind,rgb in (("wood",(.255,.175,.115)),("slate",(.23,.275,.30)),("plaster",(.70,.665,.565)),("stone",(.37,.385,.37))):
        MATERIALS["maps_"+kind]={suffix:image_map(kind,suffix,rgb) for suffix in ("basecolor","roughness","normal")}
    pbr("wood","76502F",texture_kind="wood")
    pbr("wood_light","71553B",.78)
    pbr("wood_dark","32251B",.78)
    for i,tint in enumerate(((.97,.985,1.0),(1.025,1.02,1.015),(.94,.965,.985))):
        MATERIALS["maps_slate_"+str(i)]=dict(MATERIALS["maps_slate"])
        MATERIALS["maps_slate_"+str(i)]["basecolor"]=tinted_base_image(MATERIALS["maps_slate"]["basecolor"],"slate_variant_%d_basecolor"%i,tint)
        pbr("slate_"+str(i),"42545B",.62,texture_kind="slate_"+str(i))
    pbr("plaster","C0AF8E",texture_kind="plaster")
    pbr("stone","6D736E",texture_kind="stone")
    pbr("stone_light","777768",.87)
    pbr("paper","B1A482",.88)
    pbr("linen","7D765E",.94)
    pbr("bed_red","6D3030",.94)
    pbr("bed_blue","3F526E",.94)
    pbr("bed_green","4E6650",.94)
    pbr("bed_gold","998052",.94)
    pbr("lantern","FFAF53",.75,emission=.50)
    pbr("gold","B98E42",.43,metallic=.58)
    pbr("iron","323A36",.48,metallic=.68)
    pbr("ceramic","375552",.27)
    pbr("stage","343B36",.95)
    for floor in FLOOR_Z:
        number="1" if floor=="floor_1" else "2"
        make_floor(floor,COLLECTIONS["03_Floor_1" if number=="1" else "04_Floor_2"])
        make_boundary_floor(binding,floor,{side:COLLECTIONS["05_Walls_Floor"+number+"_"+side] for side in ("North","South","East","West")},COLLECTIONS["07_Ceiling_Floor"+number])
        make_partitions_and_furniture(binding,floor,COLLECTIONS["08_FurnitureAndPartitions_Floor"+number])
    make_roof(COLLECTIONS["01_Roof_Main"],"Sihai_MainRoof")
    make_roof(COLLECTIONS["02_Roof_NorthCanopy"],"Sihai_NorthCanopy",canopy=True)
    make_facade_details()
    make_source_markers(binding)
    make_export_hierarchy()
    make_preview_stage()
    occupation=verify_source_occupation(binding)
    scene["jh_source_binding_sha256"]=BINDING_SHA256
    scene["jh_site_id"]="qinghe.sihai_inn"
    scene["jh_axis_mapping"]="Blender X=sourceX-10+.5; Y=-(sourceY-36+.5); Z=height. glTF standard Y-up => Godot (X,height,+sourceY)."
    scene["jh_geometry_tuning"]="1 source cell = 1 presentation meter; floor2=3.4m; roof/camera/materials are presentation tuning."
    scene["jh_camera_axes"]="North facade camera is an inspection view with source East screen-left; the south camera preserves north-up gameplay East screen-right. Geometry is never mirrored."
    scene["jh_runtime_status"]="LIVE_INN_CANDIDATE_PENDING_ROOT_ART_ACCEPTANCE_AND_NATIVE_INTEGRATION"
    bpy.context.view_layer.update()
    # Only authored meshes and source marker empties, no stage/cameras/lights.
    bpy.ops.object.select_all(action="DESELECT")
    for obj in EXPORT_OBJECTS:
        obj.select_set(True)
    bpy.context.view_layer.objects.active=MESHES[0]
    root=bpy.data.objects["JH_Sihai_ModelRoot"]
    descendants={root}
    def add_children(parent):
        for child in parent.children:
            descendants.add(child)
            add_children(child)
    add_children(root)
    if descendants!=set(EXPORT_OBJECTS):
        raise RuntimeError("Export selection differs from exact study root descendants")
    export_contract={
        "schema":"jianghu.sihai_model.expected_export.v1",
        "scope":"Actual Blender model-root descendant set before export; compare GLB node names and which nodes own meshes, not exporter-dependent mesh datablock names.",
        "root_node":"JH_Sihai_ModelRoot",
        "source_binding_sha256":BINDING_SHA256,
        "expected_node_names":sorted(obj.name for obj in EXPORT_OBJECTS),
        "expected_mesh_node_names":sorted(obj.name for obj in EXPORT_OBJECTS if obj.type=="MESH"),
        "expected_empty_node_names":sorted(obj.name for obj in EXPORT_OBJECTS if obj.type=="EMPTY"),
        "objects":[{"name":obj.name,"blender_type":obj.type,"parent":obj.parent.name if obj.parent else None,"mesh_datablock_name":obj.data.name if obj.type=="MESH" else None} for obj in sorted(EXPORT_OBJECTS,key=lambda item:item.name)],
        "forbidden_node_names":["Cube","Camera","Light","STAGE_ONLY_NeutralGround"],
        "required_direct_groups":["Roof","Floor1","Floor2","NorthWalls1","SouthWalls1","EastWalls1","WestWalls1","NorthWalls2","SouthWalls2","EastWalls2","WestWalls2","Ceiling1","Ceiling2","SourceAnchors"],
        "runtime_gameplay_or_collision_authority":False,
    }
    export_contract_path=ROOT/"export_contract.expected.json"
    export_contract_path.write_text(json.dumps(export_contract,ensure_ascii=False,indent=2),encoding="utf-8")
    export_args=dict(filepath=str(GLB_PATH),export_format="GLB",use_selection=True,
                     export_yup=True,export_extras=True,export_cameras=False,export_lights=False,
                     export_apply=True,export_texcoords=True,export_normals=True,export_materials="EXPORT")
    if "use_active_scene" in bpy.ops.export_scene.gltf.get_rna_type().properties.keys():
        export_args["use_active_scene"]=True
    bpy.ops.export_scene.gltf(**export_args)
    bpy.ops.object.select_all(action="DESELECT")
    bpy.ops.wm.save_as_mainfile(filepath=str(BLEND_PATH))
    deps=bpy.context.evaluated_depsgraph_get()
    triangles=0
    points=[]
    for obj in MESHES:
        evaluated=obj.evaluated_get(deps)
        mesh=evaluated.to_mesh()
        mesh.calc_loop_triangles()
        triangles+=len(mesh.loop_triangles)
        points.extend(obj.matrix_world@Vector(corner) for corner in obj.bound_box)
        evaluated.to_mesh_clear()
    bounds={"min":[round(min(p[i] for p in points),4) for i in range(3)],"max":[round(max(p[i] for p in points),4) for i in range(3)]}
    receipt={"schema":"jianghu.sihai_live_model_authoring.v1","status":"BUILT_EXPORTED_SAVED_PENDING_ART_REVIEW",
             "blend":str(BLEND_PATH),"glb":str(GLB_PATH),"blend_sha256":digest(BLEND_PATH),"glb_sha256":digest(GLB_PATH),
             "source_binding_sha256":BINDING_SHA256,"build_script_sha256":digest(__file__),"builder_parent_sha256":"3171548e10d6e7fceb0a5e92e9d6757ba1987e9ac3a0425e43efa29e5ec0834a",
             "mesh_objects":len(MESHES),"export_objects":len(EXPORT_OBJECTS),"evaluated_triangles":triangles,"blender_bounds":bounds,
             "maps":TEXTURE_RECEIPTS,"source_occupation_authoring_check":occupation,
             "furniture_semantics":SEMANTIC_RECEIPTS,"semantic_source_sha256":digest(SEMANTICS_PATH),
             "stage_exported":False,"render_executed":False,"game_engine_executed":False,
             "removed_only_new_factory_objects":removed_factory,"export_exact_root_descendants":True,
             "expected_export_contract":str(export_contract_path),"expected_export_contract_sha256":digest(export_contract_path),
             "color_workflow":"Explicit encoded sRGB PNGs loaded as sRGB once; normal/roughness loaded Non-Color. No implicit image.save color transform.",
             "texture_provenance":"Mathematical patterns authored by this script. No concept or video image pixels sampled.",
             "font":"Existing project Fusion Pixel Chinese font SIL OFL, packed in blend; GLB converted sign geometry; provenance licence and raw hashes retained.",
             "remaining_gates":["Inspect actual exterior and cutaway renders","Check missing-file summary","Audit evaluated mesh body clearance","Verify native Godot import and material/axis/anchor parity before runtime use"]}
    (ROOT/"build_receipt_live_v1.json").write_text(json.dumps(receipt,ensure_ascii=False,indent=2),encoding="utf-8")
    return {k:receipt[k] for k in ("status","blend","glb","mesh_objects","evaluated_triangles","blender_bounds")}


if __name__=="__main__":
    result=main()
    print(json.dumps(result,ensure_ascii=False))
