"""Bias folds and facing colours for the two working tunics.

All dimensions are millimetres. Cut from the whole shirt in bind space.
The collar and the traveller's mantle are fitted to this result, never
translated after the fact. Preserve the rolled cuffs and belt.
"""
import numpy as np
from .glb import ease, require


def ridge(u, width):
    return np.exp(-(u/width)**2)


def breast_fold(x, h, z):
    """Bridge the fitted breastbone with a single loose cloth plane.

    Read the high points of the actual shirt, including its depth
    relative to the armhole. Carry their envelope down toward the belt.
    Leave enough crown across the chest for the facing to turn under.
    """
    hz = np.arange(60., 355., 18.)
    profile = []
    depth = z + .00086*x*x
    for y in hz:
        band = (abs(h-y)<42.) & (abs(x)<129.)
        require(band.sum() >= 4, "missing breast section")
        profile.append(np.percentile(depth[band], 89.))
    smooth = np.convolve(np.pad(profile, 2, mode="edge"),
                         [.09, .24, .34, .24, .09], mode="valid")
    # Run a shallow diagonal past the collar toward the left hip.
    target = np.interp(h-.087*x, hz, smooth) - depth + 3.2
    cloth = 21.*np.tanh(np.maximum(0., target)/21.)
    return cloth*ease(58., 115., h)*ease(330., 237., h)


def shoulder(ch, p, top):
    x, y, z = p.T
    a, h = abs(x), top-y
    joint = ch.inv[ch.bones.index("L_UpperArm")]
    b = np.column_stack((a, y, z))
    inside, length, front = (b @ joint[:3, :3].T + joint[:3, 3]).T
    rise = ease(-24., 72., length)*ease(284., 163., length)
    # Ease over the shoulder. Stop at the armhole on the inside.
    out = ease(12., -57., inside)
    wrap = rise*ease(32., -17., inside)*ease(180., 242., a)
    flute = length+.53*front+.29*inside-.042*x
    pinch = ridge(flute-154., 30.)
    roll = ridge(flute-105., 37.)+.81*ridge(flute-196., 27.)
    lift = (9.5+6.8*out+8.5*roll-6.3*pinch)*wrap
    move = -lift[:, None]*joint[0, :3]
    move[:, 0] *= np.sign(x)
    # Pull two broad, asymmetric ridges into the diagonal facing.
    # A broad bridge of cloth covers the gap between the pectorals.
    face = ease(184., 109., a)*ease(-55., 9., z)*ease(38., 147., h)*ease(389., 294., h)
    left = ease(-32., 46., x)
    seam = h+.43*x+.0013*x*x
    gather = h-.52*x+.0019*x*x
    valley = ridge(seam-254., 24.)*left+ridge(gather-297., 22.)*(1.-left)
    fold = ridge(seam-210., 31.)*left+ridge(gather-251., 34.)*(1.-left)
    crown = breast_fold(x, h, z) + 7.2*ridge(a, 81.)*ridge(h-169., 121.)
    move[:, 2] += face*(7.+crown+10.*fold-3.5*valley)
    # Preserve the normals of the sliver triangles around UV splits.
    tri = ch.tri("OuterGarment")
    def areas(cloth):
        v, u, w = cloth[tri].transpose(1, 0, 2)
        return np.cross(u-v, w-v)
    before = areas(p)
    after = areas(p+move)
    require(np.all((before*after).sum(1) >= .45*(before*before).sum(1)-1.e-6), "torn sleeve")
    shadow = .295*wrap*pinch + face*(.225*valley+.077*ridge(seam-181., 16.))
    return p+move, np.maximum(wrap, face), shadow


def workcloth(ch):
    """Cypress green at the water, warm hemp over the knees. A single
    double line turns around the rim of each band. Keep the bright
    points on a few folded edges, well clear of the broad front.
    """
    from .complexion import png
    material = ch.doc["materials"][ch.prim("OuterGarment")["material"]]
    pbr = material["pbrMetallicRoughness"]
    pbr["roughnessFactor"] = .84
    t = (np.arange(256)+.5)/256.
    u, v = np.meshgrid(t, t)
    tau = 2.*np.pi
    sweep = np.sin(tau*(u-v))+.28*np.cos(tau*(2.*u+v))
    reed = np.cos(tau*(4.*u+v)+.6*sweep)
    # Authentic woven Northern Song hemp-linen warp/weft slub & twill micro-texture (fixes flat clay!)
    pick = .5 + .5*np.cos(tau*(32.*u - 32.*v))
    warp = np.sin(tau*(46.*v + 1.5*u + .06*np.sin(tau*6.*u)))
    weft = np.sin(tau*(2.*v - 42.*u + .06*np.cos(tau*5.*v)))
    twill = warp*pick + weft*(1.-pick)
    slub = np.sin(tau*(9.*u + 3.*v))*np.cos(tau*(7.*v - 2.*u))
    cloud = 3.2*sweep + 4.8*twill + 2.6*slub + 4.5*reed**7
    dye = np.clip(np.array([62., 103., 94.])+cloud[:, :, None], 16., 225.)
    height = .42*twill + .22*slub + .16*sweep + .20*(reed**7)
    dx = (np.roll(height, -1, axis=1) - np.roll(height, 1, axis=1)) * 0.42
    dy = (np.roll(height, -1, axis=0) - np.roll(height, 1, axis=0)) * 0.42
    inv_len = 1.0 / np.sqrt(dx*dx + dy*dy + 1.0)
    yarn = np.stack((127.5*(-dx*inv_len + 1.0), 127.5*(-dy*inv_len + 1.0), 127.5*(inv_len + 1.0)), axis=2)
    for link, field in [(pbr["baseColorTexture"], dye), (material["normalTexture"], yarn)]:
        tex = ch.doc["textures"][link["index"]]
        image = ch.doc["images"][tex["source"]]
        image["bufferView"] = ch.view(np.frombuffer(png(field), dtype=np.uint8))
        image["mimeType"] = "image/png"

    def colour(name):
        return ch.attr(name, "COLOR_0")
    def dye_in(name, data):
        ch.set_attr(name, "COLOR_0", np.clip(data, 0., 1.))
    coat = "OuterGarment"
    p = ch.attr(coat)
    x, y, z = p.T
    col = colour(coat)
    shade = .14*ease(1400., 1088., y)+.31*ease(960., 687., y)
    col *= 1.-shade[:, None]*[.97, .89, .68]
    shade = .21*ease(94., 156., abs(x))*ease(215., 165., abs(x))*ease(993., 886., y)
    col *= 1.-shade[:, None]
    dye_in(coat, col)
    lapel = "SongJiaolingLapel"
    border = colour(lapel).reshape(-1, 21, 3)
    border[:, 4:7] *= [.33, .48, .61]
    border[:, 8:13] *= [.25, .57, .65]
    border[:, 15:17] *= [.77, .34, .24]
    dye_in(lapel, border.reshape(-1, 3))
    apron = "MerchantApron"
    face = colour(apron).reshape(20, 25, 3)
    face[:, [0, 1, -2, -1]] *= [.36, .62, .64]
    face[-3] *= [.31, .53, .50]
    face[-2] *= [.89, .55, .41]
    dye_in(apron, face.reshape(-1, 3))
