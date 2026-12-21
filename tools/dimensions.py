"""Small independent decoder and fixture generator for EXP-008."""
import io
import json
import sys
from pathlib import Path
from graph_vectors import examples, vector, count


def decode(data):
    stream = io.BytesIO(data)

    def take(n):
        b = stream.read(n)
        if len(b) != n:
            raise ValueError("truncation")
        return b

    def num(n=4, signed=False):
        return int.from_bytes(take(n), "little", signed=signed)

    def text():
        return take(num()).decode("utf8")

    def boolean():
        return [False, True][num(1)]

    def attrs():
        name = text()
        props = {}
        readers = [lambda: None, boolean, lambda: num(8, True), text,
                   lambda: ("ref", num(8))]
        for _ in range(num()):
            key = text()
            props[key] = readers[num(1)]()
        return name, props

    if take(8) != b"MORPH012":
        raise ValueError("magic")
    layout, size = num(1), num()
    n, m = num(), num()
    vertices = [(num(8), *attrs()) for _ in range(n)]
    edges = [(num(8), num(8), num(8), *attrs()) for _ in range(m)]
    expected = vector(vertices, edges)
    if stream.tell() != 13 + size or data[13:13+size].hex() != expected["canonical_hex"]:
        raise ValueError("noncanonical records")
    if layout in (1, 2):
        offsets = [num() for _ in range(n+1)]
        slots = [num() for _ in range(m)]
        if offsets[0] or offsets[-1] != m or offsets != sorted(offsets):
            raise ValueError("offsets")
        for i, (v, *_) in enumerate(vertices):
            if slots[offsets[i]:offsets[i+1]] != [j for j,e in enumerate(edges) if e[layout] == v]:
                raise ValueError("neighborhood")
    elif layout:
        raise ValueError("layout")
    if take(32).hex() != expected["mlid"] or stream.read():
        raise ValueError("footer")
    return expected


def fixtures():
    vectors = examples()
    if vectors != json.loads(Path("spec/graph-vectors.json").read_text()):
        raise ValueError("draft vectors changed")
    for name, v in vectors.items():
        c = bytes.fromhex(v["canonical_hex"])
        for tag in range(3):
            index = []
            if tag:
                index = [0] if name == "empty" else [0, 2 if tag == 1 else 0, 3, 3, 0, 1, 2]
            data = (b"MORPH012" + bytes([tag]) + count(len(c)) + c
                    + b"".join(map(count,index)) + bytes.fromhex(v["mlid"]))
            if decode(data) != v:
                raise ValueError("invalid fixture")
            yield data.hex()


if __name__ == "__main__":
    output = "\n".join(fixtures()) + "\n"
    if "--check" in sys.argv:
        if Path("tests/dimensions.hex").read_text() != output:
            raise ValueError("fixture drift")
    else:
        print(output, end="")
