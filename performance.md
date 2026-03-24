New challenge: make the BWT faster

Entropy loss shouldn't suffer too much on "human" files if we partition
the file in to chunks and process each chunk separately.

Idea is that we want the jump table & input vector to fit into cache.
OR we want to pack jump table values & input bytes together, like so:

```rs
#[repr(C)]
struct Node {
  next: u32,
  byte: u8, // <- this is pulled from input
}
```

From the small testing I did with the global BWT (no partitioning),
struct packing seems to have hurt performance. Leaving them separate
was faster on both The Bible and the random binary stream.

Question now is: What block size do we use?

I would like to get the struct packing working. The issue seems to be that it's
wasteful in space, since alignof(Node) is 8 bytes, aka 3 bytes wasted.

+-----------+-----------+---------------+---------------+
|Block Size | Idx  Bits | Size/Alignment|  Total Size   |
+-----------+-----------+---------------+---------------+
| 256 KB    | 18        | 4/4           | 1 MB          |               
| 512 KB    | 19        | 4/4           | 2 MB*         |               
| 1 MB      | 20        | 4/4           | 4 MB          |
| 2 MB      | 21        | 4/4           | 8 MB          |
| 4 MB      | 22        | 4/4           | 16 MB*        |
|    ...    |    ...    |      ...      |      ...      |
| 32 MB     | 25*       | 5/8           | 256 MB        |
+-----------+-----------+---------------+---------------+

Note* : If Idx Bits < 25, we can pack the idx AND input byte into a single u32
Note* : L3 cache size is 12 MB
Note* : L2 cache size is 1.2 MB per core

I ideally want to target the L2 cache, since it's local to each core,
meaning we can process each block in parallel for an even greater speedup.
Thus, **256 KB** block size is probably the best for speed.

However, I might consider a larger block size for a larger context window,
which could improve compression (this is probably a tunable parameter)
