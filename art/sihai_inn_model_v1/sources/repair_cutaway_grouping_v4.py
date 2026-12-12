"""Additive V3 ownership repair. Root/source geometry is immutable; no Godot API.

Direct installed Blender CLI is explicitly authorized after the recorded MCP block.
Build starts from exact V2. Audit runs in a new process reopening saved V3.
"""
from pathlib import Path
from collections import Counter
import hashlib, json, math, struct, time
import bpy, bmesh
from mathutils import Matrix, Quaternion, Vector

ROOT=Path(__file__).resolve().parent
BASE=ROOT.parent/"refinement_v2"
OLD_BLEND=BASE/"sihai_inn_live_v2.blend"
OLD_GLB=BASE/"sihai_inn_live_v2.glb"
BLEND=ROOT/"sihai_inn_live_v3.blend"
GLB=ROOT/"sihai_inn_live_v3.glb"
MODE=globals().get("MODE","build")
BASE_BLEND_SHA="71b4cc336babc472019fc7630ac1af6f61a09ccdf3a110efae330cf24ca8c6d4"
BASE_GLB_SHA="ec02ba45e89b47903dda75172fbeb03da494104219f840e4930a7a428f9763e3"
BINDING_SHA="92275303c02e2e645847b6b9714c935f28bbaecdba904bdc6e7b2f7b336271cb"
GROUPS=["Roof","Floor1","Floor2","NorthWalls1","SouthWalls1","EastWalls1","WestWalls1",
        "NorthWalls2","SouthWalls2","EastWalls2","WestWalls2","Ceiling1","Ceiling2","SourceAnchors","ExteriorDetails"]
WOOD="Sihai_Exterior_SignAndCarvedBrackets"
UPPER="Sihai_Exterior_UpperFacadeSillsAndRails"
EXTERIOR=[WOOD,"Sihai_Exterior_GiltInlay","Sihai_Sign_\u56db\u6d77\u5ba2\u6808"]

def pin(path):
    b=Path(path).read_bytes()
    return {"path":str(path),"bytes":len(b),"sha256":hashlib.sha256(b).hexdigest()}

def dump(path,value):
    assert not Path(path).exists(),"Preserve prior artifact: "+str(path)
    with Path(path).open("x",encoding="utf-8",newline="\n") as f:
        json.dump(value,f,ensure_ascii=False,indent=2);f.write("\n")

def descendants(obj):
    for child in obj.children:
        yield child
        yield from descendants(child)

def plain(value):
    if hasattr(value,"to_dict"):return {k:plain(v) for k,v in value.to_dict().items()}
    if hasattr(value,"to_list"):return [plain(v) for v in value.to_list()]
    if isinstance(value,dict):return {k:plain(v) for k,v in value.items()}
    if isinstance(value,(list,tuple)):return [plain(v) for v in value]
    return value

def props(obj):return {k:plain(v) for k,v in obj.items()}
def matrix_list(m):return [[float(x) for x in row] for row in m]
def f32(values):return struct.pack("<"+"f"*len(values),*values)

def triangle_key(material,corners):
    # Oriented triangle: cyclic starts normalize; winding is never discarded.
    starts=[tuple(corners[k:]+corners[:k]) for k in range(3)]
    return (material,min(starts))

def counter_pin(counter):
    h=hashlib.sha256()
    for (material,corners),count in sorted(counter.items()):
        m=material.encode("utf-8");h.update(struct.pack("<I",len(m)));h.update(m)
        for corner in corners:h.update(struct.pack("<I",len(corner)));h.update(corner)
        h.update(struct.pack("<Q",count))
    return {"sha256":h.hexdigest(),"triangles":sum(counter.values()),"unique_oriented_surface_signatures":len(counter)}

def source_snapshot():
    bpy.context.view_layer.update();deps=bpy.context.evaluated_depsgraph_get()
    root=bpy.data.objects["JH_Sihai_ModelRoot"];objects=[root]+list(descendants(root))
    counter=Counter();facts=[]
    for obj in sorted(objects,key=lambda o:o.name):
        count=0
        if obj.type=="MESH":
            ev=obj.evaluated_get(deps);mesh=ev.to_mesh();mesh.calc_loop_triangles();uv=mesh.uv_layers.active
            for tri in mesh.loop_triangles:
                mat=mesh.materials[tri.material_index].name if len(mesh.materials)>tri.material_index else ""
                corners=[]
                for vi,li in zip(tri.vertices,tri.loops):
                    pt=obj.matrix_world@mesh.vertices[vi].co
                    coords=tuple(uv.data[li].uv) if uv else ()
                    corners.append(f32(tuple(pt))+f32(coords))
                counter[triangle_key(mat,corners)]+=1;count+=1
            ev.to_mesh_clear()
        else:assert obj.type=="EMPTY",obj.name
        facts.append({"name":obj.name,"blender_type":obj.type,"parent":obj.parent.name if obj.parent else None,
                      "world_matrix":matrix_list(obj.matrix_world),"evaluated_surface_triangles":count,
                      "expects_gltf_mesh_owner":obj.type=="MESH" and count>0,"properties":props(obj)})
    anchors=[f for f in facts if f["name"]=="SourceAnchors" or f["name"].startswith("CELL_") or any(o.name==f["name"] for o in descendants(bpy.data.objects["SourceAnchors"]))]
    return counter,facts,anchors

def images_snapshot():
    result=[]
    for image in sorted(bpy.data.images,key=lambda i:i.name):
        if image.type in {"RENDER_RESULT","COMPOSITING"}:continue
        packed=image.packed_file
        result.append({"name":image.name,"size":list(image.size),"filepath":image.filepath,
                       "packed":packed is not None,"packed_sha256":hashlib.sha256(bytes(packed.data)).hexdigest() if packed else None,
                       "unpacked_file_exists":Path(bpy.path.abspath(image.filepath)).is_file() if image.filepath else False})
    return result

def subset_mesh(source,indices,name):
    # Keep original vertex indices and ordered face loops. BMesh deletion may
    # choose different diagonals for planar quads; the exact surface guard
    # intentionally rejected that representation in retained build V1.
    assert not source.has_custom_normals,"Custom normals require explicit transfer"
    selected=[p for p in source.polygons if p.index in indices]
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata([tuple(v.co) for v in source.vertices],[],[tuple(p.vertices) for p in selected])
    for material in source.materials:mesh.materials.append(material)
    for old,new in zip(selected,mesh.polygons):
        new.material_index=old.material_index;new.use_smooth=old.use_smooth
    for layer in source.uv_layers:
        dest=mesh.uv_layers.new(name=layer.name)
        for old,new in zip(selected,mesh.polygons):
            for src_li,dst_li in zip(old.loop_indices,new.loop_indices):dest.data[dst_li].uv=layer.data[src_li].uv
    if source.uv_layers:mesh.uv_layers.active_index=source.uv_layers.active_index
    mesh.update()
    return mesh

def keep_world_parent(obj,parent):
    # All target facade groups share exactly the same identity world transform.
    # Retain the original Euler/quaternion basis and parent inverse verbatim:
    # assigning matrix_world would decompose the rotated text and add f32 ULPs.
    prior_parent=obj.parent.matrix_world.copy() if obj.parent else Matrix.Identity(4)
    assert parent.matrix_world==prior_parent,"Reparent requires equal parent world matrices"
    basis=obj.matrix_basis.copy();inverse=obj.matrix_parent_inverse.copy()
    obj.parent=parent
    assert obj.matrix_basis==basis and obj.matrix_parent_inverse==inverse

def build():
    assert Path(bpy.data.filepath).resolve()==OLD_BLEND.resolve()
    assert pin(OLD_BLEND)["sha256"]==BASE_BLEND_SHA and pin(OLD_GLB)["sha256"]==BASE_GLB_SHA
    assert pin(BASE/"source_binding.json")["sha256"]==BINDING_SHA
    assert not BLEND.exists() and not GLB.exists() and not (ROOT/"build_receipt_v1.json").exists()
    root=bpy.data.objects["JH_Sihai_ModelRoot"];assert len(root.children)==14
    before,facts0,anchors0=source_snapshot();images0=images_snapshot()
    wood=bpy.data.objects[WOOD];source=wood.data
    lower=set();upper=set()
    for face in source.polygons:
        zz=[(wood.matrix_world@source.vertices[i].co).z for i in face.vertices]
        assert not(min(zz)<3.6<max(zz)),"Base polygon crosses split plane"
        if min(zz)>3.6:upper.add(face.index)
        else:
            assert max(zz)<3.6,"Polygon touches ambiguous split plane"
            lower.add(face.index)
    assert lower and upper and len(lower)+len(upper)==len(source.polygons)
    exterior=bpy.data.objects.new("ExteriorDetails",None);root.users_collection[0].objects.link(exterior);exterior.parent=root
    exterior["jh_visibility_policy"]="EXTERIOR_ONLY; hidden for all interior floors and inspection angles"
    exterior["jh_presentation_only"]=True
    rails=wood.copy();rails.name=UPPER;rails.data=subset_mesh(source,upper,source.name+"_UpperRailsV3")
    for collection in wood.users_collection:collection.objects.link(rails)
    wood.data=subset_mesh(source,lower,source.name+"_LowerExteriorV3")
    keep_world_parent(rails,bpy.data.objects["NorthWalls2"])
    rails["jh_cutaway_repair"]="Original upper-storey sill/rail faces split without geometry/UV/material edits; floor2 north facade"
    for name in EXTERIOR:keep_world_parent(bpy.data.objects[name],exterior)
    wood["jh_cutaway_repair"]="Original lower sign/bracket faces; exterior-only; source footprint and triangles unchanged"
    after,facts1,anchors1=source_snapshot()
    if before!=after:
        lost=before-after;gained=after-before
        dump(ROOT/"failed_surface_difference_v4.json",{"before":counter_pin(before),"after":counter_pin(after),"lost_triangles":sum(lost.values()),"gained_triangles":sum(gained.values()),"lost_examples":[{"material":k[0],"corners_hex":[v.hex() for v in k[1]],"count":v} for k,v in list(lost.items())[:16]],"gained_examples":[{"material":k[0],"corners_hex":[v.hex() for v in k[1]],"count":v} for k,v in list(gained.items())[:16]]})
    assert before==after,"Evaluated world triangle/material/UV multiset changed"
    assert anchors0==anchors1,"Source anchors, transforms or identity properties changed"
    assert images0==images_snapshot(),"Packed maps changed"
    old_by={r["name"]:r for r in facts0};new_by={r["name"]:r for r in facts1}
    assert set(new_by)-set(old_by)=={"ExteriorDetails",UPPER} and not(set(old_by)-set(new_by))
    changed=[]
    for name,old in old_by.items():
        if old!=new_by[name]:changed.append({"name":name,"before":old,"after":new_by[name]})
        assert old["world_matrix"]==new_by[name]["world_matrix"],"Existing transform moved: "+name
    assert {r["name"] for r in changed}==set(EXTERIOR),"Unexpected original object change"
    assert {o.name for o in root.children}==set(GROUPS)
    objects=[root]+list(descendants(root));bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:obj.select_set(True)
    bpy.context.view_layer.objects.active=root
    bpy.ops.export_scene.gltf(filepath=str(GLB),export_format="GLB",use_selection=True,export_yup=True,
                              export_extras=True,export_cameras=False,export_lights=False,export_apply=True,
                              export_texcoords=True,export_normals=True,export_materials="EXPORT")
    bpy.ops.object.select_all(action="DESELECT")
    bpy.ops.wm.save_as_mainfile(filepath=str(BLEND),relative_remap=False)
    receipt={"schema":"jianghu.sihai_cutaway_grouping_repair.v1","status":"SAVED_EXPORTED_EXACT_SOURCE_SURFACES_PRESERVED_PENDING_INDEPENDENT_REOPEN_AUDIT",
             "producer":pin(__file__),"base_blend":pin(OLD_BLEND),"base_glb":pin(OLD_GLB),"source_binding":pin(BASE/"source_binding.json"),
             "blend":pin(BLEND),"glb":pin(GLB),"signature_grammar":"SHA256 of sorted oriented cyclic-normalized triangle Counter: UTF8 material name, IEEE754 little-endian f32 Blender world XYZ and active UV per corner, multiplicity. No geometric tolerance in before/after source equality.",
             "before_surface_multiset":counter_pin(before),"after_surface_multiset":counter_pin(after),"exact_source_geometry_uv_material_multiset_equal":True,
             "split_plane_blender_world_height":3.6,"crossing_polygons":0,"split_lower_base_polygons":len(lower),"split_upper_base_polygons":len(upper),
             "added_objects":["ExteriorDetails",UPPER],"modified_existing_object_facts":changed,"source_anchors_and_root":anchors0,
             "source_anchor_count":len(anchors0)-1,"source_cell_markers":sum(r["name"].startswith("CELL_") for r in anchors0),"images":images0,
             "original_images_unchanged":True,"direct_groups":GROUPS,"all_saved_object_facts":facts1,
             "canonical_source_geometry_identity_collision_changes":False,"godot_executed":False,"render_executed":False,
             "limits":["Only ownership and explicit cutaway metadata changed; new upper-rail mesh is a subset of original polygons.","Independent saved-source/GLB audit and pixels remain required.","Original V2 assets, producers and evidence remain unchanged."]}
    dump(ROOT/"build_receipt_v1.json",receipt)
    return {"status":receipt["status"],"blend":str(BLEND),"glb":str(GLB),"triangles":counter_pin(after)["triangles"],"nodes":len(facts1)}

def gltf_matrix(node):
    if "matrix" in node:return Matrix([node["matrix"][i:i+4] for i in (0,4,8,12)]).transposed()
    q=node.get("rotation",[0,0,0,1])
    return Matrix.Translation(Vector(node.get("translation",[0,0,0])))@Quaternion((q[3],q[0],q[1],q[2])).to_matrix().to_4x4()@Matrix.Diagonal((*node.get("scale",[1,1,1]),1))

def glb_read(path):
    raw=Path(path).read_bytes();assert struct.unpack_from("<III",raw)==(0x46546c67,2,len(raw))
    size,kind=struct.unpack_from("<II",raw,12);assert kind==0x4e4f534a
    d=json.loads(raw[20:20+size].decode("utf-8",errors="strict"));offset=20+size
    length,kind=struct.unpack_from("<II",raw,offset);assert kind==0x004e4942
    binary=raw[offset+8:offset+8+length];nodes=d["nodes"];parents={c:i for i,n in enumerate(nodes) for c in n.get("children",[])};worlds={}
    def world(i):
        if i not in worlds:worlds[i]=(world(parents[i]) if i in parents else Matrix.Identity(4))@gltf_matrix(nodes[i])
        return worlds[i]
    def accessor(index):
        a=d["accessors"][index];view=d["bufferViews"][a["bufferView"]];types={5126:("f",4),5125:("I",4),5123:("H",2),5121:("B",1)};fmt,width=types[a["componentType"]];n={"VEC3":3,"VEC2":2,"SCALAR":1}[a["type"]];stride=view.get("byteStride",width*n);offset=view.get("byteOffset",0)+a.get("byteOffset",0)
        return [struct.unpack_from("<"+fmt*n,binary,offset+i*stride) for i in range(a["count"])]
    counter=Counter();triangles={}
    for i,node in enumerate(nodes):
        if "mesh" not in node:continue
        count=0
        for prim in d["meshes"][node["mesh"]]["primitives"]:
            assert prim.get("mode",4)==4
            positions=accessor(prim["attributes"]["POSITION"]);uvs=accessor(prim["attributes"]["TEXCOORD_0"]) if "TEXCOORD_0" in prim["attributes"] else None
            indices=[v[0] for v in accessor(prim["indices"])] if "indices" in prim else list(range(len(positions)))
            assert len(indices)%3==0
            material=d["materials"][prim["material"]].get("name","") if "material" in prim else ""
            for start in range(0,len(indices),3):
                corners=[]
                for vi in indices[start:start+3]:
                    p=world(i)@Vector(positions[vi]);corners.append(f32(tuple(p))+f32(uvs[vi] if uvs else ()))
                counter[triangle_key(material,corners)]+=1;count+=1
        triangles[node["name"]]=count
    return d,parents,world,counter,triangles

def audit():
    assert Path(bpy.data.filepath).resolve()==BLEND.resolve()
    build_rec=json.loads((ROOT/"build_receipt_v1.json").read_bytes());assert pin(BLEND)==build_rec["blend"] and pin(GLB)==build_rec["glb"]
    current,facts,anchors=source_snapshot();assert counter_pin(current)==build_rec["after_surface_multiset"]
    assert facts==build_rec["all_saved_object_facts"] and anchors==build_rec["source_anchors_and_root"]
    assert images_snapshot()==build_rec["images"]
    doc,parents,world,glb_triangles,counts=glb_read(GLB)
    olddoc,oldparents,oldworld,oldcounter,oldcounts=glb_read(OLD_GLB)
    assert glb_triangles==oldcounter,"Independent V2/V3 decoded GLB f32 world triangle/material/UV multisets differ"
    names={n["name"] for n in doc["nodes"]};byname={n["name"]:i for i,n in enumerate(doc["nodes"])};assert len(names)==len(doc["nodes"])
    assert names=={r["name"] for r in facts}
    errors=[]
    for fact in facts:
        index=byname[fact["name"]];node=doc["nodes"][index];parent=doc["nodes"][parents[index]]["name"] if index in parents else None
        assert parent==fact["parent"]
        assert ("mesh" in node)==fact["expects_gltf_mesh_owner"]
        assert counts.get(fact["name"],0)==fact["evaluated_surface_triangles"]
        if fact["name"] in {a["name"] for a in anchors}:
            original=Matrix(fact["world_matrix"]).translation;expected=Vector((original.x,original.z,-original.y));actual=world(index).translation
            error=max(abs(a-b) for a,b in zip(expected,actual));assert error<=1e-5
            assert node.get("extras",{})==fact["properties"]
            errors.append(error)
    actual_groups={n["name"] for i,n in enumerate(doc["nodes"]) if i in parents and doc["nodes"][parents[i]]["name"]=="JH_Sihai_ModelRoot"};assert actual_groups==set(GROUPS)
    expected={"schema":"jianghu.sihai_model.expected_export.v3","scope":"Independently reopened saved V3 model; every descendant classified by evaluated positive surface triangles, then compared to actual GLB node graph.","root_node":"JH_Sihai_ModelRoot","source_binding_sha256":BINDING_SHA,
              "expected_node_names":sorted(names),"expected_mesh_node_names":sorted(r["name"] for r in facts if r["expects_gltf_mesh_owner"]),"expected_no_mesh_node_names":sorted(r["name"] for r in facts if not r["expects_gltf_mesh_owner"]),"expected_empty_node_names":sorted(r["name"] for r in facts if not r["expects_gltf_mesh_owner"]),
              "objects":facts,"required_direct_groups":GROUPS,"visibility_policy":{"ExteriorDetails":"exterior only; hidden on both interior floors at every inspection angle","NorthWalls2":"owns original upstairs facade sill/rail triangles"},"forbidden_node_names":["Cube","Camera","Light","STAGE_ONLY_NeutralGround"],"classification_rule":"Every saved MESH with evaluated surface triangles owns a GLB mesh; EMPTY and zero-surface MESH remain nodes without mesh ownership.","saved_source":pin(BLEND),"glb":pin(GLB),"prior_contract":pin(BASE/"export_contract.expected.v2.json"),"producer":pin(__file__),"runtime_gameplay_or_collision_authority":False}
    dump(ROOT/"export_contract.expected.v3.json",expected)
    result={"schema":"jianghu.sihai_grouping_saved_source_glb_audit.v1","status":"PASS_SAVED_SOURCE_GRAPH_AND_EXACT_SURFACE_PRESERVATION","producer":pin(__file__),"build_receipt":pin(ROOT/"build_receipt_v1.json"),"blend":pin(BLEND),"glb":pin(GLB),"contract":pin(ROOT/"export_contract.expected.v3.json"),"base_blend":pin(OLD_BLEND),"base_glb":pin(OLD_GLB),"source_binding":pin(BASE/"source_binding.json"),
            "source_geometry_material_uv_multiset_exact":True,"decoded_glb_f32_world_geometry_material_uv_multiset_exact":True,"glb_signature":counter_pin(glb_triangles),"source_signature":counter_pin(current),"glb_comparison_numeric_policy":"Decode accessors as stored IEEE754 f32, compose GLB world matrices with Blender mathutils f32 arithmetic, cyclic-normalize oriented triangles and require exact multiset equality. No position or UV tolerance used for V2/V3 GLB comparison. Source-axis anchor comparison alone allows maximum component error 1e-5m.",
            "counts":{"nodes":len(facts),"source_mesh_objects":sum(r["blender_type"]=="MESH" for r in facts),"positive_mesh_owners":len(counts),"zero_surface_meshes":sum(r["blender_type"]=="MESH" and not r["expects_gltf_mesh_owner"] for r in facts),"triangles":sum(counts.values()),"source_anchors":len(anchors)-1,"source_cell_markers":sum(r["name"].startswith("CELL_") for r in anchors),"direct_groups":len(GROUPS)},"max_anchor_component_error":max(errors),"all_source_anchor_properties_equal":True,"all_name_parent_mesh_owner_triangle_checks_equal":True,"all_saved_images_unchanged":True,"packed_map_missing_files":[r["name"] for r in build_rec["images"] if not r["packed"] and not r["unpacked_file_exists"]],"canonical_geometry_or_collision_changed":False,"game_engine_executed":False,"render_executed":False}
    assert not result["packed_map_missing_files"]
    dump(ROOT/"saved_source_glb_audit_v1.json",result)
    return {"status":result["status"],"counts":result["counts"],"glb_sha256":pin(GLB)["sha256"]}

def render():
    assert Path(bpy.data.filepath).resolve()==BLEND.resolve();before=pin(BLEND);scene=bpy.context.scene
    floor=1 if "floor1" in MODE else 2;yaw=0.0 if "cardinal" in MODE else math.pi/2
    near="SouthWalls" if yaw==0 else "EastWalls"
    visible=[]
    for name in GROUPS:
        show=name.endswith(str(floor)) and not name.startswith(near) and not name.startswith("Ceiling")
        if show:visible.append(name)
        for o in descendants(bpy.data.objects[name]):o.hide_render=not show
    # Temporary review camera only; saved scene, materials and lighting untouched.
    camera=bpy.data.cameras.new("V3_REVIEW_ONLY_CAMERA");obj=bpy.data.objects.new("V3_REVIEW_ONLY_CAMERA",camera);scene.collection.objects.link(obj)
    target=Vector((7.5,-7.5,(3.4 if floor==2 else 0)+.7));pitch=math.radians(58);distance=28
    obj.location=target+Vector((math.sin(yaw)*math.cos(pitch)*distance,-math.cos(yaw)*math.cos(pitch)*distance,math.sin(pitch)*distance));obj.rotation_euler=(target-obj.location).to_track_quat('-Z','Y').to_euler();camera.type='ORTHO';camera.ortho_scale=25
    scene.camera=obj;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1280;scene.render.resolution_y=720;scene.render.resolution_percentage=100
    folder=ROOT/'renders';folder.mkdir(exist_ok=True);output=folder/(MODE+'.png');assert not output.exists();scene.render.filepath=str(output);started=time.monotonic();bpy.ops.render.render(write_still=True)
    assert pin(BLEND)==before
    result={"status":"RENDERED_PENDING_ROOT_PIXEL_REVIEW","view":MODE,"image":pin(output),"blend":before,"saved_blend_unchanged":True,"visible_groups":visible,"exterior_details_visible":False,"camera_yaw_radians":yaw,"engine":"CYCLES_CPU","samples":24,"resolution":[1280,720],"seconds":round(time.monotonic()-started,3),"runtime_or_human_input":False}
    dump(folder/(MODE+'.json'),result);return result

if __name__=='__main__':
    result=build() if MODE=='build' else audit() if MODE=='audit' else render()
    print('JH_RESULT '+json.dumps(result,ensure_ascii=False))
