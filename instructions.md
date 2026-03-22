# Analysis of the Google Problem and a High-Performance Bitwise Solution

This document presents an alternative, high-performance approach to solving the **largest all-1 square** problem in a binary matrix, as illustrated in the Google video *How to solve a Google coding interview question*.

The goal is to show:

- how to transform the matrix into a bitwise representation
- how to use vertical ANDs to detect squares
- how to identify runs of consecutive set bits
- why this approach is massively faster than classic solutions
- how to prepare a rigorous technical evaluation (benchmarks, CPU costs, robustness)

> This work is intended for publication — the analysis must therefore be rigorous, reproducible, and backed by solid tests.

---

## 1. The Problem (Google Example)

The matrix used in the video is:

```
1 1 1 0 1
1 1 1 1 1
1 1 1 1 1
1 0 1 1 1
```

The largest all-1 square in this example has side **3×3**, and it appears **twice**:

- top-left
- bottom-right

The classic DP solution works, but we propose here a **bitwise** approach, much closer to the hardware and extremely fast.

---

## 2. Core Idea: Encoding Each Row as a Binary Word

Each row is converted to an integer (`u64` in our Rust implementation):

```
Row 0 : 1 1 1 0 1  ->  0b11101  =  29
Row 1 : 1 1 1 1 1  ->  0b11111  =  31
Row 2 : 1 1 1 1 1  ->  0b11111  =  31
Row 3 : 1 0 1 1 1  ->  0b10111  =  23
```

This representation allows bitwise operations in **a single CPU cycle** to process up to 64 columns simultaneously.

---

## 3. Detecting a k×k Square via Vertical AND

For a square of side k, the procedure is:

1. Take a block of k consecutive rows
2. Compute their vertical AND: `and_row = row[i] & row[i+1] & ... & row[i+k-1]`
3. In `and_row`, look for a **run of k consecutive set bits**
4. If such a run exists → a k×k square exists

---

## 4. Full Example on the Google Matrix

### Searching for a 4×4 Square

```
AND(rows 0..3) = 29 & 31 & 31 & 23 = 0b10101 = 21
```

The result `10101` contains no run of 4 consecutive set bits → no 4×4 square.

### Searching for a 3×3 Square

**Block 1: rows 0-1-2**

```
AND(rows 0..2) = 29 & 31 & 31 = 0b11101 = 29
```

29 (`0b11101`) contains a run of 3 consecutive set bits (bits 2–4) → 3×3 square at (0, 0).

**Block 2: rows 1-2-3**

```
AND(rows 1..3) = 31 & 31 & 23 = 0b10111 = 23
```

23 (`0b10111`) also contains a run of 3 consecutive set bits (bits 0–2) → 3×3 square at (1, 1).

---

## 5. Why This Method Is Ultra-Performant

### 1. Bitwise ANDs are O(1)

An AND across 64 columns = **1 CPU cycle**.

### 2. No nested loops over the square

We never explicitly iterate over the interior of a k×k square.

### 3. SIMD-vectorizable

| Instruction | Columns processed simultaneously |
|-------------|----------------------------------|
| AVX2        | 256                              |
| AVX-512     | 512                              |
| GPU         | thousands of threads             |

### 4. Embarrassingly parallel

- Each block of k rows is independent
- Each candidate size k is independent
- Each column is independent

### 5. Very low memory pressure

Each row is read **exactly once**.

---

## 6. Rust Implementation

See [`src/bitwise.rs`](src/bitwise.rs) for the full implementation:

- `encode_matrix` — encodes `&[&[u8]]` into `Vec<Vec<u64>>` chunks
- `find_largest_square_bitwise` — AND-table precomputation + consecutive-run search
- `find_largest_square_dp` — classic DP reference implementation

---

## 7. Benchmarking Plan

We compare the classic DP and bitwise approaches.

**Planned benchmarks:**

- sizes: 32×32 → 512×512 (Criterion, extendable to 4096×4096)
- variable density of 1s
- adversarial matrices (dense all-1)
- random matrices (~50% density)
- degenerate matrices (checkerboard — no 2×2 square)

**Metrics:**

- wall time (`criterion` with statistical analysis)
- CPU cycles (via `perf` / RDTSC on Linux)
- memory allocation
- branch misprediction
- effective vectorization (via `cargo-asm` / `perf stat`)

---

## 8. Robust Testing

Implemented:

- unit tests (simple cases, edge cases, wide matrices > 64 cols, chunk-boundary squares)
- property-based tests via [`proptest`](https://docs.rs/proptest) — validates bitwise == DP for random inputs
- non-regression tests
- planned: fuzzing via `cargo-fuzz`

---

## 9. Publication Goal

The final write-up should:

- clearly explain the intuition
- demonstrate empirical superiority with real benchmark numbers
- provide reproducible benchmarks (`cargo bench`)
- include a detailed CPU analysis
- present idiomatic Rust implementation
- be accessible to a demanding technical audience

**Target platforms:**

- [Medium](https://medium.com)
- [Dev.to](https://dev.to)
- Reddit: r/rust + r/algorithms
