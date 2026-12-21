"""Encode both MORPH010 modes for the published MORPH008 sample."""
from hashlib import sha256
from struct import pack
from memory_vector import commit, put


def block(data):
    return pack("<I", len(data)) + data


def archive(n, payload):
    body = b"MORPH010" + pack("<H", n) + second[-32:] + dictionary + payload
    return (body + sha256(b"MORPH:ARCHIVE:v1\0" + body).digest()).hex()


if __name__ == "__main__":
    first = commit(1, bytes(32), [put(7, 10), put(42, 10)])
    second = commit(2, first[-32:], [put(42, 11)])
    original = b"MORPH008" + first + second
    dictionary = pack("<I", 2)
    for value in (10, 11):
        edit = put(42, value)
        dictionary += edit[17:49] + block(edit[85:])
    full = pack("<I", 3)
    cursor = 0
    for index, value in ((0, 10), (0, 10), (1, 11)):
        table = put(42, value)[85:]
        start = original.index(table, cursor)
        full += block(original[cursor:start]) + pack("<I", index)
        cursor = start + len(table)
    print(archive(0, full + block(original[cursor:])))
    point = pack("<IQ", 1, 2) + second[-32:] + block(b"main") + pack("<IQIQI", 2, 7, 0, 42, 1)
    print(archive(1, point))
