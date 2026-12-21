"""Independent MORPH011 vector with two groups, two fields and nulls."""
from hashlib import sha256
from struct import pack


def vector():
    schema = (b"MORPH002" + pack("<II", 0, 2)
              + pack("<IBBI", 1, 1, 1, 2) + b"id"
              + pack("<IBBI", 2, 4, 1, 4) + b"name"
              + pack("<IIIII", 1, 2, 0, 1, 0))
    index = pack("<I", len(schema)) + schema + pack("<I", 2)
    body = b"MORPH011"
    groups = [
        (2, [(pack("<BqB", 1, -7, 0), (1, -7, -7)),
             (pack("<BI", 1, 4) + "Olá".encode() + bytes(1), (0, 0, 0))]),
        (1, [(bytes(1), (0, 0, 0)), (pack("<BI", 1, 0), (0, 0, 0))]),
    ]
    for count, pages in groups:
        index += pack("<I", count)
        for data, bounds in pages:
            index += pack("<QIBqq", len(body), len(data), *bounds)
            index += sha256(b"MORPH:MPID:v1\0" + data).digest()
            body += data
    seal = sha256(b"MORPH:HORIZON:v1\0" + index).digest()
    return body + index + pack("<I", len(index)) + seal + b"MORPH011"


if __name__ == "__main__":
    print(vector().hex())
