"""Memory draft: executable graph identity examples, not a container reader."""
import hashlib
import json
import struct


def uint(n, width=8):
    if type(n) is not int or not 0 < n < 2 ** (8 * width):
        raise ValueError("expected a positive identifier")
    return n.to_bytes(width, "little")


def count(n):
    return struct.pack("<I", n)


def text(value):
    raw = value.encode("utf8")
    if len(raw) > 65535:
        raise ValueError("string too long")
    return count(len(raw)) + raw


def scalar(v):
    if v is None:
        return b"\x00"
    if type(v) is bool:
        return b"\x01" + bytes([v])
    if type(v) is int:
        return b"\x02" + struct.pack("<q", v)
    if type(v) is str:
        return b"\x03" + text(v)
    if type(v) is tuple and len(v) == 2 and v[0] == "ref":
        return b"\x04" + uint(v[1])
    raise ValueError("unknown property type")


def attributes(label, props):
    if not label or "" in props or len(props) > 1024:
        raise ValueError("invalid label or property map")
    return text(label) + count(len(props)) + b"".join(
        text(k) + scalar(props[k]) for k in sorted(props)
    )


def canonical(vertices, edges):
    ids = {v[0] for v in vertices}
    if len(ids) != len(vertices) or len({e[0] for e in edges}) != len(edges):
        raise ValueError("duplicate ID")
    if len(vertices) > 1000000 or len(edges) > 4000000:
        raise ValueError("too many records")
    data = bytearray(count(len(vertices)) + count(len(edges)))
    for i, label, props in sorted(vertices):
        data.extend(uint(i) + attributes(label, props))
    for i, src, dst, label, props in sorted(edges):
        if src not in ids or dst not in ids:
            raise ValueError("dangling endpoint")
        data.extend(uint(i) + uint(src) + uint(dst) + attributes(label, props))
    if len(data) > 64 * 1024**2:
        raise ValueError("canonical stream too large")
    return bytes(data)


def vector(vertices, edges):
    data = canonical(vertices, edges)
    prefix = b"MORPH:MLID:v1\0" + struct.pack("<II", 2, 1)
    return {"canonical_hex": data.hex(), "mlid": hashlib.sha256(prefix + data).hexdigest()}


def examples():
    vertices = [(1, "person", {"name": "Ana", "active": True}),
                (2, "project", {"name": "MORPH"}), (3, "isolated", {})]
    edges = [(10, 1, 2, "works", {"rank": -1}), (11, 1, 2, "works", {}),
             (12, 2, 2, "links", {"note": None, "doc": ("ref", 42)})]
    expected = vector(vertices, edges)
    for index in (1, 2):  # CSR by source, CSC by destination
        # Each slot retains the opposite endpoint, edge ID, label and properties.
        offsets, slots = [0], []
        for v, *_ in vertices:
            slots.extend((e[0], e[3-index], *e[3:]) for e in edges if e[index] == v)
            offsets.append(len(slots))
        restored = []
        for j, (v, *_) in enumerate(vertices):
            for i, other, label, props in slots[offsets[j]:offsets[j+1]]:
                src, dst = (v, other) if index == 1 else (other, v)
                restored.append((i, src, dst, label, props))
        if vector(vertices[::-1], restored[::-1]) != expected:
            raise AssertionError("layout changed identity")
    reordered = [(1, "person", {"active": True, "name": "Ana"}), *vertices[1:]]
    if vector(reordered, edges) != expected:
        raise AssertionError("map order changed identity")
    for changed in (edges[1:], [(10, 2, 1, "works", {"rank": -1}), *edges[1:]],
                    [*edges[:2], (12, 2, 2, "links", {"doc": ("ref", 42)})]):
        if vector(vertices, changed)["mlid"] == expected["mlid"]:
            raise AssertionError("mutation missed")
    for vs, es in [(vertices * 2, edges), (vertices, edges * 2),
                   (vertices[:1], edges), ([(0, "person", {})], [])]:
        try:
            canonical(vs, es)
        except ValueError:
            continue
        raise AssertionError("invalid graph accepted")
    return {"empty": vector([], []), "multi": expected}


if __name__ == "__main__":
    print(json.dumps(examples(), indent=2))
