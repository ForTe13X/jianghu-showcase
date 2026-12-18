"""Curved individual crowns fitted to the original upper and lower arch."""
import numpy as np
from .cloth import Cloth
from .glb import SMILE_JAW, require, unit


def mouth(teeth, joint, y0, z0):
    # A shaded, curved return behind the upper arch. The original scan
    # left a sightline from the corners of the mouth through to the
    # underside of the cheek. Rest the lining behind both rows and let
    # the separate tongue and lower teeth pass in front as the jaw opens.
    x, y = np.meshgrid(np.linspace(-34.5, 34.5, 15),
                       np.array([-24., -18., -11., -6., 1., 11.]))
    z = z0 - 13.6 + .9*(x/34.5)**2 - 6.8*(y/21.)**2
    p = np.stack([x, y+y0, z], 2)
    color = np.array([.036, .011, .013])[None, None, :]
    ridge = .61 + .48*np.exp(-((y+11.)**2/18.+x*x/380.))
    uv = np.stack([x/66.+.5, (y+24.)/35.], 2)
    teeth.add(p, joint, uv, color*ridge[:, :, None])


def tongue(ch):
    # Keep the moving tip and the existing jaw response. The clear
    # lacquer on the source tongue caught the shop lamp at every angle.
    name = "TongueMesh"
    if ch.seller:
        smile, talk = ch.prim(name)["targets"][1:3]
        for key in ("POSITION", "NORMAL"):
            before, jaw = ch.read(smile[key]), ch.read(talk[key])
            if np.any(jaw):
                smile[key] = ch.morph(before - SMILE_JAW*jaw)
    p = ch.attr(name)
    shade = .29+.61*np.clip((p[:, 2]+12.)/34., 0., 1.)
    shade *= .91 + .09*np.cos(p[:, 0]*.32)
    ch.set_attr(name, "COLOR_0", shade[:, None]*[1., .89, .87])
    mat = ch.doc["materials"][ch.prim(name)["material"]]
    mat.get("extensions", {}).pop("KHR_materials_clearcoat", None)
    if not mat.get("extensions"):
        mat.pop("extensions", None)
    surface = mat["pbrMetallicRoughness"]
    surface["baseColorFactor"] = [.078, .013, .018, 1.]
    surface["roughnessFactor"] = .61


def crowns(ch, upper):
    name = "UpperTeethMesh" if upper else "LowerTeethMesh"
    old = ch.attr(name)
    center = old[abs(old[:, 0]) < .05]
    sign = 1 if upper else -1
    _, y0, z0 = center[np.argmin(sign*center[:, 1])]
    depth = 8.4 if upper else 7.6
    # Arc length from the centre line. The side teeth narrow and
    # recede into the mouth. Leave a small natural central seam.
    x = np.array([0., 7., 11., 16., 21., 25., 28., 30., 31., 31.4, 31.3])
    z = np.array([0., -.19, -.73, -2.34, -5.35, -9.45, -14.3, -19., -25., -31., -38.])
    arc = np.r_[0., np.cumsum(np.hypot(np.diff(x), np.diff(z)))]
    cuts = np.array([0., 8.55, 15.43, 23.04, 30.61, 37.94, 45.4])
    if not upper:
        cuts *= .92
        x *= .938
    # Soft rectangles from the incisal edge into the darker root.
    # Millimetres in the local plane of each tooth at the gum.
    profiles = [
        (0., .04, .05, .36), (.19, .77, .43, .76),
        (.64, .96, .76, .93), (1.55, 1., .92, 1.),
        (4.76, .97, 1., .88), (8.21, .85, .93, .51),
        (11.6, .56, .72, .16), (13.1, .03, .08, .12)]
    high, wide, thick, shade = np.asarray(profiles).T[:, :, None]
    a = np.linspace(-np.pi, np.pi, 13)[None, :]
    def soft(t):
        return np.sign(t)*np.abs(t)**.60
    joint = np.eye(27)[ch.bones.index("Head")]
    teeth = Cloth()
    for side in [-1, 1]:
        for i,(a0,a1) in enumerate(zip(cuts,cuts[1:])):
            peak = (.345 if i == 2 else .0)
            variation = np.cos(2.1*i + side*.8)
            across = soft(np.sin(a))*wide
            along = .5*(a0+a1) + across*(.5*(a1-a0)-.08)
            skew = .118*variation*across
            front = (.26 + .04*high)*variation
            rise = .32 + (.0, .79, .40, .91, 1.16, 1.43)[i] + skew + .14*variation
            rise += peak*(across**2 - .35)
            width = 2.32+.21*i
            back = width*(1.-thick*soft(np.cos(a)))
            xx = side*np.interp(along, arc, x)
            zz = z0 - (.72 if upper else 2.67) + np.interp(along, arc, z) + front
            yy = y0 + sign*(rise+high*depth/8.4+.0027*xx*xx)
            slope_x = np.interp(along, arc, np.gradient(x, arc))
            slope_z = np.interp(along, arc, np.gradient(z, arc))
            xx += side*back*slope_z
            zz += sign*high*.066 - back*slope_x
            p = np.stack((xx, yy, zz), 2)
            col = shade * (1.-.051*i) * (.58+.42*np.maximum(0., np.cos(a))**.70)
            # Darker in the lower arch and between the lips. Avoid a
            # bright row of square teeth on a quiet acknowledgement.
            col *= (.75 if upper else .56) + .033*variation
            uv = np.stack((along/57., (yy-y0)/23.), 2)
            teeth.add(p, joint, uv, col[:, :, None]*[.96,.915,.827],
                      flip=side*sign<0, seam=True)
    if upper:
        mouth(teeth, joint, y0, z0)
    prim = ch.prim(name)
    targets = prim.pop("targets")
    teeth.put(ch, name)
    # Transfer the existing jaw motion in head space. Use the inverse
    # transpose for the normals, so light stays attached to the enamel.
    p, n = ch.attr(name),ch.attr(name, "NORMAL")
    null = ch.add(np.zeros_like(p))
    old_fit = np.column_stack((old, np.ones(len(old))))
    out = []
    for index, target in enumerate(targets):
        d = ch.read(target["POSITION"])*1000.
        if index == 1 and ch.seller:
            d -= SMILE_JAW*ch.read(targets[2]["POSITION"])*1000.
        if not np.any(d):
            out.append(dict(POSITION=null, NORMAL=null))
            continue
        coeff = np.linalg.lstsq(old_fit,d,rcond=None)[0]
        require(np.max(abs(old_fit@coeff-d))<.34, "jaw is not a rigid fit")
        delta = p @ coeff[:3] + coeff[3]
        normal = unit(n @ np.linalg.inv(np.eye(3)+coeff[:3]).T)
        out.append(dict(POSITION=ch.add(delta*.001), NORMAL=ch.add(normal-n)))
    prim["targets"] = out
    require(len(out)==10 and len(p)<1350, "dental rig")


def enamel(ch):
    crowns(ch, True)
    crowns(ch, False)
    tongue(ch)
