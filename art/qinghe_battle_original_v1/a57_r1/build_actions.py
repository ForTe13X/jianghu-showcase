"""Original code-native action artwork, extending A56 integer recipe and palette.
No image file is used as drawing input. Source animation timing is not runtime timing.
"""
from pathlib import Path
from fractions import Fraction
from PIL import Image, ImageDraw
import io,json,hashlib,struct,zlib,sys
import directional_base as base

R=Path(__file__).resolve().parent
P=base.P
DIRS=base.DIRECTIONS
CLIPS=('basic_attack','hit','down')
CHECK='--check' in sys.argv
OUT={}
def sha(b):return hashlib.sha256(b).hexdigest()
def emit(path,raw):
    if isinstance(raw,str):raw=raw.encode('utf-8')
    p=R/path
    if CHECK:assert p.read_bytes()==raw,path
    else:p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(raw)
    OUT[path]={'path':path,'bytes':len(raw),'sha256':sha(raw)}
def chunk(name,data):return struct.pack('>I',len(data))+name+data+struct.pack('>I',zlib.crc32(name+data)&0xffffffff)
def exact_apng(frames,durations,plays=1):
    # APNG has rational time fields:12fps must be1/12sec, never rounded83ms.
    assert len(frames)==len(durations)
    w,h=frames[0].size
    out=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6,0,0,0))+chunk(b'acTL',struct.pack('>II',len(frames),plays))
    seq=0
    for i,(im,delay) in enumerate(zip(frames,durations)):
        assert im.mode=='RGBA' and im.size==(w,h)
        f=Fraction(delay);assert 0<f and f.numerator<=65535 and f.denominator<=65535
        out+=chunk(b'fcTL',struct.pack('>IIIIIHHBB',seq,w,h,0,0,f.numerator,f.denominator,0,0));seq+=1
        rgba=im.tobytes();scan=b''.join(b'\0'+rgba[y*w*4:(y+1)*w*4] for y in range(h));compressed=zlib.compress(scan,9)
        if i==0:out+=chunk(b'IDAT',compressed)
        else:out+=chunk(b'fdAT',struct.pack('>I',seq)+compressed);seq+=1
    return out+chunk(b'IEND',b'')

def actor(who,action,facing,phase):
    assert who in ('chen_yu','a_he') and action in CLIPS and facing in DIRS
    assert type(phase) is int and 0<=phase<4
    hero=who=='chen_yu';side=facing in ('west','east');north=facing=='north'
    im=Image.new('RGBA',(48,48));d=ImageDraw.Draw(im)
    main,lit,dark=('jade','jade_lit','jade_dark') if hero else ('wood_lit','wood_edge','wood_shadow')
    def point(x,y):return (48-x if facing=='west' else x,y)
    def poly(points,c):d.polygon([point(x,y) for x,y in points],fill=P[c])
    def line(points,c,width=1):d.line([point(x,y) for x,y in points],fill=P[c],width=width)
    def box(x0,y0,x1,y1,c):
        a,b=point(x0,y0),point(x1,y1)
        d.rectangle((min(a[0],b[0]),min(a[1],b[1]),max(a[0],b[0]),max(a[1],b[1])),fill=P[c])
    def head(cx,top,back=False,profile=False):
        # Native A56 head planes, translated by articulated torso landmarks, never a raster crop.
        box(cx-5,top+4,cx+5,top+15,'ink');box(cx-4,top+3,cx+3,top+12,'hair')
        if back:
            box(cx-4,top+6,cx+4,top+15,'hair');box(cx-1,top+15,cx+2,top+17,'skin_dark')
            line([(cx-4,top+7),(cx-4,top+12)],'roof_dark')
        elif profile:
            poly([(cx,top+7),(cx+5,top+8),(cx+5,top+10),(cx+7,top+11),(cx+5,top+12),(cx+4,top+15),(cx,top+15)],'skin')
            box(cx+2,top+8,cx+4,top+9,'skin_lit');box(cx+4,top+10,cx+4,top+10,'ink')
            line([(cx+3,top+14),(cx+5,top+14)],'skin_dark');box(cx-2,top+9,cx,top+11,'skin_dark')
            line([(cx-2,top+6),(cx+2,top+7)],'hair',2)
        else:
            poly([(cx-4,top+8),(cx+4,top+8),(cx+4,top+13),(cx+2,top+16),(cx-2,top+16),(cx-4,top+13)],'skin')
            box(cx-2,top+8,cx+2,top+9,'skin_lit');box(cx-3,top+10,cx-3,top+10,'ink');box(cx+3,top+10,cx+3,top+10,'ink')
            line([(cx,top+14),(cx+2,top+14)],'skin_dark');line([(cx-4,top+6),(cx+3,top+7)],'hair',2)
        if hero:
            box(cx-2,top,cx+2,top+4,'hair');line([(cx-3,top+5),(cx+3,top+5)],'jade_lit')
            if back:line([(cx+3,top+11),(cx+4,top+20)],'hair',3)
        else:
            box(cx-4,top+2,cx+4,top+5,'roof');box(cx-6,top+6,cx+6,top+7,'roof_dark')
            line([(cx-3,top+3),(cx+2,top+3)],'roof_edge')
            if not back:box(cx,top+4,cx+1,top+5,'cream')
    if action=='down':
        # The real consumer may choose ANY ordinal. Every frame is already grounded.
        settle=(0,1,1,2)[phase];curl=(0,1,-1,0)[phase]
        d.ellipse((7,37,40,45),fill=P['wood_dark'])
        if side:
            poly([(8,37),(12,30+settle),(23,29+settle),(31,34),(32,41),(23,44),(12,42)],'ink')
            poly([(10,37),(14,32+settle),(22,31+settle),(28,35),(28,41),(22,42),(13,40)],main)
            poly([(13,34+settle),(18,35),(16,41),(11,39)],dark)
            line([(19,32+settle),(25,36)],lit,2)
            box(6,39,12,42,'hair');box(13,41,20,44,'hair')
            if hero:
                line([(11,31+settle),(8,39)],'indigo',2);line([(11,30+settle),(14,31+settle)],'wood_edge')
                poly([(24,33),(26,35),(22,38),(20,36)],'cream')
            else:
                poly([(18,34),(25,35),(23,40),(17,39)],'cream')
            # Head lies side-on with cap/bun still part of body silhouette.
            box(28,32+settle,39,40+settle,'hair');box(32,36+settle,39,41+settle,'skin')
            if hero:box(27,31+settle,31,35+settle,'hair');line([(29,35+settle),(37,34+settle)],'jade_lit')
            else:box(28,31+settle,37,34+settle,'roof');line([(28,35+settle),(39,35+settle)],'roof_dark',2)
            line([(37,38+settle),(38,38+settle)],'skin_dark')
            poly([(26,36),(29,39),(26+curl,42),(22,41)],dark);box(26+curl,40,30+curl,42,'skin')
            if not hero:
                box(31,42,40,44,'wood_dark');line([(31,42),(40,42)],'wood_edge')
                box(35,40,38,42,'cream')
        else:
            # Front/back collapsed torso: broad pooled cloth and folded boots below it.
            poly([(14,33),(22,29+settle),(31,32),(35,38),(32,43),(14,43),(10,39)],'ink')
            poly([(15,34),(22,31+settle),(30,34),(32,39),(29,42),(15,41),(12,38)],main)
            poly([(15,35),(20,36),(18,41),(13,39)],dark)
            box(13,40,19,44,'hair');box(28,40,34,43,'hair')
            if not north:
                poly([(21,32),(28,34),(28,38),(21,38)],'cream' if not hero else 'jade_lit')
            else:
                line([(16,35),(29,35)],lit)
                if not hero:line([(16,38),(29,38)],'cream')
            # A compressed resting head plane avoids an upright seated/meditating silhouette.
            hx=24+curl;hy=29+settle
            box(hx-6,hy,hx+5,hy+10,'hair')
            if not north:
                box(hx-3,hy+5,hx+4,hy+11,'skin')
                line([(hx-2,hy+6),(hx+2,hy+6)],'skin_lit')
                line([(hx-2,hy+8),(hx,hy+8)],'skin_dark')
                line([(hx+2,hy+8),(hx+3,hy+8)],'skin_dark')
            else:line([(hx-4,hy+2),(hx-4,hy+7)],'roof_dark')
            if hero:
                box(hx-2,hy-2,hx+2,hy+1,'hair');line([(hx-4,hy+3),(hx+4,hy+3)],'jade_lit')
            else:
                box(hx-5,hy-1,hx+4,hy+2,'roof');line([(hx-6,hy+3),(hx+5,hy+3)],'roof_dark',2)
                line([(hx-3,hy),(hx+2,hy)],'roof_edge')
            poly([(14,35),(17,37),(14,40),(10,39)],dark);box(9,38,13,40,'skin')
            poly([(31,35),(34,36),(36,40),(32,41)],main);box(34,39,38,41,'skin')
            if hero:
                line([(31,35),(38,42)],'indigo',2);line([(29,34),(33,34)],'wood_edge')
            elif not north:
                box(29,42,40,44,'wood_dark');line([(29,42),(40,42)],'wood_edge');box(34,40,38,42,'cream')
            else:
                box(35,39,40,41,'wood_dark');line([(36,39),(40,39)],'wood_edge')
        marks={'category':'grounded_down','all_ordinals_grounded':True,'head_max_y':44,'settle_px':settle,'curl_px':curl}
    else:
        attacking=action=='basic_attack'
        extension=(1,5,8,2)[phase] if attacking else (2,3,2,1)[phase]
        recoil=0 if attacking else (2,3,2,1)[phase]
        thrust=(0,1,2,0)[phase] if attacking else -recoil
        ox=thrust if side else (-3,-2,-3,-2)[phase] if not attacking else ((0,-1,-2,0)[phase] if facing=='south' else 0)
        oy=(0,1,0,0)[phase] if attacking else (1,2,1,1)[phase]
        d.ellipse((12,40,35,45),fill=P['wood_dark'])
        # A planted rear foot and a bracing lead foot, no world translation.
        if side:
            box(17,37,22,43,'hair');box(28+int(attacking and phase==2),37,34,43,'hair')
            poly([(19,30),(24,31),(21,40),(18,40)],dark)
            poly([(26,31),(29,31),(32,39),(28,40)],main)
        else:
            box(15,38,21,43,'hair');box(27,38,33,43,'hair')
            poly([(18,31),(22,32),(20,40),(16,40)],dark)
            poly([(26,31),(30,32),(31,40),(27,40)],main)
        def p(points,c):poly([(x+ox,y+oy) for x,y in points],c)
        def l(points,c,w=1):line([(x+ox,y+oy) for x,y in points],c,w)
        # Far arm is a guard at chest/face level; every hit frame is visibly defensive.
        if side:
            p([(20,19),(17,21),(15,25),(18,28),(21,24)],dark)
            box(16+ox,23+oy,19+ox,26+oy,'skin_dark')
        if hero and facing in ('east','north'):
            l([(16,21),(12,36)],'ink',3);l([(16,23),(13,35)],'indigo',2);l([(15,20),(18,21)],'wood_edge',2)
        if side:
            p([(20,17),(28,18),(31,24),(28,30),(32,36),(27,39),(18,37),(19,29),(17,23)],'ink')
            p([(21,19),(27,19),(29,24),(26,30),(29,36),(26,37),(20,35),(21,28),(19,23)],main)
            p([(20,26),(24,29),(23,36),(19,35)],dark);l([(27,29),(29,35)],lit)
            p([(24,19),(28,20),(25,24),(22,22)],'cream' if hero else 'wood_edge')
            if not hero:p([(27,22),(30,24),(28,34),(24,35),(25,27)],'cream')
        else:
            p([(17,18),(29,18),(33,23),(31,29),(34,36),(27,39),(23,36),(18,39),(14,36),(16,29),(13,24)],'ink')
            p([(18,19),(28,19),(31,24),(28,29),(31,35),(27,37),(23,34),(18,37),(17,34),(19,29),(16,24)],main)
            p([(17,25),(21,29),(19,35),(17,34)],dark);l([(29,27),(28,33)],lit)
            if north:
                l([(18,20),(28,20)],lit);l([(22,22),(22,33)],dark)
                if not hero:l([(18,27),(29,27)],'cream');l([(23,27),(23,32)],'apron_shade')
            elif hero:
                p([(18,19),(21,19),(27,24),(24,26)],'cream');p([(28,19),(30,20),(24,27),(22,24)],'jade_lit')
            else:p([(19,22),(27,22),(29,35),(18,35)],'cream');l([(19,34),(27,34)],'apron_shade')
        if hero:
            box(19+ox,28+oy,28+ox,30+oy,'wood_dark');box(23+ox,28+oy,25+ox,29+oy,'wood_edge')
        # Head leans with torso. Cardinal attack hands are drawn outside its silhouette.
        hx=(25 if side else 23)+ox-(1 if not side and not attacking else 0);top=2+oy
        head(hx,top,back=north,profile=side)
        if side:
            if attacking:
                p([(27,21),(30,20),(31+extension,23),(30+extension,26),(27,26)],'ink')
                p([(28,22),(30,22),(30+extension,23),(29+extension,25),(28,24)],main)
                box(30+extension+ox,22+oy,33+extension+ox,25+oy,'skin')
                if hero:line([(31+extension+ox,22+oy),(33+extension+ox,22+oy)],'skin_lit')
                else:box(32+extension+ox,20+oy,33+extension+ox,25+oy,'skin_lit')
            else:
                p([(27,23),(30,24),(33,19),(31,15),(28,17),(29,20)],'ink')
                p([(28,23),(30,22),(31,19),(30,17),(29,18)],main)
                box(28+ox,14+oy,32+ox,17+oy,'skin')
                p([(20,22),(17,24),(15,19),(17,16),(19,18)],dark)
                box(16+ox,15+oy,19+ox,18+oy,'skin_dark')
        elif attacking:
            if north:
                tx=(31,34,35,32)[phase];ty=(18,11,6,16)[phase]
                # Reaching toward screen north at the shoulder's side avoids hiding the hand behind hair.
                p([(28,22),(32,22),(tx+2,ty+4),(tx-1,ty+2),(28,18)],'ink')
                p([(29,21),(31,20),(tx+1,ty+4),(tx,ty+3),(29,19)],main)
                l([(31,20),(tx+1,ty+4)],lit)
                if hero:
                    box(tx-1+ox,ty+oy,tx+3+ox,ty+4+oy,'skin')
                    line([(tx+ox,ty+oy),(tx+2+ox,ty+oy)],'skin_lit')
                    line([(tx+2+ox,ty+3+oy),(tx+3+ox,ty+3+oy)],'skin_dark')
                else:
                    box(tx+ox,ty+oy,tx+3+ox,ty+5+oy,'skin')
                    box(tx+ox,ty-2+oy,tx+ox,ty+1+oy,'skin_lit')
                    box(tx+2+ox,ty-3+oy,tx+2+ox,ty+1+oy,'skin_lit')
                    box(tx+4+ox,ty-1+oy,tx+4+ox,ty+3+oy,'skin')
                p([(15,21),(19,23),(20,26),(15,28),(12,25)],dark)
                box(16+ox,22+oy,20+ox,25+oy,'skin')
            else:
                tx=(15,11,8,14)[phase];ty=(27,29,30,28)[phase]
                # Foreshortened forward strike remains visible at the torso's left edge.
                p([(16,20),(20,22),(tx+4,ty),(tx+1,ty+2),(13,24)],'ink')
                p([(16,22),(18,23),(tx+3,ty),(tx+2,ty+1),(15,24)],main)
                l([(16,23),(tx+2,ty)],lit)
                if hero:
                    fw=6 if phase in (1,2) else 4
                    box(tx+ox,ty+oy,tx+fw+ox,ty+5+oy,'skin')
                    line([(tx+ox,ty+4+oy),(tx+fw-1+ox,ty+4+oy)],'skin_lit')
                    line([(tx+fw-1+ox,ty+1+oy),(tx+fw+ox,ty+1+oy)],'skin_dark')
                else:
                    box(tx+ox,ty+oy,tx+3+ox,ty+4+oy,'skin')
                    box(tx+ox,ty+3+oy,tx+ox,ty+6+oy,'skin_lit')
                    box(tx+2+ox,ty+3+oy,tx+2+ox,ty+7+oy,'skin_lit')
                    box(tx+4+ox,ty+1+oy,tx+4+ox,ty+5+oy,'skin')
                p([(30,21),(33,24),(29,28),(25,25),(26,22)],main)
                box(24+ox,22+oy,28+ox,25+oy,'skin')
        else:
            # Crossed raised guards plus an off-centre shoulder produce a hit silhouette in every ordinal.
            p([(13,24),(17,26),(22,19),(20,16),(17,18)],dark)
            box(19+ox,15+oy,23+ox,18+oy,'skin_dark')
            p([(32,24),(29,26),(24,20),(26,17),(29,19)],'ink')
            p([(30,23),(28,23),(25,20),(27,19)],main)
            box(24+ox,16+oy,28+ox,19+oy,'skin')
        # Familiar carried items remain attached; neither is used as a weapon or separate game object.
        if hero and facing in ('south','west'):
            if facing=='south':l([(32,22),(35,36)],'indigo',2);l([(30,21),(34,20)],'wood_edge',2)
            else:l([(21,23),(17,36)],'indigo',2);l([(19,21),(23,22)],'wood_edge',2)
        elif not hero:
            # Tray tucked upright under the non-striking arm; changing carry pose is cosmetic only.
            if side:
                p([(17,24),(20,25),(19,34),(16,32)],'wood_dark');l([(17,25),(17,31)],'wood_edge')
                box(17+ox,26+oy,19+ox,28+oy,'cream')
            elif facing=='south' and attacking:
                p([(31,26),(34,25),(35,33),(32,34)],'wood_dark');l([(32,27),(33,32)],'wood_edge')
                box(32+ox,28+oy,34+ox,30+oy,'cream')
            else:
                p([(12,26),(15,25),(16,33),(13,34)],'wood_dark');l([(13,27),(14,32)],'wood_edge')
                if not north:box(13+ox,28+oy,15+ox,30+oy,'cream')
        marks={'category':'unarmed_punch' if attacking and hero else 'unarmed_palm_jab' if attacking else 'guarded_hit',
               'extension_px':extension,'torso_shift':[ox,oy],'every_hit_frame_guarded':not attacking,
               'external_weapon_or_fx':False}
    bounds=im.getbbox();assert bounds and 0<bounds[0]<bounds[2]<48 and 0<bounds[1]<bounds[3]<48,(who,action,facing,phase,bounds)
    marks.update({'pivot':[24,44],'bbox':list(bounds),'direction':facing,'phase':phase})
    return im,marks

def main():
    source=base.MANIFEST.read_bytes();assert sha(source)=='f2975d3596565fac4d5f47b88818413d1885dcfd3c22a3157f953bc796c12cf5'
    manifest=json.loads(source);bindings=[];groups=[];imgs={};marks={}
    for person in manifest['actors']:
        who=person['character_id'].split('.')[-1]
        if who not in ('chen_yu','a_he'):continue
        for c in person['clips']:
            if c['id'] not in CLIPS:continue
            assert c['loop'] is False
            action=c['id'];fps=c['fps'];assert fps=={'basic_attack':12,'hit':10,'down':1}[action]
            for f in c['facings']:
                direction=f['facing'];assert len(f['frames'])==4
                strip=Image.new('RGBA',(192,48));cycle=[]
                for i,column in enumerate(f['frames']):
                    im,landmarks=actor(who,action,direction,i);key=f'{who}/{action}_{direction}_{i:02}'
                    imgs[(who,action,direction,i)]=im;marks[key]=landmarks
                    emit(f'frames/{key}.png',base.png(im));emit(f'source/{key}.svg',base.svg(im,key))
                    strip.alpha_composite(im,(i*48,0));cycle.append(im)
                    bindings.append({'actor_id':person['character_id'],'clip':action,'direction':direction,'ordinal':i,
                        'original_atlas_frame':column,'original_atlas_rect':[column*48,c['row']*48,48,48],
                        'frame_size':person['frame_size'],'pivot':person['pivot'],'fps':fps,'loop':False,
                        'source_png':f'frames/{key}.png','source_svg':f'source/{key}.svg',
                        'png_sha256':sha(base.png(im)),'rgba_sha256':sha(im.tobytes())})
                name=f'{who}_{action}_{direction}'
                emit(f'sheets/{name}.png',base.png(strip));emit(f'sheets/{name}.svg',base.svg(strip,name))
                emit(f'cycles/{name}.png',exact_apng(cycle,[Fraction(1,fps)]*4,plays=1))
                groups.append({'name':name,'frames':4,'delay_num':1,'delay_den':fps,'plays':1,'loop':False,'source_timing_only':True})
    assert len(bindings)==96
    for action in CLIPS:
        table=Image.new('RGBA',(544,318),P['roof_lit'])
        base.text(table,12,6,{'basic_attack':'普通攻击 · 徒手动作源 · 非实机','hit':'受击 · 每帧均为受击姿态 · 非实机','down':'倒地 · 每帧均已倒地 · 非实机'}[action])
        for ai,who in enumerate(('chen_yu','a_he')):
            for di,direction in enumerate(DIRS):
                x=12+ai*272;y=34+di*68
                base.text(table,x,y,('南','西','东','北')[di])
                for i in range(4):table.alpha_composite(imgs[(who,action,direction,i)],(x+44+i*48,y+14))
        emit(f'preview/{action}_ALL_FRAMES_NATIVE_1x.png',base.png(table))
    # Sequence preview adopts source manifest cadence only. Not normal BEAT_INTERVAL playback.
    points=sorted({0,240}|{i*5 for i in range(5)}|{i*6 for i in range(5)}|{i*60 for i in range(5)})
    overview=[];timings=[]
    for index,t in enumerate(points[:-1]):
        im=Image.new('RGBA',(544,280),P['roof_lit'])
        base.text(im,12,8,'清河基础动作源 · 非实机 · 非正常回放时钟')
        base.text(im,12,26,'上：攻击12fps   中：受击10fps   下：倒地1fps')
        for ai,who in enumerate(('chen_yu','a_he')):
            for di,direction in enumerate(DIRS):
                x=16+(ai*4+di)*64;base.text(im,x,47,('南','西','东','北')[di])
                for ci,action in enumerate(CLIPS):
                    fps={'basic_attack':12,'hit':10,'down':1}[action];phase=min(3,t*fps//60)
                    im.alpha_composite(imgs[(who,action,direction,phase)],(x,66+ci*64))
        base.text(im,12,260,f'源时间 {t}/60 秒 · 单次播放后保留末帧')
        emit(f'preview/timeline_{index:02}_NATIVE_1x.png',base.png(im))
        overview.append(im);timings.append(Fraction(points[index+1]-t,60))
    emit('preview/BASIC_ACTION_SOURCE_NATIVE_1x.png',exact_apng(overview,timings,plays=1))
    # Side-by-side original identities generated directly from unchanged A56 code.
    identity=Image.new('RGBA',(544,208),P['wood'])
    base.text(identity,12,8,'身份对照：A56站立 / A57受击 / A57倒地')
    for ai,who in enumerate(('chen_yu','a_he')):
        for di,direction in enumerate(DIRS):
            x=16+(ai*4+di)*64
            idle,_=base.character(who,'idle',direction,0)
            for row,image in enumerate((idle,imgs[(who,'hit',direction,1)],imgs[(who,'down',direction,3)])):
                identity.alpha_composite(image,(x,30+row*56))
    emit('preview/IDENTITY_COMPARISON_NATIVE_1x.png',base.png(identity))
    emit('BINDINGS.json',json.dumps({'classification':'ORIGINAL_SOURCE_NOT_ADMITTED','source_head':'317a810f15dffd1a1e9f713fc30f674a9d537bc5',
         'source_tree':'2e54844b6430fabdb45b703608609cf8da9c5691','runtime_manifest_sha256':sha(source),
         'bindings':bindings,'groups':groups,'count':96,'preview_time_base':60,'preview_boundaries_ticks':points,
         'source_timing_is_runtime_timing':False,'all_down_frames_already_grounded':True,'all_hit_frames_guarded':True,
         'normal_behavior':'Attack progress over120ms; hit and down choose next-beat ordinal modulo4, not metadata-fps sequences.',
         'runtime_admission':'NOT_ADMITTED','gameplay':'NOT_RUN','human_acceptance':'NOT_RUN'},ensure_ascii=False,indent=2)+'\n')
    emit('LANDMARKS.json',json.dumps(marks,indent=2)+'\n')
    emit('PALETTE.json',json.dumps(P,indent=2)+'\n')
    emit('OUTPUT_INVENTORY.json',json.dumps(list(OUT.values()),indent=2)+'\n')
    print(json.dumps({'status':'BYTE_REPLAY_PASS' if CHECK else 'BUILT','outputs':len(OUT),'bindings':len(bindings),'preview_frames':len(overview)}))

if __name__=='__main__':main()
