/// Transposes a grid from row-major (Vec<Vec<T>>) to column-major (Vec<Vec<T>>)
/// and vice versa.
pub fn transpose_grid<T: Clone>(grid: &[Vec<T>]) -> Vec<Vec<T>> {
    if grid.is_empty() || grid[0].is_empty() {
        return Vec::new();
    }
    let cols = grid[0].len();
    if !grid.iter().all(|row| row.len() == cols) {
        panic!("Loaded grid must be rectangular.");
    }
    (0..cols)
        .map(|c| grid.iter().map(|row| row[c].clone()).collect())
        .collect()
}

/// Updates the grid by averaging each cell with its 4 neighbors.
/// Borders (index 0 and last) are not updated.
#[allow(dead_code)]
pub fn update_grid(grid: &[Vec<f32>]) -> Vec<Vec<f32>> {
    let width = grid.len();
    let height = grid[0].len();
    let mut new_grid = grid.to_vec();
    for c in 1..width - 1 {
        for l in 1..height - 1 {
            new_grid[c][l] =
                (grid[c - 1][l] + grid[c + 1][l] + grid[c][l - 1] + grid[c][l + 1]) * 0.25;
        }
    }
    new_grid
}

/// In-place grid update: reads from `src`, writes to `dst`.
/// Reuses allocated buffers to avoid allocation in hot loop.
pub fn update_grid_inplace(src: &[Vec<f32>], dst: &mut [Vec<f32>]) {
    let width = src.len();
    let height = src[0].len();
    // Copy borders (they don't change)
    for c in 0..width {
        dst[c][0] = src[c][0];
        dst[c][height - 1] = src[c][height - 1];
    }
    for l in 0..height {
        dst[0][l] = src[0][l];
        dst[width - 1][l] = src[width - 1][l];
    }
    // Update interior cells
    for c in 1..width - 1 {
        let src_col = &src[c];
        let src_col_left = &src[c - 1];
        let src_col_right = &src[c + 1];
        let dst_col = &mut dst[c];
        for l in 1..height - 1 {
            dst_col[l] = (src_col_left[l] + src_col_right[l] + src_col[l - 1] + src_col[l + 1]) * 0.25;
        }
    }
}