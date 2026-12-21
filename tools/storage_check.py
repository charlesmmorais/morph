"""Cross-check all three MORPH012 layouts and the independent mmap reader."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

exe = Path("target/release/morph-storage" + (".exe" if sys.platform == "win32" else ""))
mlid = json.loads(Path("spec/graph-vectors.json").read_text())["multi"]["mlid"]


def run(*args):
    return subprocess.check_output([str(exe), *map(str, args)])


def check(ok):
    if not ok:
        raise ValueError("MORPH013 conversion mismatch")


with tempfile.TemporaryDirectory() as tmp:
    base = Path(tmp)
    old = base / "input"
    receipt = base / "receipt.json"
    golden = json.loads(Path("spec/graph-storage-vectors.json").read_text())
    roots = set()
    for i, row in enumerate(Path("tests/dimensions.hex").read_text().splitlines()[3:]):
        old.write_bytes(bytes.fromhex(row))
        file = base / f"converted-{i}"
        receipt.write_bytes(run("convert", old, mlid, file, 1))
        result = json.loads(receipt.read_bytes())
        roots.add(result["root"])
        check(result["root"] == golden["root"])
        check(file.read_bytes() == bytes.fromhex(golden["file_hex"]))
        check(result["mlid"] == mlid)
        check(json.loads(run("audit", file, receipt)) == {"verified": True, "vertices": 3, "edges": 3})
        check(json.loads(run("vertex", file, receipt, 1))["attrs"]["properties"]["name"] == "Ana")
        check(json.loads(run("edge", file, receipt, 10))["dst"] == 2)
        index = base / f"name-{i}.idx"
        digest = run("index", file, receipt, "name", index).decode().strip()
        statement = "MATCH (a)-[r]->(b) WHERE a.name='Ana' RETURN ID(r)"
        answer = json.loads(run("query", file, receipt, statement, 3, index, digest))
        check(answer["rows"] == [[10], [11]] and answer["workers"] == 3)
        for command, expected in [("in", [10, 11, 12]), ("out", [12])]:
            ids = [json.loads(line)["id"] for line in run(command, file, receipt, 2).splitlines()]
            check(ids == expected)
            other = subprocess.check_output([sys.executable, "tools/storage_mmap.py", file, receipt,
                                             "--vertex", "2"] + (["--incoming"] if command == "in" else []))
            check(ids == [json.loads(line)["id"] for line in other.splitlines()])
    check(len(roots) == 1)
    print("MORPH012 => MORPH013 verified", mlid, roots.pop())
