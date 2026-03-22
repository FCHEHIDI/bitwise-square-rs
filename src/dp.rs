/// Finds the side length of the largest all-1 square using classic DP.
///
/// `dp[i][j]` is the side of the largest all-1 square whose **bottom-right**
/// corner is cell `(i, j)`. Recurrence:
///
/// ```text
/// dp[i][j] = 0                                        if grid[i][j] == 0
/// dp[i][j] = 1                                        if i == 0 or j == 0
/// dp[i][j] = min(dp[i-1][j], dp[i][j-1], dp[i-1][j-1]) + 1  otherwise
/// ```
///
/// Time: O(nrows × ncols) — Space: O(nrows × ncols).
/// Used as the correctness oracle in tests and benchmarks.
///
/// # Arguments
/// * `grid` - Binary matrix as a slice of row slices (values 0 or 1).
///
/// # Returns
/// The side length of the largest all-1 square, or `0` if none exists.
pub fn find_largest_square_dp(grid: &[&[u8]]) -> usize {
    let nrows = grid.len();
    if nrows == 0 {
        return 0;
    }
    let ncols = grid[0].len();
    if ncols == 0 {
        return 0;
    }

    let mut dp = vec![vec![0usize; ncols]; nrows];
    let mut best = 0usize;

    for i in 0..nrows {
        for j in 0..ncols {
            if grid[i][j] == 1 {
                dp[i][j] = if i == 0 || j == 0 {
                    1
                } else {
                    dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1]) + 1
                };
                best = best.max(dp[i][j]);
            }
        }
    }

    best
}
