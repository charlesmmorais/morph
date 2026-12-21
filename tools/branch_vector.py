"""Independent MORPH009 fixture. Reuse the MORPH002 table encoder."""
from hashlib import sha256
from struct import pack
from memory_vector import put


def frame(generation, parent, previous, name, edits):
    label = name.encode("ascii")
    body = (pack("<Q32s32sB", generation, parent, previous, len(label))
            + label + pack("<I", len(edits)) + b"".join(edits))
    return pack("<I", len(body)) + body + sha256(b"MORPH:MSID:v2\0" + body).digest()


if __name__ == "__main__":
    zero = bytes(32)
    first = frame(1, zero, zero, "main", [put(42, 100)])
    second = frame(2, first[-32:], first[-32:], "main", [put(42, 110)])
    fork = frame(3, first[-32:], second[-32:], "case-A", [])
    change = frame(4, fork[-32:], fork[-32:], "case-A", [put(42, 120)])
    print((b"MORPH009" + first + second + fork + change).hex())
