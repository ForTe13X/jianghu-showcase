"""Original integer-vector Shen artwork. No source image is loaded or resized."""
from PIL import Image,ImageDraw
from directional_base import P as COMMON,DIRECTIONS

P={**COMMON,'red_lit':'#b46761','indigo_lit':'#708198'}

def character(action,facing,phase):
    assert action in ('idle','walk','basic_attack','hit','down') and facing in DIRECTIONS
    assert type(phase) is int and 0<=phase<(1 if action=='idle' else 4)
    im=Image.new('RGBA',(48,48));d=ImageDraw.Draw(im)
    side=facing in ('west','east');north=facing=='north'
    def point(x,y):return (48-x if facing=='west' else x,y)
    def poly(points,c):d.polygon([point(x,y) for x,y in points],fill=P[c])
    def line(points,c,width=1):d.line([point(x,y) for x,y in points],fill=P[c],width=width)
    def box(x0,y0,x1,y1,c):
        a,b=point(x0,y0),point(x1,y1)
        d.rectangle((min(a[0],b[0]),min(a[1],b[1]),max(a[0],b[0]),max(a[1],b[1])),fill=P[c])
    def head(cx,top):
        box(cx-5,top+4,cx+5,top+15,'ink')
        poly([(cx-5,top+7),(cx-4,top+3),(cx+1,top+1),(cx+5,top+4),(cx+5,top+11),(cx-4,top+12)],'hair')
        line([(cx-3,top+4),(cx+2,top+3)],'indigo_lit')
        if north:
            box(cx-4,top+7,cx+4,top+15,'hair');box(cx-1,top+15,cx+2,top+17,'skin_dark')
            line([(cx-4,top+8),(cx-4,top+13)],'cream',2);line([(cx+4,top+9),(cx+4,top+13)],'apron_shade')
        elif side:
            poly([(cx,top+7),(cx+5,top+8),(cx+5,top+10),(cx+7,top+11),(cx+5,top+12),(cx+4,top+15),(cx,top+15)],'skin')
            line([(cx+2,top+8),(cx+4,top+8)],'skin_lit');box(cx+4,top+10,cx+4,top+10,'ink')
            box(cx-1,top+8,cx,top+13,'cream');box(cx+2,top+14,cx+4,top+16,'hair')
            line([(cx+3,top+15),(cx+4,top+15)],'cream')
        else:
            poly([(cx-4,top+8),(cx+4,top+8),(cx+4,top+13),(cx+2,top+16),(cx-2,top+16),(cx-4,top+13)],'skin')
            line([(cx-2,top+8),(cx+2,top+8)],'skin_lit')
            box(cx-3,top+10,cx-3,top+10,'ink');box(cx+3,top+10,cx+3,top+10,'ink')
            box(cx-5,top+8,cx-4,top+12,'cream');box(cx+4,top+8,cx+5,top+12,'cream')
            line([(cx-2,top+14),(cx+2,top+14)],'cream')
            poly([(cx-2,top+15),(cx+2,top+15),(cx+1,top+18),(cx-1,top+18)],'hair')
            box(cx,top+17,cx+1,top+17,'cream')
    def fan(x,y,opened=True,lean=1):
        # x/y is the hand-held hinge, so the fan never detaches or becomes a projectile.
        box(x-1,y-1,x+2,y+2,'skin')
        if opened:
            poly([(x,y),(x-6*lean,y-9),(x-4*lean,y-13),(x+1*lean,y-12),(x+5*lean,y-6)],'wood_dark')
            poly([(x,y-2),(x-5*lean,y-9),(x-3*lean,y-12),(x+1*lean,y-11),(x+4*lean,y-6)],'paper')
            line([(x,y-1),(x-2*lean,y-10)],'wood_edge')
            line([(x,y-1),(x+2*lean,y-7)],'wood_edge')
        else:
            line([(x,y),(x+2*lean,y+7)],'wood_dark',3)
            line([(x,y+1),(x+2*lean,y+5)],'paper',2)
    if action=='down':
        settle=(0,1,1,2)[phase];curl=(0,1,-1,0)[phase]
        d.ellipse((7,38,41,45),fill=P['wood_dark'])
        if side:
            poly([(8,36),(15,30+settle),(25,31+settle),(32,36),(32,41),(24,44),(11,42)],'ink')
            poly([(10,36),(16,32+settle),(24,33+settle),(29,37),(28,42),(23,43),(12,40)],'red')
            poly([(11,37),(17,35),(18,41),(12,40)],'wood_shadow')
            line([(16,33+settle),(22,36),(27,37)],'red_lit')
            box(7,39,12,42,'hair');box(12,42,19,44,'hair')
            line([(22,34+settle),(26,36)],'cream',2)
            box(29,32+settle,39,39+settle,'hair');box(33,35+settle,40,41+settle,'skin')
            line([(30,34+settle),(33,34+settle)],'indigo_lit')
            box(31,35+settle,33,39+settle,'cream');box(37,40+settle,39,41+settle,'hair')
            box(38,40+settle,39,40+settle,'cream')
            poly([(25,36),(28,38),(26+curl,42),(22,40)],'wood_shadow')
            box(24+curl,40,28+curl,42,'skin');fan(19,36,False,1)
        else:
            poly([(12,35),(21,30+settle),(30,32),(36,38),(33,44),(12,44),(8,40)],'ink')
            poly([(14,35),(22,32+settle),(29,34),(33,39),(30,43),(14,42),(10,39)],'red')
            poly([(12,38),(19,36),(21,40),(17,43),(12,41)],'wood_shadow')
            line([(26,35),(30,38),(29,41)],'red_lit')
            box(12,41,18,44,'hair');box(29,42,35,44,'hair')
            hx=23+curl;hy=29+settle
            box(hx-6,hy,hx+5,hy+10,'hair')
            if not north:
                box(hx-3,hy+4,hx+4,hy+10,'skin');line([(hx-2,hy+5),(hx+2,hy+5)],'skin_lit')
                line([(hx-2,hy+7),(hx-1,hy+7)],'skin_dark');line([(hx+2,hy+7),(hx+3,hy+7)],'skin_dark')
                line([(hx-1,hy+9),(hx+2,hy+9)],'cream')
            box(hx-5,hy+3,hx-4,hy+7,'cream');box(hx+4,hy+3,hx+5,hy+7,'apron_shade')
            line([(hx-3,hy+1),(hx+2,hy)],'indigo_lit')
            poly([(12,35),(16,37),(13,40),(9,39)],'wood_shadow');box(9,38,12,40,'skin')
            poly([(30,36),(34,37),(36,40),(32,41)],'red');box(34,39,37,41,'skin')
            fan(12 if not north else 34,36,False,1 if not north else -1)
        marks={'category':'already_grounded_down','every_ordinal_grounded':True,'settle_px':settle,'fan':'folded_held','external_fx_or_weapon':False}
    else:
        walking=action=='walk';attacking=action=='basic_attack';hit=action=='hit'
        stride=(3,0,-3,0)[phase] if walking else 0
        lift=(0,2,0,-2)[phase] if walking else 0
        bob=(0,-1,0,-1)[phase] if walking else (1,2,1,0)[phase] if hit else (0,1,0,0)[phase] if attacking else 0
        ox=((0,1,1,0)[phase] if attacking else (-1,-2,0,-1)[phase] if hit else 0) if side else (-2,-3,-1,-1)[phase] if hit else 0
        d.ellipse((13,41,34,45),fill=P['wood_dark'])
        boots=[]
        if side:
            for far,shift in ((True,stride),(False,-stride)):
                cx=(22 if far else 26)+shift;fy=43-(max(lift,0) if far else max(-lift,0))
                poly([(21 if far else 26,33),(24 if far else 29,33),(cx+2,fy-1),(cx-2,fy-1)],'wood_shadow')
                box(cx-3,fy-2,cx+2,fy,'hair');boots.append([cx-3,fy-2,cx+2,fy])
        else:
            for leg,cx in enumerate((19,28)):
                depth=(2 if stride>0 else -2 if stride<0 else 0)*(1 if leg==0 else -1)
                fy=43-(max(lift,0) if leg==0 else max(-lift,0))-(2 if walking and depth<0 else 0)
                poly([(cx-2,33),(cx+2,33),(cx+2,fy),(cx-2,fy)],'wood_shadow');box(cx-3,fy-2,cx+2,fy,'hair')
                boots.append([cx-3,fy-2,cx+2,fy])
        def p(points,c):poly([(x+ox,y+bob) for x,y in points],c)
        def l(points,c,w=1):line([(x+ox,y+bob) for x,y in points],c,w)
        def b(x0,y0,x1,y1,c):box(x0+ox,y0+bob,x1+ox,y1+bob,c)
        hem=(0,1,0,-1)[phase] if walking else 0
        if side:
            p([(20,18),(28,18),(31,24),(29,31),(32,39),(28,41),(23,38),(18,41),(16,38),(19,28),(17,23)],'ink')
            p([(21,19),(27,20),(29,25),(27,31),(29,38),(27,39),(23,35),(19,39),(18,37),(21,27),(19,23)],'red')
            p([(19,28),(23,31),(21,37),(19,39),(18,37)],'wood_shadow');l([(27,27),(27,34),(29,38)],'red_lit')
            p([(24,19),(28,20),(25,24),(22,22)],'cream')
        else:
            p([(17,18),(29,18),(32,24),(30,31),(33,39),(29,41),(24,38),(19,41),(14,39),(17,29),(14,23)],'ink')
            p([(18,19),(28,19),(30,24),(28,31),(30+hem,38),(28,39),(24,35),(19,39),(16+hem,38),(19,29),(16,24)],'red')
            p([(17,27),(22,30),(20,37),(18,38),(16,37)],'wood_shadow');l([(28,27),(28,35),(29+hem,38)],'red_lit')
            if north:l([(19,21),(28,21)],'red_lit');l([(23,23),(23,34)],'wood_shadow')
            else:
                p([(18,19),(21,19),(26,24),(24,26)],'cream')
                p([(28,19),(29,20),(23,26),(22,23)],'paper')
        b(19,28,28,30,'indigo');l([(20,28),(27,28)],'indigo_lit')
        head((25 if side else 23)+ox,2+bob)
        if attacking:
            extension=(1,5,8,2)[phase]
            if side:
                p([(27,21),(31,21),(32+extension,22),(31+extension,27),(28,27),(26,25)],'ink')
                p([(28,22),(31,23),(31+extension,23),(30+extension,26),(28,25)],'red')
                l([(29,24),(30+extension,24)],'red_lit');b(31+extension,22,34+extension,25,'skin')
                b(33+extension,19,34+extension,25,'skin_lit');b(35+extension,21,35+extension,24,'skin')
                p([(18,21),(15,24),(16,29),(20,30),(21,26)],'wood_shadow');fan(17+ox,27+bob,False,1)
            elif north:
                tx=(16,12,10,15)[phase];ty=(19,12,7,17)[phase]
                p([(17,22),(14,21),(tx-1,ty+4),(tx+2,ty+2),(20,19)],'ink')
                p([(17,20),(16,21),(tx,ty+4),(tx+1,ty+3),(18,20)],'red')
                b(tx-2,ty,tx+1,ty+5,'skin');b(tx-2,ty-2,tx-2,ty+2,'skin_lit');b(tx,ty-3,tx,ty+2,'skin_lit');b(tx+2,ty,tx+2,ty+3,'skin')
                p([(29,21),(32,23),(32,28),(29,30),(27,26)],'red');fan(32+ox,27+bob,False,-1)
            else:
                tx=(30,34,36,31)[phase];ty=(26,29,30,27)[phase]
                p([(29,20),(33,22),(tx+2,ty),(tx-2,ty+3),(28,27),(26,23)],'ink')
                p([(29,22),(31,23),(tx+1,ty),(tx-1,ty+1),(29,26)],'red');l([(31,24),(tx,ty)],'red_lit')
                b(tx-1,ty,tx+2,ty+4,'skin');b(tx-1,ty+3,tx-1,ty+6,'skin_lit');b(tx+1,ty+3,tx+1,ty+7,'skin_lit');b(tx+3,ty+1,tx+3,ty+5,'skin')
                p([(16,21),(13,24),(14,29),(18,29),(20,24)],'wood_shadow');fan(14+ox,27+bob,False,1)
        elif hit:
            if side:
                p([(27,23),(30,24),(32,20),(30,17),(28,18),(28,21)],'ink')
                p([(28,22),(30,22),(30,19),(29,18)],'red');b(29,15,32,18,'skin')
                p([(19,21),(17,24),(22,28),(26,26),(23,24)],'wood_shadow');fan(24+ox,26+bob,False,-1)
            else:
                p([(29,21),(32,24),(26,28),(19,25),(21,22),(27,24)],'ink')
                p([(29,22),(30,24),(26,26),(21,24),(22,23),(27,25)],'red');b(18,22,22,25,'skin')
                p([(16,22),(13,25),(17,29),(22,28),(21,25)],'wood_shadow');fan((31 if north else 14)+ox,26+bob,False,-1 if north else 1)
        else:
            swing=(1,0,-1,0)[phase] if walking else 0
            if side:
                p([(27,21),(30,23),(30+swing,29),(27+swing,31),(25,26)],'ink')
                p([(28,22),(29,24),(29+swing,28),(27+swing,29),(26,25)],'red');b(28+swing,29,31+swing,31,'skin')
                p([(19,21),(16,24),(16,28),(20,29),(21,25)],'wood_shadow');fan(16+ox,26+bob,True,1)
            elif north:
                p([(17,21),(14,24),(14+swing,29),(18+swing,31),(20,26)],'wood_shadow');b(14+swing,29,17+swing,31,'skin_dark')
                p([(29,21),(32,23),(32,28),(29,30),(27,26)],'red');fan(33+ox,26+bob,True,-1)
            else:
                p([(29,21),(32,24),(32-swing,30),(28-swing,31),(27,26)],'red');b(29-swing,29,32-swing,31,'skin')
                p([(16,21),(13,23),(12,28),(16,29),(19,25)],'wood_shadow');fan(13+ox,26+bob,True,1)
        marks={'category':action,'body_bob_px':bob,'torso_shift_x':ox,'stride_px':stride,'unreflected_boot_bounds':boots,
            'fan':'open_held' if action in ('idle','walk') else 'folded_held','every_hit_ordinal_recoiling':hit,
            'attack':'restrained_unarmed_palm' if attacking else None,'external_fx_or_weapon':False}
    bounds=im.getbbox();assert bounds and 0<bounds[0]<bounds[2]<48 and 0<bounds[1]<bounds[3]<48,(action,facing,phase,bounds)
    marks.update({'pivot':[24,44],'direction':facing,'ordinal':phase,'bbox':list(bounds),'reflection_axis_x':24 if facing=='west' else None})
    return im,marks
