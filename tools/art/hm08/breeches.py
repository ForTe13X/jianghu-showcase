"""Cut the traveller's breeches, with a continuous saddle from front to back.

The shin wraps and both trouser legs share the same cross sections.
Nothing in this module changes the joint hierarchy, heels or foot poses.
All dimensions here are millimetres.
"""
import numpy as np

from .cloth import Cloth
from .glb import ease, unit


SIDES = 20
LAP = 7
WAIST = 4*(SIDES//2+1)


def calf(y, axis):
    t = np.clip((y-168.)/209.6, 0., 1.)
    f = ease(0., 1., t)
    # The gait solver separates the shin axes by 150 mm. Draw the
    # wrap around that same axis. Leave 3 mm for the turned selvedge.
    knee, ankle = axis
    u = (y-ankle[1]) / (knee[1]-ankle[1])
    x = ankle[0]+(knee[0]-ankle[0])*u
    z = ankle[2]+(knee[2]-ankle[2])*u
    return x, z, 56.5+10.*f, 59.+8.*f


def tie(ch, side, joint, axis):
    name = "SongXingteng_" + side
    sign = 1. if side == "L" else -1.
    # Return both ends over the tucked leg. Carry a bright strand and
    # a narrow occlusion into each turn of the seven overlapping bands.
    bands = [(0., -19., .15), (0., 1., .40), (.025, 3., .64), (.062, 0., .36)]
    for i in range(7):
        t = .065 + i*.124
        bands.extend([(t+.006, 1., .74), (t+.099, 2.8, 1.06), (t+.120, -.2, .38)])
    bands.extend([(.934, 0., .33), (.972, 3., .54), (1., 1., .34), (1., -19., .15)])
    t, relief, value = np.array(bands).T[:, :, None]
    u = np.linspace(0., 1., SIDES+1)[None, :]
    s, z = np.sin(2*np.pi*u), np.cos(2*np.pi*u)
    twist = 10.*z*sign*np.minimum(np.minimum(5.*t, 5.*(1.-t)), 1.)
    y = 168.+209.6*t+twist
    cx, cz, rx, rz = calf(y, axis)
    p = np.stack((cx+(rx+relief)*s, y, cz+(rz+relief)*z), 2)
    # Keep the visible sides smooth over the turned hems.
    slope = np.clip(-np.gradient(relief, axis=0)/np.maximum(np.gradient(209.6*t, axis=0), 2.), -.24, .24)
    n = unit(np.stack((s/rx, np.zeros_like(y), z/rz), 2))
    n = unit(n+slope[:, :, None]*[0., 1., 0.])
    tangent = np.concatenate((unit(np.stack((rx*z, np.zeros_like(y), -rz*s), 2)),
                              np.ones(y.shape+(1,))), 2)
    w = np.zeros(p.shape[:2]+(27,))
    w[:, :, joint] = 1.
    uv = np.stack(np.broadcast_arrays(u, .04+.8*t+.08*np.linspace(0., 1., len(t))[:, None]), 2)
    part = Cloth()
    part.add(p, w, uv, value[:, :, None]*[.52, .64, .71], seam=True)
    part.grids[0][1][:] = n.reshape(-1, 3)
    part.grids[0][5][:] = tangent.reshape(-1, 4)
    part.put(ch, name)


def cut_leg(ch, side, cloth):
    # Use the same anterior seam and saddle curve on both sides. The
    # thigh takes the lower part, the hip keeps the two top edges sewn.
    sign = 1. if side == "L" else -1.
    thigh, shin, foot = (ch.bones.index(side+"_"+s) for s in ("Thigh", "Shin", "Foot"))
    axis = np.linalg.inv(ch.inv[[shin, foot]])[:, :3, 3]
    tie(ch, side, shin, axis)
    a = np.linspace(0., 2.*np.pi, SIDES+1)
    s, c = np.sin(a), np.cos(a)
    u = a/(2.*np.pi)
    waist = np.array([
        [1044., 150., -89., 100.], [1000., 171., -96., 110.],
        [959., 176., -101., 110.], [924., 179., -100., 106.],
    ])
    basis = np.eye(27)
    hip = ch.bones.index("Hips")
    root = basis[hip]
    q = slice(None, SIDES//2+1)
    y, rx, z, rz = waist.T[:, :, None]
    x0 = sign*rx*s[q]
    upper = np.stack((x0, np.broadcast_to(y, x0.shape), z+rz*c[q]), 2)
    uv = np.stack(np.broadcast_arrays(u[q], (1044.-y)/322.), 2)
    cloth.add(upper, root, uv, np.array([.61, .64, .75]), flip=sign>0.)
    saddle = np.stack((sign*179.*np.maximum(s, 0.), 924.+93.*np.minimum(s, 0.), -100.+106.*c), 1)
    # Section centre, transverse and sagittal ease, and pleat depth.
    # Let the outside fall past the leg while the inside tucks early.
    spec = np.array([
        [755., 112., -92., 79., 86., 2.],
        [705., 121., -89., 91., 93., 3.],
        [654., 136., -86., 87., 90., 4.],
        [607., 144., -87., 86., 85., 5.],
        [566., 151., -90., 83., 85., 5.],
        [539., 155., -95., 81., 83., 4.],
        [516., 158., -95., 80., 80., 2.],
        [493., 160., -97., 80., 79., 3.],
        [469., 164., -101., 83., 83., 5.],
        [451., 167., -96., 84., 82., 4.],
        [436., 168., -99., 85., 84., 3.],
        [414., 170., -104., 83., 80., 1.],
    ])
    # Leave room for the crossing stride at the rail.
    spec[:3, 1] += np.array([11., 11., 6.05])
    y, cx, cz, rx, rz, wave = spec.T[:, :, None]
    fold = wave*(.67*np.cos(7.*a-.008*y)+.33*np.cos(5.*a+.023*y))
    knee = np.stack((sign*(cx+(rx+fold)*s), y+fold*.6, cz+(rz+fold)*c), 2)
    t = np.array([0.,.18, .37, .57, .79])[:, None, None]
    seat = saddle+t*(knee[0]-saddle)
    seat[:, :, 0] += sign*8.*np.sin(t[:, 0]*np.pi)*np.maximum(0.,s)
    seat[:, :, 0] += sign*4.*np.sin(t[:, 0]*np.pi)*np.maximum(0., -s)
    y = np.array([396., 377.6, 324., 240., 162., 145., 115., 85.])[:, None]
    cx, cz, rx, rz = calf(y, axis)
    shin_p = np.stack((cx+sign*(rx-12.)*s, y+np.zeros_like(s), cz+(rz-12.)*c), 2)
    p = np.concatenate((seat, knee, shin_p))
    # Hollow the outer thigh under the dart in the long coat.
    p[:, :, 0] -= sign*15.*ease(910., 773., p[:, :, 1])*ease(526., 682., p[:, :, 1])*ease(124., 205., abs(p[:, :, 0]))
    y = p[:, :, 1]
    split = np.arange(len(p))[:, None]
    release = np.minimum(1., split/LAP)
    bend = np.clip((650.-y)/272., 0., 1.)
    # Hold the turned hem to the shin. Transfer to the foot below it.
    boot = np.clip((162.-y)/77., 0., 1.)
    w = ((1.-release)[:, :, None]*root + release[:, :, None]*(
        (1.-bend)[:, :, None]*basis[thigh] + bend[:, :, None]*(
            (1.-boot)[:, :, None]*basis[shin] + boot[:, :, None]*basis[foot])))
    stripe = .65+.23*ease(918.,680., y)-.21*ease(474.,405., y)
    tint = stripe[:, :, None]*[.94, .97, 1.]
    uv = np.stack(np.broadcast_arrays(u, (120.+split*34.)/322.), 2)
    cloth.add(p, w, uv, tint, flip=sign>0., seam=True)


def breeches(ch):
    cloth = Cloth()
    for side in ("L", "R"):
        cut_leg(ch, side, cloth)
    cloth.put(ch, "Trousers")
