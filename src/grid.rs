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
        // Align to 16 bytes (4 f32) for SIMD
        let size = width * height;
        let aligned_size = (size + 3) & !3;
        Self {
            data: vec![0.0; aligned_size],
            width,
            height,
        }
    }

    /// Create from raw data (must be width * height elements, column-major)
    pub fn from_vec(data: Vec<f32>, width: usize, height: usize) -> Self {
        assert_eq!(data.len(), width * height);
        // Ensure alignment
        let aligned_size = (data.len() + 3) & !3;
        let mut aligned_data = vec![0.0; aligned_size];
        aligned_data[..data.len()].copy_from_slice(&data);
        Self { data: aligned_data, width, height }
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

    /// Get value without bounds checking (unsafe - caller must ensure valid indices)
    #[inline(always)]
    pub unsafe fn get_unchecked(&self, c: usize, l: usize) -> f32 {
        *self.data.get_unchecked(c * self.height + l)
    }

    /// Set value without bounds checking (unsafe - caller must ensure valid indices)
    #[inline(always)]
    pub unsafe fn set_unchecked(&mut self, c: usize, l: usize, v: f32) {
        *self.data.get_unchecked_mut(c * self.height + l) = v;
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

    /// Get pointer to column data for SIMD operations
    #[inline(always)]
    pub fn column_ptr(&self, c: usize) -> *const f32 {
        let start = c * self.height;
        self.data[start..].as_ptr()
    }

    /// Get mutable pointer to column data for SIMD operations
    #[inline(always)]
    pub fn column_ptr_mut(&mut self, c: usize) -> *mut f32 {
        let start = c * self.height;
        self.data[start..].as_mut_ptr()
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
    // Use unsafe unchecked access to eliminate bounds checks in hot loop
    for c in 1..width - 1 {
        let base = c * height;
        let base_left = (c - 1) * height;
        let base_right = (c + 1) * height;
        
        unsafe {
            for l in 1..height - 1 {
                let idx = base + l;
                let idx_left = base_left + l;
                let idx_right = base_right + l;
                
                // Use get_unchecked/set_unchecked to eliminate bounds checks
                let val = (src.data.get_unchecked(idx_left) 
                    + src.data.get_unchecked(idx_right)
                    + src.data.get_unchecked(idx - 1)
                    + src.data.get_unchecked(idx + 1)) * 0.25;
                
                *dst.data.get_unchecked_mut(idx) = val;
            }
        }
    }
}

/// SIMD-accelerated grid update using explicit x86_64 intrinsics (SSE4.1/AVX).
/// Processes 4 rows at a time for significant speedup on x86_64 CPUs.
#[cfg(target_arch = "x86_64")]
pub fn update_grid_inplace_simd(src: &Grid, dst: &mut Grid) {
    use std::arch::x86_64::*;

    let width = src.width;
    let height = src.height;

    // Copy borders (they don't change)
    for c in 0..width {
        dst.set(c, 0, src.get(c, 0));
        dst.set(c, height - 1, src.get(c, height - 1));
    }
    for l in 0..height {
        dst.set(0, l, src.get(0, l));
        dst.set(width - 1, l, src.get(width - 1, l));
    }

    // SIMD update for interior cells
    // Process 4 rows at a time using SSE4.1 __m128
    for c in 1..width - 1 {
        let src_col = src.column(c);
        let src_col_left = src.column(c - 1);
        let src_col_right = src.column(c + 1);
        let dst_col = dst.column_mut(c);

        // Vectorized loop: process 4 elements at a time
        let mut l = 1;
        let simd_limit = height - 1 - (height - 1) % 4;
        while l < simd_limit {
            unsafe {
                // Load 4 values from each neighbor column
                // left column at [l..l+4]
                let left = _mm_loadu_ps(src_col_left.as_ptr().add(l));
                // right column at [l..l+4]
                let right = _mm_loadu_ps(src_col_right.as_ptr().add(l));
                // current column at [l-1..l+3] and [l+1..l+5]
                let up = _mm_loadu_ps(src_col.as_ptr().add(l - 1));
                let down = _mm_loadu_ps(src_col.as_ptr().add(l + 1));

                // Average: (left + right + up + down) * 0.25
                let sum = _mm_add_ps(_mm_add_ps(left, right), _mm_add_ps(up, down));
                let avg = _mm_mul_ps(sum, _mm_set1_ps(0.25));

                // Store result
                _mm_storeu_ps(dst_col.as_mut_ptr().add(l), avg);
            }
            l += 4;
        }

        // Handle remaining elements (1-3)
        while l < height - 1 {
            dst_col[l] = (src_col_left[l] + src_col_right[l] + src_col[l - 1] + src_col[l + 1]) * 0.25;
            l += 1;
        }
    }
}

/// Fallback for non-x86_64 architectures
#[cfg(not(target_arch = "x86_64"))]
pub fn update_grid_inplace_simd(src: &Grid, dst: &mut Grid) {
    update_grid_inplace(src, dst);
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