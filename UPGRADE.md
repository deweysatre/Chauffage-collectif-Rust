# UPGRADE.md - Performance Improvement Roadmap

## Overview
Current performance: ~3,600 iterations/sec on 200×200 grid (release build)
Target: 10,000-50,000+ iterations/sec with optimizations below

---

## 1. ✅ Buffer Reuse in Hot Loop (Highest Impact)
**File:** `src/grid.rs` + `src/simulation.rs`

**Current:** Allocates new `Vec<Vec<f32>>` every iteration via `grid.to_vec()`

**Optimization:** Pre-allocate two buffers, swap references
```rust
// Before loop:
let mut grid_a = initial_grid;
let mut grid_b = grid_a.clone();

// In hot loop:
update_grid_inplace(&grid_a, &mut grid_b);
std::mem::swap(&mut grid_a, &mut grid_b);
```

**Expected gain:** 2-3× speedup (eliminates allocation + deallocation)

---

## 2. ✅ Flat Vec<f32> Instead of Vec<Vec<f32>> (High Impact)
**File:** `src/grid.rs`, `src/simulation.rs`, `src/display.rs`

**Current:** Column-major `Vec<Vec<f32>>` → scattered heap allocations, poor cache locality

**Optimization:** Single contiguous `Vec<f32>` with manual indexing `idx = c * height + l`
```rust
struct Grid {
    data: Vec<f32>,
    width: usize,
    height: usize,
}
impl Grid {
    fn get(&self, c: usize, l: usize) -> f32 { self.data[c * self.height + l] }
    fn set(&mut self, c: usize, l: usize, v: f32) { self.data[c * self.height + l] = v; }
}
```

**Expected gain:** 1.5-2× speedup (cache-friendly, single allocation)

---

## 3. ✅ SIMD Vectorization (High Impact)
**File:** `src/grid.rs`

**Current:** Scalar f32 operations in inner loop

**Optimization:** Use `std::simd` (stabilized in Rust 1.77+) or `packed_simd` for 4-wide f32
```rust
use std::simd::f32x4;

let left = f32x4::from_slice(&grid[c * height + l - 1..]);
// ... load 4 neighbors, compute average with single instruction
```

**Expected gain:** 2-4× speedup on AVX2/SSE4.1 CPUs

---

## 4. ✅ Remove Bounds Checks in Inner Loop (Medium Impact)
**File:** `src/grid.rs`

**Current:** Rust inserts bounds checks for every `grid[c][l]` access

**Optimization:** 
- Use `get_unchecked` / `set_unchecked` with unsafe (verified indices)
- Or iterate with raw pointers
- Or use iterator-based approach that LLVM can optimize

```rust
// With flat vec and known-safe indices:
unsafe { *data.get_unchecked_mut(idx) = ... }
```

**Implemented:** Added `get_unchecked`/`set_unchecked` methods to `Grid` struct, used in `update_grid_inplace` inner loop with pre-computed base indices. The SIMD version already uses raw pointers (no bounds checks).

**Actual gain:** ~4% speedup on scalar version (9,150 → 9,520 iter/sec on 200×200 grid)

---

## 5. Parallelize Grid Update with Rayon (Medium-High Impact)
**File:** `src/grid.rs`, add `rayon` dependency

**Current:** Single-threaded row-by-row update

**Optimization:** Parallelize over columns (independent work)
```rust
use rayon::prelude::*;

fn update_grid_parallel(grid: &mut [f32], width: usize, height: usize) {
    (1..width - 1).into_par_iter().for_each(|c| {
        let base = c * height;
        for l in 1..height - 1 {
            // ... compute
        }
    });
}
```

**Expected gain:** Near-linear scaling with cores (4-8× on 8-core CPU)

---

## 6. GPU Acceleration via Compute Shaders (Highest Potential)
**File:** New module `src/gpu.rs`, use `wgpu` or `ash` (Vulkan)

**Current:** CPU-side pixel iteration for both simulation + rendering

**Optimization:** 
- Upload grid to GPU texture
- Compute shader: each thread handles 1 cell (4-neighbor average)
- Render: single draw call with texture sampling

**Expected gain:** 50-200× speedup for large grids (1000×1000+)

---

## 7. Reduce Event Polling Frequency (Low Effort, Medium Impact)
**File:** `src/simulation.rs`, `src/events.rs`

**Current:** `poll_raw_events` called every iteration (even when not displaying)

**Optimization:** 
- Poll events only when `dt >= target_frame_time` (display update)
- Or poll at fixed intervals (e.g., every 100 iterations)
- Separate event thread with channel for input

```rust
// Only poll when displaying:
if args.do_display && (dt >= target_frame_time || iterations == 1) {
    for event in poll_raw_events(event_pump) { ... }
}
```

**Expected gain:** 5-15% speedup in headless mode

---

## 8. Hoist Config Checks Out of Hot Loop (Low Effort)
**File:** `src/simulation.rs`

**Current:** `args.do_display`, `args.do_limit_fps`, etc. checked every iteration

**Optimization:** Capture as local `let` before loop:
```rust
let do_display = args.do_display;
let do_limit_fps = args.do_limit_fps;
let target_fps = args.fps;
// ... inside loop use locals
```

**Expected gain:** 1-3% (branch prediction friendly)

---

## 9. Optimize JSON Serialization (Medium Impact for Data Saving)
**File:** `src/simulation.rs`, `src/data.rs`

**Current:** Serializes entire grid history to JSON (can be MBs)

**Optimizations:**
- Use `serde_json::to_vec` + `std::io::BufWriter` for streaming
- Skip `grid_list` if not needed (huge memory)
- Use binary format (bincode, msgpack) for intermediate saves
- Compress with `zstd` if file size matters

**Expected gain:** 2-5× faster saves, 50-90% smaller files

---

## 10. Profile-Guided Optimization (PGO) (Zero Code Change)
**Build system:** `Cargo.toml` + `rustup`

**Steps:**
```bash
# 1. Instrument
RUSTFLAGS="-Cprofile-generate=/tmp/pgo" cargo build --release

# 2. Run representative workload
./target/release/chauffage-collectif --width 200 --height 200 --iterations-per-cycle 10000 --do-display=false

# 3. Optimize with profile data
RUSTFLAGS="-Cprofile-use=/tmp/pgo" cargo build --release
```

**Expected gain:** 5-15% across the board (better inlining, layout)

---

## Priority Order for Implementation

| Phase | Tasks | Effort | Combined Gain |
|-------|-------|--------|---------------|
| **1. Quick Wins** | #4 ✅, #7, #8 | 1-2 hours | 15-25% |
| **2. Core Algorithm** | #1 ✅, #2 ✅ | 2-4 hours | 3-5× |
| **3. Parallelism** | #5 | 2-3 hours | 4-8× (multi-core) |
| **4. SIMD** | #3 ✅ | 3-5 hours | 2-4× |
| **5. Data I/O** | #9 | 1-2 hours | 2-5× (saves) |
| **6. GPU** | #6 | 1-2 weeks | 50-200× (large grids) |
| **7. PGO** | #10 | 30 min | 5-15% |

---

## Recommended First Implementation (Phase 1 + 2)

Start with **buffer reuse + flat Vec** in a single PR:
1. Create `Grid` struct with flat `Vec<f32>`
2. Implement `update_grid_inplace(src: &Grid, dst: &mut Grid)`
3. In simulation: allocate two `Grid` buffers, swap each iteration
4. Update `display.rs` to work with flat grid
5. Benchmark: should hit 10,000-15,000 iter/sec on 200×200

This gives ~3-5× speedup with ~200 lines of focused changes.