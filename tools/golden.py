"""Independent MORPH002 golden vector generator (Python standard library)."""
import hashlib
import struct
from pathlib import Path

def u32(n): return struct.pack("<I", n)
def blob(b): return u32(len(b)) + b
def digest(domain, data): return hashlib.sha256(domain + b"\0" + data).hexdigest()

def generate():
    schema = b"MORPH002" + u32(2) + u32(2)
    schema += u32(1) + bytes([1, 0]) + blob(b"id")
    schema += u32(2) + bytes([4, 1]) + blob(b"name")
    rows = [(b"\1" + struct.pack("<q", 1), b"\1" + blob("Olá".encode())), (b"\1" + struct.pack("<q", 2), b"\0")]
    def encode(groups):
        payloads = [b"".join(row[i] for row in rows for i in group) for group in groups]
        return schema + u32(len(groups)) + b"".join(u32(len(g)) + b"".join(map(u32,g)) + u32(len(p)) for g,p in zip(groups,payloads)) + b"".join(payloads)
    a,b = encode([[0,1]]),encode([[0],[1]])
    return "\n".join([a.hex(),b.hex(),digest(b"MORPH:MLID:v1",u32(1)+u32(1)+a),digest(b"MORPH:MPID:v1",a),digest(b"MORPH:MPID:v1",b)])+"\n"

if __name__ == "__main__":
    import sys
    Path(sys.argv[1]).write_text(generate(), encoding="ascii")
