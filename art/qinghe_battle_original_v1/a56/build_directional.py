"""Editable original integer pixel drawing. No input bitmap is read or edited.

Palette and pixel-run SVG technique extend the project's A55 code-native source.
Animation source only: it does not compute report positions or enter the game.
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import hashlib, io, json, sys

ROOT = Path(__file__).resolve().parent
REPO = Path('D:/Documents/Dev/Jianghu-wt-qinghe-battle-fx-lifetime-a54')
MANIFEST = REPO/'godot/labs/skeleton_lab/assets/qinghe_battle_runtime_v1/manifest.json'
FONT = REPO/'godot/assets/fonts/fusion-pixel-12px-monospaced-zh_hans.ttf'
P = {'ink':'#283238','hair':'#283033','wood_dark':'#493b32',
     'wood_shadow':'#624733','wood':'#8b6140','wood_lit':'#b88a59',
     'wood_edge':'#d0a970','roof_dark':'#34464d','roof':'#506b73',
     'roof_lit':'#647d82','roof_edge':'#7d9494','jade_dark':'#2f534f',
     'jade':'#52786b','jade_lit':'#7fa28c','skin_dark':'#aa795b',
     'skin':'#d3a67a','skin_lit':'#eed1a0','cream':'#e1d6b3',
     'paper':'#e5d9b7','apron_shade':'#aa9d81','tea':'#71948c',
     'indigo':'#48546b','red':'#863f42'}
DIRECTIONS = ('south','west','east','north')
CHECK = '--check' in sys.argv
OUT = {}

def digest(b): return hashlib.sha256(b).hexdigest()
def emit(path, data):
    if isinstance(data, str): data = data.encode('utf-8')
    target = ROOT/path
    if CHECK:
        assert target.read_bytes() == data, f'byte replay mismatch: {path}'
    else:
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    OUT[path] = {'path':path,'bytes':len(data),'sha256':digest(data)}

def png(im):
    out = io.BytesIO(); im.save(out,format='PNG',compress_level=9); return out.getvalue()

def svg(im, name):
    parts = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{im.width}" height="{im.height}" viewBox="0 0 {im.width} {im.height}" shape-rendering="crispEdges">', f'<title>{name}</title>']
    for y in range(im.height):
        x = 0
        while x < im.width:
            c = im.getpixel((x,y)); end = x+1
            while end < im.width and im.getpixel((end,y)) == c: end += 1
            if c[3]:
                assert c[3] == 255
                parts.append(f'<rect x="{x}" y="{y}" width="{end-x}" height="1" fill="#{c[0]:02x}{c[1]:02x}{c[2]:02x}"/>')
            x = end
    return '\n'.join(parts+['</svg>',''])

def character(who, clip, facing, phase):
    assert who in ('chen_yu','a_he')
    assert clip in ('idle','walk') and facing in DIRECTIONS
    count = 1 if who == 'a_he' and clip == 'idle' else 4
    assert type(phase) is int and 0 <= phase < count
    im = Image.new('RGBA',(48,48)); d = ImageDraw.Draw(im)
    hero, walking, side = who == 'chen_yu', clip == 'walk', facing in ('west','east')
    bob = (0,-1,0,-1)[phase] if walking else ((0,-1,0,0)[phase] if hero else 0)
    # Body landmarks move inside an unchanged 48px quad/pivot. Floor shadow stays fixed.
    d.ellipse((13,41,34,45),fill=P['wood_dark'])
    def pt(x,y,body=True):
        # Reflect around the contractual x=24 pivot, not the image edge x=23.5.
        return (48-x if facing == 'west' else x, y+(bob if body else 0))
    def poly(points,c,body=True): d.polygon([pt(x,y,body) for x,y in points],fill=P[c])
    def box(x0,y0,x1,y1,c,body=True):
        a,b = pt(x0,y0,body),pt(x1,y1,body)
        d.rectangle((min(a[0],b[0]),min(a[1],b[1]),max(a[0],b[0]),max(a[1],b[1])),fill=P[c])
    def line(points,c,width=1,body=True): d.line([pt(x,y,body) for x,y in points],fill=P[c],width=width)
    main, light, dark = ('jade','jade_lit','jade_dark') if hero else ('wood_lit','wood_edge','wood_shadow')
    # Four phases: L contact, passing, R contact, passing. Knees/boots are independently drawn.
    stride = (4,0,-4,0)[phase] if walking else 0
    lift = (0,2,0,-2)[phase] if walking else 0
    boots = []
    if side:
        for far,offset in ((True,stride),(False,-stride)):
            cx = (23 if far else 25)+offset
            footy = 43 - (max(lift,0) if far else max(-lift,0))
            poly([(22 if far else 25,32),(25 if far else 29,33),(cx+2,footy-2),(cx-3,footy-2)],dark,False)
            box(cx-3,footy-3,cx+3,footy,'hair',False)
            line([(cx-2,footy-3),(cx+1,footy-3)],'wood_shadow',body=False)
            boots.append([cx-3,footy-3,cx+3,footy])
    else:
        for leg,cx in enumerate((19,28)):
            # Alternate depth and lift, keeping the planted boot at the floor in contact poses.
            fwd = (2 if stride > 0 else -2 if stride < 0 else 0)*(1 if leg == 0 else -1)
            footy = 43 - (max(lift,0) if leg == 0 else max(-lift,0))
            if walking and fwd < 0: footy -= 2
            shift = (1 if leg == 0 else -1) if walking and not stride else 0
            poly([(cx-2,32),(cx+2,32),(cx+2+shift,footy),(cx-2+shift,footy)],dark,False)
            box(cx-3+shift,footy-3,cx+2+shift,footy,'hair',False)
            line([(cx-2+shift,footy-3),(cx+1+shift,footy-3)],'wood_shadow',body=False)
            boots.append([cx-3+shift,footy-3,cx+2+shift,footy])
    # The far arm and carried sheath sit behind the torso in the appropriate views.
    swing = (2,-1,-2,1)[phase] if walking else (0,0,1,0)[phase] if hero else 0
    if side:
        poly([(20,18),(17,22),(18-swing,29),(21-swing,30),(23,23)],dark)
        box(18-swing,28,20-swing,31,'skin_dark')
    if hero and (facing in ('east','north')):
        line([(16,20),(12,36)],'ink',3);line([(16,23),(13,35)],'indigo',2)
        line([(15,20),(18,21)],'wood_edge',2)
    if side:
        # Martial traveller has a longer split hem; the server has a shorter square working coat.
        poly([(20,17),(28,18),(31,24),(28,30),(32,37),(26,40),(18,37),(19,29),(17,24)],'ink')
        poly([(21,19),(27,19),(29,24),(26,30),(29,37),(25,38),(20,35),(21,28),(19,24)],main)
        poly([(20,26),(24,29),(23,36),(19,35)],dark)
        line([(27,29),(29,36)],light)
        if hero:
            poly([(24,18),(28,19),(25,24),(22,22)],'cream')
            line([(25,30),(24,37)],'jade_dark')
        else:
            poly([(27,21),(30,23),(28,34),(24,35),(25,27)],'cream')
            line([(25,32),(28,32)],'apron_shade')
    else:
        poly([(17,18),(29,18),(33,23),(31,29),(34,37),(27,40),(23,37),(18,40),(14,37),(16,29),(13,24)],'ink')
        poly([(18,19),(28,19),(31,24),(28,29),(31,36),(27,38),(23,35),(18,38),(17,35),(19,29),(16,24)],main)
        poly([(17,25),(21,29),(19,36),(17,35)],dark)
        line([(29,27),(28,34),(30,36)],light)
        if facing == 'north':
            line([(18,20),(28,20)],light)
            line([(22,22),(22,33)],dark)
            if not hero:
                line([(18,26),(29,26)],'cream');poly([(23,26),(20,28),(23,29),(26,27)],'cream')
                line([(23,28),(23,33)],'apron_shade')
        elif hero:
            poly([(18,19),(21,19),(27,24),(24,26)],'cream')
            poly([(28,19),(30,20),(24,27),(22,24)],'jade_lit')
        else:
            poly([(19,22),(27,22),(29,35),(18,35)],'cream')
            box(22,28,26,31,'apron_shade');line([(19,34),(27,34)],'paper')
    # Belt fixes torso landmarks across all four phases.
    if hero:
        box(19,28,28,30,'wood_dark');box(23,28,25,29,'wood_edge')
    # Near sleeve: free swing for traveller, steady carrying forearms for the server.
    if side:
        ax = 0 if not hero else swing
        poly([(26,20),(30,22),(31+ax,28),(28+ax,30),(25,26)],'ink')
        poly([(27,21),(29,23),(29+ax,27),(27+ax,28),(26,25)],main)
        box(28+ax,28,31+ax,31,'skin');line([(28+ax,28),(30+ax,28)],'skin_lit')
    else:
        for right in (False,True):
            x = 29 if right else 14
            sy = ((-swing if right else swing) if hero else 0)
            poly([(x,21),(x+3,22),(x+3,28+sy),(x,30+sy),(x-2,26)],dark if not right else main)
            box(x,28+sy,x+3,31+sy,'skin')
            line([(x,28+sy),(x+2,28+sy)],'skin_lit')
    # A-He carries a stable tea tray. The north view hides its far side behind his torso.
    if not hero:
        if side:
            box(28,26,39,29,'wood_dark');line([(28,26),(39,26)],'wood_edge')
            box(33,23,37,26,'cream');box(34,23,36,24,'tea')
        elif facing == 'south':
            box(14,27,34,30,'wood_dark');line([(14,27),(34,27)],'wood_edge')
            box(24,24,28,27,'cream');box(25,24,27,25,'tea')
        else:
            # Visible side handle only, no cup painted through the back.
            box(31,25,36,27,'wood_dark');line([(32,25),(36,25)],'wood_edge')
    if hero and facing in ('south','west'):
        if facing == 'south':
            line([(32,21),(35,37)],'ink',3);line([(32,23),(35,35)],'indigo',2)
            line([(30,21),(34,20)],'wood_edge',2)
        else:
            line([(21,22),(17,37)],'ink',3);line([(21,24),(18,35)],'indigo',2)
            line([(19,21),(23,22)],'wood_edge',2)
    # Clear front, profile and rear head planes, rather than an arrow or tint swap.
    hx = 25 if side else 23
    box(hx-5,6,hx+5,17,'ink');box(hx-4,5,hx+3,14,'hair')
    if facing == 'north':
        box(hx-4,8,hx+4,17,'hair');box(hx-1,17,hx+2,19,'skin_dark')
        line([(hx-4,9),(hx-4,14)],'roof_dark')
    elif side:
        poly([(hx,9),(hx+5,10),(hx+5,12),(hx+7,13),(hx+5,14),(hx+4,17),(hx,17)],'skin')
        box(hx+2,10,hx+4,11,'skin_lit');box(hx+4,12,hx+4,12,'ink')
        line([(hx+3,16),(hx+5,16)],'skin_dark');box(hx-2,11,hx,13,'skin_dark')
        line([(hx-2,8),(hx+2,9)],'hair',2)
    else:
        poly([(hx-4,10),(hx+4,10),(hx+4,15),(hx+2,18),(hx-2,18),(hx-4,15)],'skin')
        box(hx-2,10,hx+2,11,'skin_lit');box(hx-3,12,hx-3,12,'ink');box(hx+3,12,hx+3,12,'ink')
        line([(hx,16),(hx+2,16)],'skin_dark');line([(hx-4,8),(hx+3,9)],'hair',2)
    if hero:
        box(hx-2,2,hx+2,6,'hair');line([(hx-3,7),(hx+3,7)],'jade_lit')
        if facing == 'north':line([(hx+3,13),(hx+4,22)],'hair',3)
    else:
        box(hx-4,4,hx+4,7,'roof');box(hx-6,8,hx+6,9,'roof_dark')
        line([(hx-3,5),(hx+2,5)],'roof_edge')
        if facing != 'north':box(hx,6,hx+1,7,'cream')
    bounds = im.getbbox()
    assert bounds and bounds[0] > 0 and bounds[1] > 0 and bounds[2] < 48 and bounds[3] < 48
    return im, {'body_bob_px':bob,'stride_px':stride,'arm_swing_px':swing,
                'fixed_pivot':[24,44],'fixed_shadow_rect':[13,41,34,45],
                'unreflected_boot_bounds':boots,'body_bounds':list(bounds),
                'reflection_axis_x':24 if facing=='west' else None}

def text(im,x,y,value,c='cream'):
    mask = Image.new('1',im.size)
    ImageDraw.Draw(mask).text((x,y),value,font=ImageFont.truetype(str(FONT),12),fill=1)
    im.paste(P[c],(0,0,im.width,im.height),mask)

def apng(frames,durations):
    result = io.BytesIO()
    frames[0].save(result,format='PNG',save_all=True,append_images=frames[1:],
                   duration=durations,loop=0,disposal=0,blend=0,compress_level=9)
    return result.getvalue()

def main():
    raw = MANIFEST.read_bytes()
    assert digest(raw) == 'f2975d3596565fac4d5f47b88818413d1885dcfd3c22a3157f953bc796c12cf5'
    runtime = json.loads(raw)
    bindings, images, clips, landmarks = [],{},[],{}
    for actor in runtime['actors']:
        who = actor['character_id'].split('.')[-1]
        if who not in ('chen_yu','a_he'): continue
        assert actor['frame_size'] == [48,48] and actor['pivot'] == [24,44]
        for clip in actor['clips']:
            if clip['id'] not in ('idle','walk'):continue
            action = clip['id']; assert clip['fps'] == (4 if action=='idle' else 8) and clip['loop'] is True
            for facing in clip['facings']:
                direction = facing['facing']; frames = facing['frames']
                assert len(frames) == (1 if who=='a_he' and action=='idle' else 4)
                strip = Image.new('RGBA',(48*len(frames),48)); cycle=[]
                for ordinal,column in enumerate(frames):
                    im, marks = character(who,action,direction,ordinal)
                    key = f'{who}/{action}_{direction}_{ordinal:02}'
                    images[(who,action,direction,ordinal)]=im
                    emit(f'frames/{key}.png',png(im));emit(f'source/{key}.svg',svg(im,key))
                    strip.alpha_composite(im,(ordinal*48,0));cycle.append(im)
                    bindings.append({'actor_id':actor['character_id'],'clip':action,'direction':direction,
                                     'ordinal':ordinal,'source_png':f'frames/{key}.png','source_svg':f'source/{key}.svg',
                                     'original_atlas_frame':column,'original_atlas_rect':[column*48,clip['row']*48,48,48],
                                     'frame_size':[48,48],'pivot':[24,44],'fps':clip['fps'],'loop':True,
                                     'png_sha256':digest(png(im)),'rgba_sha256':digest(im.tobytes())})
                    landmarks[key]=marks
                name=f'{who}_{action}_{direction}'
                emit(f'sheets/{name}.png',png(strip));emit(f'sheets/{name}.svg',svg(strip,name))
                # An intentional 1-frame idle stays static: do not invent animation frames.
                emit(f'cycles/{name}.png',apng(cycle,[1000/clip['fps']]*len(cycle)) if len(cycle)>1 else png(cycle[0]))
                clips.append({'name':name,'source_count':len(frames),'duration_ms':1000/clip['fps'],
                              'cycle_ms':len(frames)*1000/clip['fps'],'static':len(frames)==1})
    assert len(bindings)==52
    # All source frames side by side at 1x: no labels inside sprite cells.
    sheet=Image.new('RGBA',(544,568),P['ink'])
    text(sheet,12,6,'陈羽 / 阿禾 · 四向原生动作源 · 非实机')
    for ai,who in enumerate(('chen_yu','a_he')):
        for ci,action in enumerate(('idle','walk')):
            for di,direction in enumerate(DIRECTIONS):
                row=ci*4+di;y=34+row*66;x=12+ai*272
                text(sheet,x,y,f'{"站立" if action=="idle" else "行走"} {("南","西","东","北")[di]}')
                count=1 if who=='a_he' and action=='idle' else 4
                for i in range(count):sheet.alpha_composite(images[(who,action,direction,i)],(x+56+i*48,y+14))
    emit('preview/ALL_FRAMES_NATIVE_1x.png',png(sheet))
    timeline=[];unlabelled=[]
    for tick in range(8):
        frame=Image.new('RGBA',(544,194),P['ink'])
        bare=Image.new('RGBA',(512,128),P['ink'])
        text(frame,12,8,'清河人物动作源 · 原生1倍 · 非实机')
        text(frame,12,26,'站立4fps / 行走8fps · 阿禾站立保留单帧')
        for ai,who in enumerate(('chen_yu','a_he')):
            for di,direction in enumerate(DIRECTIONS):
                x=16+(ai*4+di)*64
                text(frame,x,46,('南','西','东','北')[di])
                for ci,action in enumerate(('idle','walk')):
                    ordinal=0 if who=='a_he' and action=='idle' else tick//2 if action=='idle' else tick%4
                    actor=images[(who,action,direction,ordinal)]
                    frame.alpha_composite(actor,(x,66+ci*64))
                    bare.alpha_composite(actor,((ai*4+di)*64,ci*64))
        text(frame,12,178,f'源帧 {tick+1}/8  | 125ms  | 固定脚底锚点')
        timeline.append(frame);unlabelled.append(bare)
        emit(f'preview/timeline_{tick:02}_NATIVE_1x.png',png(frame))
        emit(f'preview/unlabelled_{tick:02}_NATIVE_1x.png',png(bare))
    emit('preview/DIRECTIONAL_CYCLES_NATIVE_1x.png',apng(timeline,[125]*8))
    emit('preview/UNLABELLED_CYCLES_NATIVE_1x.png',apng(unlabelled,[125]*8))
    # Three actual palette backgrounds reveal outlines that the dark diagnostic can hide.
    backgrounds=Image.new('RGBA',(544,236),P['ink'])
    for row,color in enumerate(('wood','paper','roof_lit')):
        ImageDraw.Draw(backgrounds).rectangle((0,row*76+8,543,row*76+77),fill=P[color])
        for ai,who in enumerate(('chen_yu','a_he')):
            for di,direction in enumerate(DIRECTIONS):
                backgrounds.alpha_composite(images[(who,'idle',direction,0)],(16+(ai*4+di)*64,row*76+20))
    emit('preview/THREE_BACKGROUNDS_NATIVE_1x.png',png(backgrounds))
    data={'classification':'ORIGINAL_SOURCE_ONLY_NOT_RUNTIME','source_head':'317a810f15dffd1a1e9f713fc30f674a9d537bc5',
          'source_tree':'2e54844b6430fabdb45b703608609cf8da9c5691',
          'runtime_manifest_path':str(MANIFEST),'runtime_manifest_sha256':digest(raw),
          'total_bindings':52,'bindings':bindings,'clips':clips,
          'preview':{'frames':8,'frame_duration_ms':125,'cycle_ms':1000,'native_size':[544,194]},
          'runtime_admission':'NOT_ADMITTED','gameplay_capture':'NOT_RUN','human_acceptance':'NOT_RUN'}
    emit('BINDINGS.json',json.dumps(data,ensure_ascii=False,indent=2)+'\n')
    emit('LANDMARKS.json',json.dumps(landmarks,ensure_ascii=False,indent=2)+'\n')
    emit('PALETTE.json',json.dumps(P,ensure_ascii=False,indent=2)+'\n')
    emit('OUTPUT_INVENTORY.json',json.dumps(list(OUT.values()),ensure_ascii=False,indent=2)+'\n')
    print(json.dumps({'status':'BYTE_REPLAY_PASS' if CHECK else 'BUILT','outputs':len(OUT),'bindings':len(bindings)},ensure_ascii=False))

if __name__=='__main__':main()
