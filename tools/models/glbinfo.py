#!/usr/bin/env python3
'''打印 GLB 的节点、材质与包围盒（glTF/Bevy 坐标：X 右、Y 上、Z 朝前）。

用法：python3 tools/models/glbinfo.py model.glb [--nodes]
用于核对 sculta 导出的模型：命名节点、材质名、整体与逐节点包围盒、三角形数。
'''

import json
import struct
import sys


def load(path):
    data = open(path, 'rb').read()
    magic, _version, _total = struct.unpack('<4sII', data[:12])
    if magic != b'glTF':
        raise SystemExit('不是 GLB 文件: ' + path)
    length, kind = struct.unpack('<II', data[12:20])
    if kind != 0x4E4F534A:
        raise SystemExit('第一个块不是 JSON')
    return json.loads(data[20:20 + length]), len(data)
def quat_rotate(q, v):
    x, y, z, w = q
    vx, vy, vz = v
    tx = 2.0 * (y * vz - z * vy)
    ty = 2.0 * (z * vx - x * vz)
    tz = 2.0 * (x * vy - y * vx)
    return (
        vx + w * tx + (y * tz - z * ty),
        vy + w * ty + (z * tx - x * tz),
        vz + w * tz + (x * ty - y * tx),
    )


def apply_trs(node, point):
    scale = node.get('scale', [1.0, 1.0, 1.0])
    p = (point[0] * scale[0], point[1] * scale[1], point[2] * scale[2])
    if 'rotation' in node:
        p = quat_rotate(node['rotation'], p)
    t = node.get('translation', [0.0, 0.0, 0.0])
    return (p[0] + t[0], p[1] + t[1], p[2] + t[2])


def corners(lo, hi):
    return [
        (x, y, z)
        for x in (lo[0], hi[0])
        for y in (lo[1], hi[1])
        for z in (lo[2], hi[2])
    ]


def merge(bounds, lo, hi):
    if bounds is None:
        return [list(lo), list(hi)]
    if bounds[0] is None:
        bounds[0] = list(lo)
        bounds[1] = list(hi)
        return bounds
    for i in range(3):
        bounds[0][i] = min(bounds[0][i], lo[i])
        bounds[1][i] = max(bounds[1][i], hi[i])
    return bounds


def fmt(v):
    return '[' + ', '.join('{:+.3f}'.format(x) for x in v) + ']'
def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    show_nodes = '--nodes' in sys.argv[2:]
    path = sys.argv[1]
    gltf, size = load(path)
    nodes = gltf.get('nodes', [])
    meshes = gltf.get('meshes', [])
    materials = gltf.get('materials', [])
    accessors = gltf.get('accessors', [])

    def walk(index, bounds, depth, rows):
        node = nodes[index]
        local = None
        tris = 0
        names = []
        if 'mesh' in node:
            for prim in meshes[node['mesh']]['primitives']:
                acc = accessors[prim['attributes']['POSITION']]
                pts = [apply_trs(node, c) for c in corners(acc['min'], acc['max'])]
                lo = [min(p[i] for p in pts) for i in range(3)]
                hi = [max(p[i] for p in pts) for i in range(3)]
                local = merge(local, lo, hi)
                if 'indices' in prim:
                    tris += accessors[prim['indices']]['count'] // 3
                else:
                    tris += acc['count'] // 3
                mat = prim.get('material')
                if mat is not None:
                    names.append(materials[mat].get('name', str(mat)))
        if local is not None:
            merge(bounds, local[0], local[1])
        rows.append((depth, node.get('name', '#' + str(index)), node.get('translation', [0, 0, 0]), local, tris, names))
        for child in node.get('children', []):
            walk(child, bounds, depth + 1, rows)
    bounds = [None, None]
    rows = []
    for scene in gltf.get('scenes', []):
        for root in scene.get('nodes', []):
            walk(root, bounds, 0, rows)

    total_tris = sum(r[4] for r in rows)
    print('{}: {} bytes, {} nodes, {} triangles'.format(path, size, len(rows), total_tris))
    if bounds[0] is not None:
        lo, hi = bounds
        size3 = [hi[i] - lo[i] for i in range(3)]
        center = [(hi[i] + lo[i]) / 2 for i in range(3)]
        print('  overall min {} max {}'.format(fmt(lo), fmt(hi)))
        print('  size (x, y, z) {}  center {}'.format(fmt(size3), fmt(center)))
    if show_nodes:
        for depth, name, translation, local, tris, names in rows:
            pad = '  ' * (depth + 1)
            line = '{}{}  t={}  tris={}'.format(pad, name, fmt(translation), tris)
            if names:
                line += '  mat=' + ','.join(sorted(set(names)))
            if local is not None:
                line += '  min {} max {}'.format(fmt(local[0]), fmt(local[1]))
            print(line)


if __name__ == '__main__':
    main()
