use bitwise_square_rs::{
    encode_matrix, find_largest_square_bitwise, find_largest_square_dp,
};
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};

// ── Matrix generators ─────────────────────────────────────────────────────────

/// Dense all-1 matrix of size `n×n`.
fn dense_matrix(n: usize) -> Vec<Vec<u8>> {
    vec![vec![1u8; n]; n]
}

/// Checkerboard pattern — no 2×2 square of 1s exists.
fn checkerboard(n: usize) -> Vec<Vec<u8>> {
    (0..n)
        .map(|i| (0..n).map(|j| ((i + j) % 2) as u8).collect())
        .collect()
}

/// Pseudo-random matrix seeded deterministically.
fn random_matrix(n: usize, seed: u64) -> Vec<Vec<u8>> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            (0..n)
                .map(|_| {
                    // xorshift64
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    (state & 1) as u8
                })
                .collect()
        })
        .collect()
}

// ── Benchmark helpers ─────────────────────────────────────────────────────────

fn bench_bitwise(grid: &[Vec<u8>]) -> usize {
    let refs: Vec<&[u8]> = grid.iter().map(|r| r.as_slice()).collect();
    let (rows, ncols) = encode_matrix(refs.as_slice());
    find_largest_square_bitwise(black_box(&rows), black_box(ncols))
}

fn bench_dp(grid: &[Vec<u8>]) -> usize {
    let refs: Vec<&[u8]> = grid.iter().map(|r| r.as_slice()).collect();
    find_largest_square_dp(black_box(refs.as_slice()))
}

// ── Criterion groups ──────────────────────────────────────────────────────────

fn bench_dense(c: &mut Criterion) {
    let mut group = c.benchmark_group("dense");
    for &n in &[32usize, 64, 128, 256, 512] {
        let grid = dense_matrix(n);
        group.bench_with_input(BenchmarkId::new("bitwise", n), &n, |b, _| {
            b.iter(|| bench_bitwise(&grid))
        });
        group.bench_with_input(BenchmarkId::new("dp", n), &n, |b, _| {
            b.iter(|| bench_dp(&grid))
        });
    }
    group.finish();
}

fn bench_random(c: &mut Criterion) {
    let mut group = c.benchmark_group("random");
    for &n in &[32usize, 64, 128, 256, 512] {
        let grid = random_matrix(n, 0xdeadbeef);
        group.bench_with_input(BenchmarkId::new("bitwise", n), &n, |b, _| {
            b.iter(|| bench_bitwise(&grid))
        });
        group.bench_with_input(BenchmarkId::new("dp", n), &n, |b, _| {
            b.iter(|| bench_dp(&grid))
        });
    }
    group.finish();
}

fn bench_checkerboard(c: &mut Criterion) {
    let mut group = c.benchmark_group("checkerboard");
    for &n in &[32usize, 64, 128, 256, 512] {
        let grid = checkerboard(n);
        group.bench_with_input(BenchmarkId::new("bitwise", n), &n, |b, _| {
            b.iter(|| bench_bitwise(&grid))
        });
        group.bench_with_input(BenchmarkId::new("dp", n), &n, |b, _| {
            b.iter(|| bench_dp(&grid))
        });
    }
    group.finish();
}

criterion_group!(benches, bench_dense, bench_random, bench_checkerboard);
criterion_main!(benches);
