"""A right-closing robe. Face cloth, turned edges and lining share a skin."""
import numpy as np
from .glb import PRINCIPALS, ease, require, unit
from .cloth import Cast, Cloth, refit
from .drape import PATTERN, drape, volume
from .bands import wrap
from .mantle import mantle
from .dart import shoulder, workcloth


def frame(ch, side):
    i = ch.bones.index(side + "_Forearm")
    m = ch.inv[i]
    wrist = ch.inv[i+1]
    tip = m[:3, 3] - m[:3, :3] @ wrist[:3, :3].T @ wrist[:3, 3]
    require(abs(tip[0]) < .1 and abs(tip[2]) < .1 and 230 < tip[1] < 280, side)
    return i, m[:3, :3], m[:3, 3] - tip


def cuff(ch, side, garment, influence):
    i, r, t = frame(ch, side)
    local = garment @ r.T + t
    use = (influence[:, i] > .5) & (local[:, 1] > -145.)
    require(120 < use.sum() < 430, "sleeve")
    arm = local[use]
    x, s, z = arm.T.copy()
    a = np.arctan2(z, x)
    gather = ease(-145, -82, s)
    # Fold the stepped ends inside the facing. Stop pulling at the elbow.
    w = ease(-117, -38, s)
    d = np.hypot(x, z)
    # Bias-cut folds gathered into the band. They follow the grain on
    # both arms and feather out where the sleeve joins the shoulder.
    twist = 1. if side == "L" else -1.
    grain = a + twist*(.008*s + .21*np.cos(3*a))
    fold = (3.85*np.sin(5*grain) + 2.1*np.sin(9*a - .043*s)) * gather
    tension = np.exp(-((s + 111. + 8.*np.cos(3.*a))/14.)**2)
    fold += tension*(4.7*np.sin(2.*a+1.25) + 3.2*np.cos(5.*a+2.))
    d1 = d + (57.-d)*w - w*3 + fold
    arm[:, 0] = d1 * np.cos(a) * (1.-.098*gather)
    arm[:, 2] = d1 * np.sin(a)
    arm[:, 1] = s - .71*np.maximum(s+102., 0.)
    garment[use] = (arm - t) @ r
    # The visible side starts inside the sleeve, turns out and back under
    # the opening. A smaller pleated undercuff then emerges near the wrist.
    top = Cloth()
    forearm, wrist = np.eye(27)[i:i+2]
    theta = np.linspace(0., 2*np.pi, 49)[None, :]
    for under, rows in enumerate((
        [(-104, 47, .22), (-94, 64, .38), (-92, 67, .58), (-89, 68, .91),
         (-87, 68, .99), (-85, 67, .47), (-83, 66, .40), (-79, 65, .63),
         (-58, 63, .74), (-53, 63, .43), (-51, 64, .99), (-49, 64, .94),
         (-47, 63, .41), (-45, 62, .40), (-43, 60, .57), (-42, 58, .60),
         (-43, 56, .36), (-47, 54, .30), (-68, 52, .18), (-76, 49, .13)],
        [(-76, 50, .24), (-57, 47, .45), (-40, 41, .73), (-35, 40, .52),
         (-32, 39, .67), (-26, 39, .87), (-20, 38, .76), (-18, 37, .54),
         (-16, 36, .88), (-15, 35, .95), (-16, 33, .63), (-18, 32, .50),
         (-21, 32, .32), (-38, 31, .19)])):
        y, rad, shade = np.asarray(rows, float).T[:, :, None]
        wave = np.sin(5*theta + .026*y + twist*.82*np.sin(2*theta))
        flutter = wave + .43*np.sin(9*theta - .033*y)
        pinch = ease(-69., -29., y)
        hem = ease(-69., -44., y) if not under else ease(-56., -18., y)
        # A second crease turns back into the facing under the hanging
        # side. The darker silk at its base sits below the braid.
        furrow = np.cos(3.*theta - .034*y + twist*.57)
        pleat = np.exp(-((y+62.+3.7*furrow)/5.9)**2)
        radius = rad + flutter*(1.12 if under else 2.66)
        radius -= (1.-under)*pleat*(2.75+1.44*wave)
        y = y + (1.31 if under else 3.15)*furrow + hem*np.sin(2*theta)*1.4
        wide = radius * (.906 if under else .90)
        p = np.stack([wide*np.cos(theta), y,
                      radius*np.sin(theta)*(1.01 + .027*hem)], axis=2)
        col = shade*(1. + .082*wave - .18*pleat)
        # Let the leading edge compress as the hand bends. The seam
        # nearest the elbow remains attached to the forearm.
        follow = pinch[:, :, None]*(.095 if under else .043)
        weights = forearm + follow*(wrist-forearm)
        color = col[:, :, None] * (np.array([.98, .94, .86]) if under else [1., .80, .60])
        arc = np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=2), axis=0)
        uv = np.stack([np.broadcast_to(theta * (2. if under else 3.) / (2*np.pi), radius.shape),
                       np.pad(arc, ((1, 0), (0, 0))) / 149], axis=2)
        top.add((p - t) @ r, weights, uv, color, flip=True, seam=True)
    top.put(ch, "Cuff_" + side)
    return use


def underarm(ch, p, top):
    """Make room for the folded sleeve without opening the arms or
    moving the hands. A field in bind space preserves the UV splits.
    Blending by the exported joint weights turned small faces inside out.
    """
    x, y, z = p.T
    a, height = abs(x), top-y
    joint = ch.inv[ch.bones.index("L_UpperArm")]
    mirrored = np.column_stack((a, y, z))
    inward, along, _ = (mirrored @ joint[:3, :3].T + joint[:3, 3]).T
    side = ease(-14., 31., a-np.linalg.inv(joint)[0, 3])
    fold = side * ease(17., 65., inward) * ease(30., 92., along) * ease(286., 181., along)
    take = (1.-side) * ease(83., 164., a) * ease(123., 214., height) * ease(370., 284., height)
    step = -14.*fold[:, None]*joint[0, :3]
    step[:, 0] = np.sign(x)*(step[:, 0]-14.*take)
    tri = ch.tri("OuterGarment")

    def area(points):
        a, b, c = points[tri].transpose(1, 0, 2)
        return np.cross(b-a, c-a)

    before = area(p)
    after = area(p+step)
    require(np.all((before*after).sum(1) >= .48*(before*before).sum(1)-1.e-6),
            "folded or collapsed armhole")
    return p+step, np.maximum(take, fold)


def inside(ch, top):
    """Only the fitted costume. Keep a margin under the full neckline
    and forearms inside the turned cuffs. Retain all vertex numbers and
    morph channels for the face, exposed wrists and contact references.
    """
    name = "BodyMesh"
    x, y, z = ch.attr(name).T
    arm = ch.inv[ch.bones.index("L_Forearm")]
    mirror = np.column_stack((abs(x), y, z))
    along = mirror @ arm[1, :3] + arm[1, 3]
    neck = (abs(x) < 142.) & (y > top-184.)
    hands = (abs(x) > 320.) & (along > 111.)
    tri = ch.tri(name)
    keep = (neck | hands)[tri].any(1)
    require(15_000 < keep.sum() < 19_000, "unexpected body coverage")
    joints = ch.bind(name)
    for side in ("L", "R"):
        i = ch.bones.index(side+"_Hand")
        require(np.all(hands[joints[:, i:i+3].sum(1) > .001]), "trimmed wrist")
    ch.trim(name, keep)


def sew(ch, top):
    name = "OuterGarment"
    p = ch.attr(name)
    x, y, z = p.T.copy()
    weights = ch.bind(name)
    sleeves = cuff(ch, "R", p, weights) | cuff(ch, "L", p, weights)
    # Low-amplitude tension ridges from the tied waist toward the arm.
    # Hold both the shoulder and the armhole. Duplicate UV splits see the
    # same displacement in bind space including along the contact seam.
    a = abs(x)
    h = top - y
    body = (ease(185., 108., a) * ease(-78., 5., z) *
            ease(28., 137., h) * ease(442., 363., h))
    require(not np.any((body > 0) & sleeves), "torso mask")
    arc = h + .52*a + .0018*x*x + .035*x
    tension = np.sin(arc*.062) + .45*np.sin(arc*.143)
    waist = np.sin(h*.116+.002*(x+18)**2) * ease(255, 368, h)
    roll = body * (tension*1.45+waist) if ch.role in PRINCIPALS else body * (tension*2.6+waist*1.5)
    p[:, 2] += roll
    p, ease_at_arm = underarm(ch, p, top)
    influence = np.maximum(np.maximum(body, sleeves), ease_at_arm)
    crease = 0.
    if ch.role in PRINCIPALS:
        p, panel, crease = shoulder(ch, p, top)
        influence = np.maximum(influence, panel)
    refit(ch, name, p, influence)
    # Contact shade under the embroidered facing.
    distance = abs(abs(x)-(81.-.48*h+.00012*h*h))
    shade = .23*ease(43, 17, distance)*ease(236, 190, h)
    shade += .22*ease(39, 12, abs(x-(81.-.48*h+.00012*h*h)))*ease(165, 203, h)
    k = 1. - shade*ease(-90., -22., z)*ease(-20, 15, h)*ease(403, 334, h)
    k += .043*roll - crease
    ch.set_attr(name, "COLOR_0", ch.attr(name, "COLOR_0") * np.clip(k[:, None], .46, 1.))
    return Cast(ch, name, (abs(x)<168.) & (y>920) & (z>-138.))


def neckline(ch, top):
    # Cut the round neck out of both exported shirts, inside the area
    # covered by the folded facing. Keep the original sleeves intact.
    for name in ["OuterGarment", "InnerShirt"]:
        tri = ch.tri(name)
        x, y, z = ch.attr(name)[tri].mean(1).T
        h = top-y
        open_v = (abs(x) < 82.-.47*h) & (h<165.) & (z > -96.)
        require(70 < open_v.sum() < 1500, "neckline")
        keep = ~open_v
        if name == "InnerShirt":
            # The short lining is visible at the neck only. End it
            # under the closed shoulder instead of across the armhole.
            p = ch.attr(name)
            border = (abs(p[:, 0]) < 134.) & (p[:, 1] > top-180.)
            keep &= border[tri].any(1)
            require(800 < keep.sum() < 2000, "unexpected neck lining")
        ch.trim(name, keep)


def shoulder_support(ch, top):
    x, y, z = ch.attr("OuterGarment").T
    upper = (abs(x) < 165.) & (y > top-160.) & (z > -250.)
    return Cast(ch, "OuterGarment", upper, axes=(0, 2, 1))


def settle(cast, p, w, width):
    # The row after the shoulder meets the chest. Columns 0..18 are
    # the raised face, 19 and 20 turn underneath into the seam.
    require(p.shape[1] == 21 and len(p) >= 64, "unexpected collar pattern")
    hs, _, _ = cast.at(p[:43, :, ::2])
    hs = hs.reshape(43, -1)
    fit = np.isfinite(hs)
    require(fit[:, 18].sum() >= 25, "unbound piping")
    delta = np.where(fit, hs-p[:43, :, 1], -1.e4)
    # Fit one smooth upper envelope to the shirt in the vertical
    # projection. Tilt the fold gently about its standing edge.
    s = p[:43, 15]
    arc = np.r_[0., np.cumsum(np.linalg.norm(np.diff(s, axis=0), axis=1))]
    dist2 = (arc[:, None] - arc[None, :])**2
    # Lift by distance across the pattern, not the stitch count. The
    # raised piping has nine stitches in a space that elsewhere takes
    # one. An index gradient turned the upper edge back through itself.
    span = width[:19] - width[0]
    require(np.all(np.diff(span) > 0.), "folded pattern")
    tilt = .52 + .48*span/span[-1]
    h = (np.maximum(0., delta[:, :19]+3.2)/tilt).max(1)
    h = (h[None, :] - dist2*.011).max(1)
    # Soften high curvature left by the local max.
    for _ in range(3):
        h = np.convolve(np.pad(h, 1, mode="edge"), [.25, .50, .25], mode="valid")
    h *= ease(42., 34., np.arange(43))
    require(h.max() < 34., 'shoulder height')
    rise = h[:, None]*tilt
    require((rise-delta[:, :19]).min() > 1., 'shoulder clearance')
    p[:43, :19, 1] += rise
    p[:43, 19, 1] += .88*h
    p[:43, 20, 1] -= .21*h
    # Give the piping room in front of the raised armhole without floating forward.
    forward = np.exp(-((np.arange(58)-35.)/9.)**2)
    p[:58, :, 2] += forward[:, None]*3.0
    # Blend in physical space. Interpolating by column number gave two
    # stitches 0.6 mm apart very different joint weights. Average over
    # the actual shirt by triangle area to allow uneven tessellation.
    q = cast.p[:, [0, 2, 1]][cast.f]
    a, b, c = q.transpose(1, 0, 2)
    area = np.linalg.norm(np.cross(b-a, c-a), axis=1)
    centres = q.mean(1)
    weights = cast.weights[cast.f].mean(1)
    points = p[:64].reshape(-1, 3)
    radius = 21.
    blends = []
    for start in range(0, len(points), 64):
        batch = points[start:start+64]
        d = batch[:, None, :] - centres
        d = np.einsum("ijk,ijk->ij", d, d)
        kernel = area*np.exp(-(d-d.min(1, keepdims=True))/radius**2)
        kernel /= kernel.sum(1, keepdims=True)
        blends.append(kernel @ weights)
    field = np.concatenate(blends).reshape(64, -1, 27)
    k = ease(63., 47., np.arange(64))
    w[:64] += k[:, None, None]*(field-w[:64])


def facing(ch, cast, top):
    # The length coordinate runs from the back of the neck, up over
    # the shoulder, then down the facing. The silk crosses on the
    # wearer's left and encloses a folded linen underlap.
    silk, linen = Cloth(), Cloth()
    neckline(ch, top)
    shoulder = shoulder_support(ch, top)
    upper = np.zeros(27)
    upper[ch.bones.index("Chest")] = .40
    upper[ch.bones.index("Neck")] = .60
    for side in [-1, 1]:
        for inner in [True, False]:
            if inner:
                edge = [(-5, -3, .32), (-6, 2, .49), (-5, 5, .96),
                        (-3, 6, .98), (0, 5, .74), (2, 4, .60), (4, 5, .86),
                        (11, 5, .91), (14, 4, .63), (19, 3, .74), (32, 3, .59),
                        (42, -6, .46), (50, -19, .31)]
                end = 132 if side < 0 else 143
            else:
                # Tailored Song Jiaoling collar profile (cinched cleanly to clavicle/chest; zero 3-4cm float!)
                edge = [(-28, -2.5, .32), (-27, 2.5, .65), (-26, 4.4, .99), (-24, 4.4, .91),
                        (-22, 3.8, .37), (-21, 5.0, .44), (-20, 6.4, .71), (-18, 7.0, .97),
                        (-16, 7.0, .99), (-15, 6.4, .51), (-13, 6.4, .47), (-11, 7.0, .73),
                        (3, 7.4, .83), (8, 6.8, .76), (10, 6.2, .42), (12, 6.2, .46),
                        (13, 6.8, 1.), (15, 6.8, .95), (17, 6.2, .65), (18, 4.2, .40),
                        (19, -2.0, .24)]
                end = 209 if side < 0 else 397
                if side > 0 and ch.role in PRINCIPALS:
                    # The longer front fold has to enter the roll of the
                    # sash. Follow the actual cut at this waist height.
                    end = int(top - PATTERN[ch.role][0] + 10.)
            u, loft, shade = np.asarray(edge, float).T[:, None, :]
            h = np.linspace(0., end, end//5+1)[:, None]
            if not inner and side < 0 and ch.role in PRINCIPALS:
                # The underlap used to poke out again below the crossing.
                # Mitre its entire width beneath the visible silk edge.
                limit = 156. + 1.05*(u+26.)
                h = h + (limit-end)*ease(67., end, h)
                end = limit
            span = (46. - .612*h) if inner else (81. - .48*h + .00012*h*h)
            x = span + u
            y = -h + (.15 if inner else .35)*u
            # Sample below the round opening. Continue the known chest
            # slope smoothly to the neckline instead of casting rays
            # through a moving gap at the top of the shirt.
            floor = -np.minimum(y, -58.)
            xy = np.stack((side*x, top-floor), 2)
            oz, w = cast.fit(xy)
            rel = 1.-ease(0., 87., h)
            w += rel[:, :, None]*(upper-w)
            z = oz + np.minimum(0., -y-58.)*.62
            if inner:
                z -= 5.*ease(16., 65., h)
            rise = 0.
            if side > 0:
                rise = (ease(27., 73., h)*ease(135., 75., h)*4.5 if inner else
                        ease(83., 137., h)*ease(254., 184., h)*7.5)
            if not inner and side > 0 and ch.role in PRINCIPALS:
                # Keep the facing in relief up to the rolled edge, then
                # bury the cut in the shirt across the entire width.
                fade = ease(21., -4., top+y-PATTERN[ch.role][0])*25.
            else:
                fade = ease(end-28., end, h)*25.
            z = z + loft + rise - fade
            p = np.stack((x, y, z), axis=2)
            # Turn the cut edge over the shoulder into a split standing
            # collar, rolling from +Z to +X to -Z in a single strip.
            rad = (75.+.11*u) if inner else (84.+.14*u)
            turn_y = (31.-.62*u) if inner else (21.-.78*u)
            theta = np.linspace(np.pi/2, 0., 23)[:, None]
            # Anchor horizontal neck ring over shirt shoulder support while keeping low vertical/chest loft
            ring_loft = loft if inner else np.maximum(loft, 10.5 * ease(-28., -20., u) * ease(19., 17., u))
            back_x = (rad+ring_loft)*np.cos(theta)
            back_y = turn_y + 3.*np.sin(theta)
            if inner:
                # Lift the underlap over the trapezius as it turns the
                # corner. The buried tail still follows the shirt seam.
                back_y += 6.*np.cos(theta)**3 * ease(1., 19., u)
            back_z = -105. - ((65. if inner else 72.)+ring_loft)*np.sin(theta)
            # The nape rises inside the collar, several centimetres
            # forward of the widest part of the shoulders.
            if ch.role in PRINCIPALS:
                if inner:
                    back_z += 24.*np.sin(theta)**3.5
                else:
                    # Return to the shoulder seam a little earlier on
                    # the outer fold. Leave space for the coat below it.
                    back_z += 20.*np.sin(theta)**6.
                    back_y += 2.25*np.sin(2.*theta)**4*ease(4., 16., u)
            back = np.stack((back_x, back_y, back_z), axis=2)
            # Blend the whole turn through the shoulder into the chest.
            # Match the outgoing tangent on both ends for every stitch,
            # including the turned edges. The flat front used to kink
            # abruptly at the side of the neck.
            join = 12
            start = back[-1]
            stop = p[join]
            outgoing = start + [0., -1.6, 39.]
            incoming = stop - 2.85*(p[join+2]-stop)
            t = np.linspace(0., 1., 15+join)[1:-1, None, None]
            over = ((1.-t)**3*start + 3.*t*(1.-t)**2*outgoing +
                    3.*t*t*(1.-t)*incoming + t**3*stop)
            neck = np.concatenate((back, over[:-join]))
            p[:join] = over[-join:]
            p = np.concatenate((neck, p))
            p[:, :, 0] *= side
            p[:, :, 1] += top
            w = np.concatenate((np.broadcast_to(upper, (*neck.shape[:2], 27)), w))
            if not inner:
                settle(shoulder, p, w, u[0])
            direction = unit(np.diff(p[len(back)-2:len(neck)+join+3], axis=0))
            alignment = (direction[1:] * direction[:-1]).sum(2)
            require(np.min(alignment) > .97, "folded shoulder edge")
            arc = np.linalg.norm(np.diff(p, axis=0), axis=2).cumsum(0)
            uv = np.stack((np.broadcast_to(u/112., p.shape[:2]),
                           np.pad(arc, ((1, 0), (0, 0)))/132.), 2)
            col = [.94, .89, .79] if inner else [.90, .79, .64]
            (linen if inner else silk).add(p, w, uv, shade[:, :, None]*col, flip=side==1)
    silk.put(ch, "SongJiaolingLapel")
    linen.put(ch, "SongInnerCollar")


def dress(ch):
    top = {"merchant_zhang": 1450., "hero_xingzhe": 1510.,
           "constable_zhan": 1539., "scholar_su": 1484.}[ch.role]
    skirt = volume(ch)
    wrap(ch, skirt)
    drape(ch, skirt)
    # Remove the exporter's weak head influence at the shoulder as
    # well as the full head assignment of the original loose trim.
    for part in ("OuterGarment", "InnerShirt"):
        w = ch.bind(part)
        head = ch.bones.index("Head")
        w[:, ch.bones.index("Neck")] += w[:, head]
        w[:, head] = 0.
        if part == "InnerShirt":
            ch.patch_weights(part, w)
        else:
            ch.weights(part, w)
    cast = sew(ch, top)
    facing(ch, cast, top)
    inside(ch, top)
    if ch.role == "hero_xingzhe":
        mantle(ch, skirt)
    elif ch.seller:
        workcloth(ch)
