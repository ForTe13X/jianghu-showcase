"""Read-only-source planning diagram. No output here is a runtime asset."""
from pathlib import Path
from hashlib import sha256
import json, math
from html import escape
import cairosvg
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
DESIGN = ROOT / 'docs/design'
BASE = ROOT / 'labs/skeleton_lab/assets/bamboo_pass_v1'
AUDIT_PATH = DESIGN / 'art_trials/bamboo_v34/runtime_route_audit.json'
audit = json.loads(AUDIT_PATH.read_text(encoding='utf-8'))
manifest = json.loads((BASE/'objects.json').read_text(encoding='utf-8'))
v35 = json.loads((DESIGN/'art_trials/bamboo_v35/integration_plan.json').read_text(encoding='utf-8'))
west = next(r['world_samples'] for r in audit['routes'] if r['name']=='branch_0')
spine = next(r['world_samples'] for r in audit['routes'] if r['name']=='spine')

def contains(r,p): return r[0] <= p[0] < r[0]+r[2] and r[1] <= p[1] < r[1]+r[3]
def intersects(a,b): return a[0]<b[0]+b[2] and a[0]+a[2]>b[0] and a[1]<b[1]+b[3] and a[1]+a[3]>b[1]
def crossing(axis,value):
    out=[]
    for a,b in zip(west,west[1:]):
        if a[axis]!=b[axis] and min(a[axis],b[axis]) <= value < max(a[axis],b[axis]):
            t=(value-a[axis])/(b[axis]-a[axis]);out.append([round(a[k]+t*(b[k]-a[k]),5) for k in (0,1)])
    return out
def record(p):
    data=p.read_bytes();r={'path':p.relative_to(ROOT).as_posix(),'sha256':sha256(data).hexdigest(),'bytes':len(data)}
    if p.suffix=='.png':r['native_dimensions']=list(Image.open(p).size)
    return r

current=[]
for o in manifest['objects']:
    d=dict(o);d['native_dimensions']=list(Image.open(BASE/o['path']).size)
    d['visual_world_rect']=d['world_top_left']+d['native_dimensions'];d['status']='existing_keep_exact'
    current.append(d)

transfer_names={'bamboo_boundary_7_0','bamboo_9_0','bamboo_10_0','bamboo_12_0','bamboo_13_0'}
legacy=[]
for b in audit['blockers']:
    if 'sprite_world_rect' not in b:continue
    r=b['sprite_world_rect'];contact=[r[0]+r[2]*.5,r[1]+r[3]*.93]
    if not intersects(r,[0,0,736,768]):continue
    d=dict(b);d['world_contact']=contact
    if contains(manifest['ownership_core'],contact):d['status']='already_retired_by_current_core'
    elif b['name'] in transfer_names:d['status']='proposed_transfer_whole_visual_and_base'
    else:d['status']='keep_exact_whole_neighbor_or_rock'
    legacy.append(d)

def slot(id,filename,pos,relative_foot,relative_base,size=None,new=False):
    dims=size or list(Image.open(BASE/filename).size)
    return {'id':id,'source':filename,'status':'new_variant_required' if new else 'reuse_native_source',
      'world_top_left':pos,'native_dimensions':dims,'visual_world_rect':pos+dims,
      'world_foot':[pos[i]+relative_foot[i] for i in (0,1)],
      'proposed_world_footprints':[[pos[0]+relative_base[0],pos[1]+relative_base[1],*relative_base[2:]]],
      'geometry_status':'composition_target_only; verify visible contact on native source before implementation'}

slots=[
slot('N01','dense_bamboo.png',[16,0],[125,188],[28,154,144,56]),
slot('N02','bamboo_dense_asymmetric_B.png',[250,0],[128,184],[44,152,168,36],[256,192],True),
slot('N03','bamboo_lateral_candidate.png',[172,96],[88,145],[68,124,40,28]),
slot('N04','district_tree.png',[44,228],[112,236],[82,214,62,30]),
slot('N05','understory_low_19.png',[198,276],[47,53],[25,36,44,15]),
slot('N06','bamboo_edge_culms_26.png',[4,380],[80,186],[58,164,44,28]),
slot('N07','fern_bracken_B.png',[206,468],[64,60],[12,44,104,16],[128,64],True),
slot('N08','bamboo_edge_mass_candidate.png',[20,478],[79,148],[58,127,42,25]),
slot('N09','low_forest_edge.png',[144,540],[96,54],[15,28,162,24]),
]

east=crossing(0,704)[0];south=crossing(1,704)[0]
c1foot=crossing(1,256)[0];c2foot=crossing(1,560)[0]
def cam(foot):return [max(0,round(foot[0]-320)),max(0,round(foot[1]-15-360*.58)),640,360]
cameras=[{'id':'C1','name':'North bend / east entrance','world_rect':cam(c1foot),'actor_foot':c1foot},
         {'id':'C2','name':'West forest / district junction','world_rect':cam(c2foot),'actor_foot':c2foot}]
sources=[AUDIT_PATH,DESIGN/'QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.md',
 ROOT/'labs/skeleton_lab/encounter_tile_catalog.gd',ROOT/'labs/skeleton_lab/screens/encounter_tile_screen.gd',
 ROOT/'labs/skeleton_lab/encounter_layered_region.gd',BASE/'objects.json',BASE/'layout.gd',BASE/'SOURCE_ASSETS.json',
 DESIGN/'art_trials/bamboo_v35/integration_plan.json',DESIGN/'art_trials/bamboo_v35/assemble_roads.py',
 DESIGN/'art_trials/bamboo_v35/runtime_base_terrain.png',DESIGN/'art_trials/bamboo_v29/terrain_route_study_18.png',
 ROOT/'labs/skeleton_lab/assets/encounter_tiles/biome_props/mossy_outcrop_128x112.png',
 ROOT/'labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_culms_bare_160.png',
 ROOT/'labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_boundary_bare_160.png']
sources += sorted(BASE.glob('*.png'))
plan={
 'kind':'planning_geometry_and_source_handoff_not_runtime_pixels_or_validation',
 'date':'2026-09-26','world_rect':[0,0,2048,1152],'approved_block_rect':[0,0,704,704],
 'context_canvas_rect':[0,0,736,736],'actor_size':[24,36],'actor_foot_offset':[12,33],
 'current_ground_world_rect':[358,288,1042,512],'current_contact_core':[390,320,978,448],
 'terrain_ownership':{
  'priority':['current production ground inside [358,288,1400,800)','same-coordinate native outer context in protected bands','new NW materials within remaining L-shaped domain'],
  'remaining_domain_polygon':[[0,0],[704,0],[704,288],[358,288],[358,704],[0,704]],
  'existing_ground_pixels_immutable':True,
  'outer_bands_px':32,
  'sides':{
   'north':{'rect':[0,0,704,32],'owner':'native full terrain at same coordinates; world boundary, no imagined northern source'},
   'west':{'rect':[0,0,32,704],'owner':'native full terrain at same coordinates; world boundary, no imagined western source'},
   'east':{'rect':[672,0,32,704],'owner':'native full terrain for y<288; current production ground for y>=288','route_crossing':east},
   'south':{'rect':[0,672,704,32],'owner':'native full terrain for x<358; current production ground for x>=358','route_crossing':south}},
  'inner_district_contact':{'horizontal_y':288,'horizontal_x_span':[358,704],'vertical_x':358,'vertical_y_span':[288,704],
    'context_each_side_px':32,'instruction':'Preserve current production pixels; new-side grass/soil edges match by binary source ownership, no alpha fade or road drift.'},
  'materials':['low-contrast moss/soil plane','leaf litter clustered below forest','existing native road material with shoulders'],
  'excluded_materials':['new water','raised soil islands','baked trunks/canopies','new clue/forage symbols']},
 'source_stages':[
  {'id':'T1','world_rect':[0,0,512,320],'role':'northwest continuous ground; lock map-edge bands and current-ground intersection'},
  {'id':'T2','world_rect':[480,0,256,320],'role':'north bend and east collar; use accepted T1 overlap, preserve native road crossing and current-ground intersection'},
  {'id':'T3','world_rect':[0,288,416,448],'role':'west forest floor to southern neighbor; lock accepted top overlap, current ground x>=358, and outer context below y704'}],
 'routes':{'branch_0_world_samples':west,'spine_world_samples':spine,
   'current_connector_world':v35['proposed_connector_world'],'current_bypass_world':v35['proposed_bypass_world'],
   'north_east_entry_foot':east,'south_entry_foot':south,'district_entry_world':[680,580,0,56],
   'current_old_native_paint_radius':5.5,'new_interior_road_radius_target':17,
   'road_width_contract':'Preserve actual source width at all fixed collars. Match current V35 width at y288; taper within 80px on new side if needed. No unreviewed 34px road at an 11px protected boundary.',
   'clear_base_tube_radius':30,'canopy_readable_tube_radius':18,
   'walk_tour':'east crossing -> north bend -> west loop -> existing y608 district connector -> return west loop -> south crossing; optional quiet pocket approached from (480,410) to (300,410)',
   'quiet_pocket_walk_points':[[480,410],[300,410]],'quiet_pocket_is_new_action_or_painted_road':False},
 'existing_native_objects_keep_exact':current,'legacy_geometry_and_handoff':legacy,'proposed_new_object_slots':slots,
 'new_variant_requests':[
   {'id':'bamboo_dense_asymmetric_B','native_size':[256,192],'transparent':True,'placement':'N02','count':1,
    'reference':'dense_bamboo.png; bamboo_lateral_candidate.png; current district lighting',
    'brief':'Compact clustered bamboo with left-high/right-low irregular crown, visible grouped lower culms, one readable negative-space notch; muted deep greens; upper-left light; same high three-quarter view. No flower-like radial crown, soil slab, repeating stalk fence or mirrored copy. Foot near (128,184); target solid contact x44..212,y152..188.'},
   {'id':'fern_bracken_B','native_size':[128,64],'transparent':True,'placement':'N07','count':1,
    'reference':'low_forest_edge.png; understory_low_19.png',
    'brief':'Low asymmetric fern/bracken and bamboo-leaf cluster, sparse tips, dense contact at bottom, quiet green values and upper-left light; no flowers, trunks, rock, opaque soil slab or geometric row. Foot near (64,60); target contact x12..116,y44..60.'}],
 'camera_targets':cameras,
 'occlusion_guards':[
  'Existing native object geometry remains exact, including the canopy-only hero object with zero bases.',
  'Proposed bases must stay outside a 30px tube around actual branch samples and the y608 connector; preserve at least 60px total foot corridor.',
  'Opaque canopy must leave the central 36px route ribbon readable. Any deliberate actor overlap lasts less than one 36px actor height along travel before a clear reappearance.',
  'Foot ordering, not visual bounding-box bottom or canopy height, drives Y sorting. Canopy-only pixels never create a solid rectangle.',
  'Quiet pocket around (300,410) has no new action marker, actor or reward; retain existing route/action authority.',
  'Use C1/C2 native 640x360 and the whole block to reject clones, texture bands, scale jumps and unclear next route.'],
 'future_runtime_dependency':{
  'current_helper_supports_plan_as_is':False,
  'constraint':'One rectangular contact core cannot describe this L-shaped extension. Enlarging it to Rect2(0,0,1368,768) would retire unrelated northern scenery.',
  'bounded_change':'Keep current core predicate. Add an explicit five-entry legacy transfer selection keyed by resource path plus exact top-left/contact; feed the identical selection into visuals and blocker rebuild. Keep other legacy props and nature. Mount NW ground with binary ownership in the same layered presentation/depth group.',
  'transfer_legacy_names':sorted(transfer_names),'keep_neighbors_whole':['bamboo_boundary_8_0','bamboo_16_0'],'retain_rock':'rock_4_0',
  'retain_existing_native_objects':14,'new_object_slots':len(slots),
  'limits':'No helper change, runtime source, source art, Godot run, collision pass, screenshot evidence or movie is produced by this planning deliverable.'},
 'source_snapshots':[record(p) for p in sources]
}

# Planning arithmetic only, to catch drafting mistakes; not runtime validation.
def point_seg(p,a,b):
    dx,dy=b[0]-a[0],b[1]-a[1];den=dx*dx+dy*dy
    t=max(0,min(1,((p[0]-a[0])*dx+(p[1]-a[1])*dy)/den)) if den else 0
    return math.dist(p,[a[0]+dx*t,a[1]+dy*t])
for s in slots:
    b=s['proposed_world_footprints'][0]
    # Sample the small rectangle perimeter every 2px to report a conservative drafting check.
    perimeter=[[x,y] for x in range(int(b[0]),int(b[0]+b[2])+1,2) for y in [b[1],b[1]+b[3]]]
    perimeter += [[x,y] for y in range(int(b[1]),int(b[1]+b[3])+1,2) for x in [b[0],b[0]+b[2]]]
    s['planning_min_base_distance_to_west_sampled_curve_px']=round(min(point_seg(p,a,z) for p in perimeter for a,z in zip(west,west[1:])),2)

(HERE/'plan.json').write_text(json.dumps(plan,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')

# SVG uses schematic fills and exact vectors, never paints production pixels.
parts=['<svg xmlns="http://www.w3.org/2000/svg" width="1760" height="1510" viewBox="0 0 1760 1510">',
 '<style>text{font-family:Segoe UI,Arial,sans-serif;fill:#e9eee5;font-size:15px}.small{font-size:12px}.tiny{font-size:10px}.title{font-size:29px;font-weight:600}.sub{font-size:18px;font-weight:600}.muted{fill:#a7bab0}</style>',
 '<rect width="1760" height="1510" fill="#101e1c"/>',
 '<text x="32" y="44" class="title">BAMBOO NORTHWEST / one forest block, shared native edges</text>',
 '<text x="32" y="75" class="muted">V1 · 2026-09-26 · PLANNING ONLY · [0,0)..[704,704) within the 2048×1152 region · no new runtime pixels or gameplay claims</text>',
 '<defs><clipPath id="worldClip"><rect width="1408" height="832"/></clipPath>',
 '<pattern id="transfer" width="8" height="8" patternUnits="userSpaceOnUse"><path d="M0 8 L8 0" stroke="#be746c" stroke-width="1"/></pattern>',
 '<g id="world">']
def rect(r,fill,stroke=None,width=1,dash=None,opacity=1):
    a=f' stroke="{stroke}" stroke-width="{width}"' if stroke else ''
    if dash:a+=f' stroke-dasharray="{dash}"'
    parts.append(f'<rect x="{r[0]}" y="{r[1]}" width="{r[2]}" height="{r[3]}" fill="{fill}" opacity="{opacity}"{a}/>')
def line(points,color,width=1,dash=None,opacity=1):
    pts=' '.join(f'{p[0]:.3f},{p[1]:.3f}' for p in points);a=f' stroke-dasharray="{dash}"' if dash else ''
    parts.append(f'<polyline points="{pts}" fill="none" stroke="{color}" stroke-width="{width}" stroke-linejoin="round" stroke-linecap="round" opacity="{opacity}"{a}/>')
def label(x,y,t,color='#e9eee5',size=14):
    parts.append(f'<text x="{x}" y="{y}" style="fill:{color};font-size:{size}px">{escape(t)}</text>')
rect([0,0,1408,832],'#293e36')
rect([0,0,704,704],'#405441')
parts.append('<path d="M32 32 L480 32 L498 112 L470 235 L307 300 L298 420 L318 568 L291 672 L32 672 Z" fill="#273e32"/>')
parts.append('<path d="M210 250 L295 236 L427 280 L459 369 L409 442 L302 439 L227 399 Z" fill="#59604a"/>')
parts.append('<path d="M32 586 L149 603 L243 630 L318 655 L326 672 L32 672 Z" fill="#3c5045"/>')
rect([358,288,1042,512],'#586251','#d2bb7d',2)
rect([390,320,978,448],'none','#e3cc80',2,'8 6')
for r in [[0,0,704,32],[0,0,32,704],[672,0,32,288],[0,672,358,32]]:rect(r,'#738076',opacity=.6)
for x in range(0,1409,64):line([[x,0],[x,832]],'#a0b5a1',.5,opacity=.18)
for y in range(0,833,64):line([[0,y],[1408,y]],'#a0b5a1',.5,opacity=.18)
rect([0,0,704,704],'none','#f3e8b5',3)
line(west,'#c0a47a',11)
line(spine,'#c0a47a',11)
line(v35['proposed_connector_world'],'#c0a47a',34)
line(v35['proposed_bypass_world'],'#c0a47a',34)
line(west,'#6ee0d3',1.8)
line(spine,'#6ee0d3',1.8)
line(v35['proposed_connector_world'],'#eed88b',2)
line(v35['proposed_bypass_world'],'#eed88b',2)
for b in legacy:
    if b['status']=='already_retired_by_current_core':continue
    if b['name'] in transfer_names:
        rect(b['world_rect'],'url(#transfer)','#bf8074',1.2,'3 3')
    else:
        rect(b['sprite_world_rect'],'none','#a5aba1',1,'4 4')
        rect(b['world_rect'],'#555e51','#b8bdb2',1.5)
        x,y=b['world_contact'];parts.append(f'<circle cx="{x}" cy="{y}" r="3" fill="#ddddc2"/>')
for i,o in enumerate(current):
    rect(o['visual_world_rect'],'none','#81ab92',1,'4 4',.65)
    for b in o['world_footprints']:rect(b,'#294938','#9ccb9d',1.5)
    x,y=o['world_foot'];parts.append(f'<circle cx="{x}" cy="{y}" r="3" fill="#c2e4a7"/>')
    if o['name'] not in ['hero_canopy','pavilion_back_bamboo','eastern_bank_bamboo']:
        label(x+6,y-5,f'K{i+1:02}', '#c2e4a7',12)
for o in slots:
    r=o['visual_world_rect'];c='#a6cef2' if o['status']=='reuse_native_source' else '#d4aff0'
    rect(r,'none',c,1.8,'7 4')
    # Irregular canopy envelope is a value/composition symbol, not source pixels.
    x,y,w,h=r
    parts.append(f'<path d="M{x+w*.06} {y+h*.65} L{x+w*.10} {y+h*.23} L{x+w*.31} {y+h*.12} L{x+w*.42} {y+h*.04} L{x+w*.66} {y+h*.16} L{x+w*.88} {y+h*.12} L{x+w*.97} {y+h*.43} L{x+w*.82} {y+h*.69} L{x+w*.52} {y+h*.59} L{x+w*.25} {y+h*.79} Z" fill="{c}" fill-opacity=".12" stroke="{c}" stroke-opacity=".7"/>')
    for b in o['proposed_world_footprints']:rect(b,'#304b40',c,2)
    x,y=o['world_foot'];parts.append(f'<circle cx="{x}" cy="{y}" r="4" fill="{c}"/>')
    label(r[0]+7,r[1]+19,o['id'],c,15)
line([[480,410],[300,410]],'#dbd6a0',2,'4 5')
for p,t in [(east,'E'),(south,'S')]:
    parts.append(f'<circle cx="{p[0]}" cy="{p[1]}" r="14" fill="#102c2a" stroke="#6ee0d3" stroke-width="2"/>')
    label(p[0]-5,p[1]+5,t,'#9bf3e5',15)
label(332,270,'rock stays','#dddac6',13)
label(268,401,'quiet pocket','#e6dfae',12)
label(860,346,'CURRENT DISTRICT / all 14 native objects stay','#ecd99b',15)
label(570,631,'existing y608 connector','#eed88b',13)
label(1123,194,'actual spine','#6ee0d3',14)
label(1164,270,'No new actors or actions','#c6d0c4',14)
label(166,779,'southern bamboo stays whole (contact y740.8)','#c8cbbb',12)
label(713,305,'neighbor stays: contact x711','#c8cbbb',12)
parts.append('</g></defs>')
parts.append('<g transform="translate(32,122) scale(.8)" clip-path="url(#worldClip)"><use href="#world"/>')
for c in cameras:
    rect(c['world_rect'],'none','#eef2e5',2,'12 5')
    label(c['world_rect'][0]+7,c['world_rect'][1]+22,c['id']+'  640 × 360','#eef2e5',16)
parts.append('</g>')
label(32,106,'A / WHOLE BLOCK + REAL LOOP AND SPINE',size=17)
label(32,812,'0',size=12);label(579,812,'704 world px / NW limit',size=12);label(1010,812,'1408',size=12)
label(32,842,'CYAN actual sampled routes     GOLD current district roads     GREEN exact current bases     BLUE proposed reuse     PURPLE 2 new variants',size=14)
label(32,868,'RED HATCH 5 old bamboo bases transfer     GREY whole neighboring contacts stay     WHITE DASH target camera     All rectangles are world pixels.',size=14)

def card(y,title,lines,height):
    rect([1186,y,542,height],'#1c302a','#3b5748',1)
    label(1204,y+27,title,'#eddda9',18)
    for i,t in enumerate(lines):label(1204,y+54+i*23,t,size=14)
card(122,'01 / Fixed geography',[
 'NW block 704×704; new terrain is an L-shaped domain.',
 'Current ground begins (358,288): preserve its pixels.',
 'Current contact core begins (390,320): different job.',
 'E: (704,143.62689) • S: (478.16478,704).',
 'The west loop bends through real sampled x≈480–544.',
 'No northern exit is invented at the top map boundary.'],195)
card(335,'02 / Four sides + inside corner',[
 'North / west: native map-edge 32px interior bands.',
 'East: native terrain above y288; current ground below.',
 'South: native terrain left of x358; current ground right.',
 'Inside L: match current ground across x358 and y288.',
 'Keep one binary owner per material; no painted fade.',
 'Road widths match the actual fixed collar pixels.'],195)
card(548,'03 / Bounded source delivery',[
 '3 linked terrain requests, one full-block composition:',
 'T1 512×320; T2 256×320; T3 416×448.',
 'Each uses exact native context and 32px shared overlap.',
 '7 native reuses + 2 new transparent variant slots.',
 'No new tree family, water, structure or action marker.',
 'Review all collars + both 640×360 frames together.'],195)
label(1186,779,'Source/geometry hashes and all 14 current objects:',size=14)
label(1186,802,'art_trials/bamboo_northwest_plan/plan.json','#adc5b7',14)
label(32,920,'B / NATIVE CAMERA SCALE — schematic composition; not source art',size=19)
for idx,c in enumerate(cameras):
    x=32+idx*680;y=973;r=c['world_rect'];foot=c['actor_foot']
    label(x,951,c['id']+'  '+c['name']+f'  [{r[0]},{r[1]}]','#e9e3c9',15)
    parts.append(f'<svg x="{x}" y="{y}" width="640" height="360" viewBox="{r[0]} {r[1]} 640 360" overflow="hidden"><use href="#world"/>')
    rect([foot[0]-12,foot[1]-33,24,36],'#f4e8b0','#182e27',2)
    parts.append(f'<circle cx="{foot[0]}" cy="{foot[1]}" r="3" fill="#e78060"/></svg>')
    rect([x,y,640,360],'none','#a0b6a4',1.5)
    label(x,y+385,'Actor rectangle 24×36; red point is foot (+12,+33).','#bacebf',13)
rect([1410,946,318,412],'#1c302a','#3b5748',1)
label(1428,975,'READABILITY GATES','#eddda9',18)
rect([1432,996,24,36],'#f4e8b0','#182e27',2)
label(1473,1018,'24×36 actor at 1:1',size=14)
for i,t in enumerate(['60px base-free route corridor.',
 '36px visible center ribbon.',
 'Short canopy overlap; clear return.',
 'One shared foot-sorted layer.',
 'N04 repeats the district tree only',
 'beyond one camera width.',
 'N02 breaks the top bamboo clone.',
 'N07 breaks the low-edge row.',
 'No new marker in the quiet pocket.',
 'Source review before runtime.']):label(1428,1060+i*25,t,size=14)
label(32,1410,'HANDOFF / Native source sheet + one 704×704 assembly + explicit ownership masks + C1/C2 contact reviews. Then one normal-screen cutover and a complete NW traversal.',size=16)
label(32,1441,'Implementation dependency: keep the current contact core; select the five exact old bamboo contacts. A larger single rectangle would retire unrelated northern scenery.', '#becfc2',15)
label(32,1472,'Remaining after this block: southwest wetland, east fields, southeast rocks, all connecting seams, five other biomes and wider game-flow polish.', '#94ad9d',14)
parts.append('</svg>')
svg=DESIGN/'BAMBOO_NORTHWEST_LAYERED_BLUEPRINT_V1.svg'
png=DESIGN/'BAMBOO_NORTHWEST_LAYERED_BLUEPRINT_V1.png'
svg.write_text('\n'.join(parts)+'\n',encoding='utf-8')
cairosvg.svg2png(url=str(svg),write_to=str(png))
print(json.dumps({'outputs':[str(svg),str(png),str(HERE/'plan.json')],
 'cameras':cameras,'new_base_clearances':{s['id']:s['planning_min_base_distance_to_west_sampled_curve_px'] for s in slots},
 'legacy':[{k:v for k,v in b.items() if k in ('name','world_contact','status')} for b in legacy]},indent=2))
