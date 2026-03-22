/// Encodes a binary matrix as a `Vec<Vec<u64>>`.
///
/// Each row is packed into `C = ⌈ncols / 64⌉` chunks of `u64`.  Within each
/// chunk, column `col` sets bit `63 − (col % 64)` of chunk `col / 64`.  This
/// places column 0 at the most-significant bit of chunk 0, preserving
/// left-to-right column adjacency across chunks as well as within each chunk.
///
/// # Arguments
/// * `grid` - Slice of rows, each row being a slice of `u8` values (0 or 1).
///
/// # Returns
/// A `(Vec<Vec<u64>>, usize)` tuple: the encoded rows (each row is
/// `⌈ncols/64⌉` chunks) and the column count.  Bits beyond column `ncols-1`
/// within the last chunk are always zero and act as harmless padding.
///
/// # Panics
/// Panics if any row has a different length, or any cell value is not 0 or 1.
pub fn encode_matrix(grid: &[&[u8]]) -> (Vec<Vec<u64>>, usize) {
    if grid.is_empty() {
        return (Vec::new(), 0);
    }

    let ncols = grid[0].len();
    let num_chunks = ncols.div_ceil(64);

    let rows = grid
        .iter()
        .enumerate()
        .map(|(r, row)| {
            assert_eq!(row.len(), ncols, "row {r} has wrong length");
            let mut chunks = vec![0u64; num_chunks];
            for (c, &v) in row.iter().enumerate() {
                assert!(v <= 1, "non-binary value {v} at ({r}, {c})");
                chunks[c / 64] |= (v as u64) << (63 - (c % 64));
            }
            chunks
        })
        .collect();

    (rows, ncols)
}
