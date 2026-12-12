from PIL import Image, ImageDraw, ImageFont
from pathlib import Path
from collections import deque
import json, hashlib
root=Path(__file__).resolve().parents[1]
mask_path=Path('labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png')
img=Image.open(mask_path).convert('RGBA'); alpha=img.getchannel('A')
center=set(); full=set()
for cy in range(-1,37):
 for cx in range(-1,65):
  c=(cx,cy); x0=cx*32; y0=cy*32
  if any(0<=x<img.width and 0<=y<img.height and alpha.getpixel((x,y))>128 for oy in (-6,-3,0,3,6) for ox in (-6,-3,0,3,6) for x,y in [(x0+ox,y0+oy)]):center.add(c)
  xa,xb=max(0,x0),min(img.width,x0+32); ya,yb=max(0,y0),min(img.height,y0+32)
  if xa<xb and ya<yb and alpha.crop((xa,ya,xb,yb)).getbbox():full.add(c)
def comps(cells):
 unseen=set(cells); sizes=[]
 while unseen:
  seed=unseen.pop(); q=[seed]; n=0
  while q:
   x,y=q.pop();n+=1
   for d in ((0,-1),(1,0),(0,1),(-1,0)):
    v=(x+d[0],y+d[1])
    if v in unseen:unseen.remove(v);q.append(v)
  sizes.append(n)
 return sorted(sizes,reverse=True)
cs,fs=comps(center),comps(full)
scale=12; panelw=64*scale; h=36*scale; out=Image.new('RGB',(panelw*2+60,h+100),(24,29,27)); d=ImageDraw.Draw(out)
d.text((20,14),f'CENTER SAMPLE  ·  {len(center)} cells  ·  {len(cs)} components',fill=(240,225,190))
d.text((panelw+40,14),f'ANY MASK PIXEL IN CELL  ·  {len(full)} cells  ·  {len(fs)} components',fill=(240,225,190))
# actual route profile visualization, adapted to TileMapLayer origin (-16,-16)
for px,py in enumerate([0]): pass
for panel,cells,off in [(0,center,20),(1,full,panelw+40)]:
 for cy in range(36):
  for cx in range(64):
   col=(58,92,75) if (cx,cy) in cells else (42,48,44)
   x=off+cx*scale;y=54+cy*scale
   d.rectangle((x,y,x+scale-1,y+scale-1),fill=col,outline=(26,32,29))
# route waypoints from the full-route driver, projected to containing map cell
waypoints=[(978,608),(480,608),(480,800),(608,800),(608,992),(1056,992),(1056,1120),(1056,992),(1504,992),(1504,800),(1632,800),(1632,352),(1600,352),(1600,160),(1056,160),(1056,32),(1056,160),(544,160),(544,352),(480,352),(480,608),(978,608)]
for off in (20,panelw+40):
 for xw,yw in waypoints:
  cx=int(xw//32);cy=int(yw//32)
  x=off+cx*scale+scale//2;y=54+cy*scale+scale//2
  d.ellipse((x-3,y-3,x+3,y+3),fill=(242,190,82),outline=(34,29,20))
d.text((20,h+68),f'Largest connected component: {cs[0]} center-sampled cells vs {fs[0]} pixel-covered cells. Gold dots mark the 22 full-tour waypoints.',fill=(210,218,201))
out_path=Path('labs/standalone_qinghe/evidence/bamboo_v51_macro_road_preview/road_mask_sampling_audit.png');out.save(out_path)
report={'mask':str(mask_path).replace('\\','/'),'mask_size':list(img.size),'mask_alpha_pixels':sum(v>128 for v in alpha.getdata()),'center_sample_5x5_offset_6_3_0_cells':len(center),'center_sample_components':cs,'any_alpha_in_32px_tile_cells':len(full),'any_alpha_components':fs,'route_waypoints':len(waypoints),'route_waypoint_cells_center_sample_misses':sum((x//32,y//32) not in center for x,y in waypoints),'route_waypoint_cells_full_scan_misses':sum((x//32,y//32) not in full for x,y in waypoints),'mask_sha256':hashlib.sha256(mask_path.read_bytes()).hexdigest()}
out_json=Path('labs/standalone_qinghe/evidence/bamboo_v51_macro_road_preview/road_mask_sampling_audit.json');out_json.write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))
