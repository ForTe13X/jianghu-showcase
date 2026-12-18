"""Waist wraps, plaques and working apron on the same hem surface."""
import numpy as np
from .cloth import Cast, Cloth
from .drape import PATTERN, section


def mount(ch, base, name, offset, *, tilt=0.):
    # Bind each small ornament to its attachment patch on the new wrap.
    p = ch.attr(name)
    shell = ch.attr(base)
    front = Cast(ch, base, shell[:, 2] > -62.)
    z, bind = front.fit(p[:, :2])
    if name == "MerchantCoinPouch":
        # The tie of the pouch rides on the face of the band. Continue
        # its support smoothly over the lip as the bag hangs clear.
        face = Cast(ch, "MerchantWaistSash", ch.attr("MerchantWaistSash")[:, 2] > -40.)
        xy = p[:, :2].copy()
        xy[:, 1] = np.maximum(xy[:, 1], PATTERN[ch.role][0]-27.)
        ledge, thread = face.fit(xy)
        on_band = np.clip((p[:, 1] - (PATTERN[ch.role][0]-47.))/18., 0., 1.)
        z += (np.maximum(ledge+2., z)-z)*on_band
        bind += on_band[:, None]*(thread-bind)
    depth = p[:, 2] - p[:, 2].min()
    p[:, 2] = z + offset + depth + tilt*(p[:, 1].max()-p[:, 1])
    ch.set_attr(name, "POSITION", p*.001)
    ch.weights(name, bind)


def wrap(ch, skirt):
    waist, _, z0, _, _ = PATTERN[ch.role]
    belt = Cloth()
    # A folded waist tie. The underside overlaps both the turned waist
    # of the skirt and the short tail of the shirt. No moving head weight.
    ang = np.linspace(-np.pi, np.pi, 57)
    bound, w = section(ch, waist, z0, ang)
    profile = np.array([(21., -11., .32), (27., 7., .67), (26., 15., .86),
                        (24., 17., 1.), (21., 17., .70), (19., 15., .45),
                        (16., 16., .77), (-13., 24., .87), (-17., 24., .41),
                        (-20., 26., .79), (-24., 27., .98), (-26., 25., .80),
                        (-27., 19., .60), (-21., 1., .26)])
    h, extra, dye = profile.T[:, :, None]
    a = ang[None, :]
    sag = 4.6*np.cos(a) + 1.8*np.cos(3*a-.43)
    y = waist + h - sag
    r = bound + extra
    if ch.seller:
        # Allow for an extra fold of cloth on the front only. Keep the
        # narrower side profile under the moving sleeves.
        roll = np.array([5., 8.5, 11.2, 16., 16., 16., 16., 16., 11., 0.])
        r[4:] += roll[:, None]*np.clip((np.cos(a)+.02)*2.6, 0., 1.)
    p = np.stack((r*np.sin(a), y, z0+r*np.cos(a)), 2)
    uv = np.stack((np.broadcast_to(5.*a/(2.*np.pi), y.shape), (waist-y)/211.), 2)
    belt.add(p, w, uv, dye[:, :, None]*[.97, .89, .81], flip=True, seam=True)

    points, _, weights, uv, _, _ = skirt.grids[0]
    points = points.reshape(28, 73, 3)
    weights = weights.reshape(28, 73, 27)
    uv = uv.reshape(28, 73, 2)
    if ch.seller:
        belt.put(ch, "MerchantWaistSash")
        apron = Cloth()
        # Same longitudinal edges as the folds below. A turned linen
        # hem and two slightly darker edges. Tuck the top into the tie.
        q = np.s_[1:21, 24:49]
        p = points[q].copy()
        p[4:, :, 2] += 9. + 2.4*np.cos(5.*p[4:, :, 0]*np.pi/100.)
        # Under the wrap the apron follows the radius of the waist.
        # The visible panel unfolds below the bottom rolled edge.
        az = np.linspace(-np.pi/3., np.pi/3., p.shape[1])
        tuck = 6. + 1.1*np.cos(5.*p[:4, :, 0]*np.pi/100.)
        p[:4, :, 0] += tuck*np.sin(az)
        p[:4, :, 2] += tuck*np.cos(az)
        p[0] = p[1] + [0., 5., 0.]
        col = np.full(p.shape[:2], .91)
        col[[0, 1, -3, -2, -1], :] *= np.array([.39, .64, .56, .92, .67])[:, None]
        col[:, [0,1,-2,-1]] *= np.array([.64, .93, .93, .64])
        apron.add(p, weights[q], uv[q]*1.21, col[:, :, None]*[1., .95, .90], flip=True)
        apron.put(ch, "MerchantApron")
        mount(ch, "MerchantApron", "MerchantCoinPouch", 4.1)
    elif ch.role == "scholar_su":
        for i in (32, 36):
            q = np.s_[1:18, i:i+3]
            p = points[q].copy()
            p[:, :, 2] += 11.
            p[:2, :, 2] += 12.
            p[-1, :, 1] += (i-32)*5.
            belt.add(p, weights[q], uv[q], np.array([.81, .73, .64]), flip=True)
        belt.put(ch, "ScholarDadaiSash")
        trim = Cloth()
        q = np.s_[15:18]
        p = points[q].copy()
        p[:, :, 0] *= 1.025
        p[:, :, 2] += .035*(p[:, :, 2]-z0)
        trim.add(p, weights[q], uv[q], np.array([.39, .90, .54])[:, None, None],
                 flip=True, seam=True)
        trim.put(ch, "ScholarHenglanHem")
    else:
        if ch.role == "hero_xingzhe":
            q = np.s_[1:8, 38:46]
            p = points[q].copy()
            p[:, :, 2] += 8.
            p[:2, :, 2] += 15.
            belt.add(p, weights[q], uv[q], np.array([.92, .85, .70]), flip=True)
        belt.put(ch, "SongDiexieBelt")
        mount(ch, "SongDiexieBelt", "SongBeltPlaques", 1.2)
        if ch.role == "hero_xingzhe":
            mount(ch, "SongDiexieBelt", "SongJadePendant", 2.4, tilt=.075)
