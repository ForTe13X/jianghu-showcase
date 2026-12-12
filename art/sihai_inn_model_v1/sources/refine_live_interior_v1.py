"""Root-executed V2 candidate: refine a NEW copy, retain the complete V1 study.

This source file is preparation only until Root launches it. It adds presentation
detail and replaces only explicit flat bench/stove faces, then turns furniture
180 degrees about its own source cell. It creates no source route or game facts.
"""
from pathlib import Path
from math import sin, cos, pi
import hashlib
import importlib.util
import json
import shutil
import bpy
from mathutils import Matrix, Vector

BASE=Path(r"E:/Jianghu/design_review/sihai_live_inn_20261019_v1/model")
ROOT=BASE/"refinement_v2"
BLEND=ROOT/"sihai_inn_live_v2.blend"
GLB=ROOT/"sihai_inn_live_v2.glb"
BASE_BLEND_SHA="b215b4bc534dfdbff9e817be64f3cf283f02099f089e7a8a24b253840f64252c"
BASE_BUILDER_SHA="3b3cee597e1e8b07923e41c66ee56cca45d119304085ff7d943ce66b817605c0"
BINDING_SHA="92275303c02e2e645847b6b9714c935f28bbaecdba904bdc6e7b2f7b336271cb"
SEMANTIC_SHA="43b1f9518adc5cdd47c4cb3b54b63902749da477e1452265cb06ced735e96882"
FLOORS={"floor_1":0.0,"floor_2":3.4}
ADDED=[]
REWRITTEN=[]

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def descendants(root):
    for child in root.children:
        yield child
        yield from descendants(child)

def load_helpers():
    source=BASE/"build_sihai_live_v3.py"
    assert digest(source)==BASE_BUILDER_SHA
    spec=importlib.util.spec_from_file_location("_jh_sihai_live_refinement_helpers",source)
    module=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.ROOT=ROOT
    module.MATERIALS={name[len("JH_"):]:mat for name,mat in bpy.data.materials.items() if name.startswith("JH_")}
    module.MATERIALS["maps_wood"]={key:bpy.data.images["JH_wood_"+key] for key in ("basecolor","roughness","normal")}
    module.COLLECTIONS={name:coll for name,coll in bpy.data.collections.items()}
    module.MESHES=[]
    module.EXPORT_OBJECTS=[]
    for name,code,rough,metal,glow in (
        ("Refine_BlueWhitePorcelain","C5CEBC",.27,0,0),
        ("Refine_IndigoGlaze","3F6172",.32,0,0),
        ("Refine_Terracotta","80513A",.70,0,0),
        ("Refine_Brick","705443",.92,0,0),
        ("Refine_Mortar","958977",.96,0,0),
        ("Refine_Ink","343C36",.98,0,0),
        ("Refine_ScrollPaper","B6AE92",.96,0,0),
        ("Refine_RunnerBorder","665B43",.98,0,0),
        ("Refine_RunnerThread","A49A7A",.98,0,0),
        ("Refine_LanternPaper","DBAA5C",.88,0,.35),
    ):
        assert "JH_"+name not in bpy.data.materials,"Refinement must run only once on a new V1 copy"
        module.pbr(name,code,rough,metallic=metal,emission=glow)
    module.pbr("Refine_WalnutGrain","5C4230",.83,texture_kind="wood")
    return module

def finish(batch,group,cell=None,floor=None,role="architectural_visual_detail"):
    obj=batch.finish()
    if obj is None:
        return None
    obj.parent=bpy.data.objects[group]
    obj["jh_procedural_authoring"]="refine_live_interior_v1.py; authored geometry, no reference pixels sampled"
    obj["jh_refinement_role"]=role
    if cell is not None:
        obj["jh_source_cell_x"],obj["jh_source_cell_y"]=cell
        obj["jh_source_floor_id"]=floor
    ADDED.append(obj)
    return obj

def rewrite_faces(obj,keep,meaning):
    """Retain UVs/material slots while replacing only the declared source faces."""
    mesh=obj.data
    retained=[poly for poly in mesh.polygons if keep(poly,mesh)]
    assert len(retained)<len(mesh.polygons),"Expected explicit faces were not identified: "+obj.name
    raw_vertices=[tuple(vertex.co) for vertex in mesh.vertices]
    polygons=[tuple(poly.vertices) for poly in retained]
    uvs=[]
    source_uv=mesh.uv_layers.active
    for poly in retained:
        uvs.append([tuple(source_uv.data[loop].uv) for loop in poly.loop_indices] if source_uv else None)
    replacement=bpy.data.meshes.new(mesh.name+"_CraftedV2")
    replacement.from_pydata(raw_vertices,[],polygons)
    for material in mesh.materials:
        replacement.materials.append(material)
    replacement.update()
    if source_uv:
        layer=replacement.uv_layers.new(name="UVMap")
        for poly,coords in zip(replacement.polygons,uvs):
            for loop,uv in zip(poly.loop_indices,coords):
                layer.data[loop].uv=uv
    for poly,old in zip(replacement.polygons,retained):
        poly.material_index=old.material_index
    obj.data=replacement
    REWRITTEN.append({"mesh":obj.name,"removed_faces":len(mesh.polygons)-len(retained),"meaning":meaning})

def source_meshes(row):
    return [obj for obj in bpy.context.scene.objects if obj.type=="MESH"
            and "SourceFurniture_" in obj.name
            and obj.get("jh_source_floor_id")==row["floor_id"]
            and obj.get("jh_source_cell_x")==row["cell"][0]
            and obj.get("jh_source_cell_y")==row["cell"][1]]

def find_material_mesh(meshes,suffix):
    found=[obj for obj in meshes if obj.name.endswith(suffix)]
    assert len(found)==1,(suffix,[obj.name for obj in meshes])
    return found[0]

def ring(batch,center,major,minor,axis="Y",segments=20,sides=6):
    x,y,z=center
    def point(a,b):
        radial=major+minor*cos(b)
        if axis=="Y":
            return (x+radial*cos(a),y+minor*sin(b),z+radial*sin(a))
        return (x+radial*cos(a),y+radial*sin(a),z+minor*sin(b))
    for i in range(segments):
        a0,a1=2*pi*i/segments,2*pi*(i+1)/segments
        for j in range(sides):
            b0,b1=2*pi*j/sides,2*pi*(j+1)/sides
            batch.face((point(a0,b0),point(a1,b0),point(a1,b1),point(a0,b1)))

def refine_furniture(h,semantic_rows):
    for row in semantic_rows:
        floor=row["floor_id"]
        z=FLOORS[floor]
        sx,sy=row["cell"]
        x,y=sx-10+.5,-(sy-36+.5)
        role=row["model_role"]
        art=row["art_id"]
        existing=source_meshes(row)
        assert existing,"Missing source furniture "+str(row)
        prefix=existing[0].name.rsplit("_",1)[0]+"_CraftV2"
        number="1" if floor=="floor_1" else "2"
        coll=h.COLLECTIONS["08_FurnitureAndPartitions_Floor"+number]
        group="Floor"+number
        wood=h.MeshBatch(prefix+"_Joinery",coll,h.MATERIALS["Refine_WalnutGrain"],.004)
        dark=h.MeshBatch(prefix+"_Inlay",coll,h.MATERIALS["wood_dark"],.002)
        metal=h.MeshBatch(prefix+"_ForgedIron",coll,h.MATERIALS["iron"],.002)
        if role=="bench":
            body=find_material_mesh(existing,"_Wood")
            def keep_seat(poly,mesh):
                points=[mesh.vertices[index].co for index in poly.vertices]
                return not all(point.z-z>=.40999 and abs(point.x-x)<=.38001
                               and abs(point.y-y)<=.28501 for point in points)
            rewrite_faces(body,keep_seat,"Replace the single flat bench seat with separate wooden slats; original legs retained")
            for offset in (-.19,0,.19):
                wood.box((x,y+offset,z+.46),(.88,.145,.085))
                for xx in (-.33,.33):
                    metal.cylinder((x+xx,y+offset,z+.505),.012,.009,8)
            for xx in (-.30,.30):
                wood.box((x+xx,y,z+.34),(.07,.57,.06))
        elif role in ("dining_table","round_table"):
            ceramic_key="Refine_BlueWhitePorcelain" if art==0 else "Refine_Terracotta"
            ceramic=h.MeshBatch(prefix+"_TeaPot",coll,h.MATERIALS[ceramic_key],.0015)
            glaze=h.MeshBatch(prefix+"_TeaPotTrim",coll,h.MATERIALS["Refine_IndigoGlaze" if art==0 else "wood_dark"])
            px,py=x-.18,y+.15
            base=z+(.825 if role=="dining_table" else .825)
            ceramic.lathe((px,py,base),[(.07,0),(.115,.025),(.14,.09),(.125,.15),(.075,.18)],24)
            ceramic.lathe((px,py,base+.18),[(.09,0),(.105,.025),(.035,.06),(.02,.075)],24)
            ceramic.beam((px+.105,py,base+.10),(px+.22,py,base+.18),.045,.06)
            ceramic.beam((px+.22,py,base+.18),(px+.24,py,base+.22),.038,.048)
            ring(ceramic,(px-.115,py,base+.10),.095,.017,"Y",20,6)
            glaze.lathe((px,py,base+.035),[(.12,0),(.127,.012)],24)
            glaze.lathe((px,py,base+.17),[(.077,0),(.077,.012)],24)
            finish(ceramic,group,row["cell"],floor,"source tea-table vessel detail")
            finish(glaze,group,row["cell"],floor,"source tea-table vessel detail")
        elif role in ("cooking_stove","steaming_stove","brick_hearth","hearth"):
            masonry=find_material_mesh(existing,"_Masonry")
            def keep_front(poly,mesh):
                points=[mesh.vertices[index].co for index in poly.vertices]
                return not (all(abs(point.y-(y+.39))<.00001 for point in points)
                            and min(point.z-z for point in points)<.03
                            and max(point.z-z for point in points)>.65)
            rewrite_faces(masonry,keep_front,"Carve only the original presentation stove front for a shallow arched firebox")
            details=find_material_mesh(existing,"_Details")
            def keep_dark(poly,mesh):
                points=[mesh.vertices[index].co for index in poly.vertices]
                return not all(abs(point.x-x)<=.17501 and y+.38449<=point.y<=y+.40951
                               and z+.09999<=point.z<=z+.36001 for point in points)
            rewrite_faces(details,keep_dark,"Remove the former flat square black firebox decal mesh")
            brick_index=len(masonry.data.materials)
            masonry.data.materials.append(h.MATERIALS["Refine_Brick"])
            for poly in masonry.data.polygons:
                levels=[masonry.data.vertices[index].co.z-z for index in poly.vertices]
                if not (min(levels)>=.64999 and max(levels)<=.73001):
                    poly.material_index=brick_index
            arch=h.MeshBatch(prefix+"_FireboxBrickwork",coll,h.MATERIALS["Refine_Brick"],.003)
            soot=h.MeshBatch(prefix+"_FireboxDepth",coll,h.MATERIALS["Refine_Ink"])
            mortar=h.MeshBatch(prefix+"_BrickMortar",coll,h.MATERIALS["Refine_Mortar"])
            r,base,center=.17,.065,.30
            fy,by=y+.39,y+.18
            def front_quad(x0,x1,z0,z1):
                arch.face(((x+x0,fy,z+z0),(x+x0,fy,z+z1),(x+x1,fy,z+z1),(x+x1,fy,z+z0)))
            front_quad(-.42,-r,.02,.66)
            front_quad(r,.42,.02,.66)
            front_quad(-r,r,.02,base)
            curve=[(-r,center)]
            curve.extend((r*cos(pi-k*pi/16),center+r*sin(pi-k*pi/16)) for k in range(1,17))
            for (ax,az),(bx,bz) in zip(curve,curve[1:]):
                arch.face(((x+ax,fy,z+az),(x+ax,fy,z+.66),(x+bx,fy,z+.66),(x+bx,fy,z+bz)))
            outline=[(-r,base)]+curve+[(r,base)]
            soot.face([(x+xx,by,z+zz) for xx,zz in outline])
            for index,(ax,az) in enumerate(outline):
                bx,bz=outline[(index+1)%len(outline)]
                arch.face(((x+ax,fy,z+az),(x+bx,fy,z+bz),(x+bx,by,z+bz),(x+ax,by,z+az)))
            for xx in (-.105,0,.105):
                metal.box((x+xx,y+.405,z+.20),(.018,.018,.25))
            metal.box((x,y+.406,z+.10),(.29,.022,.018))
            for zz in (.17,.35,.53):
                spans=((- .42,-.185),(.185,.42)) if zz<.49 else ((-.42,.42),)
                for a,b in spans:
                    mortar.box((x+(a+b)/2,y+.396,z+zz),(b-a,.009,.008))
                for xx in (-.426,.426):
                    mortar.box((x+xx,y,z+zz),(.008,.78,.008))
            for i in range(3):
                angle=2*pi*i/3
                px,py=x-.12+.23*cos(angle),y+.23*sin(angle)
                metal.beam((px,py,z+.71),(px,py,z+.79),.025)
                metal.beam((px,py,z+.79),(x-.12+.14*cos(angle),y+.14*sin(angle),z+.80),.027)
            finish(arch,group,row["cell"],floor,"source cooking furniture cavity")
            finish(soot,group,row["cell"],floor,"source cooking furniture cavity")
            finish(mortar,group,row["cell"],floor,"source cooking furniture masonry")
        elif role=="bed":
            # The existing mattress/pillow/cover becomes visible after the source
            # cell turn below; joinery and edge stitches add scale-readable depth.
            for zz in (.48,.72):
                wood.box((x,y-.373,z+zz),(.75,.018,.035))
            for xx in (-.26,0,.26):
                dark.box((x+xx,y-.365,z+.60),(.018,.012,.18))
            for yy in (-.03,.09,.21,.30):
                dark.box((x,y+yy,z+.508),(.72,.006,.006))
        elif role in ("empty_shelf","stocked_shelf"):
            for xx in (-.31,.31):
                for zz in (.10,.56,1.02,1.43):
                    wood.box((x+xx,y+.33,z+zz),(.13,.06,.075))
            for zz in (.11,.57,1.03,1.45):
                dark.box((x,y+.35,z+zz),(.74,.018,.018))
        for batch in (wood,dark,metal):
            finish(batch,group,row["cell"],floor,"source furniture crafted detail")

def wall_point(side,x,y,tangent,normal,height):
    # A point on the interior face, always within the existing solid-cell strip.
    if side=="North": return (x+tangent,y-normal,height)
    if side=="South": return (x-tangent,y+normal,height)
    if side=="West": return (x+normal,y+tangent,height)
    return (x-normal,y-tangent,height)

def wall_box(batch,side,x,y,tangent,normal,height,width,depth,span):
    center=wall_point(side,x,y,tangent,normal,height)
    dims=(width,depth,span) if side in ("North","South") else (depth,width,span)
    batch.box(center,dims)

def refine_architecture(h,binding):
    for floor,z in FLOORS.items():
        number="1" if floor=="floor_1" else "2"
        solids=set(map(tuple,binding["inn"]["floor_data"][floor]["derived_solid_cells_row_major"]))
        for side in ("North","South","East","West"):
            coll=h.COLLECTIONS["05_Walls_Floor"+number+"_"+side]
            group=side+"Walls"+number
            wood=h.MeshBatch("Sihai_"+floor+"_"+side+"_InteriorCraftedPanelsV2",coll,h.MATERIALS["Refine_WalnutGrain"],.003)
            ink=h.MeshBatch("Sihai_"+floor+"_"+side+"_InteriorDarkInlayV2",coll,h.MATERIALS["wood_dark"],.001)
            for sx,sy in sorted(solids):
                ix,iy=sx-10,sy-36
                belongs=(iy==0 if side=="North" else iy==14 if side=="South" else ix==0 and iy not in (0,14) if side=="West" else ix==14 and iy not in (0,14))
                if not belongs: continue
                x,y=ix+.5,-iy-.5
                wall_box(wood,side,x,y,0,.205,z+.47,.88,.055,.43)
                for xx in (-.41,.41):
                    wall_box(ink,side,x,y,xx,.24,z+.47,.025,.018,.38)
                for zz in (.28,.67):
                    wall_box(ink,side,x,y,0,.24,z+zz,.84,.018,.025)
                # A quiet key-fret detail occupies the existing raised panel.
                for direction in (-1,1):
                    wall_box(ink,side,x,y,direction*.30,.245,z+.48,.14,.012,.018)
                    wall_box(ink,side,x,y,direction*.23,.245,z+.52,.018,.012,.10)
                is_y=side in ("North","South")
                window=(ix in (2,3,4,10,11,12)) if is_y else iy in (3,4,9,10)
                if window:
                    baseh=.83 if floor=="floor_1" else .70
                    for offset in (-.30,-.15,0,.15,.30):
                        wall_box(wood,side,x,y,offset,.19,z+baseh+.76,.025,.045,1.40)
                    for hh in (.25,.63,1.0,1.32):
                        wall_box(wood,side,x,y,0,.19,z+baseh+hh,.84,.045,.025)
            finish(wood,group,role="source-solid interior facade panel/lattice")
            finish(ink,group,role="source-solid interior facade inlay")
        # Larger ink landscape friezes fill existing north wall window bays
        # above their lintels, never across the open source door/body volume.
        coll=h.COLLECTIONS["05_Walls_Floor"+number+"_North"]
        panel=h.MeshBatch("Sihai_"+floor+"_NorthLandscapeFriezeV2",coll,h.MATERIALS["Refine_ScrollPaper"],.002)
        frame=h.MeshBatch("Sihai_"+floor+"_NorthFriezeFrameV2",coll,h.MATERIALS["wood_dark"],.002)
        ink=h.MeshBatch("Sihai_"+floor+"_NorthFriezeInkV2",coll,h.MATERIALS["Refine_Ink"])
        for xcenter in (3.5,11.5):
            panel.box((xcenter,-.708,z+2.66),(2.65,.025,.35))
            for zz in (2.47,2.85):
                frame.box((xcenter,-.731,z+zz),(2.75,.035,.035))
            for xx in (-1.36,1.36):
                frame.box((xcenter+xx,-.731,z+2.66),(.035,.035,.40))
            points=[(-1.22,.03),(-.96,.14),(-.71,.05),(-.43,.22),(-.15,.06),(.12,.18),(.38,.03),(.66,.12),(.93,.02),(1.23,.09)]
            for (ax,az),(bx,bz) in zip(points,points[1:]):
                ink.beam((xcenter+ax,-.727,z+2.53+az),(xcenter+bx,-.727,z+2.53+bz),.015,.008)
            for xx in (-.92,.54,1.05):
                ink.beam((xcenter+xx,-.728,z+2.54),(xcenter+xx-.03,-.728,z+2.73),.011,.008)
                for yy in (.60,.65,.70):
                    ink.beam((xcenter+xx-.055,-.728,z+2+yy),(xcenter+xx+.045,-.728,z+2+yy+.025),.011,.008)
        finish(panel,"NorthWalls"+number,role="source-solid landscape frieze, authored decoration only")
        finish(frame,"NorthWalls"+number,role="source-solid landscape frieze frame")
        finish(ink,"NorthWalls"+number,role="authored ink-like geometry, no borrowed image pixels")

def refine_runners(h):
    for floor,z in FLOORS.items():
        number="1" if floor=="floor_1" else "2"
        coll=h.COLLECTIONS["03_Floor_1" if number=="1" else "04_Floor_2"]
        edge=h.MeshBatch("Sihai_"+floor+"_WovenRunnerBordersV2",coll,h.MATERIALS["Refine_RunnerBorder"])
        thread=h.MeshBatch("Sihai_"+floor+"_WovenRunnerThreadV2",coll,h.MATERIALS["Refine_RunnerThread"])
        rows=((11,38,5,1),(11,43,4,1)) if floor=="floor_1" else ((11,39,5,1),(11,44,4,1))
        for sx,sy,w,hgt in rows:
            x=sx-10+w/2
            y=-(sy-36+hgt/2)
            for yy in (-.34,.34):
                edge.box((x,y+yy,z+.024),(w-.20,.045,.007))
            for xx in (-w/2+.13,w/2-.13):
                edge.box((x+xx,y,z+.024),(.04,.72,.007))
            for k in range(int(w*12)):
                xx=-w/2+.17+k/12
                thread.box((x+xx,y,z+.026),(.009,.58,.004))
            for k in range(13):
                yy=-.31+k*.052
                for direction in (-1,1):
                    thread.box((x+direction*(w/2-.045),y+yy,z+.018),(.13,.015,.008))
        finish(edge,"Floor"+number,role="woven runner border, top below .03m")
        finish(thread,"Floor"+number,role="woven runner threads/fringe, top below .03m")

def interior_lanterns(h):
    for floor,z in FLOORS.items():
        number="1" if floor=="floor_1" else "2"
        coll=h.COLLECTIONS["08_FurnitureAndPartitions_Floor"+number]
        paper=h.MeshBatch("Sihai_"+floor+"_HighInteriorLanternPaperV2",coll,h.MATERIALS["Refine_LanternPaper"])
        ribs=h.MeshBatch("Sihai_"+floor+"_HighInteriorLanternJoineryV2",coll,h.MATERIALS["wood_dark"])
        centers=((3.5,-5.5),(10.5,-7.5)) if floor=="floor_1" else ((3.5,-7.5),(11.5,-9.5))
        for x,y in centers:
            bottom=z+2.38
            paper.lathe((x,y,bottom),[(.085,0),(.145,.045),(.17,.17),(.145,.30),(.085,.35)],20)
            for i in range(8):
                angle=2*pi*i/8
                for (r0,h0),(r1,h1) in zip(((.085,0),(.145,.045),(.17,.17),(.145,.30)),((.145,.045),(.17,.17),(.145,.30),(.085,.35))):
                    ribs.beam((x+r0*cos(angle),y+r0*sin(angle),bottom+h0),(x+r1*cos(angle),y+r1*sin(angle),bottom+h1),.009)
            for zz in (bottom-.015,bottom+.36):
                ribs.cylinder((x,y,zz),.10,.025,16)
            ribs.beam((x,y,bottom+.37),(x,y,z+3.10),.014)
        finish(paper,"Floor"+number,role="visual-only hanging lamps, all geometry above2.3m")
        finish(ribs,"Floor"+number,role="visual-only hanging lamp frames above2.3m")

def turn_furniture_to_south():
    turned=[]
    for obj in list(bpy.context.scene.objects):
        if obj.type!="MESH" or "SourceFurniture_" not in obj.name:
            continue
        assert not obj.get("jh_furniture_south_front_applied",False),"Never apply the source-cell turn twice"
        assert obj.matrix_world==Matrix.Identity(4),"Unexpected source furniture object transform"
        sx,sy=int(obj["jh_source_cell_x"]),int(obj["jh_source_cell_y"])
        center=Vector((sx-10+.5,-(sy-36+.5),FLOORS[obj["jh_source_floor_id"]]))
        transform=Matrix.Translation(center)@Matrix.Rotation(pi,4,"Z")@Matrix.Translation(-center)
        for vertex in obj.data.vertices:
            vertex.co=transform@vertex.co
        obj.data.update()
        obj["jh_furniture_south_front_applied"]=True
        obj["jh_furniture_facing_note"]="180-degree proper cell-local presentation turn; source has no authored world-facing; no source/anchor/geometry authority changed"
        turned.append(obj.name)
    assert turned
    return turned

def export_and_receipt(h,original_anchors,turned):
    root=bpy.data.objects["JH_Sihai_ModelRoot"]
    objects=[root]+list(descendants(root))
    for name,position in original_anchors.items():
        assert tuple(bpy.data.objects[name].matrix_world.translation)==position,"Source anchor moved: "+name
    contract={"schema":"jianghu.sihai_model.expected_export.v1","scope":"Actual refined root descendants before export; source parent/node identities preserved","root_node":root.name,
              "source_binding_sha256":BINDING_SHA,"expected_node_names":sorted(obj.name for obj in objects),
              "expected_mesh_node_names":sorted(obj.name for obj in objects if obj.type=="MESH"),
              "expected_empty_node_names":sorted(obj.name for obj in objects if obj.type=="EMPTY"),
              "objects":[{"name":obj.name,"blender_type":obj.type,"parent":obj.parent.name if obj.parent else None,"mesh_datablock_name":obj.data.name if obj.type=="MESH" else None} for obj in sorted(objects,key=lambda item:item.name)],
              "forbidden_node_names":["Cube","Camera","Light","STAGE_ONLY_NeutralGround"],"required_direct_groups":[obj.name for obj in root.children],"runtime_gameplay_or_collision_authority":False}
    contract_path=ROOT/"export_contract.expected.json"
    assert not contract_path.exists()
    contract_path.write_text(json.dumps(contract,ensure_ascii=False,indent=2),encoding="utf-8")
    bpy.context.view_layer.update()
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects: obj.select_set(True)
    bpy.context.view_layer.objects.active=root
    export_args=dict(filepath=str(GLB),export_format="GLB",use_selection=True,export_yup=True,export_extras=True,export_cameras=False,export_lights=False,export_apply=True,export_texcoords=True,export_normals=True,export_materials="EXPORT")
    if "use_active_scene" in bpy.ops.export_scene.gltf.get_rna_type().properties.keys(): export_args["use_active_scene"]=True
    bpy.ops.export_scene.gltf(**export_args)
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.scene["jh_live_refinement"]="V2 south-facing source furniture, crafted interiors; pending root art/clearance/native acceptance"
    bpy.context.scene["jh_runtime_status"]="EXTERNAL_REFINED_CANDIDATE_PENDING_CLEARANCE_ART_AND_NATIVE_INTEGRATION"
    bpy.ops.wm.save_as_mainfile(filepath=str(BLEND))
    deps=bpy.context.evaluated_depsgraph_get()
    triangles=0
    for obj in objects:
        if obj.type!="MESH": continue
        evaluated=obj.evaluated_get(deps)
        mesh=evaluated.to_mesh()
        mesh.calc_loop_triangles()
        triangles+=len(mesh.loop_triangles)
        evaluated.to_mesh_clear()
    receipt={"schema":"jianghu.sihai_live_interior_refinement.v2","status":"REFINED_EXPORTED_SAVED_PENDING_ACTUAL_REVIEW","producer":str(Path(__file__)),"producer_sha256":digest(__file__),
             "base_blend_sha256":BASE_BLEND_SHA,"base_builder_sha256":BASE_BUILDER_SHA,"source_binding_sha256":BINDING_SHA,"semantic_source_sha256":SEMANTIC_SHA,
             "blend":str(BLEND),"blend_sha256":digest(BLEND),"glb":str(GLB),"glb_sha256":digest(GLB),"mesh_objects":sum(obj.type=="MESH" for obj in objects),"export_nodes":len(objects),"evaluated_triangles":triangles,
             "added_mesh_names":[obj.name for obj in ADDED],"explicit_presentation_face_replacements":REWRITTEN,"turned_source_furniture_mesh_names":turned,
             "furniture_orientation":"Only furniture mesh vertices rotated180degrees about exact source cell; no model-root/world/anchor mirror or rotation",
             "source_anchors_preserved":len(original_anchors),"export_contract":str(contract_path),"export_contract_sha256":digest(contract_path),
             "new_authored_bitmap_maps":0,"original_maps_and_font_provenance_retained":True,"render_executed":False,"game_engine_executed":False,
             "limits":["Actual rendered pixels remain to be inspected against the prior target.","Evaluated297-column clearance must be rerun; construction intent alone is not a clearance PASS.","No canonical source geometry, NPC, service, collision, navigation, save or stair rule created.","No successful MCP transport, runtime integration, gameplay or physical-controller claim."]}
    (ROOT/"refinement_receipt_v1.json").write_text(json.dumps(receipt,ensure_ascii=False,indent=2),encoding="utf-8")
    return {key:receipt[key] for key in ("status","blend","glb","mesh_objects","export_nodes","evaluated_triangles")}

def main():
    assert Path(bpy.data.filepath).resolve()==BLEND.resolve(),"Refine only the new explicitly copied V2 file"
    assert digest(BLEND)==BASE_BLEND_SHA,"New copy must exactly match the accepted input candidate before edits"
    assert digest(BASE/"source_binding.json")==BINDING_SHA
    assert digest(BASE.parent/"art_audit"/"furniture_semantics_v1.json")==SEMANTIC_SHA
    assert not GLB.exists(),"Preserve existing model output"
    assert bpy.context.scene.name=="JH_Sihai_Model_Study_v1"
    anchors=bpy.data.objects["SourceAnchors"]
    original_anchors={obj.name:tuple(obj.matrix_world.translation) for obj in descendants(anchors)}
    assert len(original_anchors)>=307,"Actual source anchors and all297 cell markers are mandatory"
    binding=json.loads((BASE/"source_binding.json").read_text(encoding="utf-8-sig"))
    semantics=json.loads((BASE.parent/"art_audit"/"furniture_semantics_v1.json").read_text(encoding="utf-8-sig"))
    assert len(semantics["furnishings"])==25
    h=load_helpers()
    refine_furniture(h,semantics["furnishings"])
    refine_architecture(h,binding)
    refine_runners(h)
    interior_lanterns(h)
    turned=turn_furniture_to_south()
    return export_and_receipt(h,original_anchors,turned)

if __name__=="__main__":
    result=main()
    print(json.dumps(result,ensure_ascii=False))
