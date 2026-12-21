# Graph Storage · v0.8.5 · MORPH013

[Português](GRAPH-STORAGE.pt-BR.md) · [Experiment](../docs/EXP-013.md) · [Rust](../src/graph/storage.rs) · [Python mmap](../tools/storage_mmap.py)

A graph can outgrow the memory available to its reader. MORPH013 stores immutable, directed property multigraphs in one file. A vertex lookup needs only a sorted vertex table and one record. To find its neighbors, the reader follows one row in each relevant segment. Parallel edges, self-loops, isolated vertices, sparse IDs and property types survive conversion.

![Segment layout](../assets/graph-storage.svg)

## Try it

Run from the repository root with Rust and Python 3. The following commands use Bash and new output paths. The sample generator writes its receipt to standard output. Keep the original receipt in a trusted location.

```sh
cargo build --release --bin morph-storage --example storage_lab
target/release/examples/storage_lab sample.morph 100000 > sample.json
target/release/morph-storage vertex sample.morph sample.json 50001
target/release/morph-storage edge sample.morph sample.json 50001
target/release/morph-storage out sample.morph sample.json 50001
target/release/morph-storage in sample.morph sample.json 50001
python tools/storage_mmap.py sample.morph sample.json --vertex 50001 --incoming
target/release/morph-storage audit sample.morph sample.json
```

At degree one, edge 50001 goes from 50001 to 50002. The incoming edge is 50000. Rust returns attributes and IDs. Python streams only the ID triples from a read-only mapping. Both output one JSON object per incident edge. Check exit status before accepting a streamed result because a later page may fail validation.

To convert a [MORPH012](DIMENSIONS.md) file, supply its trusted MLID. The last argument sets the maximum edges per segment. The old reader validates the source in memory. Run the interoperability check on all three historical layouts with the second command.

```sh
target/release/morph-storage convert input.morph "$MLID" output.morph 1000000 > receipt.json
python tools/storage_check.py
```

For larger input, call `storage::create` with a sorted vertex slice, the exact edge count, an iterator yielding edges in increasing ID order and a segment size. IDs must be positive and unique within each catalog. Sort property keys before writing. Duplicate keys and unknown endpoints fail. Use a new path, wait for success and retain the returned `Receipt`. An interrupted write may leave an incomplete file. There is no transaction or resume protocol.

```rust
use morph_format::graph::{Direction, storage::{Receipt, Store}};

fn outgoing(path: &str, receipt: Receipt, id: u64) -> std::io::Result<u64> {
    let mut graph = Store::open(path, receipt, 64)?;
    graph.visit(id, Direction::Out, |edge| {
        println!("{} -> {}", edge.src, edge.dst);
        true
    })
}
```

## Binary contract

Integers are unsigned little-endian unless the property type specifies otherwise. All file positions are absolute byte offsets starting at zero. A rank is the zero-based position of a vertex in ascending ID order. A slot is a zero-based edge position within one segment.

| Region in file order | Contents |
|---|---|
| Body prefix | 8 ASCII bytes `MORPH013` followed by canonical vertex records |
| Vertex table | $n$ pairs of u64 ID and u64 record offset. Last record ends at the table |
| Each segment | $k$ canonical edge records, then $k+1$ u64 positions including the end, then CSR and CSC |
| Each index | $n+1$ u32 row offsets followed by $k$ u32 slots. Slots in each row follow ascending edge ID |
| Directory prefix | u32 vertex count, u32 edge count, 32 MLID bytes, u64 vertex table position, u32 segment count |
| Segment descriptor | u32 $k$, u64 position of the edge offset table, four u32 ranks for min/max source and min/max destination |
| Digest array | One SHA-256 per body page in order, last page unpadded |
| Footer | u64 directory length followed by `MORPH013` |

Canonical vertex and edge records use the [Dimensions encoding](DIMENSIONS.md). Let $B$ be the number of bytes before the directory, $s$ the segment count, and $D$ the directory. The complete file length is

$$
|F|=B+52+28s+32\left\lceil B/65536\right\rceil+16.
$$

For a vertex of rank $i$, CSR groups edges by source and CSC by destination. Select slots in the half-open range below. Each slot $j$ locates its record via two consecutive edge offsets. Min/max bounds can skip an entire segment. A wide interval may include empty rows.

$$
J_i=[R_i,R_{i+1}),\qquad e_j=F[O_j:O_{j+1}],\quad j\in\{S_p:p\in J_i\}.
$$

## Identity, integrity and trust

Let $V$ and $E$ concatenate canonical vertex and edge records. Let $u$ encode a u32 and $w$ encode a u64. Both domain strings below end in a zero byte. The graph profile and version remain 2 and 1.

```text
L = b"MORPH:MLID:v1\0"
A = b"MORPH013:DIR\0"
```

$$
\mathrm{MLID}=\mathrm{SHA256}(L\Vert u(2)\Vert u(1)\Vert u(n)\Vert u(m)\Vert V\Vert E)
$$

$$
\mathrm{root}=\mathrm{SHA256}(A\Vert w(B)\Vert D).
$$

Repartitioning preserves MLID. Changing physical boundaries changes the directory commitment. Opening checks a trusted root and MLID, validates the directory and reads the first page. Page misses verify the digest before caching. `audit` clears the cache, checks all body pages and recomputes MLID. It does not rebuild adjacency indexes or certify a writer. Protect the receipt independently. Keep the file immutable while open, especially with `mmap`.

## Resource limits

One million vertices, 100 million edges, 4,096 segments, one million edges per segment, 1 MiB per record and 32 GiB of body data. All limits apply together. The writer retains vertex metadata, a segment of positions and the page digests. Each segment spends $8(n+1)+8k$ bytes on the two adjacency indexes. Small segments can make the repeated row tables expensive.

Rust accepts 1 through 4,096 pages of 64 KiB with least-recently-used eviction. Cache lookup scans the resident list. Python maps the file into virtual memory and caches 64 verified page copies. Directory, records, allocator and OS caches require additional space. The new interfaces support point reads and incident edges. `morph-query` uses the in-memory reader.

## Graph Execution · v0.8.6

Use `morph-storage query` to run connected patterns on MORPH013. The optional equality index lives in a separate file.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.md) · [EXP-014](../docs/EXP-014.md)
