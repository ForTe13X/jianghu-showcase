"""Planning-only diagram from V34 route audit and current catalog; no game edits."""
import json
import re
from pathlib import Path
from xml.sax.saxutils import escape

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
ORIGIN = (358, 288)
SIZE = (1042, 512)
AUDIT = json.loads((HERE.parent / 'bamboo_v34/runtime_route_audit.json').read_text())
CATALOG = (ROOT / 'labs/skeleton_lab/encounter_tile_catalog.gd').read_text(encoding='utf-8')
TEMPLATE = CATALOG.split('"tile.qinghe.bamboo_road": {', 1)[1].split('"tile.qinghe.ruined_temple":', 1)[0]


def array_after(text, marker):
    start = text.index('[', text.index(marker) + len(marker))
    depth = 0
    for end in range(start, len(text)):
        depth += (text[end] == '[') - (text[end] == ']')
        if depth == 0:
            return json.loads(re.sub(r',\s*([\]}])', r'\1', text[start:end + 1]))


def world(item, point):
    return list(point) if item.get('space') == 'region' else [point[0]+680, point[1]+384]


def row_x(route, y):
    for a, b in zip(route, route[1:]):
        if a[1] != b[1] and min(a[1], b[1]) <= y <= max(a[1], b[1]):
            return round(a[0]+(y-a[1])/(b[1]-a[1])*(b[0]-a[0]), 4)
    raise ValueError(y)


spine = next(r['world_samples'] for r in AUDIT['routes'] if r['name'] == 'spine')
bypass = [[row_x(spine,552),552], [row_x(spine,552),568], [994,568], [978,584], [978,728], [994,744], [row_x(spine,776),744], [row_x(spine,776),776]]
connector = [[480.88569,608],[920,608],[978,608]]
actors = []
for actor in array_after(TEMPLATE, '"actors":') + array_after(TEMPLATE, '"wilderness_actors":'):
    patrol = [world(actor,p) for p in actor['patrol']]
    actors.append({'name':actor['name'],'role':actor['role'],'world_top_left':world(actor,actor['position']), 'world_patrol_top_left':patrol,'world_patrol_marker':[[p[0]+16,p[1]+34.56] for p in patrol]})
actions = []
for a in array_after(TEMPLATE,'"actions":')+array_after(TEMPLATE,'"wilderness_actions":'):
    actions.append({'id':a['id'],'kind':a['kind'],'world_authored_anchor':world(a,a['position']),'actor_name':a.get('actor_name'),'anchor_note':'bound to moving actor +[16,34.56]' if a.get('actor_name') else 'fixed authored world anchor'})
objects = json.loads((HERE.parent/'bamboo_v34/objects.json').read_text())['objects']
for obj in objects:
    obj['world_top_left']=[obj['top_left'][0]+390,obj['top_left'][1]+320]
    obj['world_foot']=[obj['foot'][0]+390,obj['foot'][1]+320]
    r=obj['footprint']; obj['world_footprint']=[r[0]+390,r[1]+320,r[2],r[3]]
new_objects = [
 {'name':'district_pavilion','visual_world_rect':[1092,368,256,192],'ground_anchor':[1206,548],'collision_owner':'existing district_2 [1112,396,218,132], refine only after native doorway review'},
 {'name':'district_stones','visual_world_rect':[990,584,144,144],'ground_anchor':[1058,716],'collision_owner':'existing district_4 [1006,608,104,108]'},
 {'name':'district_trunk','visual_world_rect':[884,346,192,208],'ground_anchor':[980,542],'proposed_footprint':[950,514,60,32],'collision_owner':'new presentation footprint, keep NPC patrol/action approaches free'},
 {'name':'district_canopy','visual_world_rect':[850,288,256,192],'ground_anchor':[980,542],'collision_owner':'none; shares trunk ground anchor for depth'},
 {'name':'east_bank_wood','visual_world_rect':[1216,568,128,64],'ground_anchor':[1280,624],'collision_owner':'optional separate fallen wood/planks; no bridge or water collision inferred'},
]
plan={'kind':'planning_not_production_art','halo_world_rect':[*ORIGIN,*SIZE],'ownership_core_world_rect':[390,320,978,448],'v34_core_world_rect':[390,320,640,360],'legacy_district_world_rect':[680,384,688,384],'proposed_bypass_world':bypass,'proposed_connector_world':connector,'road_half_width':17,'player_spawn_top_left':[966,658],'player_spawn_foot':[978,691],'actors':actors,'actions':actions,'retained_v34_object_slots':objects,'proposed_transparent_landmarks':new_objects,'legacy_blocker_policy':{'district_0':'retire rectangle as separate bamboo bases take ownership','district_1':'retire rectangle as separate bamboo/understory bases take ownership','district_2':'pavilion owner; preserve initially or refine to visible native structure','district_3':'retire rectangle when separate bank/forest bases take ownership; no new water assumed','district_4':'central stones owner; preserve rectangle for bypass proof'},'water_policy':'damp ground only; optional water requires explicit native material ownership and collision decision, not forage wording','source_references':['encounter_tile_catalog.gd:17,40-60','screens/encounter_tile_screen.gd:538-600,638-650,896-921,1014-1024,1050-1058'],'limits':['New landmark rectangles are composition targets inferred from the old painting, not canonical metadata.','The plan preserves catalog spawn, actor patrol, and action world anchors.','No native art, collision cutover, Godot run, or production admission is implied.']}
plan['source_authoring']={'status':'geometry approved for ground-only source requests, not production art admission','immutable_outer_ring_px':32,'neighbor_context':'actual runtime terrain, existing biome modulation, then original Shade exactly once if replacement renders after Shade','retained_v34_halo_rect':[64,64,608,328],'editable_v34_top_left_margin_px':32,'source_stage_rects_halo':[[0,0,512,512],[480,0,512,512],[914,0,128,512]],'water':'none inferred; keep damp ground'}
(HERE/'integration_plan.json').write_text(json.dumps(plan,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
parts=['<svg xmlns="http://www.w3.org/2000/svg" width="1042" height="656" viewBox="0 0 1042 656">','<style>text{font-family:Arial,sans-serif;font-size:12px;fill:#eee7d5}.small{font-size:10px}.label{stroke:none}</style>','<rect width="1042" height="656" fill="#14211e"/>','<text x="16" y="24" style="font-size:18px">V35 BAMBOO WEST + DISTRICT / native ownership plan</text>','<text x="16" y="44">PLANNING ONLY | world halo [358,288)..[1400,800), 1042x512 | separate terrain / objects / collision</text>','<defs><clipPath id="mapclip"><rect width="1042" height="512"/></clipPath></defs>','<g transform="translate(0,64)" clip-path="url(#mapclip)">','<rect width="1042" height="512" fill="#34483c"/>']


def rect(r,stroke,fill='none',dash=None,width=1):
    x,y,w,h=r; d=f' stroke-dasharray="{dash}"' if dash else ''
    parts.append(f'<rect x="{x-358:.2f}" y="{y-288:.2f}" width="{w}" height="{h}" fill="{fill}" stroke="{stroke}" stroke-width="{width}"{d}/>')


def line(points,color,width=2,dash=None,opacity=1):
    pts=' '.join(f'{p[0]-358:.2f},{p[1]-288:.2f}' for p in points)
    d=f' stroke-dasharray="{dash}"' if dash else ''
    parts.append(f'<polyline points="{pts}" fill="none" stroke="{color}" stroke-width="{width}" stroke-linejoin="round" stroke-linecap="round" opacity="{opacity}"{d}/>')


def label(point,text,color='#eee7d5',small=False):
    font_size = 10 if small else 12
    width = len(text) * font_size * .53 + 6
    parts.append(f'<rect x="{point[0]-361:.2f}" y="{point[1]-288-font_size:.2f}" width="{width:.2f}" height="{font_size+3}" fill="#14211e" fill-opacity=".72"/>')
    parts.append(f'<text class="label {"small" if small else ""}" x="{point[0]-358:.2f}" y="{point[1]-288:.2f}" style="fill:{color}">{escape(text)}</text>')


# Irregular value/material zones are authored design guides, not source art.
parts.append('<path d="M275 240 L490 210 L620 245 L730 200 L977 262 L1010 430 L858 471 L660 454 L529 385 L359 362 Z" fill="#60614f" opacity=".7"/>')
parts.append('<path d="M735 360 L820 325 L1010 360 L1010 480 L841 480 L790 410 Z" fill="#3d5049" opacity=".8"/>')
for x in range(384,1401,64): line([[x,288],[x,800]],'#668371',.5,opacity=.22)
for y in range(320,801,64): line([[358,y],[1400,y]],'#668371',.5,opacity=.22)
rect([358,288,1042,512],'#efcf83',width=2)
rect([390,320,978,448],'#e2bc70',dash='10 4',width=2)
rect([390,320,640,360],'#ecf0e8',dash='5 5',width=2)
rect([680,384,688,384],'#b784cc',dash='9 5',width=2)
label([402,341],'V34 retained ground core',small=True)
label([686,421],'Old district image: retire as one layer', '#d5a5e2',True)
for route in AUDIT['routes']:
    if route['name']=='spine': line(route['world_samples'],'#babeb4',3,'6 5',.9)
    elif route['name']=='branch_0':
        line(route['world_samples'],'#947751',34,opacity=.95)
        line(route['world_samples'],'#74e1d9',2)
line(connector,'#a8895e',34)
line(bypass,'#a8895e',34)
line(connector,'#ebca77',2)
line(bypass,'#ebca77',2)
for b in AUDIT['blockers']:
    if b['name'].startswith('district_'):
        retained=b['name'] in ('district_2','district_4')
        rect(b['world_rect'],'#ff8a7a' if retained else '#df7986','none','3 4' if not retained else None,2)
        r=b['world_rect'];label([r[0]+4,r[1]+14],b['name']+(' KEEP owner' if retained else ' RETIRE rect'), '#ff9d8d',True)
for obj in objects:
    r=obj['world_footprint']
    if r[2]>0:rect(r,'#85b995','#314e3e',width=1)
    f=obj['world_foot']
    if obj['name'] != 'hero_canopy':
        label([f[0]+3,f[1]-5], 'hero_trunk + canopy' if obj['name']=='hero_trunk' else obj['name'],'#b9dab3',True)
for obj in new_objects:
    rect(obj['visual_world_rect'],'#93bcec','none','5 3',1)
    label([obj['visual_world_rect'][0]+5,obj['visual_world_rect'][1]+16],obj['name'],'#b7d2ff',True)
    x,y=obj['ground_anchor'];line([[x-5,y],[x+5,y]],'#b7d2ff');line([[x,y-5],[x,y+5]],'#b7d2ff')
    if 'proposed_footprint' in obj:rect(obj['proposed_footprint'],'#a1d799',width=2)
for a in actors:
    if a['role']=='hostile':color='#ee9b86'
    else:color='#e5dd83'
    line(a['world_patrol_marker'],color,2,'3 3')
    for p in a['world_patrol_marker']:
        parts.append(f'<circle cx="{p[0]-358:.2f}" cy="{p[1]-288:.2f}" r="3" fill="{color}"/>')
for a in actions:
    x,y=a['world_authored_anchor']
    if 358<=x<=1400 and 288<=y<=800:
        parts.append(f'<circle cx="{x-358}" cy="{y-288}" r="7" fill="#1a2723" stroke="#f4e09c" stroke-width="2"/>')
        label([x+9,y+4],a['id']+('*' if a['actor_name'] else ''),'#fff0b6',True)
parts.append('<circle cx="620" cy="403" r="6" fill="#79e7ff"/>')
label([986,704],'spawn FOOT (978,691)','#91e7f2',True)
label([1190,747],'Damp bank; no new water inferred','#c8d8c9',True)
label([996,585],'x978 stone bypass','#ffe5a6',True)
label([362,312],'32px halo',small=True)
label([1140,785],'south collar / outside reference required',small=True)
parts += ['</g>','<text x="14" y="598">CYAN existing west loop | GOLD new connector + collision-safe stone bypass | GREY DASH hidden inherited spine</text>','<text x="14" y="618">RED solid: pavilion / stones | RED DASH: forest rectangles to retire | BLUE DASH: transparent-object source slots</text>','<text x="14" y="638">Dots = patrol marker/foot anchors; action * follows actor. Ground-only halo; all vegetation / pavilion / stones remain separate.</text>','</svg>']
(HERE/'integration_plan.svg').write_text('\n'.join(parts)+'\n',encoding='utf-8')
print('Wrote integration_plan.svg and integration_plan.json')
