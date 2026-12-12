"""Assemble native PixelLab road pixels over the completed V35 ground.

Default writes ground.png/road_ownership.png only when ground_known.png is fully
known. --audit-only writes road_audit.json without touching images. The complete
outer 32px ring is immutable. Width changes are binary material ownership, never
alpha compositing or color generation. Geometry checks do not admit visual art.
"""
import argparse
import hashlib
import json
import math
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
PLAN_PATH = HERE / "integration_plan.json"
ROUTE_PATH = HERE.parent / "bamboo_v34/runtime_route_audit.json"
EARTH_PATH = HERE.parent / "bamboo_v29/terrain_route_study_18.png"
BASE_PATH = HERE / "extended_ground.png"
KNOWN_PATH = HERE / "ground_known.png"
CONTEXT_PATH = HERE / "runtime_shaded_context.png"
OBJECTS_PATH = HERE / "objects.json"
CATALOG_PATH = HERE.parents[3] / "labs/skeleton_lab/encounter_tile_catalog.gd"
RING = 32
TAPER = 80.0
OLD_RADIUS = 5.5
NEW_RADIUS = 17.0


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest().upper() if path.exists() else None


def split_monotone_route(points, y):
    """Split the authored monotone spine at an exact sampled-line intersection."""
    before, after = [], []
    for p in points:
        (before if p[1] <= y else after).append(list(p))
    if not before or not after:
        raise ValueError(f"Cannot split spine at y={y}")
    a, b = before[-1], after[0]
    if a[1] == y:
        cut = a
    else:
        t = (y-a[1])/(b[1]-a[1])
        cut = [a[0]+t*(b[0]-a[0]), y]
        before.append(cut)
    return before, [cut]+after


def routes_from(plan, audit):
    west = next(r["world_samples"] for r in audit["routes"] if r["name"] == "branch_0")
    spine = next(r["world_samples"] for r in audit["routes"] if r["name"] == "spine")
    upper, _ = split_monotone_route(spine, 552)
    _, lower = split_monotone_route(spine, 776)
    bypass = plan["proposed_bypass_world"]
    for actual, planned in [(upper[-1], bypass[0]), (lower[0], bypass[-1])]:
        if math.dist(actual, planned) > 0.001:
            raise ValueError("Bypass endpoint no longer matches sampled spine")
    # Endpoint quantization is <0.001px; use the exact existing intersections.
    joined = upper + bypass[1:-1] + lower
    return [("west_loop", west), ("spine_with_stone_bypass", joined),
            ("west_district_connector", plan["proposed_connector_world"])]


def intersects(a, b):
    return a[0]<b[0]+b[2] and a[0]+a[2]>b[0] and a[1]<b[1]+b[3] and a[1]+a[3]>b[1]


def provisional_blockers(plan, audit):
    blockers, retired = [], []
    halo = plan["halo_world_rect"]
    for b in audit["blockers"]:
        name = b["name"]
        if name in ("district_0", "district_1", "district_3"):
            retired.append({"name": name, "reason": "legacy forest rectangle replaced by explicit native bases"})
            continue
        if tuple(b.get("sprite_world_rect", [None, None])[:2]) in ((315,258),(272,430)):
            retired.append({"name":name,"reason":"whole old west bamboo object handed off to V34 native replacements"})
            continue
        if intersects(b["world_rect"],halo):
            blockers.append({"name":name,"world_rect":b["world_rect"],"authority":"inherited presentation footprint"})
    for obj in plan["retained_v34_object_slots"]:
        r = obj["world_footprint"]
        if r[2]>0 and r[3]>0:
            blockers.append({"name":obj["name"],"world_rect":r,"authority":"V34 candidate native-object footprint"})
    for obj in plan["proposed_transparent_landmarks"]:
        if "proposed_footprint" in obj:
            blockers.append({"name":obj["name"],"world_rect":obj["proposed_footprint"],"authority":"V35 proposed native-object footprint; requires source review"})
    return blockers, retired


def selected_blockers(plan, audit):
    provisional, old_retired = provisional_blockers(plan, audit)
    if not OBJECTS_PATH.exists():
        return provisional, old_retired, "provisional_plan", []
    manifest=json.loads(OBJECTS_PATH.read_text(encoding="utf-8"))
    if manifest["ground_origin"]!=plan["halo_world_rect"][:2] or manifest["ground_size"]!=plan["halo_world_rect"][2:]:
        raise ValueError("Actual object manifest uses a different world ground rectangle")
    active,retired=[],[]
    for b in audit["blockers"]:
        if b["name"].startswith("district_"):
            retired.append({"name":b["name"],"reason":"actual objects.json bases replace all legacy district rectangles"})
            continue
        if tuple(b.get("sprite_world_rect",[None,None])[:2]) in ((315,258),(272,430)):
            retired.append({"name":b["name"],"reason":"whole old west bamboo object replaced by actual native manifest"})
            continue
        if intersects(b["world_rect"],plan["halo_world_rect"]):
            active.append({"name":b["name"],"world_rect":b["world_rect"],"authority":"retained outside native prop footprint"})
    for obj in manifest["objects"]:
        for i,r in enumerate(obj["world_footprints"]):
            if len(r)!=4 or r[2]<=0 or r[3]<=0:
                raise ValueError(f"Invalid actual footprint for {obj['name']}: {r}")
            active.append({"name":f"{obj['name']}:{i}","world_rect":r,"authority":"actual objects.json native-object base","source_object":obj["name"],"source_path":obj["path"]})
    return active,retired,"actual_objects_manifest",provisional


def point_hits(point, blockers):
    return [b["name"] for b in blockers if b["world_rect"][0]<=point[0]<b["world_rect"][0]+b["world_rect"][2] and b["world_rect"][1]<=point[1]<b["world_rect"][1]+b["world_rect"][3]]


def protected_approach_audit(plan, blockers, audit, origin, size):
    """Actual foot geometry + connected approaches; not a Godot/input proof."""
    step=2
    xs=np.arange(.5*step,size[0],step)+origin[0]
    ys=np.arange(.5*step,size[1],step)+origin[1]
    xx,yy=np.meshgrid(xs,ys)
    solid=np.zeros(xx.shape,dtype=bool)
    for b in blockers:
        x,y,w,h=b["world_rect"]
        solid|=(xx>=x)&(xx<x+w)&(yy>=y)&(yy<y+h)
    spawn=plan["player_spawn_foot"]
    start=(int(np.argmin(abs(xs-spawn[0]))),int(np.argmin(abs(ys-spawn[1]))))
    exact_spawn_hits=point_hits(spawn,blockers)
    visited=np.zeros_like(solid)
    queue=deque()
    if not exact_spawn_hits and not solid[start[1],start[0]]:
        visited[start[1],start[0]]=True
        queue.append(start)
    while queue:
        x,y=queue.popleft()
        for nx,ny in [(x-1,y),(x+1,y),(x,y-1),(x,y+1)]:
            if 0<=nx<len(xs) and 0<=ny<len(ys) and not solid[ny,nx] and not visited[ny,nx]:
                visited[ny,nx]=True
                queue.append((nx,ny))
    reachable=np.column_stack((xx[visited],yy[visited]))

    def approach(target):
        # Runtime compares PLAYER CENTER to action, not collision foot.
        # A 24x36 sprite center is 15px above its collision foot (+12,+33).
        if not len(reachable):
            return {"target_world":target,"reachable_within_58px":False}
        deltas=reachable-np.asarray(target)-[0,15]
        distance=np.linalg.norm(deltas,axis=1)
        i=int(np.argmin(distance))
        return {"target_world":target,"reachable_within_58px":bool(distance[i]<=58),"closest_player_center_distance":float(distance[i]),"reachable_player_foot":reachable[i].tolist()}

    fixed=[]
    for action in plan["actions"]:
        p=action["world_authored_anchor"]
        if action["actor_name"] or not (origin[0]<=p[0]<origin[0]+size[0] and origin[1]<=p[1]<origin[1]+size[1]):
            continue
        fixed.append({"action":action["id"],**approach(p)})
    patrols=[]
    bound=[]
    for actor in plan["actors"]:
        tops=actor["world_patrol_top_left"]
        if not any(origin[0]<=p[0]<origin[0]+size[0] and origin[1]<=p[1]<origin[1]+size[1] for p in tops):
            continue
        feet=[[p[0]+16,p[1]+45] for p in tops]
        closed=feet+[feet[0]]
        samples,hits=[],[]
        for a,b in zip(closed,closed[1:]):
            n=max(1,math.ceil(math.dist(a,b)))
            for i in range(n+1):
                p=[a[k]+(b[k]-a[k])*i/n for k in (0,1)]
                samples.append(p)
                blockers_here=point_hits(p,blockers)
                if blockers_here:
                    hits.append({"world_actor_visual_foot":p,"blockers":blockers_here})
        closest=None
        for p in samples:
            for b in blockers:
                x,y,w,h=b["world_rect"]
                d=math.hypot(max(x-p[0],0,p[0]-x-w),max(y-p[1],0,p[1]-y-h))
                if closest is None or d<closest["distance"]:
                    closest={"distance":d,"world_actor_visual_foot":p,"blocker":b["name"]}
        patrols.append({"actor":actor["name"],"visual_foot_offset_from_top_left":[16,45],"foot_sample_spacing_max_px":1,"foot_sample_count":len(samples),"foot_hit_count":len(hits),"first_hits":hits[:10],"minimum_base_clearance":closest})
        markers=actor["world_patrol_marker"]
        for i,(a,b) in enumerate(zip(markers,markers[1:]+[markers[0]])):
            for t in [0,.5]:
                p=[a[k]+(b[k]-a[k])*t for k in (0,1)]
                bound.append({"actor":actor["name"],"segment":i,"fraction":t,**approach(p)})
    snapshot=audit["source_sha256"]["labs/skeleton_lab/encounter_tile_catalog.gd"].upper()
    current=digest(CATALOG_PATH)
    ok=not exact_spawn_hits and len(reachable)>0 and all(x["reachable_within_58px"] for x in fixed+bound) and all(x["foot_hit_count"]==0 for x in patrols) and snapshot==current
    return {"pass":ok,"catalog_matches_coordinate_snapshot":snapshot==current,"catalog_sha256":current,"spawn_foot":spawn,"spawn_blockers":exact_spawn_hits,"grid_step_px":step,"grid_neighbor_kind":"four cardinal directions","reachable_foot_grid_points":len(reachable),"fixed_action_approaches":fixed,"actor_visual_foot_patrols":patrols,"moving_marker_waypoint_and_midpoint_approaches":bound,"limits":["NPC patrol has no collision authority; +[16,45] is its visual depth foot, while moving action anchors use +[16,34.56].","2px-grid reachability models player collision-foot movement within this halo only; it is not a native Godot traversal.","Interaction checks use the existing 58px player-center range, but do not establish action availability, nearest-E priority or canonical transaction success.","Only fixed anchors inside this package and local actor patrols are in scope; distant wilderness activities are unchanged and not audited here."]}


def route_fields(routes, origin, size):
    width,height=size
    distance=np.full((height,width),np.inf)
    signed=np.zeros_like(distance)
    along=np.zeros_like(distance)
    route_owner=np.full((height,width),-1,dtype=np.int16)
    for route_index,(_,route) in enumerate(routes):
        length=0.0
        for wa,wb in zip(route,route[1:]):
            a,b=np.asarray(wa,dtype=float)-origin,np.asarray(wb,dtype=float)-origin
            delta=b-a
            segment_length=float(np.linalg.norm(delta))
            if segment_length<1e-7:
                continue
            lo=np.maximum(np.floor(np.minimum(a,b)-NEW_RADIUS-2).astype(int),[0,0])
            hi=np.minimum(np.ceil(np.maximum(a,b)+NEW_RADIUS+2).astype(int),size)
            if np.any(hi<=lo):
                length+=segment_length
                continue
            yy,xx=np.mgrid[lo[1]:hi[1],lo[0]:hi[0]]
            px,py=xx+.5-a[0],yy+.5-a[1]
            t=np.clip((px*delta[0]+py*delta[1])/segment_length**2,0,1)
            dx,dy=px-t*delta[0],py-t*delta[1]
            dist=np.hypot(dx,dy)
            region=np.s_[lo[1]:hi[1],lo[0]:hi[0]]
            nearer=dist<distance[region]
            distance[region][nearer]=dist[nearer]
            signed[region][nearer]=((px*(-delta[1])+py*delta[0])/segment_length)[nearer]
            along[region][nearer]=(length+t*segment_length)[nearer]
            route_owner[region][nearer]=route_index
            length+=segment_length
    return distance,signed,along,route_owner


def taper_width(edge_distance):
    t=np.clip((edge_distance-RING)/TAPER,0,1)
    smooth=t*t*(3-2*t)
    return OLD_RADIUS+(NEW_RADIUS-OLD_RADIUS)*smooth,smooth


def center_audit(routes, blockers, origin, size):
    result=[]
    for name,points in routes:
        minimum=None
        hits=[]
        count=0
        for a,b in zip(points,points[1:]):
            steps=max(1,math.ceil(math.dist(a,b)))
            for i in range(steps):
                p=[a[k]+(b[k]-a[k])*i/steps for k in (0,1)]
                local=[p[k]-origin[k] for k in (0,1)]
                if not (0<=local[0]<size[0] and 0<=local[1]<size[1]):
                    continue
                count+=1
                for blocker in blockers:
                    x,y,w,h=blocker["world_rect"]
                    d=math.hypot(max(x-p[0],0,p[0]-x-w),max(y-p[1],0,p[1]-y-h))
                    if minimum is None or d<minimum["distance"]:
                        minimum={"distance":d,"world_point":p,"blocker":blocker["name"]}
                    if x<=p[0]<x+w and y<=p[1]<y+h:
                        hits.append({"world_point":p,"blocker":blocker["name"]})
        result.append({"route":name,"sample_spacing_max_px":1,"samples_inside_halo":count,"minimum_provisional_blocker_clearance":minimum,"center_hit_count":len(hits),"first_center_hits":hits[:12]})
    return result


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--audit-only",action="store_true")
    args=parser.parse_args()
    plan=json.loads(PLAN_PATH.read_text(encoding="utf-8"))
    audit=json.loads(ROUTE_PATH.read_text(encoding="utf-8"))
    ox,oy,width,height=plan["halo_world_rect"]
    origin=np.array([ox,oy],dtype=float)
    size=(width,height)
    assert size==(1042,512),size
    routes=routes_from(plan,audit)
    blockers,retired,blocker_mode,superseded=selected_blockers(plan,audit)
    distance,signed,along,route_owner=route_fields(routes,origin,size)
    yy,xx=np.mgrid[:height,:width]
    edge=np.minimum.reduce([xx+.5,yy+.5,width-xx-.5,height-yy-.5])
    mutable=edge>=RING
    half_width,transition=taper_width(edge)
    # Broken shoulders select native pixels; the geometry envelope never widens
    # beyond the approved half-width. No generated colors or alpha blending.
    shoulder=half_width-transition*(.7+.5*np.sin(along*.095)+.2*np.sin(along*.31))
    band=(distance<=half_width)&mutable
    source=np.asarray(Image.open(EARTH_PATH).convert("RGB"))
    assert source.shape[:2]==(360,640),source.shape
    sy=np.floor(along).astype(np.int64)%360
    old_y=[0,60,120,180,240,300,360]
    old_x=[130,136,140,132,130,119,125]
    source_center=np.interp(sy,old_y,old_x)
    sx=np.rint(source_center+np.clip(signed,-17,17)).astype(np.int64)
    road_pixels=source[sy,sx]
    earth=road_pixels[:,:,0].astype(np.int16)-road_pixels[:,:,1].astype(np.int16)>=8
    core_radius=np.minimum(10.0,half_width)
    ownership=(distance<=shoulder)&(earth|(distance<core_radius))&mutable
    blocker_reports=[]
    for b in blockers:
        x,y,w,h=b["world_rect"]
        solid=(xx+.5+ox>=x)&(xx+.5+ox<x+w)&(yy+.5+oy>=y)&(yy+.5+oy<y+h)
        band_hits=band&solid
        owned_hits=ownership&solid
        locations=np.argwhere(owned_hits)
        blocker_reports.append({**b,"wide_band_overlap_pixels":int(band_hits.sum()),"paint_overlap_pixels":int(owned_hits.sum()),"first_painted_world_pixel_centers":[[int(p[1])+ox+.5,int(p[0])+oy+.5] for p in locations[:8]]})
    centers=center_audit(routes,blockers,origin,size)
    protected=protected_approach_audit(plan,blockers,audit,origin,size)
    unknown=None
    if KNOWN_PATH.exists():
        known=np.asarray(Image.open(KNOWN_PATH).convert("L"))
        assert known.shape==(height,width),known.shape
        unknown=int((known!=255).sum())
    ready=BASE_PATH.exists() and unknown==0
    geometry_ok=all(r["center_hit_count"]==0 for r in centers) and all(b["wide_band_overlap_pixels"]==0 for b in blocker_reports) and protected["pass"]
    record={"kind":"offline_native_pixel_road_assembly_and_selected_geometry_audit","halo_world_rect":plan["halo_world_rect"],"status":"audit_only" if args.audit_only else "ready" if ready else "waiting_for_complete_ground","geometry_clear_against_selected_blockers":geometry_ok,"blocker_mode":blocker_mode,"actual_object_manifest_sha256":digest(OBJECTS_PATH),"superseded_provisional_blockers_not_used":superseded,"protected_approaches":protected,"images_written":False,"unknown_ground_pixels":unknown,"immutable_outer_ring_px":RING,"taper_length_inside_ring_px":TAPER,"half_width_checkpoints":[{"inside_ring_px":d,"half_width":float(taper_width(np.asarray(RING+d))[0])} for d in [0,20,40,60,80]],"routes":[{"name":n,"world_points":p} for n,p in routes],"spine_suppression_world_y":[552,776],"center_audit":centers,"blocker_audit":blocker_reports,"retired_blockers_excluded":retired,"road_owned_pixel_count":int(ownership.sum()),"outer_ring_owned_pixels":int((ownership&~mutable).sum()),"source_selection":"Pixel-exact RGB samples from V29 Study18 at original native coordinates; nearest route signed-distance/arc-length ownership; no resampling, alpha blend, or grading.","source_sha256":{p.name:digest(p) for p in [PLAN_PATH,ROUTE_PATH,EARTH_PATH,BASE_PATH,KNOWN_PATH,CONTEXT_PATH,OBJECTS_PATH]},"limits":["Actual manifest footprints supersede planned rectangles when present; matching that manifest to runtime collider installation still requires Godot evidence.","Geometry does not establish acceptable road width, material tone, pixel density, forest ecology or joins.","The incoming atlas earth and Study18 earth may make a visible tonal join even with exact ring retention and narrowing.","No Godot movement, actor visibility, action, save or RNG claim follows from this offline audit.","The protected ring retains the old native road; only interior ownership suppresses/replaces the buried spine."]}
    if ready and not args.audit_only and geometry_ok:
        base=np.asarray(Image.open(BASE_PATH).convert("RGB"))
        assert base.shape==(height,width,3),base.shape
        assembled=base.copy()
        assembled[ownership]=road_pixels[ownership]
        ring_same=bool(np.array_equal(assembled[~mutable],base[~mutable]))
        outside_same=bool(np.array_equal(assembled[~ownership],base[~ownership]))
        assert ring_same and outside_same
        if CONTEXT_PATH.exists():
            context=np.asarray(Image.open(CONTEXT_PATH).convert("RGB"))
            assert context.shape==base.shape
            context_same=bool(np.array_equal(assembled[~mutable],context[~mutable]))
            assert context_same,"Base outer ring no longer matches native shaded context"
        else:
            context_same=None
        Image.fromarray(assembled).save(HERE/"ground.png")
        Image.fromarray(ownership.astype(np.uint8)*255).save(HERE/"road_ownership.png")
        record.update({"status":"assembled_pending_visual_review","images_written":True,"outer_ring_unchanged":ring_same,"outside_road_ownership_unchanged":outside_same,"outer_ring_matches_native_shaded_context":context_same,"painted_pixels_equal_selected_native_source":bool(np.array_equal(assembled[ownership],road_pixels[ownership])),"output_sha256":{name:digest(HERE/name) for name in ["ground.png","road_ownership.png"]}})
    if not geometry_ok:
        record["status"]="selected_geometry_conflict_images_not_written"
    if ready and (HERE/"ground.png").exists() and (HERE/"road_ownership.png").exists():
        existing=np.asarray(Image.open(HERE/"ground.png").convert("RGB"))
        existing_mask=np.asarray(Image.open(HERE/"road_ownership.png").convert("L"))
        base=np.asarray(Image.open(BASE_PATH).convert("RGB"))
        expected=base.copy()
        expected[ownership]=road_pixels[ownership]
        context=np.asarray(Image.open(CONTEXT_PATH).convert("RGB"))
        record["existing_output_verification"]={"ground_matches_current_assembly":bool(np.array_equal(existing,expected)),"mask_matches_current_ownership":bool(np.array_equal(existing_mask,ownership.astype(np.uint8)*255)),"outer_ring_matches_native_shaded_context":bool(np.array_equal(existing[~mutable],context[~mutable])),"output_sha256":{name:digest(HERE/name) for name in ["ground.png","road_ownership.png"]}}
    (HERE/"road_audit.json").write_text(json.dumps(record,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
    print(json.dumps({k:record[k] for k in ["status","images_written","geometry_clear_against_selected_blockers","blocker_mode","unknown_ground_pixels","road_owned_pixel_count","outer_ring_owned_pixels"]}))
    return 0 if geometry_ok else 2


if __name__=="__main__":
    raise SystemExit(main())
