"""Bake the actors' complexion in the bind pose. Face features follow the
original skin topology through the ten facial shapes. No camera, playback
state, stochastic sampler or new material slot is involved.
"""
import struct
import zlib

import numpy as np
from .glb import ease, require, unit

SIDE = 512
SPAN = (196., 283.)
TOP = 68.


def png(surface):
    """A fixed RGB8 image. No metadata or optional image library."""
    def chunk(kind, data):
        return (struct.pack(">I", len(data)) + kind + data +
                struct.pack(">I", zlib.crc32(kind + data)))

    h, w, c = surface.shape
    require(0 < w <= SIDE and 0 < h <= SIDE and c == 3 and np.isfinite(surface).all(), "surface")
    data = np.rint(np.clip(surface, 0., 255.)).astype(np.uint8)
    # The PNG Sub filter works well on the shallow tonal gradients.
    data[:, 1:] -= data[:, :-1].copy()
    lines = b"".join(b"\x01" + row.tobytes() for row in data)
    return (b"\x89PNG\r\n\x1a\n" +
            chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) +
            chunk(b"IDAT", zlib.compress(lines, 4)) + chunk(b"IEND", b""))


def palm_atlas(albedo, normal, rough, scale, seller):
    """In hand space, the crease lies across the four metacarpals.
    Both hands and both faces of a hand use its own mirrored projection.
    The occlusion and the dorsal relief on the mesh distinguish the sides.
    """
    rows = np.flatnonzero((scale > .714) & (scale < .916))
    u, v = np.meshgrid(scale, scale[rows])
    x = (np.minimum(u, 1.-u) - .238)*342.
    y = (v - .742)*810.
    mask = (ease(-13., 8., y)*ease(132., 115., y)*
            ease(70., 49., abs(x)))
    age = 1. if seller else .8
    colour = np.zeros((*x.shape, 3))
    height = np.zeros_like(x)
    oil = np.zeros_like(x)

    # The index knuckle is higher than the little finger. The bands
    # align with the knuckles even after relaxing or closing the hand.
    for i, (along, end) in enumerate([(23.,111.), (-3.,113.), (-26.,103.), (-45.,88.)]):
        s = (along*(.46+.0051*y) + 2.4*np.sin(.036*y+i) - x)
        fold = y - end + .021*s*s
        warm = np.exp(-(s/11.)**2-((fold+7.)/18.)**2)
        colour += warm[:, :, None]*[10., -12., -11.]
        bend = np.exp(-(s/9.)**2)
        for j, offset in enumerate([-.6, -5.2, -8.6]):
            line = fold - offset + .57*np.sin(.61*x+i+.4*j)
            width = 1.12 + .32*(j==0)
            k = bend*age*(1.-.21*j)
            fine = k*np.exp(-(line/width)**2)
            rise = k*np.exp(-((line+2.1)/1.6)**2)
            height += -.245*fine + .104*rise
            colour += fine[:, :, None]*[-33., -25., -20.]
            oil += .061*fine
        valley = (ease(6., 50., y)*ease(end-6., end-25., y)*
                  np.exp(-((s-6.)/4.2)**2))
        colour += valley[:, :, None]*[-11., -7., -6.]
        height -= .23*valley
    # Short transverse folds above the wrist. Edge effects disappear
    # into a neutral border before either the sleeve or the nail beds.
    for k, offset in enumerate([.4, 7.8, 13.]):
        line = y - offset - .91*np.sin(.22*x+k) + .0031*x*x
        t = np.exp(-(x/28.)**2 - (line/1.6)**2)
        height -= .18*t
        colour += t[:, :, None]*[-24., -19., -13.]
    # Cool veins showing through on the broad planes.
    for dx, dy, sign in [(-11., 40., .21),(21.,57.,-.35),(-6.,77.,.46)]:
        k = (x - dx - sign*(y-dy) + 2.1*np.sin(.107*y+sign*11.) +
             .56*np.cos(.26*y+sign))
        t = np.exp(-(k/2.02)**2 - ((y-dy)/30.)**2)
        colour += t[:, :, None]*[-12.5, -3.6, -1.2]
        height += .13*t
    # Follow the whorl of skin over the pads instead of engraving
    # one repeat across every phalanx.
    twist = np.sin(x*.43+y*.21+1.24*np.cos(.35*y))
    grain = .6*np.cos(1.43*x+.94*y+1.9*twist)*np.sin(1.42*y-.21*x)
    grain += .4*np.cos(.78*x-1.51*y+.97*np.sin(.58*x))*np.sin(x-.67*twist)
    height += .045*grain
    colour += grain[:, :, None]*[5., 4., 3.6]
    albedo[rows] += colour*mask[:, :, None]
    rough[rows] = np.clip(rough[rows]+(oil+.033*grain)*mask, .32, .69)
    dv, du = np.gradient(height*mask, 810./SIDE, 342./SIDE)
    normal[rows] = unit(np.dstack([-du*3.3, -dv*3.3, np.ones_like(x)]))


def digits(albedo, normal, rough, scale, seller):
    """A mirrored 32-texel strip. One shared longitudinal map for all ten nails."""
    rows = np.flatnonzero(scale > .916)
    u, v = np.meshgrid(scale, scale[rows])
    s = (np.minimum(u, 1.-u)-.024)/.443
    radial = (v-.957)/.031
    visible = ease(.01, .17, s)*ease(-1.33, -1., radial)
    back = ease(-.08, .64, radial)
    palm = ease(-.27, -.83, radial)

    # Two skin creases toward the palm, narrower wrinkles over the
    # joint on the back. They travel with the interphalangeal pivots.
    pigment = np.zeros((*u.shape, 3))
    height = np.zeros_like(u)
    oil = np.zeros_like(u)
    variation = np.sin(s*323.+radial*2.)*np.cos(s*43. + radial*9.)
    pigment += variation[:, :, None]*[2.1, 1.7, 1.4]
    wear = 1. if seller else .76
    for joint in (.308, .638):
        d = s-joint-.012*(1.-np.clip(abs(radial), 0., 1.))**2
        joint_color = np.exp(-(d/.087)**2)*(.32+.68*back)
        tight = np.exp(-(d/.012)**2) + .47*np.exp(-((d+.024)/.009)**2)
        line = tight*(palm + .60*back)*wear
        raised = np.exp(-((d-.019)/.021)**2)*(back+.2)
        pigment += joint_color[:, :, None]*[6., -7., -4.]
        pigment += line[:, :, None]*[-36., -32., -25.]
        pigment += raised[:, :, None]*[11., 10., 7.]
        height += .066*raised - .126*line
        oil += .052*line
    # Model the rounded boundary on the dorsal side in the two
    # intrinsic coordinates. Keep the quick translucent and a distinct
    # pale edge where the plate separates from the pad.
    d = (s-.832)/.109
    margin = radial - .593 - .348*d**4 - .018*np.cos(d*4.)
    bed = ease(-.071, .038, margin)*back
    rim = np.exp(-((margin+.057)/.066)**2)*back
    edge = ease(.50, .76, d)*bed
    moon = ease(-.40, -.77, d)*ease(.69, .98, radial)*bed
    pigment += bed[:, :, None]*[24., 10., 16.]
    pigment += edge[:, :, None]*[36., 53., 54.]
    pigment += moon[:, :, None]*[9., 25., 25.]
    pigment -= rim[:, :, None]*[36., 30., 23.]
    height += .162*bed - .062*rim + .008*variation
    oil -= .218*bed - .078*edge
    albedo[rows] += pigment*visible[:, :, None]
    rough[rows] = np.clip(rough[rows]+oil*visible, .27, .7)
    # U follows the digit. Only use longitudinal gradients as the
    # cosine reverses orientation between the sides of the nail.
    du = np.gradient(height*visible, .30, axis=1)
    normal[rows] = unit(np.dstack([-du*2.65, np.zeros_like(s), np.ones_like(s)]))


def artwork(seller):
    scale = (np.arange(SIDE) + .5)/SIDE
    x, y = np.meshgrid((scale-.5)*SPAN[0], TOP-scale*SPAN[1])
    a = abs(x)
    pigment = np.zeros((*x.shape, 3))
    relief = np.zeros_like(x)

    def spot(dx, dy, w, h):
        return np.exp(-((a-dx)/w)**2 - ((y-dy)/h)**2)

    def tone(mask, rgb, rise=0.):
        pigment[:] += mask[:, :, None]*rgb
        if rise:
            relief[:] += rise*mask

    # Slightly different warmth in brow, cheek and shaved jaw. Keep
    # direct and specular light out of the painted surface.
    tone(spot(8., 42., 62., 30.), (10, 10, 6))
    tone(spot(45., -33.-x*.06, 25., 24.), (19, -18, -14) if seller else (16, -10, -10))
    # The planes read across a conversation. Keep their borders soft
    # enough to survive downsampling on the street. Break the hard
    # horizontal highlight under the eye into a warmer cheekbone.
    plane = ease(-37., -28., y+.18*(a-34.))*ease(-7., -17., y)
    plane *= ease(19., 32., a)*ease(65., 53., a)
    tone(plane, (11, 6, 2) if seller else (14, 7, 4))
    tone(spot(35., -33.+.16*x, 29., 18.), (9, -1, -1))
    tone(spot(24., 31.+.18*x, 44., 15.), (6, 4, 4))
    tone(spot(62., 10., 16., 34.), (-14, -11, -7))
    # A cooler hollow under the cheekbone. Preserve an irregular edge
    # near the ear and a distinct plane over each side of the mouth.
    tone(spot(56., -57.+.26*(a-43.)+.031*x, 19., 13.), (-14, -10, -6))
    tone(spot(17., -57., 11., 9.), (6, 4, 2))
    # Keep the jaw as one shape. A firmer half-tone under the cheek
    # separates it from the mouth without tracing a line around the nose.
    cheek = y + 44. - .28*(a-34.) + .028*x
    turn = ease(2., -3., cheek)*ease(-35., -13., cheek)
    turn *= ease(19., 39., a)*ease(68., 54., a)
    tone(turn, (-15, -11, -4))
    tone(spot(31., -73.+.06*x, 5., 13.), (-6, -5, -4))
    tone(spot(8., -101., 56., 34.), (-24, -13, -6) if seller else (-14, -8, -4))
    tone(spot(2., -108., 18., 11.), (10, 9, 8))
    tone(spot(0., -44., 21., 14.), (12, -5, -4))
    tone(spot(0., -21., 7., 21.), (7, 6, 5))
    tone(spot(12.7, -47.+.22*(a-13.), 4.6, 1.65), (-46, -37, -25), -.18)
    tone(spot(3., -53., 15., 3.7), (-13, -14, -12))

    # Lower rim, inner canthus and folded upper lid. All distances
    # relative to the actual open lid in millimetres.
    eye = 31. if seller else 33.
    dx = a-eye
    tilt = .094*dx + .009*x
    tone(spot(eye, tilt+2., 20., 14.), (-26, -23, -17))
    tone(spot(eye, 18.+.086*dx, 24., 5.), (-32, -26, -19))
    tone(spot(eye+1., -12.+tilt, 20., 6.), (-8, -9, -6))
    tone(spot(eye-12., -2.4, 3., 3.1), (13, -14, -6))
    arc = 1. - (dx/12.6)**2
    top = 3.98*arc + tilt
    bottom = -3.35*arc + tilt - 1.73
    tone(spot(eye, top, 12., 2.), (-76, -67, -52))
    # Give the upper lid a brush tip toward the temple. This mark is
    # on the face itself and deforms with a squint, a smile or a blink.
    flick = .42*(dx-11.) + tilt + .032*(dx-10.)**2
    pen = ease(7., 11., dx)*ease(19., 13., dx)
    width = 1.78-.84*ease(11., 18., dx)
    tone(pen*np.exp(-((y-flick)/width)**2), (-84, -71, -53))
    # An ink turn at the outside corner, separate from the fine lashes.
    ink = (ease(4., 10., dx)*ease(19., 12., dx)
           * np.exp(-((y - tilt - .35*(dx-10.))/1.6)**2))
    tone(ink, (-69, -45, -35))
    tone(spot(eye-1., bottom, 11., 1.1), (-17, -26, -20))
    tone(spot(eye, bottom-1.56, 9.1, .92), (16, 13, 7), .11)
    tone(spot(eye, top+3.9, 12.1, .92), (-25, -19, -17), -.15)
    tone(spot(eye, top+5.4, 11., .84), (7, 5, 3), .075)

    # Compression at the smile fold and temple. Leave room for the
    # smile itself, which raises the corners several millimetres.
    line = 19. - .66*(y+48.) - .005*(y+48.)**2
    wear = .76 if seller else .21
    fold = np.exp(-((a-line)/2.1)**2 - ((y+64.)/19.)**2)
    tone(wear*fold, (-22, -18, -12), -.19)
    cheek = np.exp(-((a-line-4.1)/4.8)**2 - ((y+55.+x*.076)/16.)**2)
    tone(wear*cheek, (4, 3, 2), .14)
    tone(wear*spot(26., -45., 13., 13.), (6, 5, 2))
    for j in range(3):
        track = (a-43.)*(.18-j*.36) - 1.55*j + .47*np.cos(x*.65+j)
        tone(wear*spot(49., track, 6.3, .68), (-24, -21, -16), -.21)
        crease = 30.+j*5.7 + 1.28*np.sin(x*.12+j*.53)+.43*np.sin(x*.47)
        tone(wear*spot(0., crease, 30., .84), (-10, -8, -6), -.063)
    lid = -11.5+.013*(dx+1.8)**2+.12*dx
    tone(wear*spot(eye, lid, 14., 1.12), (-20, -15, -10), -.14)

    # A bow above the lip and a shadow under the lower vermilion.
    seam = (-78. if seller else -80.)-.49*np.cos(x*.34)
    upper = seam+4.1+1.5*np.exp(-((a-7.)/3.6)**2)
    tone(spot(2.1, seam+12., 3., 5.4), (-11, -10, -8))
    taper = ease(27., 19., a)
    tone(taper*spot(7., upper, 17., 4.7), (-18, -50, -35))
    tone(taper*spot(0., seam-4.5, 20., 5.8), (12, -40, -24))
    ridges = np.sin(2.53*x+.21*y+.7*np.sin(x*1.08))
    tone(taper*spot(1., seam-4.1, 21., 4.8)*ridges, (5, 4, 3), .054)
    tone(spot(2., seam, 21., 1.67), (-66, -52, -38))
    tone(spot(22., seam+.4, 4., 3.), (-44, -35, -24))
    tone(spot(0., seam-14., 15., 4.1), (-21, -15, -12))

    # Bound, analytic frequency bands. Avoid harsh isolated pores that
    # shimmer as a cheek passes the subpixel threshold.
    warp = np.sin(.39*x+.21*y+.89*np.cos(.47*y+.12*x))
    mottle = .62*np.sin(.75*x+1.24*warp)*np.sin(.53*y+.37*x)
    mottle += .38*np.cos(.31*x-.66*y+1.37*np.sin(.28*y))*np.cos(.63*y+.36*warp)
    grain = np.cos(3.89*x+.97*y+1.21*np.sin(.78*x+1.64*y))*np.sin(3.63*y-2.17*x+warp)
    tone(mottle, (.86, .88, .66), .007)
    tone(grain, (.41, .32, .29), .004)
    flush = spot(42., -32., 23., 22.) + .53*spot(6., -48., 14., 7.)
    tone(flush*(.68+.35*mottle+.19*warp), (6., -3., -2.))
    tone(spot(27., -12., 15., 6.)*(1.+.16*warp), (-4, -3, 1))
    if seller:
        tone(spot(32., -105., 34., 18.)*np.maximum(0., grain)**3, (-34, -27, -22), -.058)
        for u, v, r in [(49, -24, .96), (-45, -31, .72), (17, 34, .62), (41, -19, .54)]:
            tone(np.exp(-((x-u)**2 + (y-v)**2)/r**2), (-42, -33, -27), .062)
    # The border stays neutral. The rest of the body and the back of
    # the skull sample it and receive pigment from the vertex field.
    fade = ease(92., 64., a)*ease(66., 51., y)*ease(-125., -116., y)
    base = [198., 143., 110.] if seller else [216., 167., 137.]
    albedo = base + pigment*fade[:, :, None]
    # Apply the same relief filter as the existing jacket and facing.
    # Leave headroom for its 0.21 slope attenuation on import.
    dv, du = np.gradient(relief*fade, SPAN[1]/SIDE, SPAN[0]/SIDE)
    n = unit(np.dstack([-du*3.4, -dv*3.4, np.ones_like(x)]))
    # The lacquer of the lip and the oily T-zone should turn with the
    # key. Occlusion is already carried by the skin's vertex field.
    rough = .661 + .008*mottle + .004*grain
    rough -= .083*spot(1., -31., 13., 28.) + .042*spot(0., 29., 38., 18.)
    rough -= .062*spot(43., -26., 23., 13.) + .046*spot(22., -92., 20., 18.)
    rough -= .191*spot(6., seam-5., 16., 5.)
    rough -= .069*spot(eye, bottom-1.6, 13., 2.)
    rough -= .281*spot(eye-1., bottom-.44, 10.6, .63)
    rough -= .13*spot(eye-12., -2.4, 2.6, 2.2)
    rough += .057*wear*fold
    rough = .59 + (np.clip(rough, .33, .72) - .59)*fade
    palm_atlas(albedo, n, rough, scale, seller)
    digits(albedo, n, rough, scale, seller)
    # glTF G = perceptual roughness, B = metallic. R remains neutral.
    maps = np.dstack([np.ones_like(x), rough, np.zeros_like(x)])
    return png(albedo), png((n+1.)*127.5), png(255.*maps)


def occlusion(p, n, area):
    # First-bounce disk form factors at the mouth, ears, finger
    # webbing and under each knuckle. Work a cell at a time. Adjacent
    # pure tangent faces contribute zero. Cull over 28 mm away.
    cell = np.floor(p/28.).astype(int)
    cells, groups = np.unique(cell, axis=0, return_inverse=True)
    shade = np.ones(len(p))
    through = np.full(len(p), 28.)
    curvature = np.zeros(len(p))
    for i, centre in enumerate(cells):
        sources = np.flatnonzero((abs(cell-centre) <= 1).all(1))
        for target in np.array_split(np.flatnonzero(groups.ravel() == i),
                                     1+np.count_nonzero(groups == i)//64):
            if not len(target):
                continue
            ray = p[sources][None] - p[target][:, None]
            r2 = np.einsum("ijk,ijk->ij", ray, ray)
            a, b = np.where((r2 > .64) & (r2 < 28.**2))
            q = sources[b]
            d = ray[a, b]
            r = r2[a, b]
            u = np.maximum(0., np.einsum("ij,ij->i", n[target[a]], d))
            v = np.maximum(0., -np.einsum("ij,ij->i", n[q], d))
            cover = area[q]/(np.pi*r + area[q])
            radius = np.sqrt(r)
            energy = u*v*cover/r * ease(28., 12., radius)
            blocked = np.bincount(a, weights=energy, minlength=len(target))
            shade[target] = np.clip(1. - .71*blocked, .43, 1.)
            # Back-facing surface elements inside a narrow inward cone.
            # This is a local approximation on the rest mesh. Unpaired
            # samples are kept opaque (lips, seams and open boundaries).
            inv = 1. / radius
            normal = n[target[a]]
            along = -np.einsum("ij,ij->i", normal, d)*inv
            exit_cos = np.einsum("ij,ij->i", n[q], d)*inv
            mutual = np.einsum("ij,ij->i", normal, n[q])
            pair = ease(.67, .93, along)*ease(.32, .84, exit_cos)*ease(-.21, -.87, mutual)
            pair *= ease(.8, 2.8, radius)*cover

            def gather(values):
                return np.bincount(a, weights=values, minlength=len(target))

            energy_in = gather(pair)
            mm = gather(radius*pair)/np.maximum(energy_in, 1.e-7)
            reliable = ease(.006, .124, energy_in)
            through[target] = 28. - reliable*(28. - np.clip(mm, 2.5, 28.))
            # Normal change per mm on the same side of the fold. Weigh
            # by surface area so a dense eyelid loop doesn't dominate.
            weight = area[q]*ease(.43, .89, mutual)*ease(16., 6., radius)
            inv_radius = np.einsum("ij,ij->i", d, n[q]-normal) / r
            convex = gather(weight*np.clip(inv_radius, 0., .24))
            curvature[target] = convex/np.maximum(gather(weight), 1.e-7)
    return shade, through, curvature


def root_shade(ch, p):
    """Scatter the roots' colour across the scalp under the combed edge.
    The first ring is the sunk line on the fitted crown. Measure from it
    around the skull instead of extending the frontal face projection
    over the temple and ear. No new texture or transparent strands.
    """
    edge = ch.attr("SongHairCap")[:113]
    angle = np.arctan2(edge[:, 0], edge[:, 2]+64.)
    angle[[0, -1]] = [-np.pi, np.pi]
    require(np.all(np.diff(angle) > 0.), "turned root")
    a = np.arctan2(p[:, 0], p[:, 2]+64.)
    # Normal distance in the tangent plane. The edge is nearly vertical
    # on the temples and nearly horizontal at the top of the forehead.
    y = np.interp(a, angle, edge[:, 1])
    slope = np.interp(a, angle, np.gradient(edge[:, 1], angle)) / 83.
    gap = (p[:, 1]-y)/np.hypot(slope, 1.)
    pigment = ease(-8.6, 2.3, gap)*ease(1.49, 1.29, abs(a))
    tint = pigment*ease(-60., -39., p[:, 2])
    # Catch a moved ring or a different skull before tinting the eyes.
    face = (abs(p[:, 0]) < 49.) & (p[:, 1] < (1620. if ch.seller else 1693.))
    require(tint[face].max() < .05 and 100 < np.count_nonzero(tint > .1) < 310,
            "root projection escaped the fitted hairline")
    return tint


def tissue(ch, p, n, line, fingers):
    x, y, z = p.T
    color = np.ones_like(p)
    triangles = ch.tri("BodyMesh")
    a, b, c = p[triangles].transpose(1, 0, 2)
    size = np.linalg.norm(np.cross(b-a, c-a), axis=1)/6.
    area = np.bincount(triangles.ravel(), np.repeat(size, 3), minlength=len(p))
    require(len(p) < 16_000, "unexpected density")
    # The second UV set is a pair of linear measurements, independent
    # of the albedo projection. Unmeasured regions keep an opaque value.
    transport = np.zeros((len(p), 2))
    transport[:, 0] = 1.
    for sel in [(abs(y-line)<144) & (abs(x)<96) & (z>-95),
                (x < -425) & (z>35), (x > 425) & (z>35)]:
        idx = np.flatnonzero(sel)
        require(200 < len(idx) < 5600, "unrecognized surface")
        light, thick, curve = occlusion(p[idx], n[idx], area[idx])
        color[idx] *= light[:, None]**[.80, 1., 1.05]
        transport[idx, 0] = thick / 28.
        transport[idx, 1] = curve / .24
    ch.set_attr("BodyMesh", "TEXCOORD_1", np.clip(transport, 0., 1.))

    def blend(k, value):
        color[:] *= 1.+k[:, None]*(np.array(value)-1.)

    # Nape, ears and jaw. The scalp line fades into the cap.
    blend(ease(70., 86., abs(x))*ease(103., 89., abs(x))*ease(52., 12., abs(y-line+25)),
          [1., .56, .55])
    blend(ease(-56., -100., z)*ease(-71., -35., y-line)*ease(89., 68., abs(x)),
          [.029, .035, .04])
    blend(ease(162., 134., abs(y-line))*ease(-94., -123., y-line), [.86, .81, .77])
    blend(root_shade(ch, p), [.073, .089, .118])
    # Inner mouth and eyelid return. Avoid bright slivers on speech.
    oral = ease(28., 19., abs(x))*ease(25., 13., abs(y-line+79))*ease(36., 22., z)
    oral *= ease(-8., 9., z)
    blend(oral, [.39, .25, .26])
    # The dorsal tendons emerge from the wrist. The creases, nail beds
    # and free edges follow their own arclength through a bent knuckle.
    for side in ("L", "R"):
        hand = ch.bones.index(side + "_Hand")
        m = ch.inv[hand]
        active = ch.bind("BodyMesh")[:, hand:hand+3].sum(1)
        r = (p@m[:3, :3].T+m[:3, 3]) / (1. if ch.seller else 1.12)
        _, length, lateral = r.T
        spread = active*ease(16., 134., length)
        blend(spread, [.91, .74, .71])
        dorsal = (n@m[0, :3]) * (1 if side == "R" else -1)
        pull = active*ease(9., 69., length)*ease(123., 89., length)*ease(.1, .8, dorsal)
        for joint in [24., -5., -28., -46.]:
            arc = (lateral-joint*(.50+.005*length))*.28
            blend(pull*np.exp(-((arc+.8)**2)), [.89, .88, .91])
            blend(pull*np.exp(-((arc-.23)**2)), [1.06, 1.07, 1.06])
    fold, nail, tip = fingers.T
    blend(fold, [.77, .71, .72])
    blend(nail, [1.09, 1.20, 1.26])
    blend(tip, [1.04, 1.12, 1.16])
    return np.clip(color, 0., 1.)


def portrait_normals(ch, p, n, line):
    """A broad bridge, two cheek planes and a turned-under jaw.

    Work in the face's millimetre coordinates. These are shading normals,
    not an edit to the eyelid, mouth, teeth or animation. Keep the source
    normals where a lip rolls inside, a lash sits on the margin or the
    closed blink uses the same surface.
    """
    x, y, z = p.T
    a, h = abs(x), y-line
    front = ease(4., 25., z)*ease(.14, .64, n[:, 2])
    face = front*ease(73., 53., a)*ease(-119., -95., h)*ease(60., 32., h)
    socket = ease(17., 8., abs(h-.1*(a-32.)))*ease(21., 12., abs(a-32.))
    lip = ease(17., 8., abs(h+79.))*ease(33., 17., a)
    # The side of the nose turns further than the flat of the cheek.
    # The tip turns under. The nasal bridge itself carries one narrow
    # stripe of light, with a flatter return along the temple.
    nose = ease(20., 9., a)*ease(13., -11., h)*ease(-59., -42., h)
    crest = ease(-47., -40., h+.28*(a-35.))*ease(-7., -20., h)
    side = .11*ease(4., 29., a)+.25*ease(33., 52., a)+.34*ease(48., 67., a)
    side = side*(1.-nose)+nose*(.39 if ch.seller else .32)*ease(2., 7., a)
    slope = .048 + .14*crest-.22*ease(-38., -59., h)
    slope -= .30*ease(-93., -114., h)
    slope -= .55*nose*ease(-34., -46., h)
    plane = unit(np.column_stack((np.sign(x)*side, slope, np.ones_like(a))))
    mask = face*(1.-socket)*(1.-lip)
    # Limit the angular change even where an imported crease is sharp.
    # Retain the sculptor's expression deltas on this quieter rest shape.
    da = plane-n
    norm = np.linalg.norm(da, axis=1)
    amount = (.49 if ch.seller else .55) * mask
    amount = np.minimum(amount, .32/np.maximum(1.e-9, norm))
    lit = n.copy()
    change = amount > .0001
    lit[change] = unit(n[change]+amount[change, None]*da[change])
    require(np.count_nonzero(np.linalg.norm(lit-n, axis=1) > .055) > 60,
            "missing cheek planes")
    require(np.all(np.sum(lit[change]*unit(n[change]), axis=1) > .925), "turned face normal")
    # A neutral face alone can hide a reversed highlight in speech.
    for target in ch.prim("BodyMesh")["targets"][:10]:
        if "NORMAL" not in target:
            continue
        delta = ch.read(target["NORMAL"])[change]
        old = unit(n[change]+delta)
        new = unit(lit[change]+delta)
        require(np.all((old*new).sum(1) > .87), "lost expression normal")
    ch.set_attr("BodyMesh", "NORMAL", lit)
    return lit


def complexion(ch, fingers):
    name = "BodyMesh"
    p, n = ch.attr(name), ch.attr(name, "NORMAL")
    x, y, z = p.T
    line = 1600. if ch.seller else 1673.
    # Planar at the front. Turn out at the temples to the blank gutter.
    horizontal = x+np.sign(x)*np.maximum(0., -z)*.92
    u = np.clip(.5+horizontal/SPAN[0], .012, .988)
    # The back of the neck and all distant body points stay in the
    # neutral gutter above the ten digits. Never project a nail on them.
    v = np.clip((TOP-(y-line))/SPAN[1], .008, .705)
    v[z < -94.] = .705
    detail, coords, along = fingers
    picked = coords[:, 0] > 0.
    digit = .024 + .443*coords[picked, 0]
    u[picked] = np.where(x[picked] < 0., digit, 1.-digit)
    v[picked] = .957 + .031*coords[picked, 1]
    require(np.all(abs(x[picked]) > 390.), "hand projection")
    # A second patch covers the wrist and metacarpals up to the
    # digital web. Project in joint space, then match the sign of
    # the bitangent on each side of the hand.
    # Keep measured thickness, curvature and local occlusion tied to
    # the geometric surface. Fit the tangent frame to the drawn planes.
    geometric = n
    n = portrait_normals(ch, p, geometric, line)
    tangent = np.cross([0., 1., 0.], n)
    orientation = -np.ones(len(n))
    weights = ch.bind(name)
    for side, mirror in (("R", 1.), ("L", -1.)):
        hand = ch.bones.index(side + "_Hand")
        m = ch.inv[hand]
        arm = (p@m[:3,:3].T + m[:3,3])/(1. if ch.seller else 1.12)
        _, length, lateral = arm.T
        area = (weights[:, hand:hand+3].sum(1) > .005) & ~picked
        loc = np.clip(.238+lateral[area]/342., .015, .484)
        u[area] = loc if side == "R" else 1.-loc
        v[area] = np.clip(.742+length[area]/810., .707, .904)
        axis = n[area]
        d = mirror*m[2, :3]
        tangent[area] = d - (axis@d)[:,None]*axis
        orientation[area] = np.where(np.cross(axis,tangent[area])@m[1,:3] > 0., 1., -1.)
    uv = np.stack((u, v), 1)
    ch.set_attr(name, "TEXCOORD_0", uv)
    d = along[picked] * (-np.sign(x[picked]))[:, None]
    axis = n[picked]
    tangent[picked] = d-axis*np.einsum("ij,ij->i", d, axis)[:, None]
    bad = np.linalg.norm(tangent, axis=1) < .06
    tangent[bad] = np.cross([0., 0., 1.], n[bad])
    ch.set_attr(name, "TANGENT", np.column_stack((unit(tangent), orientation)))
    ch.set_attr(name, "COLOR_0", tissue(ch, p, geometric, line, detail))

    doc = ch.doc
    mat = doc["materials"][ch.prim(name)["material"]]
    surface = mat["pbrMetallicRoughness"]
    surface["roughnessFactor"] = 1.
    surface["metallicFactor"] = 0.
    tex = doc["textures"][mat["pbrMetallicRoughness"]["baseColorTexture"]["index"]]
    skin = tex["source"]
    label = doc["images"][skin]["name"]
    for suffix, data in zip(("", "_relief", "_oil"), artwork(ch.seller), strict=True):
        record = dict(bufferView=len(doc["bufferViews"]), mimeType="image/png", name=label+suffix)
        doc["bufferViews"].append(dict(buffer=0, byteOffset=len(ch.payload), byteLength=len(data)))
        ch.payload.extend(data)
        ch.payload.extend(b"\0"*(-len(ch.payload) % 4))
        if suffix:
            slot = dict(index=len(doc["textures"]))
            if suffix == "_relief":
                mat["normalTexture"] = slot
            else:
                surface["metallicRoughnessTexture"] = slot
            doc["textures"].append(dict(sampler=tex["sampler"], source=len(doc["images"])))
            doc["images"].append(record)
        else:
            doc["images"][skin] = record
