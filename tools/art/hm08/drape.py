"""Continuous, vented skirts below the four men's waist ties.

Take the upper edge and its influences from the actual shirt. Below
the seat the two halves follow the adjacent thighs with a box pleat
between. No per-frame cloth solver or extra joint palette.
"""
import numpy as np
from .cloth import Cloth
from .glb import ease, require, unit


# Waist, lower edge, centre depth and ease over the hips in mm.
PATTERN = {
    "merchant_zhang": (1031, 651, -70., 240., 167.),
    "hero_xingzhe": (1067, 616, -87., 240., 150.),
    "constable_zhan": (1094, 577, -87., 234., 159.),
    "scholar_su": (1054, 526, -82., 241., 155.),
}


def section(ch, height, center, angles):
    """Horizontal section. Interpolate the joint field at each crossing."""
    name = "OuterGarment"
    p, t, w = ch.attr(name), ch.tri(name), ch.bind(name)
    f = p[t]
    cuts = (np.max(abs(f[:, :, 0]), 1) < 297)
    cuts &= (f[:, :, 1].min(1) < height) & (f[:, :, 1].max(1) >= height)
    tri = t[cuts]
    a = tri.reshape(-1)
    b = np.roll(tri, -1, axis=1).reshape(-1)
    keep = (p[a, 1] < height) != (p[b, 1] < height)
    a, b = a[keep], b[keep]
    s = (height - p[a, 1]) / (p[b, 1] - p[a, 1])
    def sample(values):
        return (values[a] + s[:, None] * (values[b]-values[a])).reshape(len(tri), 2, -1)
    pair = sample(p[:, [0, 2]]) - [0., center]
    ray = np.column_stack((np.sin(angles), np.cos(angles)))
    signed = ray[:, 0, None, None]*pair[:, :, 1] - ray[:, 1, None, None]*pair[:, :, 0]
    near, far = signed.transpose(2, 0, 1)
    denom = near-far
    along = near / np.where(abs(denom) > 1e-7, denom, 1.)
    xy = pair[:, 0] + along[:, :, None] * (pair[:, 1]-pair[:, 0])
    dist = np.einsum("ik,ijk->ij", ray, xy)
    dist[(along < -1e-7) | (along > 1.0000001) | (abs(denom) < 1.e-7)] = -np.inf
    i = np.arange(len(ray))
    j = dist.argmax(1)
    require(dist[i, j].min() > 90 and dist[i, j].max() < 275., "broken waist")
    beta = np.clip(along[i, j, None], 0., 1.)
    bind = sample(w)[j]
    return dist[i, j], bind[:, 0]+beta*(bind[:, 1]-bind[:, 0])


def travelling_coat(p, u, front):
    """Two narrow front skirts with an off-centre opening below the hip.

    Keep the wrapped waistband, its first five rows and the two rear ties
    in place. Below the hand, let the two folds fan out into unequal
    points. Position each edge on the same side as the leg it follows.
    """
    x, y, z = p.transpose(2, 0, 1)
    out = ease(.45, .96, u)
    f = ease(-.48, .34, front)*out
    side = np.where(np.arange(x.shape[1]) >= 36, 1., -1.)[None,:]
    s = np.arange(73)[None,:]-35.5
    corner = ease(12., 2., abs(s))
    y -= f*(36.+42.*corner+20.*side*corner)
    # Keep a folded edge over the trouser leg as the knee comes up.
    x += out*.137*x*(.48+.52*ease(-1., .05, front))
    x += side*46.*corner*f
    z += 18.*f + 7.*corner*f*np.cos(.73*s+2.6*u)
    z -= out*ease(.0,-.83,front)*9.
    rear = ease(.26, .66, u)*ease(-.55, -.986, front)
    x += side*39.*rear
    # Give the hand clearance where the cuff turns past this fold.
    dart = 21.*ease(.35, .68, u) + 37.*ease(.59, .78, u)*ease(-.093, .168, front)
    x -= side*dart*ease(1.03, .85, u)*ease(168., 235., abs(x))
    x += side*17.*ease(.14, .51, u)*corner


def turn_back(strip, p):
    tri = strip.triangles[0]
    row, j = tri.min(1)//73, (tri%73).min(1)
    between = (row >= 5) & (j == 35)
    require(np.count_nonzero(between) == 44, "wrong skirt slit")
    strip.triangles[0] = tri[~between]

    # Rebuild the normal and tangent on each open edge. The central
    # difference across the other panel no longer describes this cloth.
    _, n, _, _, _, tangent = strip.grids[0]
    down = np.gradient(p, axis=0)
    for edge, a, b in ((35, 34, 35), (36, 36, 37)):
        # Follow the local panel past the first released edge.
        over = p[6:, b] - p[6:, a]
        normals = unit(np.cross(down[6:, edge], over))
        n.reshape(28, 73, 3)[6:, edge] = normals
        tangent.reshape(28, 73, 4)[6:, edge, :3] = unit(over)


def volume(ch):
    waist, hem, z0, rx, rz = PATTERN[ch.role]
    ang = np.linspace(-np.pi, np.pi, 73)
    edge, bind = section(ch, waist, z0, ang)
    a = ang[None, :]
    u = np.array([-.031, -.010, .020, .051, .092, .142, .199, .26,
                  .33, .4, .47, .54, .61, .68, .75, .82, .89, .92, .939,
                  .946, .953, .961, .983, .990, .997, 1., .998, .985])[:, None]
    # The ends turn under by a few mm. A narrow inwoven line on either
    # side of the folded hem helps read the volume against the trousers.
    lip = np.array([0., 1., 2.8, 2., 1., 1., 0., -5., -10.])
    roll = np.pad(lip, (len(u)-len(lip), 0))[:, None]
    x, z = np.sin(a), np.cos(a)
    k = ease(-.03, .041, u)
    flare = ease(.0, .46, u)
    width = edge[None, :] - 19. + 27.*k
    # Round off the corners but leave the seat broad. Each wearer
    # gathers a different amount of cloth over the back of the belt.
    extension = (abs(x)**2.94 + abs(z)**2.94)**(-1./2.94)
    seat = 27.*ease(-.36, -.87, z)*np.exp(-((u-.31)/.22)**2)
    swing = (u-.42)*26.
    ex = (rx + swing) * extension
    ez = (rz + seat + .25*swing) * extension
    seams = .42*np.cos(13*a-1.97*u) + .3*np.cos(19*a+u+.83)+.28*np.cos(9*a+.28)
    pleat = 1.-ease(.005, .24, abs(x))
    folds = k*(3.1+3.5*flare)*seams + 2.5*pleat*flare
    px = x*((1.-flare)*width + flare*ex + folds + roll)
    pz = z*((1.-flare)*width + flare*ez + folds + roll)
    slit = ease(.80, .16, abs(z))**3. * ease(.48, 1., u)
    py = waist - (waist-hem)*u + (39.*slit + 4.1*seams*u - 6.8*z*u)
    raise_back = max(0., 628. - hem)
    py += raise_back*ease(.38, -.62, z)*ease(.24,.95,u)
    # Reserve a fold above the advancing knee on stairs.
    pump = ease(48., 92., abs(px))*ease(0., .77, z)
    lap = 12.*ease(.16, .86, z) + 8.*pump
    pz += lap*ease(.025, .176, u)*ease(.69, .435, u)
    p = np.stack((px, py, pz+z0), 2)
    traveller = ch.role == "hero_xingzhe"
    if traveller:
        travelling_coat(p, u, z)
        px, py = p[:, :, 0], p[:, :, 1]
    # Near the middle line share both leg influences. Keep the belt
    # independent of the walk and the vent above the knee.
    thigh = -ch.inv[ch.bones.index("L_Thigh"), :3, :3].T @ ch.inv[ch.bones.index("L_Thigh"), :3, 3]
    front = ease(-.38, .62, z)
    # The front rounds the lap. The back folds closer to the seat.
    hip = thigh[1] - py
    release = 71. if ch.seller else 11.
    g = ease(-132. + 53.*front, 118. + release*front, hip)
    # Transfer the remainder gradually from the moving waistband to
    # the pelvis. Finishing this above the hip inverted several front
    # rows when a lean pulled the sash down over the apron.
    f = g + (1.-g)*ease(.006, .51, u)
    if ch.seller:
        # In the deep reach the fronts of both panels compress. Do not
        # add a second bend at the thigh transition. Give the front a
        # longer fall from the waistband, keeping the rear vent mobile.
        f += front * (np.maximum(g, ease(.006, .71, u)) - f)
    left = ease(-69., 69., px)
    if traveller:
        # Hold the seam closed above the slit. Let each tip follow
        # one thigh instead of keeping both on the midline.
        edge = ease(.09, .3, u)*ease(.5, .96, z)
        left += (np.where(np.arange(73) >= 36, 1., 0.) - left)*edge
        book = ease(.26, .45, u)*ease(-.45, -.91, z)
        left += (np.where(np.arange(73) >= 36, 1., 0.) - left)*book
    w = bind * (1.-f)[:, :, None]
    if ch.seller:
        # These panels share a four-joint palette. As the legs take over,
        # hand the remaining chest influence to the spine continuously.
        # Truncating the smallest of five weights changed joints between
        # adjacent vertices and folded the linen through the robe.
        chest = ch.bones.index("Chest")
        lower = w[:, :, chest] * ease(.055, .17, u)
        w[:, :, ch.bones.index("Spine")] += lower
        w[:, :, chest] -= lower
    if ch.seller:
        # The unbroken apron cannot rotate about two separate thigh
        # axes. Give the pleat to the pelvis and open it with the four
        # fitted folds in stride.py, keeping the top on the shirt.
        g = np.zeros_like(g)
    w[:, :, ch.bones.index("Hips")] += f-g
    for side, factor in [("L", left), ("R", 1.-left)]:
        w[:, :, ch.bones.index(side+"_Thigh")] += factor*g
    shade = (.87 + .077*seams) * (.71+.28*ease(.025, .18, u))
    shade[-11:] *= np.array([1., .76, .51, .97, .61, .52, .66, .84, .61, .30, .26])[:, None]
    col = shade[:, :, None] * [.96, .97, .99]
    col[-8] *= [1.17, 1.05, .81]
    if traveller:
        # Midnight binding with a quiet jade stripe down each front.
        end = ease(.415, .52, u)
        col[:, [35, 36]] *= (1.-end[:, :, None]*[.71, .68, .52])
        col[:, [34, 37]] *= (1.-end[:, :, None]*[.23, -.06, .11])
    # The material already supplies the weave. Continue its world scale.
    uv = np.stack((np.broadcast_to(5.*a/(2*np.pi), px.shape), (waist-py)/276.), 2)
    strip = Cloth()
    strip.add(p, w, uv, col, seam=not traveller, flip=True)
    if traveller:
        turn_back(strip, p)
    return strip


def drape(ch, strip):
    name = "OuterGarment"
    waist = PATTERN[ch.role][0]
    p = ch.attr(name)
    t = ch.tri(name)
    # Leave the upper tunic and its sleeve openings intact. Cut away
    # the two trouser-shaped flaps under the new continuous hem.
    keep = np.max(p[t, 1], axis=1) > waist - 43.
    require(1200 < np.sum(~keep) < 4700, "loose trouser trim")
    indices, inverse = np.unique(t[keep], return_inverse=True)
    shell = [p, ch.attr(name, "NORMAL"), ch.bind(name), ch.attr(name, "TEXCOORD_0"),
             np.ones_like(p), ch.attr(name, "TANGENT")]
    orig = [a[indices] for a in shell]
    arrays = [np.vstack(pair) for pair in zip(orig, strip.grids[0])]
    tris = np.vstack((inverse.reshape(-1, 3), strip.triangles[0]+len(indices)))
    pos, n, w, uv, col, tangent = arrays
    ch.surface(name, pos, tris, n, w, uv, col, tangent)
