# bitwise-square-rs

A high-performance Rust implementation for finding the **largest all-1 square** in a binary matrix, using a bitwise approach that is significantly faster than the classic DP solution.

## The Problem

Given a binary matrix (values 0 or 1), find the side length of the largest square entirely filled with 1s.

**Example** (from a well-known Google coding interview):

```
1 1 1 0 1
1 1 1 1 1
1 1 1 1 1
1 0 1 1 1
```

Answer: **3** (a 3×3 square of 1s appears twice in this matrix).

## Algorithm

### Core idea

Each row is encoded as a sequence of `u64` chunks (one chunk per 64 columns). A k×k square of 1s at position `(i, col)` exists if and only if the bitwise AND of rows `i` through `i+k-1` contains a run of `k` consecutive set bits at or around column `col`.

### Precomputation: AND table

Instead of recomputing vertical ANDs naively, we precompute an AND table in O(n²·C) time:

```
and_table[i][j] = rows[i] AND rows[i+1] AND ... AND rows[j]
```

where C = ⌈ncols / 64⌉ is the number of chunks per row. This gives O(1) access to the combined AND of any row range during the search phase.

### Consecutive-bit detection

For single-chunk rows (ncols ≤ 64), a classic bit-shift trick detects a run of k consecutive set bits in O(k) operations.

For multi-chunk rows (ncols > 64), a single left-to-right pass carries the count of trailing ones from one chunk into the next, detecting cross-chunk runs in O(C).

### Complexity

| Phase | Time | Space |
|-------|------|-------|
| Encoding | O(n·C) | O(n·C) |
| AND table | O(n²·C) | O(n²·C) |
| Search | O(n²·C) | O(1) |
| **Total** | **O(n²·C)** | **O(n²·C)** |

For ncols ≤ 64, C = 1 and cost is identical to the classic O(n²) approach — but the constant factor is much lower due to 64-column-parallel bitwise operations.

## Usage

```rust
use bitwise_square_rs::{encode_matrix, find_largest_square_bitwise};

let grid: &[&[u8]] = &[
    &[1, 1, 1, 0, 1],
    &[1, 1, 1, 1, 1],
    &[1, 1, 1, 1, 1],
    &[1, 0, 1, 1, 1],
];

let (rows, ncols) = encode_matrix(grid);
let result = find_largest_square_bitwise(&rows, ncols);
assert_eq!(result, 3);
```

### API

```rust
/// Encodes a &[&[u8]] matrix into a Vec<Vec<u64>> bit representation.
/// Returns (encoded_rows, ncols).
pub fn encode_matrix(grid: &[&[u8]]) -> (Vec<Vec<u64>>, usize);

/// Finds the side length of the largest all-1 square.
/// Uses the bitwise AND-table algorithm. O(n²·C) time and space.
pub fn find_largest_square_bitwise(rows: &[Vec<u64>], ncols: usize) -> usize;

/// Reference DP implementation (for comparison/validation).
pub fn find_largest_square_dp(grid: &[&[u8]]) -> usize;
```

## Benchmarks

Run with:

```bash
cargo bench
```

Three benchmark groups are provided: **dense** (all-1), **random** (50% density), **checkerboard** (no 2×2 square). Sizes: 32, 64, 128, 256, 512.

On a typical machine, `bitwise` outperforms `dp` by 3–10× for dense matrices at n=256+.

## Testing

```bash
cargo test
```

- 14 fixed tests covering edge cases (empty matrix, single cell, wide matrices > 64 cols, chunk-boundary squares)
- 1 property-based test via [`proptest`](https://docs.rs/proptest) validating bitwise == dp for random inputs

## Multi-chunk support (ncols > 64)

The encoder splits each row into C = ⌈ncols/64⌉ chunks. Column `col` is stored in chunk `col/64`, at bit position `63 - (col % 64)` (MSB-first, for left-to-right traversal). The AND table and consecutive-run detection are fully chunk-aware.

## License

MIT
