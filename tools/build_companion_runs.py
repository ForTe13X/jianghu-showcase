"""Reproduce the two missing HM08 companion run tracks from the shipped hero.

Offline, Python standard library, fixed inputs only. Default checks the committed
asset. --create requires a vacant target and never overwrites a source GLB.
There are no child processes, external URIs, caches or renderer dependencies.
"""
import json
import math
from pathlib import Path
import struct
import sys


ASSETS = Path(__file__).resolve().parents[1] / 'rust/assets/models/m38_chars'
OUTPUT = ASSETS / 'companion_runs.glb'
IDENTITY = (0., 0., 0., 1.)


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def plus(a, b):
    return tuple(x + y for x, y in zip(a, b))


def inv(q):
    x, y, z, w = q
    return -x, -y, -z, w


def multiply(p, q):
    a, b, c, d = p
    x, y, z, w = q
    return (d*x + a*w + b*z - c*y, d*y - a*z + b*w + c*x,
            d*z + a*y - b*x + c*w, d*w - a*x - b*y - c*z)


def rotate(q, v):
    return multiply(multiply(q, (*v, 0.)), inv(q))[:3]


def unit(q):
    length = math.sqrt(sum(v*v for v in q))
    require(0.99 < length < 1.01, 'invalid source rotation')
    return tuple(v / length for v in q)


class Source:
    """Read only the uncompressed, packed accessors used by these three rigs."""
    def __init__(self, role):
        self.name = 'song_' + role + '_27j_Armature'
        path = ASSETS / ('song_' + role + '_27j.glb')
        require(path.resolve().parent == ASSETS and path.stat().st_size < 10_000_000, 'bad source')
        raw = path.read_bytes()
        sig, version, size, count, kind = struct.unpack_from('<4sIII4s', raw)
        require((sig, version, size, kind) == (b'glTF', 2, len(raw), b'JSON'), 'bad header')
        doc = self.doc = json.loads(raw[20:20+count])
        require(raw[24+count:28+count] == b'BIN\0', 'embedded buffer required')
        self.data = memoryview(raw)[28+count:]
        source = doc['nodes']
        skin = doc['skins'][0]
        self.joints = [source[i] for i in skin['joints']]
        self.names = [node['name'] for node in self.joints]
        require(len(self.names) == len(set(self.names)) == 27 and self.names[0] == 'Hips', 'bad skin')
        root = next(n for n in source if n['name'] == self.name)
        require(skin['joints'][0] in root['children'], 'unexpected armature path')
        self.parents = [-1] * 27
        for i, n in enumerate(self.joints):
            for child in n.get('children', []):
                j = skin['joints'].index(child)
                require(i < j, 'skeleton must be topologically sorted')
                self.parents[j] = i
        require(all(i >= 0 for i in self.parents[1:]), 'missing parent')
        self.local = [unit(n.get('rotation', IDENTITY)) for n in self.joints]
        self.rest = []
        for i, q in enumerate(self.local):
            self.rest.append(multiply(self.rest[self.parents[i]], q) if i else q)
        self.hips = self.joints[0]['translation']

    def read(self, index):
        ac = self.doc['accessors'][index]
        view = self.doc['bufferViews'][ac['bufferView']]
        require(view['buffer'] == 0 and 'byteStride' not in view and 'sparse' not in ac, 'packed only')
        width = dict(SCALAR=1, VEC3=3, VEC4=4, MAT4=16)[ac['type']]
        reader = struct.Struct('<' + str(width) + {5126: 'f', 5121: 'B'}[ac['componentType']])
        start = view.get('byteOffset', 0) + ac.get('byteOffset', 0)
        require(0 < ac['count'] <= 256, 'unexpected number of elements')
        return [reader.unpack_from(self.data, start + i*reader.size) for i in range(ac['count'])]

    def soles(self):
        inverse = self.read(self.doc['skins'][0]['inverseBindMatrices'])
        points = []
        for mesh in self.doc['meshes']:
            if 'BootSole_' not in mesh['name']:
                continue
            a = mesh['primitives'][0]['attributes']
            for v, indices, weights in zip(*(self.read(a[k]) for k in ('POSITION', 'JOINTS_0', 'WEIGHTS_0'))):
                influences = []
                for j, w in zip(indices, weights):
                    if w > 0.:
                        mat = inverse[j]
                        local = tuple(sum(mat[c*4+r]*x for c, x in enumerate((*v, 1.))) for r in range(3))
                        influences.append((j, w, local))
                points.append(influences)
        require(len(points) == 208, 'expected the paired shoe meshes')
        return points

    def run(self):
        clip = self.doc['animations'][2]
        require(clip['name'] == 'Run_Strut_Fluid', 'not the measured run')
        tracks = {}
        for ch in clip['channels']:
            tgt = ch['target']
            joint = self.doc['nodes'][tgt['node']]['name']
            if tgt['path'] != 'rotation' and (joint, tgt['path']) != ('Hips', 'translation'):
                continue
            s = clip['samplers'][ch['sampler']]
            require(len(self.read(s['input'])) == 33 and all(
                abs(t - (i+1)/30) < 1e-6 for i, (t,) in enumerate(self.read(s['input']))), 'unexpected time base')
            tracks[joint if tgt['path'] == 'rotation' else 'travel'] = self.read(s['output'])
        return tracks


def transfer(source, target):
    """Carry each rotation through the common character-space rest frame."""
    require(source.names == target.names and source.parents == target.parents, 'incompatible skeletons')
    reference = source.run()
    result = {}
    for i, name in enumerate(target.names):
        basis = multiply(inv(source.rest[i]), target.rest[i])
        left = multiply(multiply(target.local[i], inv(basis)), inv(source.local[i]))
        result[name] = [unit(multiply(multiply(left, q), basis)) for q in reference[name]]
    soles = target.soles()
    result['travel'] = []
    for t, p in enumerate(reference['travel']):
        scale = target.hips[1]/source.hips[1]
        hips = [base + scale*(value-offset) for base, value, offset in zip(target.hips, p, source.hips)]
        positions, rotations = [hips], [result['Hips'][t]]
        for i in range(1, len(target.names)):
            j = target.parents[i]
            positions.append(plus(positions[j], rotate(rotations[j], target.joints[i]['translation'])))
            rotations.append(multiply(rotations[j], result[target.names[i]][t]))
        floor = min(sum(w*(positions[j][1] + rotate(rotations[j], v)[1]) for j, w, v in point)
                    for point in soles)
        require(abs(floor) < 0.11, 'retargeted sole too far from ground')
        hips[1] -= floor
        result['travel'].append(hips)
    return result


def bake():
    source = Source('hero_xingzhe')
    blob = bytearray()
    views, accessors, animations, nodes, roots = [], [], [], [], []

    def pack(values, kind):
        offset = len(blob)
        for v in values:
            blob.extend(struct.pack('<' + str(len(v)) + 'f', *v))
        views.append(dict(buffer=0, byteOffset=offset, byteLength=len(blob)-offset))
        ac = dict(bufferView=len(views)-1, componentType=5126, count=len(values), type=kind)
        if kind == 'SCALAR':
            ac.update(min=values[0], max=values[-1])
        accessors.append(ac)
        return len(accessors)-1

    clock = pack([[(i+1)/30] for i in range(33)], 'SCALAR')
    for role in ('heroine_linwan', 'scholar_su'):
        rig = Source(role)
        motion = transfer(source, rig)
        base = len(nodes)+1
        roots.append(base-1)
        nodes.append(dict(name=rig.name, children=[base]))
        channels, samplers = [], []
        for i, name in enumerate(rig.names):
            node = dict(name=name, translation=rig.joints[i]['translation'], rotation=rig.local[i])
            children = [base+k for k, j in enumerate(rig.parents) if j == i]
            if children:
                node['children'] = children
            nodes.append(node)
            for track, attr, kind in [(name, 'rotation', 'VEC4'), ('travel', 'translation', 'VEC3')]:
                if i and attr == 'translation':
                    continue
                channels.append(dict(sampler=len(samplers), target=dict(node=base+i, path=attr)))
                samplers.append(dict(input=clock, output=pack(motion[track], kind), interpolation='LINEAR'))
        animations.append(dict(name=role+'_run', channels=channels, samplers=samplers))
    doc = dict(asset=dict(version='2.0', generator='Jianghu HM08 companion retarget'),
               scenes=[dict(nodes=roots)], scene=0, nodes=nodes, animations=animations,
               buffers=[dict(byteLength=len(blob))], accessors=accessors, bufferViews=views)
    header = json.dumps(doc, separators=(',', ':'), allow_nan=False).encode('ascii')
    header += b' '*(-len(header) % 4)
    return (struct.pack('<4sIII4s', b'glTF', 2, 28+len(header)+len(blob), len(header), b'JSON')
            + header + struct.pack('<I4s', len(blob), b'BIN\0') + bytes(blob))


if __name__ == '__main__':
    require(ASSETS.resolve() == ASSETS and OUTPUT.resolve().parent == ASSETS, 'unexpected asset root')
    require(sys.argv[1:] in ([], ['--create']), 'usage: build_companion_runs.py [--create]')
    result = bake()
    if sys.argv[1:]:
        with OUTPUT.open('xb') as out:
            out.write(result)
    require(OUTPUT.stat().st_size == len(result) and result == OUTPUT.read_bytes(), 'stale run asset')
    print(f'{OUTPUT.name} matches both 27-joint retargets, {len(result)} bytes')
