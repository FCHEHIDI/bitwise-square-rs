use bitwise_square_rs::{encode_matrix, find_largest_square_bitwise, find_largest_square_dp};

// ── Helper ────────────────────────────────────────────────────────────────────

/// Runs both algorithms on `grid` and asserts they agree.
/// Returns the common result for additional assertions.
fn check(grid: &[&[u8]]) -> usize {
    let (rows, ncols) = encode_matrix(grid);
    let bitwise = find_largest_square_bitwise(&rows, ncols);
    let dp = find_largest_square_dp(grid);
    assert_eq!(
        bitwise, dp,
        "bitwise={bitwise} != dp={dp} on grid:\n{grid:?}"
    );
    bitwise
}

// ── Fixed cases ───────────────────────────────────────────────────────────────

#[test]
fn test_google_matrix() {
    // The exact matrix from the Google interview video.
    let grid: &[&[u8]] = &[
        &[1, 1, 1, 0, 1],
        &[1, 1, 1, 1, 1],
        &[1, 1, 1, 1, 1],
        &[1, 0, 1, 1, 1],
    ];
    assert_eq!(check(grid), 3);
}

#[test]
fn test_all_ones_3x3() {
    let grid: &[&[u8]] = &[&[1, 1, 1], &[1, 1, 1], &[1, 1, 1]];
    assert_eq!(check(grid), 3);
}

#[test]
fn test_all_zeros() {
    let grid: &[&[u8]] = &[&[0, 0, 0], &[0, 0, 0], &[0, 0, 0]];
    assert_eq!(check(grid), 0);
}

#[test]
fn test_single_one() {
    let grid: &[&[u8]] = &[&[0, 0], &[0, 1]];
    assert_eq!(check(grid), 1);
}

#[test]
fn test_single_row() {
    let grid: &[&[u8]] = &[&[1, 1, 1, 1]];
    assert_eq!(check(grid), 1);
}

#[test]
fn test_single_column() {
    let grid: &[&[u8]] = &[&[1], &[1], &[1]];
    assert_eq!(check(grid), 1);
}

#[test]
fn test_empty_matrix() {
    let grid: &[&[u8]] = &[];
    assert_eq!(check(grid), 0);
}

#[test]
fn test_no_square_of_2() {
    // Only isolated 1s — no 2×2 block.
    let grid: &[&[u8]] = &[&[1, 0, 1], &[0, 1, 0], &[1, 0, 1]];
    assert_eq!(check(grid), 1);
}

#[test]
fn test_4x4_all_ones() {
    let grid: &[&[u8]] = &[
        &[1, 1, 1, 1],
        &[1, 1, 1, 1],
        &[1, 1, 1, 1],
        &[1, 1, 1, 1],
    ];
    assert_eq!(check(grid), 4);
}

#[test]
fn test_square_bottom_right() {
    // 2×2 square only in bottom-right corner.
    let grid: &[&[u8]] = &[&[1, 0, 0], &[0, 1, 1], &[0, 1, 1]];
    assert_eq!(check(grid), 2);
}

#[test]
fn test_wide_matrix_64_cols() {
    // 1×64 row — exactly one chunk.
    let row: Vec<u8> = vec![1u8; 64];
    let grid: Vec<&[u8]> = vec![row.as_slice()];
    assert_eq!(check(grid.as_slice()), 1);
}

#[test]
fn test_wide_matrix_128_cols_single_row() {
    // 1×128 all-ones row — two chunks, but only one row → square = 1.
    let row: Vec<u8> = vec![1u8; 128];
    let grid: Vec<&[u8]> = vec![row.as_slice()];
    assert_eq!(check(grid.as_slice()), 1);
}

#[test]
fn test_wide_matrix_128_cols_all_ones() {
    // 3×128 all-ones matrix → largest square = 3.
    let row: Vec<u8> = vec![1u8; 128];
    let grid: Vec<&[u8]> = vec![row.as_slice(), row.as_slice(), row.as_slice()];
    assert_eq!(check(grid.as_slice()), 3);
}

#[test]
fn test_square_crosses_chunk_boundary() {
    // 2×2 square whose columns straddle the chunk boundary (cols 63 and 64).
    // In the encoding: col 63 = bit 0 of chunk 0, col 64 = bit 63 of chunk 1.
    let mut row = vec![0u8; 128];
    row[63] = 1;
    row[64] = 1;
    let grid: Vec<&[u8]> = vec![row.as_slice(), row.as_slice()];
    assert_eq!(check(grid.as_slice()), 2);
}

// ── Property-based tests ──────────────────────────────────────────────────────

use proptest::prelude::*;

proptest! {
    /// For any random binary matrix, bitwise and DP must agree.
    /// ncols goes up to 96 to exercise the two-chunk (ncols > 64) path.
    #[test]
    fn prop_bitwise_equals_dp(
        nrows in 1usize..=16,
        ncols in 1usize..=96,
        cells in prop::collection::vec(0u8..=1, 1..=1536),
    ) {
        // Fill a nrows×ncols grid, repeating `cells` if necessary.
        let flat: Vec<u8> = (0..nrows * ncols)
            .map(|i| cells[i % cells.len()])
            .collect();

        let rows_owned: Vec<Vec<u8>> = flat.chunks(ncols).map(|r| r.to_vec()).collect();
        let grid: Vec<&[u8]> = rows_owned.iter().map(|r| r.as_slice()).collect();

        let (encoded, nc) = encode_matrix(grid.as_slice());
        let bitwise = find_largest_square_bitwise(&encoded, nc);
        let dp = find_largest_square_dp(grid.as_slice());

        prop_assert_eq!(bitwise, dp);
    }
}
