"""Independent integer checks for the published EXP-014 samples (Python 3)."""
import json
from pathlib import Path
from statistics import median

# Recreate the attachment process without graph storage or query code.
pool = [1, 2, 3, 4]
state = 1729
degrees = [0] * 20_000
direct = total = paths = 0
for target in range(5, 20_001):
    owners = []
    while len(owners) < 4:
        state = (state * 6364136223846793005 + 1442695040888963407) % (2**64)
        owner = pool[(state >> 16) % len(pool)]
        if owner not in owners:
            owners.append(owner)
    for owner, share in zip(owners, (40, 30, 20, 10)):
        degrees[owner - 1] += 1
        if target % 100 == 7:
            paths += 4 if owner >= 5 else 0
            if share > 25:
                direct += 1
                total += share
    pool.extend(owners + [target])
degrees.sort()


def check(actual, expected):
    if actual != expected:
        raise ValueError((actual, expected))


for system in ("linux", "windows", "macos"):
    data = json.loads(Path(f"results/EXP-014/{system}.json").read_text())
    check([x["edges"] for x in data["cases"]], ([10**7, 10**8] if system == "linux" else [10**5]) + [79984])
    for case in data["cases"]:
        if case["kind"] == "companies":
            check([case["out_degree_p50"], case["out_degree_p99"], case["out_degree_max"]],
                  [degrees[9999], degrees[19799], degrees[-1]])
            expected = {"scan": [[direct, total]], "indexed": [[direct, total]],
                        "paths": [[paths]], "parallel": [[paths]]}
        else:
            d = case["edges"] // 100_000
            incoming = sum((50000 - j) * d + j for j in range(1, d + 1))
            expected = {"incoming": [[d, incoming]], "paths": [[d, 50003, 50002 + d]],
                        "parallel": [[d, 50003, 50002 + d]]}
        for key, rows in expected.items():
            q = case[key]
            check(q["rows"], rows)
            check(len(q["samples"]), 6)
            for sample in q["samples"]:
                check(sample[2], rows[0][0])
            print(system, case["edges"], key, median(s[0] for s in q["samples"][1:]) / 1e6, "ms")
