"""Read-only, independent MORPH013 adjacency reader. Use a trusted receipt."""
import argparse
import hashlib
import json
import mmap
import struct
from functools import lru_cache
from pathlib import Path

PAGE = 65536
MAGIC = b"MORPH013"


def require(condition):
    if not condition:
        raise ValueError("invalid MORPH013 data or receipt")


class MappedGraph:
    """Use with an immutable file. Never truncate a live mapping."""

    def __init__(self, mapping, receipt):
        self.data = mapping
        size = len(mapping)
        require(size >= 24 and mapping[-8:] == MAGIC)
        length, = struct.unpack_from("<Q", mapping, size - 16)
        self.body = size - 16 - length
        require(8 <= self.body <= 32 << 30 and 52 <= length <= 17 << 20)
        directory = mapping[self.body:size - 16]
        h = hashlib.sha256(b"MORPH013:DIR\0" + struct.pack("<Q", self.body))
        h.update(directory)
        require(h.hexdigest() == receipt["root"])
        n, m, mlid, vt, count = struct.unpack_from("<II32sQI", directory)
        require(mlid.hex() == receipt["mlid"] and n <= 1_000_000 and m <= 100_000_000)
        require(8 <= vt <= self.body and count <= 4096)
        cut = 52 + 28 * count
        require(length == cut + 32 * ((self.body + PAGE - 1) // PAGE))
        self.n, self.m, self.vt = n, m, vt
        self.segments = []
        start = vt + n * 16
        total = 0
        for k, table, a, b, c, d in struct.iter_unpack("<IQ4I", directory[52:cut]):
            require(1 <= k <= 1_000_000 and start < table <= self.body)
            require(a <= b < n and c <= d < n)
            self.segments.append((start, table, k, (a, c), (b, d)))
            start = table + 8 * (k + 1) + 8 * (n + 1 + k)
            total += k
        require(start == self.body and total == m)
        self.digests = directory[cut:]
        self.page = lru_cache(maxsize=64)(self._page)
        require(self.page(0)[:8] == MAGIC)

    def _page(self, i):
        data = self.data[i * PAGE:min((i + 1) * PAGE, self.body)]
        require(hashlib.sha256(data).digest() == self.digests[32*i:32*i+32])
        return data

    def unpack(self, fmt, offset):
        length = struct.calcsize(fmt)
        require(0 <= offset <= self.body - length)
        i, j = divmod(offset, PAGE)
        buf = self.page(i)
        if j + length > len(buf):
            buf = buf[j:] + self.page(i+1)[:j+length-len(buf)]
            j = 0
        return struct.unpack_from(fmt, buf, j)

    def incident(self, vertex, incoming=False):
        lo, hi = 0, self.n
        while lo < hi:
            rank = (lo + hi) // 2
            current, = self.unpack("<Q", self.vt + 16 * rank)
            if current == vertex:
                break
            if current < vertex:
                lo = rank + 1
            else:
                hi = rank
        else:
            return
        for start, table, k, low, high in self.segments:
            if not low[incoming] <= rank <= high[incoming]:
                continue
            index = table + 8 * (k + 1) + incoming * 4 * (self.n + 1 + k)
            first, last = self.unpack("<II", index + 4 * rank)
            require(first <= last <= k)
            for j in range(first, last):
                slot, = self.unpack("<I", index + 4 * (self.n + 1 + j))
                require(slot < k)
                a, b = self.unpack("<QQ", table + 8 * slot)
                require(start <= a < b <= table and 33 <= b - a <= 1 << 20)
                edge = self.unpack("<QQQ", a)
                require(edge[1 + incoming] == vertex)
                yield edge


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("file", type=Path)
    parser.add_argument("receipt", type=Path)
    parser.add_argument("--vertex", type=int)
    parser.add_argument("--incoming", action="store_true")
    parser.add_argument("--check-lab", action="store_true")
    args = parser.parse_args()
    receipt = json.loads(args.receipt.read_bytes())
    with args.file.open("rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as mm:
        g = MappedGraph(mm, receipt)
        if args.check_lab:
            v, d = receipt["vertex"], receipt["degree"]
            require((g.n, g.m) == (receipt["vertices"], receipt["edges"]))
            out = list(g.incident(v))
            inc = list(g.incident(v, True))
            require(out == [((v-1)*d+j, v, v+j) for j in range(1, d+1)])
            require(inc == [((v-j-1)*d+j, v-j, v) for j in range(d, 0, -1)])
            require(sum(e[0] for e in inc) == receipt["in_sum"])
            require(sum(e[0] for e in out) == receipt["out_sum"])
            print(json.dumps({"mmap_edges": g.m, "checked": len(inc)+len(out),
                              "page_misses": g.page.cache_info().misses}))
        elif args.vertex is not None:
            for edge in g.incident(args.vertex, args.incoming):
                print(json.dumps(dict(zip(("id", "src", "dst"), edge))))
        else:
            parser.error("provide --vertex or --check-lab")


if __name__ == "__main__":
    main()
