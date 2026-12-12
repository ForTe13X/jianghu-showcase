"""Standalone source export and diagnostic composition; no runtime or bitmap drawing input."""
from pathlib import Path
from fractions import Fraction
from PIL import Image,ImageDraw
import hashlib,json,sys
import directional_base as base
from apng_codec import exact_apng

ROOT=Path(__file__).resolve().parent
CHECK='--check' in sys.argv
OUT={}
CLIPS=('idle','walk','basic_attack','hit','down')
NAMES={'idle':'站立','walk':'行走','basic_attack':'掌击','hit':'受击','down':'倒地'}
FPS={'idle':4,'walk':8,'basic_attack':12,'hit':10,'down':1}
def sha(raw):return hashlib.sha256(raw).hexdigest()
def emit(name,raw):
    if isinstance(raw,str):raw=raw.encode('utf-8')
    p=ROOT/name
    if CHECK:assert p.read_bytes()==raw,name
    else:p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(raw)
    OUT[name]={'path':name,'bytes':len(raw),'sha256':sha(raw)}
def main():
    activation=ROOT.parent/'qinghe-a58-coordinator-20260906/a58_contract_consumed.json'
    assert activation.is_file(),'Independent contract must be consumed first'
    receipt=json.loads(activation.read_text(encoding='utf-8-sig'))
    contract=Path(receipt['manifest']);assert sha(contract.read_bytes())==receipt['manifest_sha256']
    from draw_shen import character,P
    raw=base.MANIFEST.read_bytes();assert sha(raw)=='f2975d3596565fac4d5f47b88818413d1885dcfd3c22a3157f953bc796c12cf5'
    runtime=json.loads(raw);actor=next(a for a in runtime['actors'] if a['character_id']=='npc.qinghe.shen_shuoshu')
    assert actor['frame_size']==[48,48] and actor['pivot']==[24,44]
    images={};bindings=[];groups=[];landmarks={}
    assert [c['id'] for c in actor['clips']]==list(CLIPS)
    for c in actor['clips']:
        action=c['id'];assert c['fps']==FPS[action] and c['loop']==(action in ('idle','walk'))
        assert [f['facing'] for f in c['facings']]==list(base.DIRECTIONS)
        for f in c['facings']:
            direction=f['facing'];count=1 if action=='idle' else 4;assert len(f['frames'])==count
            frames=[];strip=Image.new('RGBA',(48*count,48))
            for i,column in enumerate(f['frames']):
                im,marks=character(action,direction,i);key=f'shen_shuoshu/{action}_{direction}_{i:02}'
                images[action,direction,i]=im;landmarks[key]=marks;frames.append(im);strip.alpha_composite(im,(i*48,0))
                pn=f'frames/{key}.png';sv=f'source/{key}.svg';payload=base.png(im)
                emit(pn,payload);emit(sv,base.svg(im,key))
                bindings.append({'actor_id':actor['character_id'],'clip':action,'direction':direction,'ordinal':i,
                    'original_atlas_frame':column,'original_atlas_rect':[column*48,c['row']*48,48,48],
                    'frame_size':actor['frame_size'],'pivot':actor['pivot'],'fps':c['fps'],'loop':c['loop'],
                    'source_png':pn,'source_svg':sv,'png_sha256':sha(payload),'rgba_sha256':sha(im.tobytes())})
            name=f'shen_shuoshu_{action}_{direction}';emit(f'sheets/{name}.png',base.png(strip));emit(f'sheets/{name}.svg',base.svg(strip,name))
            plays=0 if c['loop'] else 1
            emit(f'cycles/{name}.png',base.png(frames[0]) if count==1 else exact_apng(frames,[Fraction(1,c['fps'])]*count,plays))
            groups.append({'name':name,'actor_id':actor['character_id'],'clip':action,'direction':direction,
                'frames':count,'static':count==1,'delay_num':1,'delay_den':c['fps'],'plays':None if count==1 else plays,'loop':c['loop'],'source_timing_only':True})
    assert len(bindings)==68 and len(groups)==20
    for action in CLIPS:
        table=Image.new('RGBA',(288,318),P['roof_lit']);base.text(table,12,6,f'沈说书 · {NAMES[action]}源 · 非实机')
        for di,direction in enumerate(base.DIRECTIONS):
            y=34+di*68;base.text(table,12,y,('南','西','东','北')[di])
            for i in range(1 if action=='idle' else 4):table.alpha_composite(images[action,direction,i],(60+i*48,y+14))
        emit(f'preview/{action}_ALL_FRAMES_NATIVE_1x.png',base.png(table))
    # Common120Hz diagnostic source clock. Walk repeats; one-shot clips hold their last frame.
    points=sorted(set(range(0,481,15))|set(range(0,41,10))|set(range(0,49,12))|set(range(0,481,120)))
    overview=[];bareviews=[];delays=[]
    for j,t in enumerate(points[:-1]):
        im=Image.new('RGBA',(368,414),P['roof_lit']);bare=Image.new('RGBA',(256,320),P['roof_lit'])
        base.text(im,12,8,'沈说书 · 原创动作源 · 非实机')
        base.text(im,12,27,'行走循环；掌击、受击、倒地单次')
        for di,direction in enumerate(base.DIRECTIONS):
            x=88+di*64;base.text(im,x,49,('南','西','东','北')[di])
            for ci,action in enumerate(CLIPS):
                ordinal=0 if action=='idle' else (t*8//120)%4 if action=='walk' else min(3,t*FPS[action]//120)
                im.alpha_composite(images[action,direction,ordinal],(x,69+ci*64));bare.alpha_composite(images[action,direction,ordinal],(di*64,ci*64))
                if di==0:base.text(im,12,86+ci*64,NAMES[action])
        base.text(im,12,396,f'源时间 {t}/120 秒；非正常回放时钟')
        emit(f'preview/timeline_{j:02}_NATIVE_1x.png',base.png(im));emit(f'preview/unlabelled_{j:02}_NATIVE_1x.png',base.png(bare))
        overview.append(im);bareviews.append(bare);delays.append(Fraction(points[j+1]-t,120))
    emit('preview/SHEN_SOURCE_NATIVE_1x.png',exact_apng(overview,delays,1))
    emit('preview/UNLABELLED_SOURCE_NATIVE_1x.png',exact_apng(bareviews,delays,1))
    identity=Image.new('RGBA',(352,238),P['wood']);base.text(identity,12,8,'三人身份对照 · 原生动作源')
    for row,who in enumerate(('chen_yu','a_he','shen_shuoshu')):
        base.text(identity,8,52+row*64,('陈羽','阿禾','沈说书')[row])
        for di,direction in enumerate(base.DIRECTIONS):
            im=images['idle',direction,0] if who=='shen_shuoshu' else base.character(who,'idle',direction,0)[0]
            identity.alpha_composite(im,(72+di*64,34+row*64))
    emit('preview/IDENTITY_COMPARISON_NATIVE_1x.png',base.png(identity))
    backgrounds=Image.new('RGBA',(544,238),P['roof_lit'])
    for row,color in enumerate(('wood','paper','roof_lit')):
        ImageDraw.Draw(backgrounds).rectangle((0,row*78,543,row*78+77),fill=P[color])
        for ci,action in enumerate(('idle','basic_attack')):
            for di,direction in enumerate(base.DIRECTIONS):backgrounds.alpha_composite(images[action,direction,0 if action=='idle' else 2],(16+(ci*4+di)*64,row*78+16))
    emit('preview/THREE_BACKGROUNDS_NATIVE_1x.png',base.png(backgrounds))
    data={'classification':'ORIGINAL_SHEN_BODY_SOURCE_NOT_ADMITTED','source_head':'317a810f15dffd1a1e9f713fc30f674a9d537bc5',
        'source_tree':'2e54844b6430fabdb45b703608609cf8da9c5691','runtime_manifest_sha256':sha(raw),
        'count':68,'bindings':bindings,'groups':groups,'preview_time_base':120,'preview_boundaries_ticks':points,
        'source_timing_is_runtime_timing':False,'all_down_frames_already_grounded':True,'all_hit_frames_recoiling':True,
        'runtime_admission':'NOT_ADMITTED','gameplay':'NOT_RUN','human_acceptance':'NOT_RUN'}
    emit('BINDINGS.json',json.dumps(data,ensure_ascii=False,indent=2)+'\n')
    emit('LANDMARKS.json',json.dumps(landmarks,indent=2)+'\n');emit('PALETTE.json',json.dumps(P,indent=2)+'\n')
    emit('OUTPUT_INVENTORY.json',json.dumps(list(OUT.values()),indent=2)+'\n')
    print(json.dumps({'status':'BYTE_REPLAY_PASS' if CHECK else 'BUILT','bindings':68,'groups':20,'preview_frames':len(overview),'outputs':len(OUT)}))

if __name__=='__main__':main()
