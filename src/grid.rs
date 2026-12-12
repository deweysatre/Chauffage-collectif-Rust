/// Flat grid representation for cache-friendly memory layout.
/// Data stored in column-major order: index = c * height + l
#[derive(Clone, Debug)]
pub struct Grid {
    pub data: Vec<f32>,
    pub width: usize,
    pub height: usize,
}

impl Grid {
    /// Create a new grid with given dimensions, initialized to 0.0
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            data: vec![0.0; width * height],
            width,
            height,
        }
    }

    /// Create from raw data (must be width * height elements, column-major)
    pub fn from_vec(data: Vec<f32>, width: usize, height: usize) -> Self {
        assert_eq!(data.len(), width * height);
        Self { data, width, height }
    }

    /// Get value at (c, l) - column-major indexing
    #[inline(always)]
    pub fn get(&self, c: usize, l: usize) -> f32 {
        self.data[c * self.height + l]
    }

    /// Set value at (c, l)
    #[inline(always)]
    pub fn set(&mut self, c: usize, l: usize, v: f32) {
        self.data[c * self.height + l] = v;
    }

    /// Get entire column as slice
    #[inline(always)]
    pub fn column(&self, c: usize) -> &[f32] {
        let start = c * self.height;
        &self.data[start..start + self.height]
    }

    /// Get mutable column as slice
    #[inline(always)]
    pub fn column_mut(&mut self, c: usize) -> &mut [f32] {
        let start = c * self.height;
        &mut self.data[start..start + self.height]
    }
}

/// Transposes a grid from row-major (Vec<Vec<T>>) to column-major flat Grid
pub fn transpose_to_grid<T: Clone + Into<f32>>(grid: &[Vec<T>]) -> Grid {
    if grid.is_empty() || grid[0].is_empty() {
        return Grid::new(0, 0);
    }
    let rows = grid.len();
    let cols = grid[0].len();
    if !grid.iter().all(|row| row.len() == cols) {
        panic!("Loaded grid must be rectangular.");
    }
    let mut data = Vec::with_capacity(cols * rows);
    for c in 0..cols {
        for l in 0..rows {
            data.push(grid[l][c].clone().into());
        }
    }
    Grid::from_vec(data, cols, rows)
}

/// Transposes a flat Grid back to row-major Vec<Vec<u8>> for serialization
pub fn transpose_from_grid(grid: &Grid) -> Vec<Vec<u8>> {
    if grid.width == 0 || grid.height == 0 {
        return Vec::new();
    }
    let mut result = vec![vec![0u8; grid.width]; grid.height];
    for c in 0..grid.width {
        for l in 0..grid.height {
            result[l][c] = grid.get(c, l).clamp(0.0, 255.0) as u8;
        }
    }
    result
}

/// In-place grid update: reads from `src`, writes to `dst`.
/// Reuses allocated buffers to avoid allocation in hot loop.
pub fn update_grid_inplace(src: &Grid, dst: &mut Grid) {
    let width = src.width;
    let height = src.height;

    // Copy borders (they don't change)
    // Top and bottom borders
    for c in 0..width {
        dst.set(c, 0, src.get(c, 0));
        dst.set(c, height - 1, src.get(c, height - 1));
    }
    // Left and right borders
    for l in 0..height {
        dst.set(0, l, src.get(0, l));
        dst.set(width - 1, l, src.get(width - 1, l));
    }

    // Update interior cells - iterate column by column for cache efficiency
    for c in 1..width - 1 {
        let src_col = src.column(c);
        let src_col_left = src.column(c - 1);
        let src_col_right = src.column(c + 1);
        let dst_col = dst.column_mut(c);
        for l in 1..height - 1 {
            dst_col[l] = (src_col_left[l] + src_col_right[l] + src_col[l - 1] + src_col[l + 1]) * 0.25;
        }
    }
}

/// Calculate border and interior averages
pub fn calculate_grid_averages(grid: &Grid) -> (f64, f64, f64) {
    let width = grid.width;
    let height = grid.height;

    let mut border_sum = 0.0;
    let mut border_count = 0;
    let mut interior_sum = 0.0;
    let mut interior_count = 0;

    for c in 0..width {
        for l in 0..height {
            let val = grid.get(c, l) as f64;
            if c == 0 || c == width - 1 || l == 0 || l == height - 1 {
                border_sum += val;
                border_count += 1;
            } else {
                interior_sum += val;
                interior_count += 1;
            }
        }
    }

    let borders = if border_count > 0 { border_sum / border_count as f64 } else { 0.0 };
    let interior = if interior_count > 0 { interior_sum / interior_count as f64 } else { 0.0 };
    let difference = borders - interior;

    (borders, interior, difference)
}