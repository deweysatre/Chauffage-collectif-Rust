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