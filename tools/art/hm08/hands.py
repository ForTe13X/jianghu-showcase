"""Fit four pairs of hands on the original HM08 rigs.

Replace the folded fingertip geometry with closed, rounded sections.
Each section uses vertices already on that digit. Sparse skin corrections
ease the wrist and the thumb without altering the facial shapes.
CounterGrip adds one local flexion channel on the working hand only.
"""
import numpy as np
from .glb import PRINCIPALS, ease, require, unit
from .cloth import normals


def stitch(a, b):
    """Join two circular edge loops. Dorsal is angle zero on each loop."""
    m, n = len(a), len(b)
    i, j = 0, 0
    faces = []
    while i < m or j < n:
        v, u = a[i % m], b[j % n]
        if j == n or (i < m and (i+1)/m < (j+1)/n):
            faces.append([v, u, a[(i+1) % m]])
            i += 1
        else:
            faces.append([v, u, b[(j+1) % n]])
            j += 1
    return faces


def cut(arm, tri, weld, side, i):
    # Each cut removes a disk in the single-weight part of one digit.
    # Deduplicate texture seams before walking the boundary.
    old = weld[tri]
    e = np.concatenate((old[:, :2], old[:, 1:], old[:, ::-2]))
    _, idx, count = np.unique(np.sort(e, axis=1), axis=0, return_index=True, return_counts=True)
    require(count.max() == 2, "bad finger topology")
    boundary = e[idx[count == 1]]
    require(len(boundary) == len(np.unique(boundary)) == 14, "unexpected cut")
    r = boundary[:, 0]
    point = arm[r]
    origin = point.mean(0)
    theta = (.23, .25, .30, .405)[i]
    dorsal = np.array([np.cos(theta), np.sin(theta), 0.])
    a = np.arctan2((point-origin)[:, 2], (point-origin) @ dorsal)
    spin = np.argmin(abs(a))
    r = r[np.argsort((a-a[spin]) % (2.*np.pi))]
    outline = np.stack([r, np.roll(r, -1)], 1)
    if side == "R":
        outline = outline[:, ::-1]
    require(set(map(tuple, outline)) == set(map(tuple, boundary)), "winding")
    return r, origin


def bend(distance, i, fraction, seller):
    # Flexion in a plane through each knuckle and lateral splay across
    # the palm. Treat the two interphalangeal joints separately.
    s = distance
    if seller:
        flex = ((.10, .13, .10), (0., 0., 0.), (.13, .16, .09), (.18, .20, .11))[i]
    else:
        flex = ((0., 0., 0.), (.062, .372, .116), (.18, .59, .21), (.22, .57, .20))[i]
    t = (.285, .18, .248, .354)[i] + flex[0]*fraction*ease(0., 13., s)
    joint = (16., 20., 19., 12.)[i]
    t += ((.175, .135, .131, .119)[i]+flex[1]*fraction)*ease(joint-9., joint+10., s)
    last = (38., 42., 39., 25.)[i]
    t += ((.119, .155, .127, .117)[i]+flex[2]*fraction)*ease(last-7., last+8., s)
    if seller:
        lateral = (-.073, -.066, -.016, -.113)[i]
    else:
        lateral = (.093, .071, .045, -.019)[i]
    phi = lateral + ((-.03, -.025, -.094, -.157)[i]-lateral)*ease(12., 0., s)
    return t, phi


def basis(s, i, f, seller):
    t, slope = bend(s, i, f, seller)
    c, r = np.cos(t), np.sin(t)
    a, b = np.cos(slope), np.sin(slope)
    tangent = np.stack([-r*a, c*a, b], 1)
    dorsal = np.stack([c, r, np.zeros_like(c)], 1)
    return tangent, dorsal, np.cross(dorsal, tangent)


def profile(i, seller, fraction, origin):
    # A sequence of elliptical sections carried along each curved finger.
    # Length stops at the equator of a rounded fingertip. Samples pack
    # closer together over the last joint, the cuticle and the free edge.
    length = (49., 57., 51., 35.)[i]
    radius = (6.46, 6.65, 6.05, 5.24)[i]
    rows = 12 if i == 3 else 13
    equator = np.linspace(4.2, length, rows)
    if i == 0:
        equator[8] = 33.5
    arc = np.r_[np.zeros(rows), .40, .85, 1.14, 1.36, np.pi*.5]
    s = np.r_[equator, np.full(5, length)]
    axial = s+np.sin(arc)*radius
    # Midpoint integration bounds the segment length. Radial axes are
    # orthogonal to the centre line even after both joints flex.
    samples = s[:, None]*(np.arange(40)+.5)/40.
    tangent, _, _ = basis(samples.ravel(), i, fraction, seller)
    centre = origin + tangent.reshape(len(s), -1, 3).mean(1)*s[:, None]
    tangent, back, across = basis(s, i, fraction, seller)
    centre += tangent*(axial-s)[:, None]
    sizes = [16]*(rows+3) + [6, 1]
    r = np.repeat(np.arange(len(sizes)), sizes)
    a = np.concatenate([np.arange(n)/n for n in sizes])*(2.*np.pi)
    if not seller and i == 0:
        a -= .178*ease(4., 30., axial[r])
    ca = np.cos(a)
    sn = np.sin(a)
    k = axial[r]
    # Skin folds form on the palm side. The opposing knuckle keeps
    # its breadth while the pad rounds toward the nail.
    joint = (16., 20., 19., 12.)[i]
    last = (38., 42., 39., 25.)[i]
    side = radius + (2.37, 1.02, .69, .60)[i]*ease(last, 2., axial)
    base = side + .47*np.exp(-((axial-joint)/5.)**2)
    base += .52*np.exp(-((axial-last)/4.7)**2)
    base += .38*np.exp(-((axial-length+5.)/3.5)**2)
    width = base[r]*np.cos(arc[r])
    palm = ease(-.25, -.85, ca)
    line = (np.exp(-((k-last+.75)/1.7)**2) + np.exp(-((k-joint)/1.72)**2))
    depth = width*ca + palm*line*(.27+.36*fraction)
    span = width*sn
    # Curve the nail across the fingertip and soften the perimeter.
    nail = ease(length-10., length-6., k)*ease(length+5.5, length+2.5, k)
    nail *= ease(.33, .82, ca)
    edge = ease(length+1., length+4.1, k)*nail
    depth += nail*(.36-.59*ca**2)
    p = centre[r] + depth[:, None]*back[r] + span[:, None]*across[r]
    tint = np.stack([line*(.29+.71*palm), nail, edge], 1)
    pin = None
    if i == 1 and seller:
        # Middle pad tangent to the gilt rim in the original bind frame.
        pin = (rows+1)*16 + 8
        pad = np.array([-34.0107, 179.9266, -8.2738])
    if i == 0 and not seller:
        # Index on the fluted side of the pastry. The thumb is unmodified.
        pin = 8*16 + 7
        pad = np.array([-26.954, 150.216, 31.5968])
    if pin is not None:
        shift = pad-p[pin]
        require(np.linalg.norm(shift) < 6., "unexpected grip centre")
        p += ease(0., k[pin]-5., k)[:, None]*shift
        if not seller:
            # The support plane at the fluted edge. Compress the soft
            # part of the pad locally instead of shearing the nail.
            n = np.array([-.59428, -.60511, .52978])
            under = p - pad
            distance = np.linalg.norm(under, axis=1)
            sink = ease(8.5, 4., distance)*np.maximum(0., under @ n)
            require(sink.max() < 1.5, "pinch exceeds pad depth")
            p -= sink[:, None]*n
    # The same two material coordinates span all eight fingers. Map the
    # knuckles, cuticle and free edge explicitly so a short little finger
    # still gets a complete nail. A cosine on the rounded section avoids
    # a seam across the inside of the grip.
    along = np.interp(k, [0., joint, last, length, length+radius],
                      [0., .308, .638, .862, 1.])
    coords = np.stack([along, ca*np.cos(arc[r])], 1)
    return p, tint, sizes, pin, coords, tangent[r]


def blend_hand(arm, weights, j):
    # Roll the wrist through the forearm and palm. A hard bend at the
    # ulnar side folded the skin when the shopkeeper released the dish.
    _, y, z = arm.T
    total = weights[:, j-1:j+1].sum(1)
    k = (total > .01) & (y > -55.) & (y < 38.)
    hand = ease(-52., 36., y[k])
    weights[k, j] = hand*total[k]
    weights[k, j-1] = (1.-hand)*total[k]

    # Transfer a little motion from the web to the thumb. Stop before
    # the pad. Collect samples before writing to keep this independent
    # of the order of vertices and batches.
    sample = np.flatnonzero((weights[:, j:j+3].sum(1) > .99) & (z > 1.))
    thumb = weights[sample, j+2]
    use = sample[(z[sample] > 8.) & (y[sample] > 23.) & (y[sample] < 97.)]
    for start in range(0, len(use), 48):
        ids = use[start:start+48]
        d = arm[ids, None] - arm[sample]
        kernel = np.exp(-np.einsum("ijk,ijk->ij", d, d)/19.**2)
        kernel /= kernel.sum(1, keepdims=True)
        k = ease(23., 46., y[ids])*ease(97., 85., y[ids])*ease(8., 23., z[ids])
        change = (kernel@thumb-weights[ids, j+2])*k
        weights[ids, j+2] += change
        total = weights[ids, j:j+2].sum(1)
        weights[ids, j:j+2] *= (1.-change/np.maximum(total, 1.e-8))[:, None]
        weights[ids[total < 1.e-8], j] = -change[total < 1.e-8]

    # The roots of the fingers follow a sloped arc. Ease into and out
    # of a linear ramp to limit the peak compression at the little finger.
    total = weights[:, j:j+2].sum(1)
    t = y + .40*np.maximum(0., -z-14.)
    s = np.clip((t-29.)/86., 0., 1.)
    ramp = .16
    a = np.maximum(0., ramp-s)
    b = np.maximum(0., s+ramp-1.)
    blend = (s - ramp*.5 + (a*a-b*b)*(.5/ramp))/(1.-ramp)
    u = ease(24., 38., y)*ease(47., 29., z)*ease(119., 113., y)
    delta = u*(total*blend-weights[:, j+1])
    weights[:, j+1] += delta
    weights[:, j] -= delta


def add_shape(ch, rest, closed, influences):
    mesh = ch.parts["BodyMesh"]
    require(mesh["extras"]["targetNames"][:3] == ["Blink", "Smile", "TalkOpen"], "face order")
    n0 = ch.attr("BodyMesh", "NORMAL")
    n1 = normals(closed, ch.tri("BodyMesh"))
    n1[~influences] = n0[~influences]
    n1[abs(n1-n0) < 1.e-6] = n0[abs(n1-n0) < 1.e-6]
    delta = closed - rest
    require(np.linalg.norm(delta[~influences]) < .001, "stray flex")
    # Only the fingers change. Keep the inactive vertices implicit in both
    # channels and check the packed positions before any face adjustment.
    grip = ch.morph(delta * .001)
    require(np.array_equal(ch.read(grip), np.asarray(delta * .001, dtype="<f4")), "grip precision")
    ch.body_pose("CounterGrip", grip, ch.morph(n1 - n0))


def sculpt(ch):
    name = "BodyMesh"
    rest = ch.attr(name)
    closed = rest.copy()
    weights = ch.bind(name)
    active = np.zeros(len(rest), bool)
    service = ch.role in PRINCIPALS
    # Each export has a different palm length. Measure the skeleton
    # instead of applying the hero's glove size to the entire cast.
    scale = {"merchant_zhang": 1., "hero_xingzhe": 1.12,
             "scholar_su": 1.06, "constable_zhan": 1.13}[ch.role]
    uv = None if service else ch.attr(name, "TEXCOORD_0")
    tangents = None if service else ch.attr(name, "TANGENT")
    detail = np.zeros_like(rest)
    coords = np.zeros((len(rest), 2))
    direction = np.zeros_like(rest)
    tri = ch.tri(name)
    replace = np.zeros(len(tri), bool)
    new = []
    for side in ("R", "L"):
        j = ch.bones.index(side + "_Hand")
        m = ch.inv[j]
        palm = (m @ np.linalg.inv(ch.inv[j+1]))[1, 3]
        require(abs(palm/scale-101.82) < .4, "unmatched palm length")
        mirror = np.array([1. if side == "R" else -1., 1., 1.])
        mask = weights[:, j:j+2].sum(1) > .96
        arm = (rest @ m[:3, :3].T + m[:3, 3]) * mirror / scale
        _, first, weld = np.unique(arm.round(3), axis=0, return_index=True, return_inverse=True)
        weld = first[weld.ravel()]
        _, y, z = arm.T
        region = np.select([z > 42., z > 9., z > -17.-.146*(y-110.), z > -38.-.34*(y-110.)],
                           [4, 0, 1, 2], default=3)
        for i, limit in enumerate((123., 128., 116., 99.)):
            inside = mask & (region == i) & (y > limit)
            ids = np.flatnonzero(inside)
            old = inside[tri].any(1)
            require(not replace[old].any() and len(ids) == (247 if i == 3 else 263),
                    "unrecognized finger")
            require(weights[ids, j+1].min() == 1., "shared digit")
            replace |= old
            loop, origin = cut(arm, tri[old], weld, side, i)
            p, tint, sizes, pin, st, tangent = profile(i, ch.seller, 0., origin)
            working = service and ch.seller == (side == "R")
            if not service:
                # The original material is plain across the whole hand.
                # Follow the cut edge across the reused vertices instead
                # of leaving a different UV chart on each new section.
                edge = uv[loop]
                centre = edge.mean(0)
                require(np.ptp(edge, axis=0).max() < .15, "hand UV seam")
                uv[ids] = centre + .002*(st-.5)
            q = profile(i, ch.seller, 1., origin)[0] if working else p
            if pin is not None and working:
                pad = 2311 if ch.seller else 10467
                k = int(np.flatnonzero(ids == pad).item())
                ids[k], ids[pin] = ids[pin], ids[k]
            faces = []
            blocks = np.split(ids, np.cumsum(sizes)[:-1])
            for ring in blocks[:-1]:
                faces.extend(stitch(loop, ring))
                loop = ring
            for a, b in zip(loop, np.roll(loop, -1)):
                faces.append([b, a, blocks[-1][0]])
            # Mirroring the left hand reverses winding.
            part = np.asarray(faces)
            new.append(part if side == "R" else part[:, ::-1])
            active[ids] = True
            detail[ids] = tint
            coords[ids] = st
            direction[ids] = (tangent*mirror) @ m[:3, :3]
            rest[ids] += ((p-arm[ids])*mirror*scale) @ m[:3, :3]
            closed[ids] += ((q-arm[ids])*mirror*scale) @ m[:3, :3]
        blend_hand((rest @ m[:3, :3].T + m[:3, 3]) * mirror / scale, weights, j)
        # The thumb keeps its original topography. Its distal segment
        # is already bound to a separate joint, with x toward the nail.
        thumb = ch.inv[j+2]
        point = (rest@thumb[:3, :3].T + thumb[:3, 3])/scale
        pick = (weights[:, j+2] > .99) & (point[:, 1] > 60.)
        require(90 < pick.sum() < 190, "unexpected distal thumb")
        u, v, _ = point[pick].T
        coords[pick, 0] = np.interp(v, [60., 73., 87., 96.], [.32, .638, .862, 1.])
        dorsal = u * (-1. if side == "R" else 1.)
        coords[pick, 1] = np.clip((dorsal - 1.9 + .14*(v-77.))/7., -1., 1.)
        direction[pick] = thumb[1, :3]
    ch.patch_weights(name, weights)
    tris = np.concatenate([tri[~replace]]+new)
    ch.replace_faces(name, tris)
    n = ch.attr(name, "NORMAL")
    calculated = normals(rest, tris)
    touch = np.unique(tris[active[tris].any(1)])
    require(np.linalg.norm(calculated[touch], axis=1).min() > .99, "finger normals")
    n[touch] = calculated[touch]
    ch.set_attr(name, "POSITION", rest*.001)
    ch.set_attr(name, "NORMAL", n)
    active[touch] = True
    if service:
        add_shape(ch, rest, closed, active)
    else:
        # No counter animation on a bystander's hands.
        axis = n[touch]
        along = tangents[touch, :3]
        along -= axis*(along*axis).sum(1)[:, None]
        fallback = np.linalg.norm(along, axis=1) < .01
        if fallback.any():
            along[fallback] = np.cross(axis[fallback],
                                       np.eye(3)[np.argmin(abs(axis[fallback]), axis=1)])
        tangents[touch, :3] = unit(along)
        ch.set_attr(name, "TANGENT", tangents)
        ch.set_attr(name, "TEXCOORD_0", uv)
    return detail, coords, direction
