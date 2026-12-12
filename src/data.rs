use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TimeData {
    pub time_ns: u64,
    pub time_s: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GridAverageFinal {
    pub borders: f64,
    pub interior: f64,
    pub difference: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CycleData {
    pub iterations: usize,
    pub size: [usize; 2],
    pub time: TimeData,
    pub iterations_per_seconds: f64,
    pub grid_average_final: GridAverageFinal,
    pub initial_grid: Vec<Vec<u8>>,
    pub grid: Vec<Vec<u8>>,
    pub grid_list: Vec<Vec<Vec<u8>>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GeneralInfo {
    pub height: usize,
    pub width: usize,
    pub pixel_size: usize,
    pub iterations_per_cycle: usize,
    pub max_iteration: usize,
    pub do_auto_resize_pixels: bool,
    pub do_wait_time: bool,
    pub wait_time: u64,
    pub fps: f32,
    pub do_limit_display_fps_to_screen_fps: bool,
    pub display_fps: f32,
    pub total_time: TimeData,
    pub total_iterations: usize,
    pub total_iterations_per_seconds: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AllData {
    pub general_info: GeneralInfo,
    pub cycles: HashMap<String, CycleData>,
}
