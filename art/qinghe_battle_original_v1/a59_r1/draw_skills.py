"""Original integer geometry extending the adopted Chen identity; no bitmap inputs.

Every point below is an editable source point. Weapon and hand coordinates share
the same pose; FX are separate screen-oriented source tiles, never world paths.
"""
from PIL import Image, ImageDraw
import math
from directional_base import P as BASE

P=dict(BASE, sweep='#d99662', cold='#78b9c4', silver='#c7cad1',
       wind='#8fc58a', chop='#c56f63', pulse='#e0c65b', thunder='#8faee8')
KINDS=('fist_sweeping_arc','palm_cold_wave','hidden_knife_flight',
       'blade_wind_cleave','blade_pudao_chop','fist_thunder_pulse','blade_thunder_strike')

# Main hand, balancing hand, and optional weapon tip. East and frontal source
# poses are designed separately. West reflects around pivot x=24; north has a
# rear head/collar and raised far hands with their own source positions.
SIDE={
 'fist_sweeping_arc': [((19,25),(30,28)),((28,21),(18,29)),((40,24),(17,30)),((33,29),(22,26))],
 'palm_cold_wave': [((27,28),(23,25)),((31,24),(28,19)),((39,26),(36,20)),((32,28),(29,23))],
 'hidden_knife_flight': [((23,25),(20,29)),((25,16),(17,28)),((40,20),(17,29)),((32,25),(21,29))],
 'blade_wind_cleave': [((23,23),(20,27)),((28,23),(17,29)),((33,26),(17,28)),((29,28),(19,29))],
 'blade_pudao_chop': [((30,19),(26,25)),((33,17),(28,23)),((33,27),(28,20)),((33,24),(27,22))],
 'fist_thunder_pulse': [((27,30),(21,28)),((27,26),(22,23)),((36,30),(34,23)),((30,32),(26,26))],
 'blade_thunder_strike': [((28,20),(21,27)),((31,16),(18,28)),((33,27),(18,29)),((29,27),(23,29))],
}
FRONT={
 'fist_sweeping_arc': [((15,27),(31,27)),((18,21),(32,30)),((39,26),(12,30)),((33,30),(18,26))],
 'palm_cold_wave': [((16,28),(31,28)),((13,25),(34,25)),((12,30),(35,30)),((16,32),(31,32))],
 'hidden_knife_flight': [((19,25),(31,29)),((14,18),(33,28)),((37,30),(12,25)),((31,31),(17,28))],
 'blade_wind_cleave': [((16,24),(31,28)),((20,24),(33,29)),((31,27),(14,30)),((28,30),(17,29))],
 'blade_pudao_chop': [((14,20),(18,26)),((31,18),(26,22)),((31,27),(28,23)),((32,28),(27,25))],
 'fist_thunder_pulse': [((18,31),(29,31)),((20,26),(27,26)),((11,33),(36,33)),((15,34),(32,34))],
 'blade_thunder_strike': [((16,21),(31,27)),((31,17),(14,28)),((31,29),(14,28)),((29,30),(18,28))],
}
TIPS_SIDE={
 'blade_wind_cleave':[(17,10),(34,8),(45,27),(39,35)],
 'blade_pudao_chop':[(38,3),(43,4),(44,40),(44,30)],
 'blade_thunder_strike':[(19,6),(40,4),(44,39),(39,35)],
}
TIPS_FRONT={
 'blade_wind_cleave':[(5,15),(29,9),(44,25),(39,37)],
 'blade_pudao_chop':[(7,7),(42,7),(40,40),(43,34)],
 'blade_thunder_strike':[(8,7),(41,4),(42,40),(40,38)],
}

# Pudao is a continuous long shaft with separated grips. These are source-tile
# endpoints, not a trajectory in world space. Hand points are derived from the
# same shaft so the front/rear views cannot collapse to a single dao fist.
PUDAO_SIDE=[((14,37),(35,3)),((20,35),(43,3)),((17,14),(43,41)),((14,17),(44,35))]
PUDAO_FRONT=[((30,37),(8,3)),((16,36),(40,3)),((16,12),(40,41)),((14,15),(43,36))]

def character(kind, facing, phase):
    assert kind in KINDS and facing in ('south','west','east','north')
    assert type(phase) is int and 0 <= phase < 4
    side=facing in ('west','east'); rear=facing=='north'
    low=kind in ('fist_sweeping_arc','fist_thunder_pulse')
    bob=([1,0,2,1] if low else [0,-1,0,1])[phase]
    im=Image.new('RGBA',(48,48));d=ImageDraw.Draw(im)
    def pt(p): return (48-p[0] if facing=='west' else p[0],p[1])
    def poly(ps,c):d.polygon([pt(p) for p in ps],fill=P[c])
    def line(ps,c,w=1):d.line([pt(p) for p in ps],fill=P[c],width=w)
    def box(x0,y0,x1,y1,c):
        a,b=pt((x0,y0)),pt((x1,y1));d.rectangle((min(a[0],b[0]),min(a[1],b[1]),max(a[0],b[0]),max(a[1],b[1])),fill=P[c])
    def torso(ps):return [(x,y+bob) for x,y in ps]
    d.ellipse((12,41,35,45),fill=P['wood_dark'])
    spread=([1,2,5,3] if low else [0,1,3,1])[phase]
    feet=(19-spread,29+spread) if not side else (20-spread,28+spread)
    for j,x in enumerate(feet):
        line([(21+j*5,32+bob),(x,41)],'ink',6)
        line([(21+j*5,33+bob),(x,39)],'jade_dark',3)
        box(x-3,40,x+3,43,'hair');line([(x-2,40),(x+1,40)],'wood_shadow')
    # Sheath remains carried; it is never drawn as the attack weapon.
    sheath=[(15,23),(12,37)] if side or rear else [(33,22),(36,38)]
    line(sheath,'ink',3);line(sheath,'indigo',1)
    line([(sheath[0][0]-2,sheath[0][1]),(sheath[0][0]+2,sheath[0][1]+1)],'wood_edge',2)
    if side:
        outline=[(20,18),(28,18),(31,24),(28,30),(33,37),(27,40),(18,37),(19,28),(17,23)]
        fill=[(21,19),(27,19),(29,24),(26,30),(30,37),(26,38),(20,35),(21,28),(19,23)]
        poly(torso(outline),'ink');poly(torso(fill),'jade')
        poly(torso([(20,26),(24,29),(23,36),(19,35)]),'jade_dark')
        poly(torso([(24,18),(28,19),(25,24),(22,22)]),'cream')
        line(torso([(27,29),(29,36)]),'jade_lit')
    else:
        poly(torso([(17,18),(29,18),(33,24),(30,29),(34,37),(28,40),(23,37),(18,40),(13,37),(16,29),(13,24)]),'ink')
        poly(torso([(18,19),(28,19),(31,24),(28,29),(31,36),(27,38),(23,35),(18,38),(16,35),(19,29),(16,24)]),'jade')
        poly(torso([(17,25),(21,29),(19,36),(16,35)]),'jade_dark')
        line(torso([(29,27),(28,34),(30,36)]),'jade_lit')
        if rear:
            line(torso([(18,20),(28,20)]),'jade_lit');line(torso([(23,23),(23,34)]),'jade_dark')
        else:
            poly(torso([(18,19),(21,19),(27,24),(24,26)]),'cream')
            poly(torso([(28,19),(30,20),(24,27),(22,24)]),'jade_lit')
    box(19,28+bob,28,30+bob,'wood_dark');box(23,28+bob,25,29+bob,'wood_edge')
    line(torso([(25,31),(27+phase,37)]),'cream')
    hands=list((SIDE if side else FRONT)[kind][phase])
    pudao_shaft=None
    if kind=='blade_pudao_chop':
        back,end=(PUDAO_SIDE if side else PUDAO_FRONT)[phase]
        def along(t):return (round(back[0]+(end[0]-back[0])*t),round(back[1]+(end[1]-back[1])*t))
        hands=[along(.60),along(.30)]
        pudao_shaft=(back,end,along(.76))
    # Rear-facing palms/fists are directed away above their frontal positions.
    # Blade choreography keeps its readable overhead / downward sweep.
    if rear and not kind.startswith('blade_'):
        hands=[(x, y-(6 if phase==2 else 3)) for x,y in hands]
    if rear and kind=='hidden_knife_flight' and phase==2:hands=[(36,18),(12,26)]
    shoulders=[(27,21+bob),(20,22+bob)] if side else [(29,22+bob),(17,22+bob)]
    # Sweep/throw cross the chest during preparation; elbows retain attachment.
    elbows=[]
    for j,(hand,shoulder) in enumerate(zip(hands,shoulders)):
        hx,hy=hand;sx,sy=shoulder
        ex=(hx+sx)//2+(1 if hx>=sx else -1);ey=(hy+sy)//2+3
        if kind=='blade_pudao_chop':ey=(hy+sy)//2+2
        elbows.append((ex,ey))
        line([shoulder,(ex,ey),hand],'ink',7)
        line([shoulder,(ex,ey),hand],'jade_dark' if j else 'jade',5)
        line([shoulder,(ex,ey)],'jade_lit' if j==0 else 'jade',1)
        # Contrasting cuff, then skin hand (fist vs palm below).
        cx=(hx+ex)//2;cy=(hy+ey)//2
        line([(cx-1,cy),(cx+1,cy)],'cream',2)
    # The tied hair and face planes match the adopted code-native traveller.
    # Render above far sleeves; attacking hands are drawn last.
    hx=25 if side else 23;hy=bob
    box(hx-5,6+hy,hx+5,17+hy,'ink');box(hx-4,5+hy,hx+3,14+hy,'hair')
    if rear:
        box(hx-4,8+hy,hx+4,17+hy,'hair');box(hx-1,17+hy,hx+2,19+hy,'skin_dark')
        line([(hx-4,9+hy),(hx-4,14+hy)],'roof_dark')
        line([(hx+3,13+hy),(hx+4,22+hy)],'hair',3)
    elif side:
        poly([(hx,9+hy),(hx+5,10+hy),(hx+5,12+hy),(hx+7,13+hy),(hx+5,14+hy),(hx+4,17+hy),(hx,17+hy)],'skin')
        box(hx+2,10+hy,hx+4,11+hy,'skin_lit');box(hx+4,12+hy,hx+4,12+hy,'ink')
        line([(hx+3,16+hy),(hx+5,16+hy)],'skin_dark');box(hx-2,11+hy,hx,13+hy,'skin_dark')
        line([(hx-2,8+hy),(hx+2,9+hy)],'hair',2)
    else:
        poly([(hx-4,10+hy),(hx+4,10+hy),(hx+4,15+hy),(hx+2,18+hy),(hx-2,18+hy),(hx-4,15+hy)],'skin')
        box(hx-2,10+hy,hx+2,11+hy,'skin_lit');box(hx-3,12+hy,hx-3,12+hy,'ink');box(hx+3,12+hy,hx+3,12+hy,'ink')
        line([(hx,16+hy),(hx+2,16+hy)],'skin_dark');line([(hx-4,8+hy),(hx+3,9+hy)],'hair',2)
    box(hx-2,2+hy,hx+2,6+hy,'hair');line([(hx-3,7+hy),(hx+3,7+hy)],'jade_lit')
    tip=None
    if kind.startswith('blade_'):
        tip=pudao_shaft[1] if pudao_shaft else (TIPS_SIDE if side else TIPS_FRONT)[kind][phase]
        h=hands[0];dx,dy=tip[0]-h[0],tip[1]-h[1];length=math.hypot(dx,dy)
        nx,ny=-dy/length,dx/length
        def off(p,n):return (round(p[0]+nx*n),round(p[1]+ny*n))
        if kind=='blade_pudao_chop':
            # Shaft runs through both authored grip coordinates; blade occupies
            # its forward portion. All coordinates remain within the source tile.
            back,tip,start=pudao_shaft
            line([back,tip],'ink',3);line([back,tip],'wood_lit',1)
        else:
            back=(round(h[0]-dx/length*3),round(h[1]-dy/length*3))
            line([back,h],'wood_dark',3);line([back,h],'wood_edge')
            start=(round(h[0]+dx*.22),round(h[1]+dy*.22))
        belly=(round(h[0]+dx*.72),round(h[1]+dy*.72))
        poly([off(start,-1),off(belly,-2),tip,off(belly,3),off(start,2)],'ink')
        poly([start,off(belly,-1),tip,off(belly,2)],'roof_edge')
        line([off(start,1),off(belly,2),tip],'paper')
        line([off(start,-2),off(start,3)],'wood_edge')
    for j,(x,y) in enumerate(hands):
        if kind=='palm_cold_wave':
            box(x-2,y-3,x+2,y+2,'ink');box(x-1,y-3,x+1,y+1,'skin')
            line([(x-1,y-3),(x+1,y-3)],'skin_lit');box(x+2,y,x+2,y+1,'skin_dark')
        elif kind=='hidden_knife_flight' and j==0 and phase==2:
            line([(x-3,y),(x+1,y)],'ink',3);line([(x-2,y),(x+1,y)],'skin',1)
            box(x-2,y+1,x-1,y+2,'skin_dark')
        else:
            box(x-2,y-2,x+2,y+2,'ink');box(x-1,y-1,x+1,y+1,'skin_dark' if j else 'skin')
            line([(x-1,y-1),(x+1,y-1)],'skin_lit')
    bounds=im.getbbox()
    assert bounds and min(bounds[:2])>0 and max(bounds[2:])<48,(kind,facing,phase,bounds)
    return im,{'fixed_pivot':[24,44],'body_bob_px':bob,'stance_spread_px':spread,
      'hands':[list(pt(h)) for h in hands], 'elbows':[list(pt(e)) for e in elbows],
      'weapon_tip':list(pt(tip)) if tip else None,'weapon_kind':'two_hand_pudao' if kind=='blade_pudao_chop' else 'compact_dao' if tip else None,
      'pudao_shaft_endpoints':[list(pt(pudao_shaft[0])),list(pt(pudao_shaft[1]))] if pudao_shaft else None,
      'bbox':list(bounds),'reflection_axis_x':24 if facing=='west' else None,
      'in_body_fx':False,'world_translation':False}

def fx(kind, phase):
    assert kind in KINDS and type(phase) is int and 0<=phase<4
    im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im)
    def poly(ps,c):d.polygon(ps,fill=P[c])
    def line(ps,c,w=1):d.line(ps,fill=P[c],width=w)
    def box(x,y,s,c):d.rectangle((x,y,x+s-1,y+s-1),fill=P[c])
    k=phase;accent={KINDS[0]:'sweep',KINDS[1]:'cold',KINDS[2]:'silver',KINDS[3]:'wind',KINDS[4]:'chop',KINDS[5]:'pulse',KINDS[6]:'thunder'}[kind]
    if kind=='fist_sweeping_arc':
        # A broad low arc; expansion is internal to the fixed target tile.
        y=24+k;left=16-3*k;right=46+3*k
        poly([(left,y+6),(left+8,y-2),(33,y-6),(right-3,y-2),(right,y+4),(right-9,y+1),(31,y-1),(left+7,y+7)],'sweep')
        line([(left+3,y+4),(left+10,y),(32,y-4),(right-5,y)],'paper',2 if k==2 else 1)
        if k>0:line([(left+2,y+14),(left+11,y+16),(28,y+14)],'wood_edge')
        if k==3:line([(43,39),(53,35)],'sweep');box(9,35,2,'paper')
    elif kind=='palm_cold_wave':
        left=17-2*k;right=45+3*k;y=20+k
        poly([(left,y+15),(left+4,y+2),(29,y-5),(right-5,y-1),(right,y+7),(right-10,y+3),(29,y),(left+7,y+7)],'cold')
        line([(left+3,y+7),(29,y-3),(right-6,y+1)],'paper',2 if k==2 else 1)
        line([(left+4,y+21),(25,y+17),(37,y+15),(right-1,y+18)],'tea',2)
        line([(left+5,y+20),(26,y+16),(37,y+14)],'cold')
        for x,yy in [(16-k,42+k),(44+k,42),(32,11-k)]:
            poly([(x,yy-2),(x+2,yy),(x,yy+2),(x-2,yy)],'paper' if k<3 else 'cold')
    elif kind=='hidden_knife_flight':
        for j,(yy,length) in enumerate(((22,15),(32,22),(43,13))):
            tipx=37+3*k-j;start=tipx-length;shift=(j-1)*(k-1)
            poly([(start+4,yy+shift),(tipx-4,yy-4+shift),(tipx+1,yy-2+shift),(tipx-5,yy+3+shift)],'roof')
            poly([(start+5,yy+shift),(tipx-4,yy-3+shift),(tipx,yy-2+shift),(tipx-5,yy+2+shift)],'silver')
            line([(start+6,yy+shift),(tipx-1,yy-2+shift)],'paper')
            line([(max(5,start-7-k),yy+2+shift),(start+2,yy+1+shift)],'roof_edge')
            if k==2:box(start-5,yy+3+shift,2,'silver')
    elif kind=='blade_wind_cleave':
        x=30+k;top=13-2*k;bottom=49+2*k
        poly([(x-3,top),(x+10,top+7),(x+18,29),(x+15,43),(x+5,bottom),(x+9,40),(x+10,29),(x+5,19)],'wind')
        line([(x,top+3),(x+12,25),(x+14,35),(x+8,bottom-5)],'paper',2 if k==2 else 1)
        line([(17-k,19),(12-k,29),(13-k,38)],'jade_lit')
        line([(18-k,43),(24-k,48)],'wind');box(21+k,10+k,2,'paper')
    elif kind=='blade_pudao_chop':
        y=12+3*k
        poly([(25,y),(31,y-3),(39,y+15),(42,49+k),(32,43+k),(29,y+13)],'chop')
        poly([(29,y),(32,y+2),(38,45+k),(33,39+k)],'wood_edge')
        line([(29,y+1),(36,40+k),(38,46+k)],'paper',2 if k==2 else 1)
        for x,yy,s in [(19-k,49+k,3),(46+k,48,2),(25,53+k,2)]:box(x,yy,s,'chop' if k<3 else 'wood_lit')
        if k>0:line([(31,51),(28,53),(33,54),(34,57)],'wood_dark')
    elif kind=='fist_thunder_pulse':
        rad=[10,15,21,24][k]
        for a,b in ((15,68),(105,158),(195,248),(285,338)):
            d.arc((32-rad,32-rad,32+rad,32+rad),a,b,fill=P['pulse'],width=3 if k==2 else 2)
            if k<3:d.arc((35-rad,35-rad,29+rad,29+rad),a+3,b-3,fill=P['paper'],width=1)
        for dx,dy in ((0,-1),(1,0),(0,1),(-1,0)):
            a=(32+dx*(rad-1),32+dy*(rad-1));b=(32+dx*(rad+5),32+dy*(rad+5))
            line([a,b],'paper',2 if k==2 else 1)
        if k<2:poly([(32,27-k),(37+k,32),(32,37+k),(27-k,32)],'pulse')
    else:
        shift=k-1
        pts=[(20+shift,9),(31+shift,21),(27+shift,26),(39+shift,37),(35+shift,40),(46+shift,53)]
        line(pts,'thunder',5 if k==2 else 3);line(pts,'paper',1)
        line([(23+shift,14),(43+shift,48)],'roof_edge')
        if k>0:
            line([(29+shift,24),(20+shift,28),(23+shift,34)],'thunder',2)
            line([(37+shift,38),(45+shift,36),(50+shift,42)],'thunder')
        if k==3:box(15,16,2,'paper');box(49,54,2,'thunder')
    bounds=im.getbbox()
    assert bounds and min(bounds[:2])>0 and max(bounds[2:])<64,(kind,k,bounds)
    return im,{'fixed_descriptor_pivot':[32,32],'bbox':list(bounds),'accent':accent,
       'screen_oriented':True,'facing_variants':False,'world_path':False,'phase':phase}
