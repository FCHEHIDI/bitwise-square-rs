use bitwise_square_rs::{encode_matrix, find_largest_square_bitwise, find_largest_square_dp};

fn main() {
    // Matrix from the Google coding interview video.
    //
    //   1 1 1 0 1
    //   1 1 1 1 1
    //   1 1 1 1 1
    //   1 0 1 1 1
    //
    // Expected: largest square = 3×3 (appears twice).
    let grid: &[&[u8]] = &[
        &[1, 1, 1, 0, 1],
        &[1, 1, 1, 1, 1],
        &[1, 1, 1, 1, 1],
        &[1, 0, 1, 1, 1],
    ];

    let nrows = grid.len();
    let ncols = grid[0].len();

    println!("=== Bitwise Square – Google Matrix Demo ===\n");

    // ── 1. Display input matrix ───────────────────────────────────────────────
    println!("Input matrix ({}×{}):", nrows, ncols);
    for (i, row) in grid.iter().enumerate() {
        let s: String = row
            .iter()
            .map(|&v| if v == 1 { "1" } else { "0" })
            .collect::<Vec<_>>()
            .join(" ");
        println!("  row {i}: {s}");
    }
    println!();

    // ── 2. Encoding ───────────────────────────────────────────────────────────
    let (rows, ncols_enc) = encode_matrix(grid);
    println!("Encoded rows (u64, bit {} = column 0):", ncols - 1);
    for (i, row) in rows.iter().enumerate() {
        let r = row[0]; // ncols=5 fits in a single chunk
        println!(
            "  row {i}: {:0width$b}  (decimal {r})",
            r,
            width = ncols_enc
        );
    }
    println!();

    // ── 3. AND windows ────────────────────────────────────────────────────────
    println!("Vertical AND windows for k=3:");
    for i in 0..=(nrows - 3) {
        let and_val = rows[i][0] & rows[i + 1][0] & rows[i + 2][0];
        println!(
            "  AND(rows {}..{}) = {:0width$b}  (decimal {and_val})",
            i,
            i + 3,
            and_val,
            width = ncols_enc
        );
    }
    println!();

    // ── 4. Results ────────────────────────────────────────────────────────────
    let result_bitwise = find_largest_square_bitwise(&rows, ncols_enc);
    let result_dp = find_largest_square_dp(grid);

    println!("Largest square (bitwise) : {result_bitwise}×{result_bitwise}");
    println!("Largest square (DP)      : {result_dp}×{result_dp}");

    assert_eq!(result_bitwise, result_dp, "results differ!");
    println!("\nBoth agree. ✓");
}
