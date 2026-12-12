"""Original source export only. Body and FX columns are not an encounter layout."""
from pathlib import Path
from fractions import Fraction
from PIL import Image
import json,hashlib,sys
import directional_base as base
from apng_codec import exact_apng

R=Path(__file__).resolve().parent
CHECK='--check' in sys.argv;OUT={}
NAMES={'fist_sweeping_arc':'横扫千军','palm_cold_wave':'寒潭掌','hidden_knife_flight':'柳叶飞刀','blade_wind_cleave':'破风刀','blade_pudao_chop':'朴刀砍','fist_thunder_pulse':'雷音拳','blade_thunder_strike':'奔雷刀'}
def sha(raw):return hashlib.sha256(raw).hexdigest()
def emit(path,raw):
    if isinstance(raw,str):raw=raw.encode('utf-8')
    p=R/path
    if CHECK:assert p.read_bytes()==raw,path
    else:p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(raw)
    OUT[path]={'path':path,'bytes':len(raw),'sha256':sha(raw)}
def main():
    activation=R.parent/'qinghe-a59-coordinator-20260906/a59_contract_consumed.json'
    assert activation.is_file(),'Independent exact contract must be consumed first'
    receipt=json.loads(activation.read_text(encoding='utf-8-sig'));assert sha(Path(receipt['manifest']).read_bytes())==receipt['manifest_sha256']
    from draw_skills import character,fx,P
    raw=base.MANIFEST.read_bytes();assert sha(raw)=='f2975d3596565fac4d5f47b88818413d1885dcfd3c22a3157f953bc796c12cf5'
    m=json.loads(raw);actor=next(a for a in m['actors'] if a['character_id']=='npc.qinghe.chen_yu')
    assert actor['frame_size']==[48,48] and actor['pivot']==[24,44]
    clips={c['id']:c for c in actor['clips']};bodies={};effects={};bindings=[];fxbindings=[];groups=[];fxgroups=[];landmarks={}
    cues=m['cue_bindings'];assert len(cues)==7 and {c['animation_cue'] for c in cues}==set(NAMES)
    for cue in cues:
        kind=cue['animation_cue'];c=clips[cue['body_clip_id']]
        assert cue['actor_character_id']==actor['character_id'] and c['fps']==12 and c['loop'] is False
        for facing in c['facings']:
            direction=facing['facing'];assert len(facing['frames'])==4
            strip=Image.new('RGBA',(192,48));cycle=[]
            for i,col in enumerate(facing['frames']):
                im,marks=character(kind,direction,i);bodies[kind,direction,i]=im;cycle.append(im);strip.alpha_composite(im,(i*48,0))
                key=f'chen_yu/{c["id"]}_{direction}_{i:02}';pn=f'frames/body/{key}.png';sv=f'source/body/{key}.svg';payload=base.png(im)
                emit(pn,payload);emit(sv,base.svg(im,key));landmarks[key]=marks
                bindings.append({'actor_id':actor['character_id'],'skill_id':cue['skill_id'],'animation_cue':kind,'clip':c['id'],'direction':direction,'ordinal':i,'original_atlas_frame':col,'original_atlas_rect':[col*48,c['row']*48,48,48],'frame_size':[48,48],'pivot':[24,44],'fps':12,'loop':False,'source_png':pn,'source_svg':sv,'png_sha256':sha(payload),'rgba_sha256':sha(im.tobytes())})
            name=f'chen_yu_{c["id"]}_{direction}';emit(f'sheets/body/{name}.png',base.png(strip));emit(f'sheets/body/{name}.svg',base.svg(strip,name));emit(f'cycles/body/{name}.png',exact_apng(cycle,[Fraction(1,12)]*4,1))
            groups.append({'name':name,'clip':c['id'],'animation_cue':kind,'direction':direction,'frames':4,'delay_num':1,'delay_den':12,'plays':1,'loop':False})
        assert cue['fx_frames']==[0,1,2,3] and cue['fx_fps']==12 and cue['fx_loop'] is False
        strip=Image.new('RGBA',(256,64));cycle=[]
        for i,col in enumerate(cue['fx_frames']):
            im,marks=fx(kind,i);effects[kind,i]=im;cycle.append(im);strip.alpha_composite(im,(i*64,0))
            key=f'{cue["fx_clip_id"]}_{i:02}';pn=f'frames/fx/{key}.png';sv=f'source/fx/{key}.svg';payload=base.png(im)
            emit(pn,payload);emit(sv,base.svg(im,key));landmarks[key]=marks
            fxbindings.append({'skill_id':cue['skill_id'],'animation_cue':kind,'fx_file_id':cue['fx_file_id'],'clip':cue['fx_clip_id'],'ordinal':i,'original_atlas_frame':col,'original_atlas_rect':[col*64,cue['fx_row']*64,64,64],'frame_size':[64,64],'pivot':[32,32],'fps':12,'loop':False,'facing_policy':'SCREEN_ORIENTED_NO_FACING_TRANSFORM','source_png':pn,'source_svg':sv,'png_sha256':sha(payload),'rgba_sha256':sha(im.tobytes())})
        name=cue['fx_clip_id'];emit(f'sheets/fx/{name}.png',base.png(strip));emit(f'sheets/fx/{name}.svg',base.svg(strip,name));emit(f'cycles/fx/{name}.png',exact_apng(cycle,[Fraction(1,12)]*4,1));fxgroups.append({'name':name,'animation_cue':kind,'frames':4,'delay_num':1,'delay_den':12,'plays':1,'loop':False})
        table=Image.new('RGBA',(304,326),P['roof_lit']);base.text(table,12,8,f'{NAMES[kind]} · 身体源 · 非实机')
        for di,direction in enumerate(base.DIRECTIONS):
            y=42+di*66;base.text(table,12,y,('南','西','东','北')[di])
            for i in range(4):table.alpha_composite(bodies[kind,direction,i],(64+i*48,y+10))
        emit(f'preview/{kind}_BODY_NATIVE_1x.png',base.png(table))
    assert len(bindings)==112 and len(fxbindings)==28 and len(groups)==28 and len(fxgroups)==7
    timeline=[];bare=[]
    for phase in range(4):
        im=Image.new('RGBA',(448,640),P['roof_lit']);un=Image.new('RGBA',(336,560),P['roof_lit'])
        base.text(im,12,8,'陈羽七技 · 原创身体与特效源 · 非实机')
        base.text(im,12,27,'四向身体与屏幕特效分列；不是战斗排布')
        for di,word in enumerate(('南','西','东','北')):base.text(im,88+di*60,48,word)
        base.text(im,352,48,'特效')
        for ci,cue in enumerate(cues):
            kind=cue['animation_cue'];y=76+ci*76;base.text(im,8,y+22,NAMES[kind])
            for di,direction in enumerate(base.DIRECTIONS):im.alpha_composite(bodies[kind,direction,phase],(88+di*60,y+8));un.alpha_composite(bodies[kind,direction,phase],(di*60,ci*80+8))
            im.alpha_composite(effects[kind,phase],(344,y));un.alpha_composite(effects[kind,phase],(256,ci*80))
        base.text(im,12,618,f'源帧 {phase+1}/4 · 每帧1/12秒 · 单次')
        emit(f'preview/timeline_{phase:02}_NATIVE_1x.png',base.png(im));emit(f'preview/unlabelled_{phase:02}_NATIVE_1x.png',base.png(un));timeline.append(im);bare.append(un)
    emit('preview/SKILL_BODY_FX_SOURCE_NATIVE_1x.png',exact_apng(timeline,[Fraction(1,12)]*4,1));emit('preview/UNLABELLED_SOURCE_NATIVE_1x.png',exact_apng(bare,[Fraction(1,12)]*4,1))
    table=Image.new('RGBA',(384,602),P['roof_lit']);base.text(table,12,8,'七技特效 · 屏幕方向固定 · 非实机')
    for ci,cue in enumerate(cues):
        y=38+ci*80;kind=cue['animation_cue'];base.text(table,8,y+23,NAMES[kind])
        for i in range(4):table.alpha_composite(effects[kind,i],(104+i*64,y))
    emit('preview/FX_ALL_FRAMES_NATIVE_1x.png',base.png(table))
    for background in ('wood','paper','ink'):
        im=Image.new('RGBA',(512,110),P[background]);base.text(im,8,8,'七技特效峰值 · 源图背景检查','ink' if background=='paper' else 'cream')
        for ci,cue in enumerate(cues):im.alpha_composite(effects[cue['animation_cue'],2],(8+ci*72,32))
        emit(f'preview/FX_ON_{background.upper()}_NATIVE_1x.png',base.png(im))
    data={'classification':'ORIGINAL_CHEN_SKILL_BODY_AND_FX_SOURCE_NOT_ADMITTED','source_head':'317a810f15dffd1a1e9f713fc30f674a9d537bc5','source_tree':'2e54844b6430fabdb45b703608609cf8da9c5691','runtime_manifest_sha256':sha(raw),'body_count':112,'fx_count':28,'bindings':bindings,'fx_bindings':fxbindings,'groups':groups,'fx_groups':fxgroups,'cue_bindings':cues,'preview':{'frames':4,'delay_num':1,'delay_den':12,'plays':1,'duration':[1,3]},'fx_layout':'Created target-marker centre; no facing rotation/mirror/tracking/world path','normal_clock':'Synchronized body/FX120ms Tween; initial/snapshot seq modulo4; facing retained from prior valid updates','source_timing_is_runtime_timing':False,'preview_is_encounter_layout':False,'runtime_admission':'NOT_ADMITTED','gameplay':'NOT_RUN','human_acceptance':'NOT_RUN'}
    emit('BINDINGS.json',json.dumps(data,ensure_ascii=False,indent=2)+'\n');emit('LANDMARKS.json',json.dumps(landmarks,indent=2)+'\n');emit('PALETTE.json',json.dumps(P,indent=2)+'\n');emit('OUTPUT_INVENTORY.json',json.dumps(list(OUT.values()),indent=2)+'\n')
    print(json.dumps({'status':'BYTE_REPLAY_PASS' if CHECK else 'BUILT','body':112,'fx':28,'groups':35,'outputs':len(OUT)}))
if __name__=='__main__':main()
