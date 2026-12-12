"""Read-only saved Blender descendants -> corrected external export contract.

Root executes against the exact saved V2 file using its isolated direct CLI.
All objects are classified by evaluated surface triangles; no two-node whitelist
and no change to the legal GLB, saved model, prior producer or prior receipt.
"""
from pathlib import Path
import hashlib
import json
import struct
import bpy
from mathutils import Matrix, Quaternion, Vector

ROOT=Path(r"E:/Jianghu/design_review/sihai_live_inn_20261019_v1/model/refinement_v2")
BLEND=ROOT/"sihai_inn_live_v2.blend"
GLB=ROOT/"sihai_inn_live_v2.glb"
OLD_CONTRACT=ROOT/"export_contract.expected.json"
NEW_CONTRACT=ROOT/"export_contract.expected.v2.json"
RECEIPT=ROOT/"saved_source_export_graph_v2.json"
EXPECTED={
    "sihai_inn_live_v2.blend":"71b4cc336babc472019fc7630ac1af6f61a09ccdf3a110efae330cf24ca8c6d4",
    "sihai_inn_live_v2.glb":"ec02ba45e89b47903dda75172fbeb03da494104219f840e4930a7a428f9763e3",
    "export_contract.expected.json":"b3b1db1f92cc1d3368b59f22f05f66920fed4823fdc45a00e56f5f8be6dfc1d2",
    "source_binding.json":"92275303c02e2e645847b6b9714c935f28bbaecdba904bdc6e7b2f7b336271cb",
}
GROUPS={"Roof","Floor1","Floor2","NorthWalls1","SouthWalls1","EastWalls1","WestWalls1",
        "NorthWalls2","SouthWalls2","EastWalls2","WestWalls2","Ceiling1","Ceiling2","SourceAnchors"}

def pin(path):
    data=Path(path).read_bytes()
    return {"path":str(path),"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}

def descendants(obj):
    for child in obj.children:
        yield child
        yield from descendants(child)

def plain_property(value):
    if hasattr(value,"to_dict"):
        return {key:plain_property(item) for key,item in value.to_dict().items()}
    if hasattr(value,"to_list"):
        return [plain_property(item) for item in value.to_list()]
    if isinstance(value,(list,tuple)):
        return [plain_property(item) for item in value]
    if isinstance(value,dict):
        return {key:plain_property(item) for key,item in value.items()}
    return value

def gltf_matrix(node):
    if "matrix" in node:
        data=node["matrix"]
        return Matrix([data[index:index+4] for index in (0,4,8,12)]).transposed()
    translation=Matrix.Translation(Vector(node.get("translation",[0,0,0])))
    q=node.get("rotation",[0,0,0,1])
    rotation=Quaternion((q[3],q[0],q[1],q[2])).to_matrix().to_4x4()
    scale=Matrix.Diagonal((*node.get("scale",[1,1,1]),1))
    return translation@rotation@scale

def main():
    assert Path(bpy.data.filepath).resolve()==BLEND.resolve(),"Read only the explicitly pinned saved model"
    assert not NEW_CONTRACT.exists() and not RECEIPT.exists(),"Preserve all prior diagnostic outputs"
    inputs=[]
    for name,expected in EXPECTED.items():
        actual=pin(ROOT/name)
        assert actual["sha256"]==expected,"Frozen saved input changed: "+name
        inputs.append(actual)
    old=json.loads(OLD_CONTRACT.read_text(encoding="utf-8"))
    root=bpy.data.objects.get("JH_Sihai_ModelRoot")
    assert root is not None
    objects=[root]+list(descendants(root))
    bpy.context.view_layer.update()
    deps=bpy.context.evaluated_depsgraph_get()
    facts=[]
    for obj in sorted(objects,key=lambda item:item.name):
        triangle_count=0
        evaluated_vertices=None
        evaluated_polygons=None
        if obj.type=="MESH":
            evaluated=obj.evaluated_get(deps)
            mesh=evaluated.to_mesh()
            mesh.calc_loop_triangles()
            triangle_count=len(mesh.loop_triangles)
            evaluated_vertices=len(mesh.vertices)
            evaluated_polygons=len(mesh.polygons)
            evaluated.to_mesh_clear()
        else:
            assert obj.type=="EMPTY","Unexpected export object type requires explicit supported grammar: "+obj.name
        facts.append({"name":obj.name,"blender_type":obj.type,
                      "parent":obj.parent.name if obj.parent else None,
                      "mesh_datablock_name":obj.data.name if obj.type=="MESH" else None,
                      "evaluated_vertices":evaluated_vertices,"evaluated_polygons":evaluated_polygons,
                      "evaluated_surface_triangles":triangle_count,
                      "expects_gltf_mesh_owner":obj.type=="MESH" and triangle_count>0})
    # Classify the entire saved root before reading actual GLB mesh ownership.
    expected_mesh={row["name"] for row in facts if row["expects_gltf_mesh_owner"]}
    expected_no_mesh={row["name"] for row in facts if not row["expects_gltf_mesh_owner"]}
    expected_names={row["name"] for row in facts}
    expected_parents={row["name"]:row["parent"] for row in facts}
    raw=GLB.read_bytes()
    assert struct.unpack_from("<III",raw)==(0x46546C67,2,len(raw))
    json_length,json_kind=struct.unpack_from("<II",raw,12)
    assert json_kind==0x4E4F534A
    doc=json.loads(raw[20:20+json_length].decode("utf-8",errors="strict"))
    nodes=doc["nodes"]
    actual_names={node["name"] for node in nodes}
    actual_mesh={node["name"] for node in nodes if "mesh" in node}
    actual_no_mesh=actual_names-actual_mesh
    actual_parent_indices={}
    for index,node in enumerate(nodes):
        for child in node.get("children",[]):
            assert child not in actual_parent_indices,"GLB node has more than one parent"
            actual_parent_indices[child]=index
    actual_parents={node["name"]:nodes[actual_parent_indices[index]]["name"] if index in actual_parent_indices else None for index,node in enumerate(nodes)}
    differences={"missing_names":sorted(expected_names-actual_names),"unexpected_names":sorted(actual_names-expected_names),
                 "missing_mesh_owners":sorted(expected_mesh-actual_mesh),"unexpected_mesh_owners":sorted(actual_mesh-expected_mesh),
                 "missing_no_mesh_nodes":sorted(expected_no_mesh-actual_no_mesh),"unexpected_no_mesh_nodes":sorted(actual_no_mesh-expected_no_mesh),
                 "parent_mismatches":[{"name":name,"source_parent":parent,"glb_parent":actual_parents.get(name)} for name,parent in expected_parents.items() if actual_parents.get(name)!=parent]}
    assert all(not rows for rows in differences.values()),json.dumps(differences)
    assert len(expected_names)==543 and len(expected_mesh)==219 and len(expected_no_mesh)==324
    assert {child.name for child in root.children}==GROUPS
    assert {node["name"] for node in nodes if actual_parents[node["name"]]==root.name}==GROUPS
    # Compare evaluated source triangle counts with the actual GLB primitive
    # counts for every exported object, including material-split stove meshes.
    source_triangles={row["name"]:row["evaluated_surface_triangles"] for row in facts}
    mesh_triangle_facts=[]
    for node in nodes:
        if "mesh" not in node: continue
        actual_triangles=0
        for primitive in doc["meshes"][node["mesh"]]["primitives"]:
            assert primitive.get("mode",4)==4
            count=doc["accessors"][primitive["indices"]]["count"] if "indices" in primitive else doc["accessors"][primitive["attributes"]["POSITION"]]["count"]
            assert count%3==0
            actual_triangles+=count//3
        assert source_triangles[node["name"]]==actual_triangles,"Surface triangle mismatch: "+node["name"]
        mesh_triangle_facts.append({"name":node["name"],"evaluated_source_triangles":source_triangles[node["name"]],"glb_triangles":actual_triangles})
    by_name={node["name"]:index for index,node in enumerate(nodes)}
    worlds={}
    def world_for(index):
        if index in worlds: return worlds[index]
        local=gltf_matrix(nodes[index])
        worlds[index]=world_for(actual_parent_indices[index])@local if index in actual_parent_indices else local
        return worlds[index]
    source_anchors=list(descendants(bpy.data.objects["SourceAnchors"]))
    assert len(source_anchors)==307
    assert sum(obj.name.startswith("CELL_") for obj in source_anchors)==297
    anchor_facts=[]
    for obj in sorted(source_anchors,key=lambda item:item.name):
        original=obj.matrix_world.translation
        expected_position=Vector((original.x,original.z,-original.y))
        actual_position=world_for(by_name[obj.name]).translation
        error=max(abs(a-b) for a,b in zip(expected_position,actual_position))
        assert error<=.00001,"Source axis/anchor changed: "+obj.name
        source_properties={key:plain_property(value) for key,value in obj.items()}
        actual_properties=nodes[by_name[obj.name]].get("extras",{})
        assert source_properties==actual_properties,"Source anchor identity/properties changed: "+obj.name
        anchor_facts.append({"name":obj.name,"source_blender_world":list(original),"expected_godot_world":list(expected_position),"actual_glb_world":list(actual_position),"maximum_component_error":error,
                             "saved_source_properties":source_properties,"actual_glb_extras":actual_properties,"source_identity_properties_equal":True})
    empty_meshes=[row for row in facts if row["blender_type"]=="MESH" and not row["expects_gltf_mesh_owner"]]
    assert len(empty_meshes)==2
    new_contract={"schema":"jianghu.sihai_model.expected_export.v2",
                  "scope":"Read-only classification of every descendant in the frozen saved Blender source; exact node/parent graph and evaluated-surface ownership compared to unchanged GLB",
                  "root_node":root.name,"source_binding_sha256":EXPECTED["source_binding.json"],
                  "expected_node_names":sorted(expected_names),"expected_mesh_node_names":sorted(expected_mesh),
                  "expected_empty_node_names":sorted(expected_no_mesh),"expected_no_mesh_node_names":sorted(expected_no_mesh),
                  "objects":facts,"forbidden_node_names":old["forbidden_node_names"],"required_direct_groups":sorted(GROUPS),
                  "classification_rule":"For every saved descendant, a Blender MESH with at least one evaluated surface triangle expects GLB mesh ownership. Every EMPTY or zero-triangle MESH expects a legal GLB node without mesh ownership. No name whitelist.",
                  "expected_empty_field_semantics":"GLB nodes without mesh ownership, including zero-surface Blender MESH objects; not a claim that their Blender type is EMPTY.",
                  "prior_contract":pin(OLD_CONTRACT),"saved_source":pin(BLEND),"unchanged_glb":pin(GLB),"observer_producer":pin(__file__),
                  "runtime_gameplay_or_collision_authority":False}
    NEW_CONTRACT.write_text(json.dumps(new_contract,ensure_ascii=False,indent=2),encoding="utf-8")
    assert inputs==[pin(ROOT/name) for name in EXPECTED],"Read-only audit altered a frozen input"
    receipt={"schema":"jianghu.sihai_saved_source_export_graph_audit.v2","status":"PASS_EVERY_SAVED_DESCENDANT_AND_UNCHANGED_GLB_GRAPH",
             "method":"DIRECT_INSTALLED_BLENDER_CLI_READ_ONLY_AUDIT_NOT_MCP","producer":pin(__file__),"frozen_inputs":inputs,"all_frozen_input_bytes_unchanged":True,
             "counts":{"source_descendants":len(facts),"source_mesh_objects":sum(row["blender_type"]=="MESH" for row in facts),"source_empty_objects":sum(row["blender_type"]=="EMPTY" for row in facts),
                       "nonempty_source_mesh_owners":len(expected_mesh),"zero_surface_source_meshes":len(empty_meshes),"expected_gltf_nodes_without_mesh":len(expected_no_mesh),"actual_glb_nodes":len(nodes),"actual_glb_mesh_owners":len(actual_mesh),"actual_glb_mesh_datablocks":len(doc["meshes"]),
                       "evaluated_source_and_glb_triangles":sum(source_triangles.values()),"source_anchors":len(source_anchors),"source_cell_markers":297,"direct_groups":len(GROUPS)},
             "classification_rule":new_contract["classification_rule"],"all_object_classification":facts,"zero_surface_mesh_objects":empty_meshes,
             "all_positive_mesh_triangle_comparisons":mesh_triangle_facts,"all_anchor_coordinate_comparisons":anchor_facts,"exact_graph_differences":differences,
             "corrected_contract":pin(NEW_CONTRACT),"observer_correction_only":True,"geometry_or_source_data_modified":False,
             "old_contract_defect":"The prior contract treated every Blender MESH object as a GLB mesh owner, including two objects whose only flat stove-decal faces had been removed. The legal exporter retained those nodes without a mesh. This correction derives the same general evaluated-surface rule for all543 source descendants.",
             "heap_corruption_cause":"NOT_ESTABLISHED: this observer-contract defect is distinct from the separate Godot full-project import crash.",
             "limits":["No model, GLB, prior producer, contract or receipt bytes changed.","No render or game engine was executed by this audit.","This validates saved-source/evaluated-surface/export-node identities, not visual quality, controller interaction, performance or importer stability.","Root must separately close its direct CLI process and preserve its logs and input pins."]}
    RECEIPT.write_text(json.dumps(receipt,ensure_ascii=False,indent=2),encoding="utf-8")
    return {"status":receipt["status"],"receipt":str(RECEIPT),"contract":str(NEW_CONTRACT),"counts":receipt["counts"]}

if __name__=="__main__":
    result=main()
    print(json.dumps(result,ensure_ascii=False))
