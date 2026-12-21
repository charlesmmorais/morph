"""Emit the independent MORPH008 wire fixture used by tests/memory.rs."""
from hashlib import sha256
from struct import pack


def put(key, value):
    data = (b"MORPH002" + pack("<IIIBBI", 1, 1, 1, 1, 0, 5) + b"count"
            + pack("<IIIIBq", 1, 1, 0, 9, 1, value))
    profile = pack("<II", 1, 1)
    logical = sha256(b"MORPH:MLID:v1\0" + profile + data).digest()
    physical = sha256(b"MORPH:MPID:v1\0" + data).digest()
    return pack("<QB", key, 1) + profile + logical + physical + pack("<I", len(data)) + data


def commit(generation, parent, changes):
    body = pack("<Q32sI", generation, parent, len(changes)) + b"".join(changes)
    return pack("<I", len(body)) + body + sha256(b"MORPH:MSID:v1\0" + body).digest()


if __name__ == "__main__":
    a = commit(1, bytes(32), [put(7, 10), put(42, 10)])
    b = commit(2, a[-32:], [put(42, 11)])
    print((b"MORPH008" + a + b).hex())
