"""A slung silk mantle and the reed-shaped ties from the traveller's sash.

Cut the shoulder on the sewn coat in bind space. The crossing of each
radial half-plane with the cloth gives both a point and the local skin.
Using a single sweep avoids seams between chest, shoulder and back.
"""
import numpy as np

from .cloth import Cast, Cloth
from .glb import ease, require


def shoulder_cut(ch, x, angle):
    axis = [0., 1350., -95.]
    p = ch.attr("OuterGarment") - axis
    t = ch.tri("OuterGarment")
    t = t[(p[t, 1].max(1) > -253.) & (abs(p[t, 0]).min(1) < 245.)]
    require(0 < len(t) < 16_000, "unbounded shoulder cut")
    skin = ch.bind("OuterGarment")
    a, b, c = p[t].transpose(1, 0, 2)
    u, v = b-a, c-a
    result, influence = [], []
    for k in range(0, x.size, 24):
        dx = x.ravel()[k:k+24, None] - a[:, 0]
        s = np.sin(angle.ravel()[k:k+24, None])
        co = np.cos(angle.ravel()[k:k+24, None])
        # A ray has zero coordinate on the in-plane perpendicular.
        def transverse(d):
            return d[:, 1]*co - d[:, 2]*s
        dy, uy, vy = -transverse(a), transverse(u), transverse(v)
        det = u[:, 0]*vy - v[:, 0]*uy
        good = abs(det) > .00001
        det = np.where(good, det, 1.)
        wa = (dx*vy-dy*v[:, 0])/det
        wb = (dy*u[:, 0]-dx*uy)/det
        good &= (wa >= -1e-6) & (wb >= -1e-6) & (wa+wb <= 1.000001)
        distance = ((a[:, 1]+wa*u[:, 1]+wb*v[:, 1])*s +
                    (a[:, 2]+wa*u[:, 2]+wb*v[:, 2])*co)
        i = np.arange(len(dx))
        j = np.argmax(np.where(good, distance, -np.inf), axis=1)
        reach = distance[i, j]
        require(good[i, j].all() and reach.min() > 38. and reach.max() < 360.,
                f"shoulder cut at {k} leaves the coat ({reach.min():.1f}..{reach.max():.1f})")
        bary = np.stack((1.-wa[i,j]-wb[i,j], wa[i,j], wb[i,j]), axis=1)
        influence.append(np.einsum("ij,ijk->ik", np.maximum(bary, 0.), skin[t[j]]))
        result.append(reach)
    return np.concatenate(result).reshape(x.shape), np.concatenate(influence).reshape(*x.shape, -1)


def fall(ch, skirt, p, w, edge):
    """Drape continuously off the shoulder onto a folded back panel.

    At the sash the cloth changes from the shirt's influences to
    the pleats of the vented skirt. Take the crossing from the
    actual rolled belt instead of making a strip float over it.
    """
    points, _, weights, *_ = skirt.grids[0]
    pos = points.reshape(28, 73, 3)
    skin = weights.reshape(28, 73, 27)
    i = np.arange(0, 20)[:, None]
    u = (pos[0, 0, 1]-pos[i, 0, 1])/448.
    # In this quadrant the outermost column is at the wearer's
    # right hip. A long folded panel leaves the two belt ties free.
    across = 1.-edge
    flare = ease(.09, .92, u)
    column = .55 + across*(7.19 + 1.64*flare) + .73*flare
    j = np.floor(column).astype(int)

    def sample(field):
        return field[i,j] + (field[i,j+1]-field[i,j])*(column-j)[:, :, None]

    tail, tw = sample(pos), sample(skin)
    # Shaded reverse fold at the turned edge. Lift the outer corner
    # slightly. Keep it on the same thigh through a long stride.
    fold = np.cos(13.*edge + 4.+2.*u) + .33*np.sin(25.*edge-7.+1.45*u)
    width = 24. + 8.2*fold + 20.*flare + 27.*u**5
    width[:4] += np.array([35., 20., 9., 3.])[:, None]
    width += 27.*ease(.07, .28, u)*ease(.62, .35, u)*ease(.56, 0., across)
    angle = column*np.pi/36.
    tail[:, :, 0] -= np.sin(angle)*width*.44
    tail[:, :, 2] -= np.cos(angle)*width
    tail[:, :, 1] += u**5*(28.*across-18.*np.sin(across*3.9-.2))
    # Hold a clean curve past the rolled lower edge of the belt.
    tail[:5, :, 2] = np.minimum(tail[:5, :, 2],
                                  np.min(tail[:5, :, 2], 0) + 4.)

    t = np.linspace(0., 1., 14)[1:-1, None, None]
    xy = p[-1,:,:2] + (tail[0,:,:2]-p[-1,:,:2])*t
    x, y, z = ch.attr("OuterGarment").T
    mask = (abs(x)<263.) & (y>985.) & (y<1430.) & (z < -96.)
    back, bind = Cast(ch, "OuterGarment", mask, back=True).fit(xy)
    f = t[:, :, 0]
    roll = np.cos(13.*edge+4.) + .33*np.sin(25.*edge-7.)
    back -= 22. + 7.9*roll
    shoulder = p[-1,:,2] + (tail[0,:,2]-p[-1,:,2])*f
    curve = np.minimum(back, shoulder-4.*np.sin(f*np.pi))
    back = shoulder + (curve-shoulder)*ease(0.,.22,f)*ease(1.,.78,f)
    bind += (tw[0]-bind)*ease(.66, 1., t)
    bind += (w[-1]-bind)*ease(.21, 0., t)
    panel = np.concatenate((xy, back[:, :, None]), 2)
    return (np.concatenate((p,panel,tail)), np.concatenate((w,bind,tw)),
            np.concatenate((np.broadcast_to(roll,back.shape),fold)))


def shoulder(ch, skirt, cloth):
    # A short front return. The edge turns over the right shoulder
    # before it opens across the back, leaving the upright collar free.
    t = np.r_[0., .005, .012, .023, .032, np.linspace(.042, .935, 44),
              .948, .962, .969, .976, .988, .995, 1.][:, None]
    edge = np.r_[0., .012, .03, .052, .074, .097, np.linspace(.13, .87, 15),
                 .903, .926, .948, .97, .988, 1.][None, :]
    rear = ease(.575, 1., t)
    # Return the front edge across the chest as a folded hem.
    # Let the inside corner turn up again before it meets the lapel.
    start = (.368 - .256*edge + .094*np.sin(5.6*edge+.29)
             + .108*ease(.80, 1., edge))
    end = 3.56 + .25*edge + .03*np.sin(3.1*edge)
    angle = 4.*t + (1.-t)**3*start + t**3*(end-4.)
    spread = 1. - np.cos(t*2.*np.pi)
    side = -202. - 16.*spread + 24.*rear + 27.*(1.-t)**4
    inner = -112. + 34.*(1.-t)**4 + 171.*rear
    x = side + edge*(inner-side)
    radius, w = shoulder_cut(ch, x, angle)
    # Ease out shoulder blade creases without shrinking onto the sleeve.
    for _ in range(3):
        a = np.pad(radius, ((1, 1), (1, 1)), mode="edge")
        smooth = .25*(a[1:-1, :-2]+a[1:-1, 2:]+a[:-2, 1:-1]+a[2:, 1:-1])
        radius = np.maximum(radius, smooth)
    gather = ease(.236, .018, t)
    fold = (np.cos(13.*edge + 4.*t + gather*(edge-.50)*1.72)
            + .33*np.sin(25.*edge-7.*t))
    selvedge = np.minimum(edge, 1.-edge)
    dist = np.minimum(selvedge*158., 639.*t)
    radius += 10.8 + 4.6*fold + 11.*rear - 4.*ease(3., 0., dist)
    p = np.stack((x, 1350.+radius*np.sin(angle), -95.+radius*np.cos(angle)), 2)
    p, w, folds = fall(ch, skirt, p, w, edge)
    fold = np.concatenate((fold,folds))
    # The main seam falls outside the sash. Cast through its actual
    # profile, where a four mm rolled edge can shadow a full fold.
    # Follow the same local motion as the sash through the crossing.
    belt = "SongDiexieBelt"
    where = (p[:, :, 1]>998.) & (p[:, :, 1]<1167.) & (p[:, :, 2]<-120.)
    xy = p[where, :2].copy()
    h = xy[:,1].copy()
    xy[:,1] = np.clip(h,1051.,1087.)
    surface = Cast(ch, belt, ch.attr(belt)[:,2]<-100., back=True)
    ledge, bind = surface.fit(xy)
    ease_fit = ease(1000.,1035.,h)*ease(1152.,1098.,h)
    gap = 14. + 5.6*fold[where]
    p[where,2] -= np.maximum(0., p[where,2]-ledge+gap)*ease_fit
    w[where] += (bind-w[where])*ease_fit[:,None]
    # Size the woven edge on the cut pieces. The panel changes width
    # on its way past the belt and the border follows the actual hem.
    def length(axis):
        dl = np.linalg.norm(np.diff(p, axis=axis), axis=2)
        return np.concatenate((np.take(dl,[0],axis=axis)*0.,
                               np.cumsum(dl,axis=axis)),axis=axis)
    span, run = length(1), length(0)
    side = np.minimum(span, span[:, -1:]-span)
    hem = run[-1:]-run
    dist = np.minimum(side, np.minimum(hem,run))
    ink = np.array([.022, .056, .116])
    depth = ease(224., 57., hem)
    cool = np.array([.23, .52, .58])
    body = np.array([.84, .90, .845])
    body = body+(cool-body)*depth[:, :, None]
    body *= (.80+.148*fold)[:, :, None]
    # Broken highlights pick out two high folds, with a fine gold
    # inlay and one small cinnabar return woven into the lower edge.
    crest = ease(.47, 1.23, fold)
    body += crest[:, :, None]*[.094, .082, .057]
    dye = ink + (body-ink)*ease(9., 16., dist)[:, :, None]
    gold = np.array([.84, .47, .14])
    dye += (gold-dye)*np.exp(-((dist-5.6)/1.92)**2)[:, :, None]
    mark = ease(52., 3., abs(span-.29*span[:,-1:]))*ease(32., 2., abs(hem-39.))
    dye += (np.array([.57,.083,.036])-dye)*mark[:, :, None]
    dye *= (.46+.54*ease(0., 3., dist))[:, :, None]
    # One cut from the front return over the shoulder to the lower hem.
    # The longitudinal coordinate follows the measured centre seam.
    centre = run[:,run.shape[1]//2,None]
    along = np.interp(centre[:,0], centre[[0,12,55,67,-1],0],
                      [4.,79.,253.,330.,505.])[:, None]
    uv = np.stack(np.broadcast_arrays((4.+102.*edge)/128., along/512.), 2)
    cloth.add(p, w, uv, dye)


def ties(skirt, cloth):
    # Two free tips from one seam beneath the sash. Trace the existing
    # pleats row by row so their motion follows the hips on steep steps.
    points, _, weights, *_ = skirt.grids[0]
    p = points.reshape(28, 73, 3)
    w = weights.reshape(28, 73, 27)
    v = np.r_[0., .04, .09, .15, .29, .5, .71, .85, .91, .96, 1.][None, :]
    for long, length in [(False, 13), (True, 17)]:
        i = np.arange(1, length+1)[:, None]
        t = (i-1.)/(length-1.)
        center = 64.1 + t*(2.5 if long else -2.4)
        column = center + (v-.5)*((2.34 if long else 1.61)+.57*t)
        j = np.floor(column).astype(int)
        def sample(field):
            return field[i,j] + (field[i,j+1]-field[i,j])*(column-j)[:, :, None]
        strip, skin = sample(p), sample(w)
        angle = np.pi*(column-36.)/36.
        flutter = 3.8*np.cos(7.*v+11.*t)
        gap = 11. + 7.*t + flutter + 26.*t**4 + 11.*long
        # The waistband reaches out over the doubled coat seam.
        # Both ties sit outside the shirt and slip under its turned
        # lower edge. Hold them apart as they fan out over the hips.
        tuck = np.array([24., 11.5, 8.])[:, None]
        gap[:3] = tuck + np.array([4.2, 4., 5.2])[:, None]*long + .12*flutter[:3]
        strip[:, :, 0] += np.sin(angle)*gap
        strip[:, :, 2] += np.cos(angle)*gap
        strip[:, :, 1] += t**5*(18.*v + 5.*np.cos(v*6.3))
        edge = 1.-2.*np.abs(v-.5)
        fill = np.array([.04, .16, .22]) if long else np.array([.58, .068, .029])
        col = fill*(.74 + .24*np.sin(9.*t-4.*v))[:, :, None]
        col[:, [2, -3]] = [.93, .64, .23] if long else [.90, .41, .12]
        col[-2] = [.40, .25, .091]
        col *= (.18 + .82*ease(.0, .14, edge))[:, :, None]
        uv = np.stack(np.broadcast_arrays(.908+.048*v, t), 2)
        cloth.add(strip, skin, uv, col, flip=True)


def river_silk(ch):
    """Weave a shallow repeating waterline. Put the strong colour breaks
    on the edges of the garment so they follow its cut in either pose.
    """
    from .complexion import png

    def fabric(name, base, damask, ribs):
        material = ch.doc["materials"][ch.prim(name)["material"]]
        surface = material["pbrMetallicRoughness"]
        surface["roughnessFactor"] = .855
        normal = material["normalTexture"]
        # The old square repeat was present in the normal map too.
        # The uneven drape, lapel rolls and waist folds are already
        # fitted geometry. Keep just a low-slope warp and weft field.
        a = (np.arange(256)+.5)/256.
        x, y = np.meshgrid(a, a)
        bend = np.sin(np.pi*2.*x)*.068 + np.sin(np.pi*4.*x+.3)*.017
        v = np.mod(y*3.+bend*3., 1.)
        curl = np.sin(np.pi*2.*(2.*x+y))
        ripple = np.exp(-((v-.47-.12*curl)/.036)**2)
        echo = np.exp(-((v-.60-.088*curl)/.018)**2)
        pattern = (.71+.29*curl)*ripple+.54*echo
        warp = np.sin(2.*np.pi*(41.*y+9.*x))
        weft = np.cos(2.*np.pi*(19.*y-32.*x))
        dye = np.array(base) + pattern[:, :, None]*damask
        dye += (1.5*warp+1.4*weft+.8*curl)[:, :, None]
        nx = 2.*weft
        ny = 2.2*warp + ribs*np.cos(np.pi*2.*v)
        relief = np.stack((128.+nx, 128.+ny, np.full_like(nx, 255.)), 2)
        for ref, data in [(surface["baseColorTexture"], dye), (normal, relief)]:
            index = ch.doc["textures"][ref["index"]]["source"]
            image = ch.doc["images"][index]
            image["bufferView"] = ch.view(np.frombuffer(png(data), dtype=np.uint8))
            image["mimeType"] = "image/png"

    fabric("OuterGarment", [38., 74., 124.], [9., 14., 15.], 1.15)
    fabric("SongJiaolingLapel", [51., 101., 130.], [27., 44., 33.], 2.7)
    coat = "OuterGarment"
    x, y, z = ch.attr(coat).T
    col = ch.attr(coat, "COLOR_0")
    # Cool the skirt and turn a deep band up over the hem. Hold the
    # colour on the folded return as the legs change direction.
    k = ease(1130., 765., y)
    col *= 1.-k[:, None]*[.52, .54, .42]
    seam = ease(701., 649., y-.07*x)
    col *= 1.-seam[:, None]*[.44, .46, .31]
    ch.set_attr(coat, "COLOR_0", col)
    lapel = "SongJiaolingLapel"
    col = ch.attr(lapel, "COLOR_0")
    # Float a light edge above a dark fall. The two ends are different
    # lengths and share a changing number of samples along the roll.
    strip = col.reshape(-1, 21, 3)
    strip[:, 4:7] *= [.41, .54, .64]
    strip[:, 9:12] *= [.35, .56, .62]
    strip[:, 12:14] *= [.51, .63, .82]
    ch.set_attr(lapel, "COLOR_0", col)


def swallows(ch):
    """Paired swallows worked into the traveller's pale shoulder silk.

    Coordinates are on the flat pattern. Leave a white sink at the right
    for the belt cords, which share the cloth and their own vertex dyes.
    """
    from .complexion import png

    size = (512, 128)
    y, x = np.indices(size, dtype=float) + .5
    rgb = np.full((*size, 3), 255.)
    pine = [75., 111., 138.]
    ink = [56., 70., 100.]
    tide = [156., 191., 198.]
    red = [219., 85., 53.]

    def stroke(tint, *points):
        # A leading taper, a loaded turn and a long release. The joins
        # share radii so the inner corner stays unbroken at lower mips.
        cover = np.zeros(size)
        for (u,v,r), (a,b,h) in zip(points,points[1:]):
            dx,dy = a-u,b-v
            s = np.clip(((x-u)*dx+(y-v)*dy)/(dx*dx+dy*dy),0.,1.)
            d = np.hypot(x-u-dx*s, y-v-dy*s)
            cover = np.maximum(cover, np.clip(r+(h-r)*s+.55-d,0.,1.))
        rgb[:] += (tint-rgb)*cover[:, :, None]

    def bird(u, v, scale, side):
        def pen(col, *p):
            stroke(col,*[(u+side*a*scale,v+b*scale,width*scale) for a,b,width in p])
        pen(pine,(-39.,-29.,.25),(-26.,-9.,3.),(-12.,-2.,4.),(0.,1.,1.9))
        pen(ink,(-36.,-20.,.2),(-18.,-9.,2.75),(-1.,1.,3.),(12.,9.,.3))
        pen(ink,(1.,2.,3.),(10.,-7.,4.9),(24.,-13.,3.1),(38.,-13.,.1))
        pen(ink,(-8.,-14.,.15),(-3.,1.,3.9),(4.,6.,3.7),(8.,6.,2.55),(14.,7.,.2))
        pen(ink,(-17.,-6.,.2),(-4.,2.,1.9))
        pen(red,(1.,6.,.35),(6.,8.,1.8),(9.,7.,.3))

    # The small turn reads above the heart from the front. The second
    # bird breaks the tall pale shape on the back in walking view.
    bird(57.,39.,.76,-1.)
    bird(56.,342.,1.08,1.)
    stroke(tide,(18.,418.,.1),(53.,399.,2.2),(72.,401.,2.),
           (89.,410.,1.6),(100.,409.,.22))
    stroke(pine,(13.,424.,.2),(39.,412.,3.1),(57.,409.,2.8),
           (85.,418.,1.8),(97.,417.,.2))
    stroke(tide,(23.,430.,.2),(54.,419.,2.1),(76.,425.,.2))
    require(np.all(rgb[:,109:]==255.) and (rgb[:,:,0]<85.).sum()>700,"swallow pattern")
    data = png(rgb)
    doc=ch.doc
    base=doc["materials"][ch.prim("OuterGarment")["material"]]
    tex=doc["textures"][base["pbrMetallicRoughness"]["baseColorTexture"]["index"]]
    index=len(doc["textures"])
    doc["textures"].append(dict(sampler=tex["sampler"],source=len(doc["images"])))
    doc["images"].append(dict(mimeType="image/png",
                              bufferView=ch.view(np.frombuffer(data, dtype=np.uint8))))
    return dict(index=index)


def mount(ch, cloth):
    # Keep the imported armature and all its animation target indices.
    doc = ch.doc
    arm = next(n for n in doc["nodes"] if n["name"].endswith("_Armature"))
    lapel = next(i for i in arm["children"]
                 if doc["nodes"][i]["name"].endswith("_SongJiaolingLapel"))
    old = doc["nodes"][lapel]
    name = "SongRiverMantle"
    label = old["name"].removesuffix("SongJiaolingLapel")+name
    require("skin" in old and name not in ch.parts, "traveller rig")
    material = dict(name=name, doubleSided=True,
                    pbrMetallicRoughness=dict(metallicFactor=0., roughnessFactor=.78,
                                              baseColorTexture=swallows(ch)))
    mesh = dict(name=label, primitives=[dict(material=len(doc["materials"]))])
    arm["children"].append(len(doc["nodes"]))
    doc["nodes"].append(dict(name=label, mesh=len(doc["meshes"]), skin=old["skin"]))
    doc["materials"].append(material)
    doc["meshes"].append(mesh)
    ch.parts[name] = mesh
    cloth.put(ch, name)


def mantle(ch, skirt):
    cloth = Cloth()
    river_silk(ch)
    shoulder(ch, skirt, cloth)
    ties(skirt, cloth)
    mount(ch, cloth)
