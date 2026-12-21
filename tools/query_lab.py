"""EXP-011. Exercise the release binary with both synthetic and golden input."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

exe = Path("target/release/morph-query" + (".exe" if sys.platform=="win32" else ""))


def run(q, *args):
    return json.loads(subprocess.check_output([str(exe), *(args or ["--demo"]), q]))


report = {}
cases = [
    ("ownership", "MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa) WHERE r.percentual > 25 RETURN a.nome, b.nome, r.percentual",
     [["Aurora","Boreal",40],["Boreal","Cais",60],["Cais","Duna",35]]),
    ("groups", "MATCH (a)-[r]->(b) RETURN a.nome, COUNT(*), SUM(r.percentual)",
     [["Aurora",2,65],["Boreal",1,60],["Cais",1,35],["Duna",1,10]]),
    ("trails", "MATCH (a)-[:PARTICIPA*1..3]->(b) WHERE ID(a) = 1 AND ID(b) = 4 RETURN PATH(), EDGES(), LENGTH()",
     [[[1,2,3,4],[10,12,13],3],[[1,3,4],[11,13],2]]),
]
for key, q, expected in cases:
    out = run(q)
    if out["rows"] != expected:
        raise ValueError(out)
    report[key] = dict(query=q, **out)

q = "MATCH (a:person)-[r:works]->(b:project) RETURN ID(a), ID(r), ID(b)"
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp)/"multi.morph"
    expected = json.loads(Path("spec/graph-vectors.json").read_text())["multi"]["mlid"]
    for i, h in enumerate(Path("tests/dimensions.hex").read_text().splitlines()[3:]):
        path.write_bytes(bytes.fromhex(h))
        out = run(q, str(path), expected)
        if out["rows"] != [[1,10,2],[1,11,2]] or out["inspected"] != [2,2,3][i]:
            raise ValueError(out)
        report[["list","csr","csc"][i]] = dict(query=q, **out)
print(json.dumps(report, indent=2, sort_keys=True))
