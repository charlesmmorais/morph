"""Independent MORPH009 merge with one conflicting cell resolved to source."""
from hashlib import sha256
from struct import pack
from branch_vector import frame


def edit(amount, metadata=b""):
    fields = b"".join(pack("<IBBI", i, 1, 0, len(name)) + name
                      for i, name in enumerate([b"key", b"amount"], 1))
    table = (b"MORPH002" + pack("<II", 1, 2) + fields
             + pack("<IIIIIBqBq", 1, 2, 0, 1, 18, 1, 7, 1, amount))
    profile = pack("<II", 1, 1)
    logical = sha256(b"MORPH:MLID:v1\0" + profile + table).digest()
    physical = sha256(b"MORPH:MPID:v1\0" + table).digest()
    return (pack("<QB", 42, 2 if metadata else 1) + metadata + profile
            + logical + physical + pack("<I", len(table)) + table)


if __name__ == "__main__":
    zero = bytes(32)
    base = frame(1, zero, zero, "main", [edit(100)])
    fork = frame(2, base[-32:], base[-32:], "case", [])
    left = frame(3, base[-32:], fork[-32:], "main", [edit(120)])
    right = frame(4, fork[-32:], left[-32:], "case", [edit(80)])
    decisions = right[-32:] + base[-32:] + pack("<IIqIB", 1, 1, 7, 2, 1)
    merged = frame(5, left[-32:], right[-32:], "main", [edit(80, decisions)])
    print((b"MORPH009" + base + fork + left + right + merged).hex())
