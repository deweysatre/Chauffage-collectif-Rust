use crate::data::{AllData, CycleData, GeneralInfo, GridAverageFinal, TimeData};
use crate::grid::transpose_grid;
use anyhow::Result;
use rand::Rng;
use sdl2::keyboard::Keycode;
use sdl2::render::Canvas;
use sdl2::video::Window;
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::time::{Duration, Instant};

/// Saves simulation data to JSON file with verification
pub fn save_data(
    all_data: &AllData,
    data_save_name: &str,
    do_ident: bool,
    ident_size_spaces: usize,
) -> Result<()> {
    let json_string = if do_ident {
        serde_json::to_string_pretty(all_data)?
    } else {
        serde_json::to_string(all_data)?
    };

    if ident_size_spaces > 0 && do_ident {
        // Re-parse and re-serialize with custom indentation
        let value: serde_json::Value = serde_json::from_str(&json_string)?;
        let mut buffer = Vec::new();
        let indent = b" ".repeat(ident_size_spaces);
        let mut serializer = serde_json::Serializer::with_formatter(
            &mut buffer,
            serde_json::ser::PrettyFormatter::with_indent(indent.as_slice()),
        );
        value.serialize(&mut serializer)?;
        fs::write(data_save_name, &buffer)?;
    } else {
        fs::write(data_save_name, &json_string)?;
    }

    // Verify by reading back
    let _verify: AllData = serde_json::from_str(&fs::read_to_string(data_save_name)?)?;
    println!("\nDonnées correctement sauvegardées dans '{}'.", data_save_name);
    Ok(())
}

/// Calculates border and interior averages for the grid
pub fn calculate_grid_averages(grid: &[Vec<f32>]) -> GridAverageFinal {
    let width = grid.len();
    let height = grid[0].len();

    let mut border_sum = 0.0;
    let mut border_count = 0;
    let mut interior_sum = 0.0;
    let mut interior_count = 0;

    for c in 0..width {
        for l in 0..height {
            let val = grid[c][l] as f64;
            if c == 0 || c == width - 1 || l == 0 || l == height - 1 {
                border_sum += val;
                border_count += 1;
            } else {
                interior_sum += val;
                interior_count += 1;
            }
        }
    }

    GridAverageFinal {
        borders: if border_count > 0 { border_sum / border_count as f64 } else { 0.0 },
        interior: if interior_count > 0 { interior_sum / interior_count as f64 } else { 0.0 },
        difference: 0.0, // Will be calculated after
    }
}

/// Main simulation runner
pub fn run_simulation(
    args: &crate::args::Args,
    canvas: &mut Canvas<Window>,
    window_ref: &mut sdl2::video::Window,
    window_width: u32,
    window_height: u32,
    event_pump: &mut sdl2::EventPump,
    color_lookups: &crate::display::ColorLookups,
) -> Result<AllData> {
    let pixel_size = if args.do_auto_resize_pixels {
        (window_width / args.width as u32).max(1) as usize
    } else {
        args.pixel_size
    };

    let iterations_per_cycle = args.iterations_per_cycle;
    let max_iteration = args.max_iteration;
    let wait_time = args.wait_time;

    let mut all_data = AllData {
        general_info: GeneralInfo {
            height: args.height,
            width: args.width,
            pixel_size,
            iterations_per_cycle: args.iterations_per_cycle,
            max_iteration: args.max_iteration,
            do_auto_resize_pixels: args.do_auto_resize_pixels,
            do_wait_time: args.do_wait_time,
            wait_time: args.wait_time,
            fps: args.fps,
            do_limit_display_fps_to_screen_fps: args.do_limit_display_fps_to_screen_fps,
            display_fps: args.display_fps,
            total_time: TimeData {
                time_ns: 0,
                time_s: 0.0,
            },
            total_iterations: 0,
            total_iterations_per_seconds: 0.0,
        },
        cycles: HashMap::new(),
    };

    let mut width = args.width;
    let mut height = args.height;
    let mut iterations_counts = 0;
    let mut running = true;
    let mut simulating = true;

    let total_start_time = Instant::now();

    while iterations_counts < max_iteration && running {
        iterations_counts += 1;
        let mut iterations = 0;
        let mouse_value: Option<u8> = None;

        // Initialize grid
        let load_file = args.load_grid_from_file.as_deref().filter(|s| !s.eq_ignore_ascii_case("none"));
        let mut grid: Vec<Vec<f32>> = if let Some(load_file) = load_file {
            println!("Initial data loaded from file: {}", load_file);
            let content = fs::read_to_string(load_file)?;
            let loaded: serde_json::Value = serde_json::from_str(&content)?;
            if let Some(initial_grid) = loaded.get("initial_grid") {
                let grid_u8: Vec<Vec<u8>> = serde_json::from_value(initial_grid.clone())?;
                let transposed = transpose_grid(&grid_u8);
                width = transposed.len();
                height = transposed[0].len();
                transposed
                    .iter()
                    .map(|col| col.iter().map(|&v| v as f32).collect())
                    .collect()
            } else {
                vec![vec![0.0; height]; width]
            }
        } else {
            let mut rng = rand::thread_rng();
            (0..width)
                .map(|_| (0..height).map(|_| rng.gen_range(0..=255) as f32).collect())
                .collect()
        };

        // Two buffers for in-place updates (avoid allocation in hot loop)
        let mut grid_next = grid.clone();

        let grid_list: Vec<Vec<Vec<u8>>> = Vec::new();
        let cycle_start_time = Instant::now();
        let mut actual_time_ns = 0u64;

        window_ref
            .set_title(&crate::display::display_caption(
                iterations_counts,
                max_iteration,
                iterations,
                iterations_per_cycle,
                args.do_display_percentage,
                args.percentage_precision,
                args.do_display_temp,
                args.display_temp_precision,
                args.display_max_temp,
                args.display_min_temp,
                simulating,
                mouse_value,
            ))
            .ok();

        crate::display::update_display(
            canvas,
            &grid,
            pixel_size,
            window_width,
            window_height,
            args.do_gray_colors,
            color_lookups,
            true,
        );

        if args.do_wait_time {
            std::thread::sleep(Duration::from_secs(wait_time));
        }

        let mut last_screen_update = Instant::now();
        let mut dt = 0.0f32;
        let display_fps = if args.display_fps <= 0.0 { 60.0 } else { args.display_fps };
        let target_frame_time = 1.0 / display_fps;

        while iterations < iterations_per_cycle && running {
            if simulating {
                for event in crate::events::poll_raw_events(event_pump) {
                    match event {
                        crate::events::RawEvent::Quit => running = false,
                        crate::events::RawEvent::KeyDown(Keycode::LAlt | Keycode::RAlt) => {
                            actual_time_ns += cycle_start_time.elapsed().as_nanos() as u64;
                            simulating = !simulating;
                        }
                        crate::events::RawEvent::KeyDown(Keycode::Escape) => running = false,
                        _ => {}
                    }
                }

                let now = Instant::now();
                dt += now.duration_since(last_screen_update).as_secs_f32();
                last_screen_update = now;

                crate::grid::update_grid_inplace(&grid, &mut grid_next);
                std::mem::swap(&mut grid, &mut grid_next);
                iterations += 1;

                if args.do_display && (dt >= target_frame_time || iterations == 1) {
                    crate::display::update_display(
                        canvas,
                        &grid,
                        pixel_size,
                        window_width,
                        window_height,
                        args.do_gray_colors,
                        color_lookups,
                        false,
                    );
                    window_ref
                        .set_title(&crate::display::display_caption(
                            iterations_counts,
                            max_iteration,
                            iterations,
                            iterations_per_cycle,
                            args.do_display_percentage,
                            args.percentage_precision,
                            args.do_display_temp,
                            args.display_temp_precision,
                            args.display_max_temp,
                            args.display_min_temp,
                            simulating,
                            mouse_value,
                        ))
                        .ok();
                    dt = 0.0;
                }

                if args.do_limit_fps && args.fps > 0.0 {
                    let frame_duration = Duration::from_secs_f32(1.0 / args.fps);
                    let elapsed = cycle_start_time.elapsed();
                    if elapsed < frame_duration {
                        std::thread::sleep(frame_duration - elapsed);
                    }
                }
            } else {
                // Paused - handle events
                for event in crate::events::poll_raw_events(event_pump) {
                    match event {
                        crate::events::RawEvent::Quit => running = false,
                        crate::events::RawEvent::KeyDown(Keycode::LAlt | Keycode::RAlt) => {
                            simulating = !simulating;
                        }
                        crate::events::RawEvent::KeyDown(Keycode::Escape) => running = false,
                        crate::events::RawEvent::KeyDown(Keycode::Space) => {
                            // Step one iteration
                            crate::grid::update_grid_inplace(&grid, &mut grid_next);
                            std::mem::swap(&mut grid, &mut grid_next);
                            iterations += 1;
                            if args.do_display {
                                crate::display::update_display(
                                    canvas,
                                    &grid,
                                    pixel_size,
                                    window_width,
                                    window_height,
                                    args.do_gray_colors,
                                    color_lookups,
                                    false,
                                );
                                window_ref
                                    .set_title(&crate::display::display_caption(
                                        iterations_counts,
                                        max_iteration,
                                        iterations,
                                        iterations_per_cycle,
                                        args.do_display_percentage,
                                        args.percentage_precision,
                                        args.do_display_temp,
                                        args.display_temp_precision,
                                        args.display_max_temp,
                                        args.display_min_temp,
                                        simulating,
                                        mouse_value,
                                    ))
                                    .ok();
                            }
                        }
                        _ => {}
                    }
                }
                std::thread::sleep(Duration::from_millis(16));
            }
        }

        actual_time_ns += cycle_start_time.elapsed().as_nanos() as u64;
        let actual_time_s = actual_time_ns as f64 / 1_000_000_000.0;
        let iterations_per_second = if actual_time_s > 0.0 {
            iterations as f64 / actual_time_s
        } else {
            0.0
        };

        println!(
            "\nCycle {}:\n    Itérations effectuées : {}.\n    Temps écoulé : {:.2}s.\n    Itérations /s : {:.2}\n",
            iterations_counts, iterations, actual_time_s, iterations_per_second
        );

        // Collect grid data
        let initial_grid_u8: Vec<Vec<u8>> = grid
            .iter()
            .map(|col| col.iter().map(|&v| v.clamp(0.0, 255.0) as u8).collect())
            .collect();

        let grid_average = calculate_grid_averages(&grid);
        println!(
            "    Température moyenne bordures : {:.2}°C.\n    Température moyenne intérieur : {:.2}°C.\n    Différence de température : {:.2}°C.\n",
            grid_average.borders, grid_average.interior, grid_average.borders - grid_average.interior
        );

        let final_grid_u8: Vec<Vec<u8>> = initial_grid_u8.clone();

        let cycle_data = CycleData {
            iterations,
            size: [width, height],
            time: TimeData {
                time_ns: actual_time_ns,
                time_s: actual_time_s,
            },
            iterations_per_seconds: iterations_per_second,
            grid_average_final: GridAverageFinal {
                borders: grid_average.borders,
                interior: grid_average.interior,
                difference: grid_average.borders - grid_average.interior,
            },
            initial_grid: transpose_grid(&initial_grid_u8),
            grid: transpose_grid(&final_grid_u8),
            grid_list: grid_list
                .into_iter()
                .map(|g| transpose_grid(&g))
                .collect(),
        };

        all_data.cycles.insert(
            format!("iteration_{}", iterations_counts),
            cycle_data,
        );
    }

    let total_time_ns = total_start_time.elapsed().as_nanos() as u64;
    let total_time_s = total_time_ns as f64 / 1_000_000_000.0;
    let total_iterations: usize = all_data.cycles.values().map(|c| c.iterations).sum();
    let total_iterations_per_second = if total_time_s > 0.0 {
        total_iterations as f64 / total_time_s
    } else {
        0.0
    };

    all_data.general_info.total_time = TimeData {
        time_ns: total_time_ns,
        time_s: total_time_s,
    };
    all_data.general_info.total_iterations = total_iterations;
    all_data.general_info.total_iterations_per_seconds = total_iterations_per_second;

    println!(
        "\nSimulation terminée.\n    Données sauvegardées dans le fichier : '{}'.\n    Itérations totales effectuées : {}.\n    Temps total écoulé : {:.2}s.\n    Itérations totales /s : {:.2}\n        Objectif : {:.2} itérations /s.\n        Ecart : {:.2} itérations /s.\n    Taille de la grille : {} x {} pixels.\n",
        args.data_save_name,
        total_iterations,
        total_time_s,
        total_iterations_per_second,
        args.fps,
        args.fps - total_iterations_per_second as f32,
        width,
        height
    );

    Ok(all_data)
}