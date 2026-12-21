"""Summarize the EXP-002/003 CSV snapshot. Python 3.9+, standard library."""
import csv
import sys
from pathlib import Path
from statistics import median
from math import ceil

SYSTEMS = ("ubuntu", "windows", "macos")
LAYOUTS = ("row", "hybrid", "column")
READS = {(layout, op) for layout in LAYOUTS
         for op in ("full", "narrow", "pair", *("convert_" + x for x in LAYOUTS if x != layout))}
CODECS = {(dist, codec) for dist in ("monotonic", "narrow", "wide")
          for codec in ("pack", "delta_pack", "zstd")}


def samples(path, codec):
    fields = ("distribution,codec,rep,raw_bytes,payload_bytes,encode_ns,decode_ns"
              if codec else "rows,layout,operation,rep,file_bytes,read_bytes,elapsed_ns")
    groups = {}
    with path.open(encoding="utf-8", newline="") as stream:
        reader = csv.reader(stream)
        if next(reader, []) != fields.split(","):
            raise ValueError(f"{path}: unexpected header")
        for row in reader:
            if len(row) != 7 or (not codec and row.pop(0) != "10000"):
                raise ValueError(f"{path}:{reader.line_num}: unexpected shape")
            key = tuple(row[:2])
            rep, base, size, *times = map(int, row[2:])
            group = groups.setdefault(key, {})
            if (rep in group or min(base, size, *times) <= 0
                    or (codec and base != 80000) or (not codec and size > base)):
                raise ValueError(f"{path}:{reader.line_num}: invalid sample")
            group[rep] = (base, size, *times)
    if groups.keys() != (CODECS if codec else READS):
        raise ValueError(f"{path}: missing or unexpected cases")
    for key, group in sorted(groups.items()):
        if group.keys() != set(range(10)) or len({v[:2] for v in group.values()}) != 1:
            raise ValueError(f"{path}: inconsistent repetitions for {key}")
        for metric, values in zip(fields.split(",")[-(2 if codec else 1):],
                                  list(zip(*group.values()))[2:]):
            yield (*key, *group[0][:2], metric, f"{median(values):.1f}",
                   sorted(values)[ceil(.95 * len(values)) - 1])


def report(root):
    rows = []
    for system in SYSTEMS:
        for codec in (False, True):
            name = ("codec-" if codec else "") + f"benchmark-{system}.csv"
            rows.extend((system, *r) for r in samples(root / name, codec))
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow("system,case,method,base_bytes,observed_bytes,metric,median_ns,p95_ns".split(","))
    writer.writerows(rows)


if __name__ == "__main__":
    report(Path(sys.argv[1]) if len(sys.argv) > 1 else Path("results/50724630573"))
