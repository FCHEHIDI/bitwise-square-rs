/// Returns `true` if `x` contains a run of at least `k` consecutive set bits.
///
/// Technique: after `k-1` applications of `x &= x >> 1`, a bit at position
/// `p` survives iff bits `p`, `p+1`, …, `p+k-1` were all set in the original
/// value. If the final result is non-zero, such a run exists.
///
/// # Arguments
/// * `x` - Bit mask to inspect.
/// * `k` - Required run length (must be >= 1 and <= 64).
#[inline]
fn has_consecutive_run(mut x: u64, k: usize) -> bool {
    for _ in 1..k {
        x &= x >> 1;
        if x == 0 {
            return false;
        }
    }
    x != 0
}

/// Returns `true` if the flat bit-sequence formed by concatenating `chunks`
/// (each chunk in MSB-first order) contains a run of at least `k` consecutive
/// set bits.
///
/// The algorithm makes a single left-to-right pass, carrying the count of
/// trailing ones from one chunk into the next:
///
/// * An all-1 chunk (`u64::MAX`) simply adds 64 to the carry.
/// * For any other chunk, `carry + leading_ones(chunk)` is the run length that
///   bridges the previous chunk's trailing 1s and this chunk's leading 1s.
/// * Within a non-MAX chunk, an internal run of exactly `k` bits (possible
///   only when `k ≤ 64`) is checked with the standard bit-shift trick.
///
/// The padding zero-bits in the last chunk beyond `ncols-1` are never set by
/// the encoder, so they cannot produce false positives.
///
/// Complexity: O(C) per call, where C = `chunks.len()`.
///
/// # Arguments
/// * `chunks` - Contiguous slice of bit chunks; chunk 0 holds the
///   most-significant (leftmost) columns.
/// * `k`      - Required run length (>= 1).
#[inline]
fn has_consecutive_run_wide(chunks: &[u64], k: usize) -> bool {
    // Trailing ones carried from the previous chunk into this one.
    let mut carry: usize = 0;

    for &chunk in chunks {
        if chunk == u64::MAX {
            // All 64 bits set: extend any ongoing run by 64.
            carry += 64;
            if carry >= k {
                return true;
            }
        } else {
            // Bridge: trailing ones from prev chunk + leading ones of this chunk.
            let lead = chunk.leading_ones() as usize;
            if carry + lead >= k {
                return true;
            }
            // Internal run entirely within this chunk (only possible for k ≤ 64).
            if k <= 64 && has_consecutive_run(chunk, k) {
                return true;
            }
            carry = chunk.trailing_ones() as usize;
        }
    }
    false
}

/// Finds the side length of the largest all-1 square in a binary matrix
/// encoded as a slice of chunk-rows.
///
/// # Algorithm
/// 1. Precompute `and_table[i][j]` = component-wise AND of `rows[i..=j]` in
///    O(nrows² · C).  Each entry is a `C`-chunk row.  The table is stored as a
///    flat `Vec<u64>` with stride C, indexed `(i * nrows + j) * C + chunk_idx`.
/// 2. For each candidate size `k` (largest first), slide a `k`-row window
///    over the precomputed AND.  If the ANDed row contains a run of `k`
///    consecutive set bits (detected by [`has_consecutive_run_wide`]), return
///    `k` immediately.
///
/// Overall complexity: O(nrows² · C) preprocessing + O(nrows² · C) search =
/// O(n² · C), where C = ⌈ncols / 64⌉.  For ncols ≤ 64, C = 1 and the
/// algorithm is identical in cost to the classic O(n²) single-word bitwise
/// approach.
///
/// # Arguments
/// * `rows`  - Encoded rows produced by [`crate::encode::encode_matrix`].
///             Each element is a `Vec<u64>` of `C = ⌈ncols/64⌉` chunks.
/// * `ncols` - Number of columns in the original matrix.
///
/// # Returns
/// The side length of the largest square found, or `0` if the matrix contains
/// no all-1 square.
pub fn find_largest_square_bitwise(rows: &[Vec<u64>], ncols: usize) -> usize {
    let nrows = rows.len();
    if nrows == 0 || ncols == 0 {
        return 0;
    }

    let num_chunks = ncols.div_ceil(64);
    let max_k = nrows.min(ncols);

    // Flat 3-D array: and_table[(i * nrows + j) * num_chunks + c]
    //   = chunk c of (rows[i] AND rows[i+1] AND … AND rows[j]).
    // Only upper-triangle entries (j >= i) are written and read.
    let mut and_table = vec![0u64; nrows * nrows * num_chunks];

    for i in 0..nrows {
        let base_ii = (i * nrows + i) * num_chunks;
        and_table[base_ii..base_ii + num_chunks].copy_from_slice(&rows[i]);

        for j in (i + 1)..nrows {
            let base_ij = (i * nrows + j) * num_chunks;
            let base_prev = (i * nrows + j - 1) * num_chunks;
            for c in 0..num_chunks {
                and_table[base_ij + c] = and_table[base_prev + c] & rows[j][c];
            }
        }
    }

    for k in (1..=max_k).rev() {
        for i in 0..=(nrows - k) {
            let base = (i * nrows + (i + k - 1)) * num_chunks;
            let and_row = &and_table[base..base + num_chunks];
            if has_consecutive_run_wide(and_row, k) {
                return k;
            }
        }
    }

    0
}
