"""Fit the eye sockets and maintain both animation and inverse bind space."""
import numpy as np
from .glb import SMILE_JAW, ease, require, unit
from .cloth import normals, refit


def iris_map(ch):
    """Two eye surfaces in mm. Pigment only, reflections come from the dome."""
    from .complexion import png

    size = 192
    step = (np.arange(size) + .5 - .5*size) * (30./size)
    x, y = np.meshgrid(step, -step)
    a = np.arctan2(y, x)
    r = np.hypot(x, y)
    radius = 5.59 if ch.seller else 5.69
    pupil = 1.98 if ch.seller else 2.14
    halves = []
    for side in (-1., 1.):
        phase = .49*side + (1.34 if ch.seller else .14)
        # The collarette follows the irregular edge of the inner stroma.
        # Individual furrows radiate from that edge and gather at the root.
        f = a + .026*np.sin(7*a + r*.78 + phase) + .015*np.cos(13*a - r)
        folds = np.sin(68*f+.4*r) + .74*np.cos(104*f-phase) + .53*np.sin(141*a-r)
        streak = np.cos(18*f - .28*r + phase)*.56 + np.sin(29*f+.57*r + phase)
        ridge = r - pupil - .76 - .14*np.sin(15*f + phase) - .11*streak
        fleck = np.exp(-(ridge/.22)**2)
        body = (51. if ch.seller else 43.) + 5.4*folds + 6.9*streak + 14.*fleck
        body *= 1. - .24*np.exp(-((r-pupil-.35)/.38)**2)
        pigment = body[:, :, None] * [1., .61, .366] + [0., 1., 3.]
        def lay(background, mask, surface):
            return background + (surface-background)*mask[:, :, None]

        iris = lay(pigment, ease(radius-1.02, radius-.18, r), np.array([17., 13., 12.]))
        iris = lay(iris, ease(pupil+.14, pupil-.05, r), np.array([4., 3., 4.]))
        # Slight warmth towards the canthi. No painted window or catchlight.
        whites = np.broadcast_to([184., 174., 161.], pigment.shape).copy()
        whites += ease(7., 13., r)[:, :, None]*[2., -25., -26.]
        for i in range(7):
            path = np.sin(a + phase*1.6 + i*1.207 + .039*np.sin(r*1.35 + i))
            vein = np.exp(-(r*path/.096)**2)*ease(7.+.29*i, 13., r)
            whites += vein[:, :, None]*[2., -19., -18.]
        halves.append(lay(iris, ease(radius-.11, radius+.26, r), whites))

    data = png(np.concatenate(halves, axis=1))
    g = ch.doc
    surface = g["materials"][ch.prim("Eyes")["material"]]["pbrMetallicRoughness"]
    surface.update(roughnessFactor=.093, metallicFactor=0.)
    texture = g["textures"][surface["baseColorTexture"]["index"]]
    image = g["images"][texture["source"]]
    image["bufferView"] = ch.view(np.frombuffer(data, dtype=np.uint8))
    image["mimeType"] = "image/png"


def lens(origin, atlas, bone):
    # The corneal dome and optical normals rotate about the fitted pivot.
    rim = 32
    rings = np.array([1., 2., 3., 4., 4.9, 5.45, 5.85, 6.15, 6.6, 7.2, 8.7,
                      10.2, 11.6, 12.9, 13.7, 14.1])
    phi = np.r_[np.arcsin(rings/14.2), np.deg2rad([90, 103, 120, 137])]
    a = np.repeat(phi, rim)
    theta = np.tile(np.arange(rim)*(2.*np.pi/rim), len(phi))
    direction = np.column_stack((np.cos(theta), np.sin(theta)))
    r = 14.2*np.sin(a)
    dome = np.maximum(0, 1 - (r/6.4)**2)
    z = 14.2*np.cos(a) + .72*dome*dome
    normal = unit(np.column_stack((
        direction * (np.sin(a)+.72*4*dome*r/6.4**2)[:, None], np.cos(a))))
    # The two 30 mm wide fields share one texture and do not wrap
    # around the eye's equator.
    d = np.where(a < np.pi/2., r, 14.2)
    p = origin + np.vstack(([0., 0., 14.92], np.column_stack((direction*r[:, None], z))))
    uv = np.asarray(atlas) + np.vstack(([0., 0.], direction*d[:, None]*[1./60., -1./30.]))
    n = np.vstack(([0., 0., 1.], normal))
    color = np.ones_like(n)
    k = ease(6., 13., r)
    color[1:] -= k[:, None]*[.13, .23, .24]
    w = np.tile(np.eye(27)[bone], (len(n), 1))
    q = np.arange(1, len(p)).reshape(-1, rim)
    b = np.roll(q, -1, axis=1)
    tri = np.vstack((np.stack([0*q[0], q[0], b[0]], axis=1),
                     np.stack([q[:-1], q[1:], b[:-1], b[:-1], q[1:], b[1:]], axis=2).reshape(-1, 3)))
    return p, tri, n, w, uv, color


def eyes(ch):
    g = ch.doc
    skin = g["skins"][0]
    head = ch.inv[ch.bones.index("Head")]
    pieces = []
    for label, atlas in [("Eye.L", [.25, .50]), ("Eye.R", [.75, .50])]:
        i = ch.bones.index(label)
        node = skin["joints"][i]
        m = ch.inv[i]
        pivot = -m[:3, :3].T @ m[:3, 3]
        centre = np.array([pivot[0], 1598.55 if ch.seller else 1671.95,
                           17.14 if ch.seller else 18.4])
        shift = centre - pivot
        require(np.linalg.norm(shift) < 9., "eye pivot mismatch")
        m[:3, 3] -= m[:3, :3] @ shift
        delta = head[:3, :3] @ shift * .001
        eye = g["nodes"][node]
        eye["translation"] = (np.asarray(eye["translation"]) + delta).tolist()
        # Constant channels on the imported clips also set translation.
        # Duplicate the sampler rather than modifying shared keys.
        for a in g["animations"]:
            for c in a["channels"]:
                t = c["target"]
                if t["node"] != node or t["path"] != "translation":
                    continue
                s = a["samplers"][c["sampler"]].copy()
                require(s["interpolation"] in ("LINEAR", "STEP"), "unexpected offsets")
                s["output"] = ch.add(ch.read(s["output"]) + delta)
                c["sampler"] = len(a["samplers"])
                a["samplers"].append(s)
        pieces.append(lens(centre, atlas, i))
    inv = ch.inv.copy()
    inv[:, :3, 3] *= .001
    skin["inverseBindMatrices"] = ch.add(inv.transpose(0, 2, 1).reshape(-1, 16))
    pieces[1][1][:] += len(pieces[0][0])
    ch.surface("Eyes", *(np.concatenate(a) for a in zip(*pieces)))
    iris_map(ch)


def lids(ch):
    # Move the open pose up less than two millimetres, with an equal
    # opposite correction to Blink. Its endpoint is exactly preserved.
    name = "BodyMesh"
    p = ch.attr(name)
    x, y, z = p.T
    top = 1600. if ch.seller else 1673.
    mask = ease(17., 6., abs(y-top))*ease(19., 9., abs(abs(x)-(31 if ch.seller else 32)))
    mask *= ease(10, 28, z)
    target = ch.prim(name)["targets"][0]
    d = ch.read(target["POSITION"])*1000.
    full = p+d
    shift = mask*ease(-4., 1., y-top)*ease(12., 5., y-top) * (1.72 if ch.seller else 1.05)
    p[:, 1] += shift
    d[:, 1] -= shift
    require(np.max(abs(p+d-full)) < 1e-6, "blink")
    rest = ch.attr(name, "NORMAL")
    refit(ch, name, p, mask*.65)
    n = ch.attr(name, "NORMAL")
    target["POSITION"] = ch.morph(d*.001)
    target["NORMAL"] = ch.morph(ch.read(target["NORMAL"]) + rest - n)


def corrective(ch, target, p, t, original, correction):
    """Retain the sculpted rest normals everywhere the fit is unchanged."""
    rest = ch.attr("BodyMesh", "NORMAL")
    dn = ch.read(target["NORMAL"])
    face = p+original
    delta_n = normals(face+correction, t) - normals(face, t)
    moved = np.linalg.norm(delta_n, axis=1) > 1.e-7
    corrected = unit(rest + dn + delta_n) - rest
    dn[moved] = corrected[moved]
    target["POSITION"] = ch.morph((original+correction)*.001)
    target["NORMAL"] = ch.morph(dn)


def corners(ch, p, t, offset):
    """Keep tension along the closed seam as the cheek rises."""
    x, y, z = p.T
    a = abs(x)
    # Anchor the little triangles folded around each mouth corner.
    # The original smile swings them past the neutral crease. Millimetre
    # deltas fitted to the two portraits, at import topology. Match by
    # position so split vertices take exactly the same displacement.
    for index, shift in (
        (431, (.123, .172, -.004)), (4063, (-.023, .019, .032)),
        (434, (.065, -.027, -.024)), (4062, (-.052, .129, .033)),
        (4061, (-.305, -.085, .137)), (433, (-.002, .001, .004)),
        (4060, (.277, -.451, -.239)), (436, (-.050, .109, .031)),
        (532, (-.035, .137, .035)),
    ):
        mask = ((a-a[index])**2 + (y-y[index])**2 + (z-z[index])**2) < .001**2
        require(mask.sum() in (2, 4), "unmatched lip seam")
        offset[mask] += shift
        offset[mask & (x > 0.), 0] -= 2.*shift[0]

    # Speech and the unilateral smirk pull this tiny fold in different
    # directions. Use a common motion for its first millimetre.
    targets = ch.prim("BodyMesh")["targets"]
    for key in (2, 8):
        target = targets[key]
        original = ch.read(target["POSITION"])*1000.
        local = np.zeros_like(original)
        for anchor in (4061, 11294):
            r = np.linalg.norm(p-p[anchor], axis=1)
            local += ease(3.1, 1., r)[:, None]*(original[anchor]-original)
        corrective(ch, target, p, t, original, local)


def cross(points, t):
    a, b, c = points[t].transpose(1, 0, 2)
    return np.cross(b-a, c-a)


def check_pose(base, deformed):
    area2 = (base*base).sum(1)
    require(np.all(((base*deformed).sum(1) > .25*area2) | (area2 < .01)), "inverted cheek")


def check_greeting(ch, p, t):
    # Peak weights and overlaps of greeting, speech and acknowledgement.
    keys = ch.prim("BodyMesh")["targets"]
    shapes = np.stack([ch.read(keys[i]["POSITION"])*1000. for i in (1, 8, 2, 3, 5, 0)])
    ref = cross(p, t)
    for weights in ((.56, .065, 0., 0., 0., .16), (.53, .20, 0., .37, 0., 0.),
                    (.42, .12, .16, .18, .06, 0.), (.56, 0., 0., 0., 0., 0.),
                    (.29, .04, .155, .07, 0., 0.), (.30, .11, .16, .39, .07, 0.)):
        check_pose(ref, cross(p + np.einsum("i,ijk->jk", weights, shapes), t))


def smile(ch):
    """Let the cheek follow the lip corner and bunch under the eye."""
    name = "BodyMesh"
    require(ch.parts[name]["extras"]["targetNames"][1] == "Smile", "unexpected smile")
    target = ch.prim(name)["targets"][1]
    p = ch.attr(name)
    x, y, z = p.T
    y = y - (1600. if ch.seller else 1673.)
    a = abs(x)
    # Carry volume forward over the zygoma. Ease to zero above the
    # canthus and before the vermilion. Keep the buyer's bite unchanged.
    mask = ease(2., 15., z)*ease(-65., -44., y)*ease(-1., -9., y)
    mask *= ease(8., 25., a)*ease(73., 53., a)
    mask *= (1. + .078*np.tanh(x/22.))*(1. if ch.seller else .80)
    cheek = np.exp(-((a-37.)/19.)**2 - ((y+33.)/21.)**2)
    lid = np.exp(-((a-37.)/14.)**2 - ((y+8.)/8.)**2)
    fold = np.exp(-((a - (21.-.47*(y+48.)))/5.2)**2 - ((y+51.)/17.)**2)
    offset = np.column_stack((
        np.sign(x)*(.94*cheek-.27*lid),
        4.65*cheek + 1.32*lid,
        2.86*cheek + .83*lid - .68*fold,
    ))*mask[:, None]
    # Both the normal response and the positional correction are part
    # of the existing target. Nothing new to evaluate per vertex at runtime.
    d = ch.read(target["POSITION"]) * 1000.
    if ch.seller:
        # Preserve the asymmetry, keep the corners from stretching.
        # Speech and a smile no longer both drive the open jaw.
        corner = ease(6., 21., a)*ease(54., 33., a)*ease(12., 25., z)
        corner *= ease(-111., -85., y)*ease(-49., -65., y)
        offset -= corner[:, None]*d*[.32, .14, .12]
        talk = ch.prim(name)["targets"][2]
        seal = SMILE_JAW*ease(21., 6., a)
        offset -= seal[:, None]*ch.read(talk["POSITION"])*1000.
        # Measured points facing across the centre of the lip seam.
        test = p + .55*(d+offset)
        require(.06 < test[550,1]-test[557,1] < .55, "unsealed smile")
    t = ch.tri(name)
    if ch.seller:
        corners(ch, p, t, offset)
    else:
        require(np.all(offset[y < -65.] == 0.), "smile moves mouth contact")
    require(3.4 < offset[y > -57., 1].max() < 5.1, "unexpected cheek response")
    # Test at and beyond the combined weights used for the two greetings.
    for scale in (.55, 1.):
        check_pose(cross(p+scale*d, t), cross(p+scale*(d+offset), t))
    corrective(ch, target, p, t, d, offset)
    if ch.seller:
        check_greeting(ch, p, t)
