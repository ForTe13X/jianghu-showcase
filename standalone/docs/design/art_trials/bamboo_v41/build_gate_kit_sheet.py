from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

OUT=Path('docs/design/art_trials/bamboo_v41/bamboo_block1_gate_kit_review.png')
W,H=1740,1400
BG=(14,20,18,255); CARD=(25,33,29,255); FG=(225,222,199,255); MUTED=(157,166,149,255); LINE=(68,82,68,255)
im=Image.new('RGBA',(W,H),BG); d=ImageDraw.Draw(im)
font=ImageFont.truetype('C:/Windows/Fonts/consola.ttf',21)
small=ImageFont.truetype('C:/Windows/Fonts/consola.ttf',16)
title=ImageFont.truetype('C:/Windows/Fonts/consola.ttf',30)
d.text((36,22),'BAMBOO PASS — BLOCK 1 GATE KIT / V41',font=title,fill=FG)
d.text((36,64),'Source comparison only • 2026-09-28 • no candidate is admitted to normal terrain by this sheet',font=small,fill=MUTED)

def card(x,y,w,h,label,subtitle=None):
    d.rounded_rectangle((x,y,x+w,y+h),radius=8,fill=CARD,outline=LINE,width=2)
    d.text((x+16,y+12),label,font=font,fill=FG)
    if subtitle: d.text((x+16,y+40),subtitle,font=small,fill=MUTED)

def contain(src,box,upscale=False):
    x,y,w,h=box; src=src.convert('RGBA'); ratio=min(w/src.width,h/src.height)
    if not upscale: ratio=min(ratio,1)
    size=(max(1,round(src.width*ratio)),max(1,round(src.height*ratio)))
    src=src.resize(size,Image.Resampling.NEAREST)
    im.alpha_composite(src,(x+(w-size[0])//2,y+(h-size[1])//2))

x0,y0,cw,ch=36,105,810,440
card(x0,y0,cw,ch,'Ground base / Trial 04','west path and water composition; compare to V28 route')
contain(Image.open('docs/design/art_trials/bamboo_v28/terrain_base_trial_04.png'),(x0+18,y0+72,cw-36,310))
d.text((x0+18,y0+390),'640×360 source • prior ground study • not the current block acceptance',font=small,fill=MUTED)
x1=884
card(x1,y0,cw,ch,'Ground / Study 18','route and water ownership composition from the V29 studies')
contain(Image.open('docs/design/art_trials/bamboo_v29/terrain_route_study_18.png'),(x1+18,y0+72,cw-36,310))
d.text((x1+18,y0+390),'640×360 source • route study; district contacts unresolved',font=small,fill=MUTED)

cy=565; h2=295
card(36,cy,1656,h2,'World contact audit / V29','candidate west ground beside the actual district master; this is an image-placement audit, not a runtime screenshot')
contain(Image.open('docs/design/art_trials/bamboo_v29/block1_world_contact_audit.png'),(52,cy+72,1624,205))

oy=885; oh=470
card(36,oy,1656,oh,'Object sources at actor scale','PixelLab or accepted project source • transparent objects are separate from the ground plane')
items=[
 ('V38 rooted culms','labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_culms_nw_v38.png','route-scale runtime slice; not block-1 join proof'),
 ('V29 edge mass','docs/design/art_trials/bamboo_v29/bamboo_edge_mass_candidate.png','isolated source accepted; lighting/placement still open'),
 ('V29 lateral mass','docs/design/art_trials/bamboo_v29/bamboo_lateral_candidate.png','distinct source accepted; contact review still open'),
 ('V40 compact fern','labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_understory_nw_v40.png','palette matched; small base; route MP4 recorded'),
 ('Chen Yu scale','labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png','24×36 display contract; crop one source frame')]
cellw=320; gap=10
for i,(label,path,note) in enumerate(items):
    x=52+i*(cellw+gap); card(x,oy+76,cellw,350,label)
    src=Image.open(path).convert('RGBA')
    if 'Chen Yu' in label: src=src.crop((0,0,48,48))
    contain(src,(x+24,oy+135,cellw-48,188),upscale=True)
    lines=[]; line=''
    for word in note.split():
        test=(line+' '+word).strip()
        if d.textlength(test,font=small)>cellw-34: lines.append(line); line=word
        else: line=test
    if line: lines.append(line)
    for j,text in enumerate(lines[:3]): d.text((x+16,oy+336+j*18),text,font=small,fill=MUTED)
d.text((36,H-30),'V2 gate status: OPEN — solve shared ground, the 28–34px west path, two forest masses, actor scale, and x≈290 / y≈64 district contacts in one review camera.',font=small,fill=(234,190,125,255))
OUT.parent.mkdir(parents=True,exist_ok=True)
im.convert('RGB').save(OUT)
print(f'{OUT} {Image.open(OUT).size}')
