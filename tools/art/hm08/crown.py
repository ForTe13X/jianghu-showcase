"""Sculpt the hairline and build wrapped headwear on the measured skulls."""
import numpy as np
from .cloth import Cloth
from .glb import ease, require, unit


def ring(theta, y, x, z, offset, rgb):
    x, y, z, alpha = np.broadcast_arrays(x, y, z, theta)
    p = np.stack((np.sin(alpha)*x, y, np.cos(alpha)*z+offset), axis=2)
    arc = np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=2), axis=0)
    uv = np.stack([alpha/np.pi, np.pad(arc, ((1, 0), (0, 0)))/164], axis=2)
    return p, uv, np.broadcast_to(rgb, p.shape)


def head_radius(ch, p, h):
    """Intersect the scalp along horizontal rays from inside the skull."""
    v = ch.attr("BodyMesh")
    t = ch.tri("BodyMesh")
    t = t[v[t, 1].max(1) >= h-78.]
    a, b, c = v[t].transpose(1, 0, 2)
    lo = v[t, 1].min(1)
    hi = v[t, 1].max(1)
    ray = p.reshape(-1, 3).copy()
    ray[:, 2] += 64.
    y = ray[:, 1].copy()
    ray[:, 1] = 0.
    depth = np.linalg.norm(ray, axis=1)
    ray /= depth[:, None]
    hits = np.full(len(y), -np.inf)
    def dot(x, y):
        return np.einsum("ij,ij->i", x, y)
    # Keep only the narrow band of triangles crossing this section.
    for j in range(0, len(y), 48):
        at = y[j:j+48, None]
        i, k = np.where((at >= lo) & (at <= hi))
        i += j
        o = -a[k].copy()
        o[:, 1] += y[i]
        o[:, 2] -= 64.
        u, w = b[k]-a[k], c[k]-a[k]
        cross = np.cross(ray[i], w)
        det = dot(cross, u)
        good = abs(det) > 1.e-7
        inv = 1./np.where(good, det, 1.)
        r = np.cross(o, u)
        beta = dot(o, cross)*inv
        gamma = dot(r, ray[i])*inv
        d = dot(w, r)*inv
        good &= (beta >= -1.e-7) & (gamma >= -1.e-7) & (beta+gamma <= 1.0000001)
        np.maximum.at(hits, i[good], d[good])
    valid = hits > 0.
    return depth.reshape(p.shape[:2]), np.where(valid, hits, np.nan).reshape(p.shape[:2])


def fit_scalp(ch, p, h, row, groove):
    # Turn the root under the skin. Where the ellipsoid cuts into
    # the occiput, keep the combed volume above the measured skull.
    d, skull = head_radius(ch, p, h)
    margin = 4.65 + 1.28*groove
    border = ease(.0, .057, row)
    measured = np.where(np.isfinite(skull), skull, d-margin)
    outward = np.maximum(d, measured+margin)
    target = measured - 1.57 + (outward-measured+1.57)*border
    ratio = target/d
    p[:, :, 0] *= ratio
    p[:, :, 2] = (p[:, :, 2]+64.)*ratio - 64.
    require(np.nanmin((target-skull)[3:]) > 1.4, "embedded scalp")
    require(np.nanmax((target-skull)[0]) < -.5, "exposed root")


def locks(ch, cloth, p, joint):
    # Tapered locks take their direction from the comb and their width
    # from arc length on the fitted mesh. Keep the whole groom in a
    # single opaque surface. The roots and tips die inside the cap.
    across = np.gradient(p, axis=1)
    across[:, 0] = across[:, -1] = (p[:, 1]-p[:, -2])*.5
    normal = unit(np.cross(across, np.gradient(p, axis=0)))
    stride = p.shape[1]-1
    count = 41 if ch.seller else 28
    side = np.array([-.97, -.32, .35, .97])[None, :]
    for i in range(count):
        start = (i+.33*np.sin(i*42.))*stride/count
        rows = np.arange(1, (13 if ch.seller else 21) - (i%3))
        u = np.linspace(0.,1.,len(rows))[:, None]
        angle = np.pi*(2.*start/stride-1.)
        col = start + 3.9*u.ravel()*np.sin(angle) + .46*np.sin(6.*u.ravel()+i*4.)
        index = np.floor(col).astype(int)
        k = (col-index)[:, None]
        def at(grid):
            return (1.-k)*grid[rows, index%stride] + k*grid[rows, (index+1)%stride]
        spine = at(p)
        n = unit(at(normal))
        b = unit(at(across))
        fade = ease(0.,.21,u)*ease(1.,.73,u)
        r = (1.+.77*np.sin(8.4*i)**2)*(.23+1.19*fade)
        if not ch.seller:
            r *= 2.08
        delta = .67*side**2
        rise = (1.64-delta)*fade - 1.44*(1.-fade)
        if not ch.seller:
            rise += (1.8-.8*side**2)*fade
        q = spine[:, None] + n[:, None]*rise[:, :, None]+b[:, None]*(r*side)[:, :, None]
        f = .44 + .39*np.sin(i*5.43)**2
        if ch.seller and 1.07 < abs(angle) < 1.86:
            f += .16
        shade = f*(.61+.37*fade-.39*side**2)
        uv = np.stack(np.broadcast_arrays(side, u), axis=2)
        cloth.add(q, joint, uv, shade[:, :, None]*[.98,.92,.9])


def feather(ch, cloth, p, joint, h):
    """Break the hard scalp edge with small tufts fitted to the skull.

    A tuft starts just inside skin, then curves into the combed volume.
    No transparent planes or extra draws. Use an angular sample of the
    actual fitted cap to keep the little arcs attached at the temples.
    """
    n = 27 if ch.seller else 41
    side = np.repeat([-1., 1.], n)
    i = np.arange(2*n)
    w = (i % n + .45 + .33*np.sin(i * 3.17 + .71))/n
    # Emphasise the fine roots in front of each ear and leave a
    # slightly asymmetric widow's peak at the centre of the brow.
    theta = side * ((.91 + .416*w) if ch.seller else (1.34 - 1.331*(1.-w)**1.4))
    across = p.shape[1]-1
    k = (theta / np.pi + 1.) * (.5 * across)
    j = np.floor(k).astype(int)
    k -= j
    edge = p[0, j] * (1.-k[:,None]) + p[0, j+1]*k[:,None]
    a = np.arctan2(edge[:,0], edge[:,2]+64.)
    u = np.linspace(0.,1.,7)[None,:]
    temple = ease(.74, 1.21, abs(theta))
    phase = i * 2.39996
    # A fine, sparsely sampled strand stepping out of the root turns
    # into dots in moving silhouettes. Work in tapered interleaved locks
    # and bury the entire ending under the actual comb at this angle.
    length = 1.68 + 1.48*np.sin(phase*.83)**2 + .91*temple
    anchor = p[4, j] * (1.-k[:,None]) + p[4, j+1]*k[:,None]
    start = edge[:,1,None] - length[:,None]
    height = start + u*(anchor[:,1,None] - start)
    sweep = side * (.023 + .012*np.sin(phase) + .006*temple)
    angle = (a[:,None] + (u-1.)*sweep[:,None]
             + .006*np.sin(phase[:,None]+u*4.2)*(1.-u))
    direction = np.stack([np.sin(angle), np.zeros_like(angle), np.cos(angle)], 2)
    centre = np.stack([0.*height, height, 0.*height-64.], 2)
    _, r = head_radius(ch, centre + 74.*direction, h)
    require(np.isfinite(r).all(), "groom off the skull")
    lift = np.interp(u,[0.,.22,.52,.74,1.],[-.42,.28,.58,1.14,1.23])
    tint = np.array([.49,1.,.57])[None,:,None]
    thick = (.67+.86*np.sin(phase*2.01)**2)[:,None]
    width = thick * (.047 + np.sin(.95*np.pi*u)**.74)
    flow = np.stack([np.cos(angle),0.*angle,-np.sin(angle)],2)
    density = .52 + .25*np.sin(phase*.81)**2
    for j in range(len(i)):
        sweep = width[j,:,None]*np.array([-.95,0.,.95])
        high = (r[j]+lift[0])[:,None] - width[j,:,None]*[.37,0.,.37]
        pts = centre[j,:,None] + direction[j,:,None]*high[:,:,None]
        pts += flow[j,:,None]*sweep[:,:,None]
        inside = anchor[j] - 1.73*direction[j,-1]
        fall = ease(.58, 1., u.T)[:, :, None]
        pts = pts*(1.-fall) + fall*(inside + flow[j,:,None]*sweep[:,:,None]*.44)
        uv = np.stack(np.broadcast_arrays([-.5,0.,.5], u.T),2)
        hue = density[j]*(1.19-.29*u.T)
        cloth.add(pts,joint,uv,tint*hue[:,:,None]*[.98,.90,.88])


def temples(ch, cloth, joint, h):
    """Broad strokes drawn down from the parting to the cheek.

    The outermost surface of the actual skull sets a minimum radius at
    every sample. Preserve a small root under the comb, then free the tip.
    Each stroke has an ink edge, two planes and a narrow, cool return.
    """
    # Height endpoints, arc of the centre from the brow (radians),
    # half-width on the skull and the lift of the folded ridge, mm.
    strokes = [
        (94., -44., [-.84, -.98, -1.20, -1.13, -1.17], 10., 14.5),
        (93., -33., [ .98, 1.07, 1.19, 1.12, 1.22], 9., 13.4),
        (86., -12., [-.26, -.61, -.94, -1.06, -.94], 13.2, 12.8),
        (92.,  -2., [ .56, .78, .95, 1.03, .94], 12., 13.8),
        (96.,  10., [ .21, -.02, -.48, -.81, -.855], 13.2, 16.8),
        (95.,  22., [ .17, .37, .67, .83, .80], 10.5, 17.7),
        (86.,  29., [ .135, -.048, -.24, -.332, -.485], 7.8, 18.9),
        (80.,  42., [ .08, .16, .35, .47, .49], 6.7, 13.6),
    ]
    along = np.linspace(0., 1., 29)[:, None]
    side = np.array([-1., -.89, -.62, -.39, -.22, -.14, .02, .34, .75, .94, 1.])[None, :]
    for i, (start, end, bends, width, high) in enumerate(strokes):
        y = start + (end - start) * along
        # Cubic interpolation through the guide. Height is monotone, so
        # a fine point cannot double back through the preceding section.
        a = np.asarray(bends)
        m = np.gradient(a)
        span = along * (len(a) - 1.)
        j = np.minimum(span.astype(int), len(a)-2)
        v = span-j
        arc = (a[j] + (a[j+1]-a[j])*v*v*(3.-2.*v)
               + v*(1.-v)*((1.-v)*m[j]-v*m[j+1]))
        taper = .019 + np.sin(np.pi * (.11+.89*along))**.69
        theta = arc + side * (width/89.) * taper
        radial = np.stack([np.sin(theta), 0.*theta, np.cos(theta)], 2)
        origin = np.stack([0.*y, h+y, 0.*y-64.], 2)
        _, bound = head_radius(ch, origin+radial*80., h)
        require(np.isfinite(bound).all(), "temple overhang left skull")
        # Keep the planar glints continuous as a lock approaches the ear.
        smooth = bound
        for _ in range(3):
            b = np.pad(smooth, ((1, 1), (1, 1)), mode="edge")
            smooth = np.maximum(bound, .25*(b[:-2,1:-1]+b[2:,1:-1]+b[1:-1,:-2]+b[1:-1,2:]))
        fade = ease(0., .295, along)
        lift = high * (.72+.28*np.sin(3.7*along)) + 3.*ease(.79, 1., along)
        ramp = (1. - np.abs(side+.07)*.90)*taper
        thickness = lift*(.64+.36*ramp)
        radius = smooth - .7 + fade*(thickness+.7)
        p = origin + radial * radius[:, :, None]
        require(np.max(np.abs(p[:,:,0]))<108., "wild temple lock")
        gleam = np.array([.15, .23, .53, .66, .98, .81, .56, .42, .37, .19, .11])
        shine = .79 + .17*np.cos(8.*along+.38*i)
        hue = np.array([.69, .85, 1.])
        col = (gleam*shine)[:, :, None]*hue
        uv = np.stack(np.broadcast_arrays(.5+.5*side, along),2)
        cloth.add(p, joint, uv, col, flip=True)


def scalp(ch, joint, h, *, sideburns: bool = False):
    # The hairline clears the ears, narrowing into the temples. Slight
    # variation across combed locks, continuous through the rear seam.
    ang = np.linspace(-np.pi, np.pi, 113)[None, :]
    a = abs(ang)
    line = np.interp(a, [0., .13, .34, .56, .74, .91, 1.02, 1.12, 1.19, 1.24, 1.30, 1.36,
                         1.43, 1.65, 1.82, 1.98, 2.21, 2.6, np.pi],
                     [56., 58., 59., 55., 49., 38., 29., 15., 1., -9., -11., 1.,
                      13., 18., 9., -11., -37., -52., -65.])
    if ch.seller:
        line -= 4.*np.clip(np.cos(ang), 0, 1)
    if sideburns:
        # Full sideburn & temple coverage extending cleanly under the official Futou rim (closes VIS-09 bald gap!)
        temple_ext = ease(.78, 1.06, a) * ease(1.52, 1.32, a)
        line -= 16.0 * temple_ext
        line -= 5.0 * np.clip(np.cos(ang), 0, 1)
    line += .87*np.sin(10*ang) + .58*np.sin(27*ang) + 1.16*np.sin(3*ang)
    row = np.array([0., .008, .023, .048, .076, .11, .16, .21, .26, .34,
                    .42, .5, .58, .65, .72, .78, .83, .87, .90, .93, .96,
                    .975, .987, .995, 1.])[:, None]
    height = 122. if sideburns else (124. if ch.seller else 127.)
    y = line + (height - line)*row
    # Dimensions derived from the transverse sections, including the nape.
    ys = [-72., -52., -25., 0., 22., 42., 60., 76., 90., 103., 114., 121., 124.]
    rx = np.interp(y*124./height, ys, [53, 64, 72, 76, 78, 79, 78, 73, 66, 57, 42, 26, 2])
    rz = np.interp(y*124./height, ys, [68, 81, 95, 107, 113, 113, 109, 103, 94, 79, 59, 36, 2])
    comb = ang + .32*row*np.sin(ang) + .038*np.sin(ang*3+row*6)
    groove = np.sin(comb*31.) + .55*np.cos(comb*48.+row)
    # Sink the edge, then turn it out over the forehead. Do not draw
    # a dark horizontal plane above the skin.
    border = (1.-ease(0., .08, row))
    # Fade the comb into the knot. At the crown, a single groove
    # used to cross most of the remaining ring, reversing triangles.
    groove *= ease(1., .97, row)
    depth = 2.7 - 9.3*border + .94*groove
    warm = ease(1.0, 1.46, a)*ease(2.3, 1.8, a)*ease(75, 5, y)
    shade = .51 + .18*groove + (.16*warm if ch.seller else .03*warm)
    c = Cloth()
    p, uv, color = ring(ang, h+y, rx+depth, rz+depth, -64.-6.*ease(62,124,y),
                        shade[:, :, None]*[.92, .90, .88])
    fit_scalp(ch, p, h, row, groove)
    c.add(p, joint, uv, color, seam=True)
    locks(ch, c, p, joint)
    feather(ch, c, p, joint, h)
    if not ch.seller and not sideburns:
        temples(ch, c, joint, h)
    if not ch.seller:
        material = ch.doc["materials"][ch.prim("SongHairCap")["material"]]
        material["pbrMetallicRoughness"].update(
            baseColorFactor=[.026, .028, .043, 1.], metallicFactor=0., roughnessFactor=.68)
    c.put(ch, "SongHairCap")


def silk(ch, name="RuanjiaoFutou"):
    """One repeating width of fine gauze, including the turned ribbon.

    The v coordinate of the wrapped section follows its pattern pieces.
    The two lappets sample the plain upper field. All maps use the same
    period at the rear seam and the costume mip filter in the client.
    """
    from .complexion import png

    doc = ch.doc
    mat = doc["materials"][ch.prim(name)["material"]]
    surface = mat["pbrMetallicRoughness"]
    side = 256
    t = (np.arange(side) + .5)/side
    u, v = np.meshgrid(t, t)
    tau = 2.*np.pi
    s = u+.0025*np.sin(tau*(v*2.+u))
    f = v+.0011*np.sin(tau*(4.*u-2.*v))
    # Warp and weft pass alternately over one another. Keep the
    # blue-black thread visible in grazed light on the crown.
    pick = .5+.5*np.cos(tau*(s*29.-f*33.))
    warp = np.cos(tau*(58.*s+.044*pick))
    weft = np.cos(tau*(66.*f+.07*warp))
    cross = warp*pick+weft*(1.-pick)
    gauze = np.sin(tau*(12.*s+7.*f))*np.cos(tau*(11.*s-8.*f))
    slub = np.cos(tau*(2.*s+11.*f)) * np.sin(tau*(s+6.*f))
    thread = .19*cross+.095*gauze+.065*slub
    ribbon = ease(.036, .065, v)*ease(.262, .226, v)
    n = np.minimum(abs(f-.066), abs(f-.222))
    stitch = np.exp(-(n/.0067)**2) * (.57+.43*np.cos(tau*(28.*u+14.*f)))
    seam = np.exp(-((n-.010)/.006)**2)
    # Small lozenges on the woven band facing, each with a plain heart.
    a = abs((s*12.+.5)%1.-.5)
    b = abs(f-.145)*8.
    lozenge = np.exp(-((a+b-.448)/.083)**2)
    edge = (.50+.32*np.cos(tau*(23.*u-13.*v)))*lozenge
    cloth = (1.+thread+.15*ribbon-.37*seam)[:, :, None]*[34.,42.,59.]
    dye = cloth+(stitch+.65*edge)[:, :, None]*[44.,37.,20.]
    h = .3*cross+.13*gauze+.16*slub+.72*stitch-.5*seam+.31*edge
    def derivative(axis):
        return (np.roll(h,-1,axis)-np.roll(h,1,axis))*.83
    normal = unit(np.dstack([-derivative(1), -derivative(0), np.ones_like(u)]))
    require(mat["name"].startswith("GLTF_Cap_"), "hat textile")
    maps = [(surface["baseColorTexture"], dye), (mat["normalTexture"], 127.5*(normal+1.))]
    for slot, pixels in maps:
        tex = doc["textures"][slot["index"]]
        image = doc["images"][tex["source"]]
        buf = np.frombuffer(png(pixels), dtype=np.uint8)
        image.update(bufferView=ch.view(buf), mimeType="image/png")


def futou(ch, joint, h):
    hat = Cloth()
    a = np.linspace(-np.pi, np.pi, 73)[None, :]
    # Folded band over two soft panels. Their join falls into a crease
    # at the crown. Dark silk at the turn, a finer selvedge on the wrap.
    profile = np.array([
        (38, 67, 93, .24), (36, 79, 113, .29), (36, 85, 119, .35),
        (38, 87, 122, .76), (41, 87, 122, .95), (43, 86, 121, .53),
        (48, 87, 122, .62), (56, 88, 122, .79), (60, 88, 121, .55),
        (62, 89, 121, .44), (65, 90, 122, .89), (68, 90, 122, .72),
        (70, 87, 119, .38), (72, 87, 117, .28), (74, 91, 118, .68),
        (82, 94, 119, .83), (98, 92, 115, .77), (117, 87, 109, .70),
        (132, 77, 100, .69), (144, 60, 81, .82), (150, 41, 61, .76),
        (151, 24, 40, .72), (150, 11, 23, .63), (148, 2, 4, .54),
        (147, .1, .1, .48)])
    y, rx, rz, col = profile.T[:, :, None]
    sweep = np.cos(a)*(1-ease(67, 146, y))
    cloth = ease(68, 104, y)
    ridge = np.cos(a*6+.025*y)+.37*np.cos(a*13-.02*y)
    centre = np.exp(-((rx*np.sin(a))/14.)**2)
    crown = ease(102, 148, y)
    # Let the two panels drape separately. The left side turns down
    # at the temple, with smaller gathers pleating into the binding.
    pleat = np.cos(21.*a-.086*y+1.9*np.sin(4.*a))
    seam = np.sin(2.*a+.3)*ease(72., 104., y)
    book = 1.9*pleat*ease(70., 84., y)*ease(123., 90., y)
    fold = (3.46*ridge-5.*centre+1.7*seam)*cloth + book
    p, uv, color = ring(a, h+y+11.8*sweep+1.48*np.sin(3*a+.12*y)-14.*centre*crown,
                        rx+fold, rz+fold, -66.-9.5*cloth+seam*2.1,
                        (col+.049*ridge-.14*centre*cloth)[:, :, None]*[.83, .87, .99])
    p[:, :, 1] += .51*np.sin(5.*a+.085*y) + 4.4*seam
    # Four repeats around the head. Face of the wrap runs from
    # v=0.04 (lower piping) to v=0.25 (top stitched fold).
    uv[:, :, 0] = a*(2./np.pi)
    uv[:14, :, 1] = np.array([0., .011, .018, .038, .061, .075, .103,
                               .167, .195, .206, .225, .243, .257, .273])[:, None]
    uv[14:, :, 1] = np.linspace(.286, .988, len(profile)-14)[:, None]
    hat.add(p, joint, uv, color, seam=True)
    for side in (-1., 1.):
        # Cloth tails emerging from inside the folded wrap at the nape.
        y = np.linspace(0., 1., 16)[:, None]
        u = np.linspace(-1., 1., 8)[None, :]
        x = side*(39+26*y+np.sin(y*4)*6)+u*(16.+6.*y)
        z = -163.-30.*np.sin(2.08*y)+8.*side*u + 3.*np.sin(u*4.+y*3.1)
        p = np.stack([x, h+44.-y*(128.+9.*side)+u*(side*y*6.), z], axis=2)
        uv = np.stack([np.broadcast_to(u*.12, x.shape), np.broadcast_to(.296+.69*y, x.shape)], axis=2)
        hat.add(p, joint, uv, (.61+.26*np.cos(u*4.5))[:, :, None]*[.86, .9, 1.])
    hat.put(ch, "RuanjiaoFutou")
    silk(ch)


def tied_locks(knot, joint, h):
    """Two folded locks sweep out of the high knot and past the nape.

    Keep them on the head and away from the collar. The longer tip
    breaks toward the free shoulder. Each lock has its own closed
    section, dark underside and one continuous, narrow highlight.
    """
    paths = (
        [[4, 151, -84], [8, 161, -123], [11, 149, -153],
         [19, 106, -185], [43, 42, -204], [57, -33, -211], [83, -84, -219]],
        [[-16, 151, -83], [-20, 155, -129], [-24, 129, -162],
         [-19, 89, -189], [-1, 35, -209], [10, -21, -214], [31, -63, -204]],
    )
    t = np.linspace(0., 1., 35)[:, None]
    a = np.linspace(-np.pi, np.pi, 15)[None, :]
    for i, nodes in enumerate(paths):
        controls = np.array(nodes, float)
        slope = np.gradient(controls, axis=0)
        s = t*(len(nodes)-1)
        k = np.minimum(s[:, 0].astype(int), len(nodes)-2)
        f = s-k[:, None]
        guide = (controls[k] + (controls[k+1]-controls[k])*(3.-2.*f)*f*f
                 + f*(1.-f)*((1.-f)*slope[k]-f*slope[k+1]))
        guide[:, 1] += h
        tangent = unit(np.gradient(guide, axis=0))
        x = unit(np.array([1., 0., 0.]) - tangent*tangent[:, :1])
        y = np.cross(tangent, x)
        angle = a + .31*np.sin(3.6*t-.39*i) - .21
        ridge = .048*np.cos(4.*a+.39*i)+.017*np.sin(7.*a)
        curve = np.linspace(0., 1., 7)
        radii = [9., 14., 17., 19., 21., 14., .32] if i == 0 else [7., 10., 12., 13., 14., 8., .21]
        width = np.interp(t, curve, radii)
        radius = width*(1.+ridge)
        across = np.cos(angle)*radius
        under = np.sin(angle)*radius*(.70-.24*t)
        p = (guide[:, None, :] + x[:, None, :]*across[:, :, None]
             + y[:, None, :]*under[:, :, None])
        uv = np.stack(np.broadcast_arrays(.5+.5*a/np.pi, t), axis=2)
        light = .47 - .24*np.sin(a) + .14*np.cos(4.*a+.39*i)
        face = np.exp(-((a+1.04)/.32)**2)
        light = (.85+.18*np.sin(9.*t+.59*i))*(light+.50*face)
        tint = np.clip(light, .13, .99)[:, :, None]*[.62, .81, 1.]
        knot.add(p, joint, uv, tint, seam=True)


def trailing(ch):
    """Bend each free length by rotating the strand segments in order."""
    name = "Topknot"
    p, n = ch.attr(name), ch.attr(name, "NORMAL")
    mesh = ch.parts[name]
    fixed = 12*65
    hair = p[fixed:].reshape(2, 35, 15, 3)
    normal = n[fixed:].reshape(hair.shape)
    guide = hair[:, :, :-1].mean(2)
    segments = np.diff(guide, axis=1)
    t = np.linspace(0., 1., 35)[None, :]
    arch = ease(.25, 1., t)*np.array([1., .78])[:, None]
    keys = ("LockLeft", "LockRight", "LockLift")
    targets = []
    for axis, angle in ((2, -.265), (2, .265), (0, .18)):
        # A fixed crown and nape keep the pin and the knot in place.
        # Rotate each ring's normal with the section to keep the ridges.
        def turn(v, weight):
            result = v.copy()
            i, j = (axis+1)%3, (axis+2)%3
            s = np.sin(angle*weight)
            c = np.cos(angle*weight)
            result[..., i] = c*v[..., i] - s*v[..., j]
            result[..., j] = s*v[..., i] + c*v[..., j]
            return result
        tangent = turn(segments, (arch[:, :-1]+arch[:, 1:])*.5)
        offset = np.cumsum(tangent-segments, axis=1)
        centre = guide.copy()
        centre[:, 1:] += offset
        local = hair-guide[:, :, None]
        moved = turn(local, arch[:, :, None]) + centre[:, :, None]
        dn = turn(normal, arch[:, :, None])-normal
        dp = moved-hair
        dp[:, :9] = 0.
        dn[:, :9] = 0.
        def keyed(value):
            out = np.zeros_like(p)
            out[fixed:] = value.reshape(-1, 3)
            return ch.morph(out)
        targets.append(dict(POSITION=keyed(.001*dp), NORMAL=keyed(dn)))
    ch.prim(name)["targets"] = targets
    mesh["weights"] = [0.]*len(keys)
    mesh.setdefault("extras", {})["targetNames"] = list(keys)


def bun(ch, joint, h):
    # Hide the sculpted ends inside the existing brocade band. The jade
    # pin crosses the same axis. No transform offsets at runtime.
    a = np.linspace(-np.pi, np.pi, 65)[None, :]
    rows = np.array([(94, 23), (107, 36), (126, 38), (137, 36),
                     (142, 40), (150, 41), (160, 39), (170, 33),
                     (178, 25), (182, 16), (184, 6), (184, .3)])
    y, radius = rows.T[:, :, None]
    twist = a+.023*y
    fold = np.cos(twist*11.) + .46*np.sin(twist*21)
    scale = np.minimum(1., radius/14.)
    p, uv, color = ring(a, h+y, radius+scale*fold, radius*1.09+scale*fold,
                        -61. - 6.*ease(144, 174, y), (.68+.19*fold)[:, :, None]*[.91, .88, .9])
    knot = Cloth()
    knot.add(p, joint, uv, color, seam=True)
    tied_locks(knot, joint, h)
    knot.put(ch, "Topknot")
    trailing(ch)
    # A chased rim holds the gathered coil above the scalp. Match the
    # head-space axis of the pin and bury its central section in hair.
    strip = Cloth()
    profile = np.array([(121.,32.,.20), (122.,43.,.62), (123.,46.,.82),
                        (125.,46.,.96), (126.,45.,.48), (127.,44.,.28),
                        (128.,44.,.54), (136.,44.,.53), (137.,44.,.32),
                        (138.,44.,.62), (139.,45.,1.), (141.,45.,.88),
                        (142.,44.,.45), (142.,38.,.34), (140.,31.,.21)])
    y,r,gold = profile.T[:, :, None]
    fret = np.sin(8.*a+.52*y)*np.sin(8.*a-.52*y)
    motif = .51*fret*ease(126., 129., y)*ease(139., 135., y)
    p, uv, col = ring(a,h+y,r+motif,(r+motif)*1.068,-63.,
                      (gold+.37*motif)[:, :, None]*[.99,.91,.87])
    strip.add(p,joint,uv,col,seam=True)
    strip.put(ch,"CrownBand")
    pin = ch.attr("JadePin")+[0., 11., -41.]
    ch.set_attr("JadePin", "POSITION", pin*.001)


def scholar(ch):
    """Tailor a folded scholar's cloth on the actual Su armature.

    The high rear panel slopes toward the brow. Two shallow seams draw
    the fabric over the knot. Keep the bound edge outside the coiffure,
    with the dark return tucked into it. No rigid slab across the nape.
    """
    require(ch.role == "scholar_su", "wrong head for this pattern")
    joint = np.eye(27)[ch.bones.index("Head")]
    h = 1643.5  # halfway between the extrema of Su's two eyes
    scalp(ch, joint, h)
    a = np.linspace(-np.pi, np.pi, 73)[None, :]
    y, rx, rz, value = np.array([
        (47, 69, 91, .34), (44, 83, 115, .37),
        (43, 88, 121, .46), (45, 90, 124, .92),
        (47, 90, 124, .98), (49, 89, 123, .64),
        (53, 90, 124, .69), (65, 90, 122, .89),
        (70, 89, 121, .54), (73, 89, 122, .66),
        (76, 90, 123, .97), (79, 89, 121, .69),
        (81, 87, 118, .37), (83, 86, 117, .28),
        (87, 87, 118, .64), (98, 88, 115, .81),
        (116, 86, 106, .91), (142, 80, 98, .89),
        (159, 74, 89, .85), (170, 65, 78, .76),
        (178, 52, 65, .85), (182, 37, 48, .82),
        (184, 19, 25, .94), (185, 8, 11, .93),
        (185, 1, 1, .89)
    ]).T[:, :, None]
    x, z = np.sin(a), np.cos(a)
    tight = ease(20., 61., rx)
    rise = ease(82., 164., y)
    edge = 11.6*z + 2.7*np.sin(a*3. + .5)
    fold = (1. + .44*np.sin(y*.064+2.*a)) * np.sin(7.*a-.006*y)
    cross = np.exp(-((np.abs(x)-.59)/.088)**2)
    gather = 1.3*np.sin(17.*a+.018*y) + .84*np.sin(28.*a-.040*y)
    warp = (2.6*fold - 3.1*cross + gather*ease(157., 105., y))*ease(83., 112., y)
    roll = (.52+1.36*rise)*np.cos(2.*a+.019*y)
    lift = edge*(1.-rise) + rise*(-10.*z+3.6*x+roll)
    p, uv, colors = ring(a, h+y+lift*tight, rx+warp*tight, rz+warp*tight,
                          -65.-17.*rise, (value-.11*cross+.049*fold)[:, :, None]*[.90, .91, .98])
    p[:, :, 0] -= 6.*rise
    uv[:, :, 0] = a*(2./np.pi)
    uv[:14, :, 1] = np.array([0., .012, .031, .050, .069, .083, .103,
                                .16, .192, .211, .225, .239, .25, .268])[:, None]
    uv[14:, :, 1] = np.linspace(.278, .99, len(y)-14)[:, None]
    cap = Cloth()
    cap.add(p, joint, uv, colors, seam=True)
    cap.put(ch, "DongpoJin")
    silk(ch, "DongpoJin")


def constable(ch):
    """Build full matte skull & extended sideburn coverage cleanly tucked under Zhan's Futou."""
    require(ch.role == "constable_zhan", "wrong head for constable scalp")
    joint = np.eye(27)[ch.bones.index("Head")]
    h = 1710.6  # exact midpoint between Zhan's left/right eyes
    scalp(ch, joint, h, sideburns=True)


def crown(ch):
    h = 1600. if ch.seller else 1673.
    joint = np.eye(27)[ch.bones.index("Head")]
    scalp(ch, joint, h)
    (futou if ch.seller else bun)(ch, joint, h)
