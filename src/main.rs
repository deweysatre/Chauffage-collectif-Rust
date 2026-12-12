use anyhow::Result;
use clap::ArgAction;
use clap::Parser;
use rand::{thread_rng, Rng};
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::sys::SDL_Event;
use sdl2::sys::SDL_PumpEvents;
use sdl2::sys::SDL_PeepEvents;
use sdl2::sys::SDL_eventaction::SDL_PEEKEVENT;
use sdl2::sys::SDL_eventaction::SDL_GETEVENT;
use sdl2::sys::SDL_EventType::SDL_QUIT;
use sdl2::sys::SDL_EventType::SDL_KEYDOWN;
use sdl2::sys::SDL_KeyCode::SDLK_LALT;
use sdl2::sys::SDL_KeyCode::SDLK_RALT;
use sdl2::sys::SDL_KeyCode::SDLK_ESCAPE;
use sdl2::sys::SDL_KeyCode::SDLK_SPACE;
use sdl2::video::Window;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::mem;
use std::time::{Duration, Instant};

fn parse_bool(s: &str) -> Result<bool, String> {
    match s.to_lowercase().as_str() {
        "yes" | "true" | "t" | "y" | "1" | "oui" => Ok(true),
        "no" | "false" | "f" | "n" | "0" | "non" => Ok(false),
        _ => Err(format!("Boolean value expected, got: {}", s)),
    }
}

#[derive(Debug, Clone, Copy)]
enum RawEvent {
    Quit,
    KeyDown(Keycode),
    Other,
}

fn poll_raw_events(_event_pump: &mut sdl2::EventPump) -> Vec<RawEvent> {
    let mut events = Vec::new();
    unsafe {
        SDL_PumpEvents();
        let mut sdl_event: SDL_Event = mem::zeroed();
        while SDL_PeepEvents(&mut sdl_event, 1, SDL_PEEKEVENT, 0, u32::MAX) > 0 {
            let event_type = sdl_event.type_ as u32;
            let raw_event = match event_type {
                x if x == SDL_QUIT as u32 => RawEvent::Quit,
                x if x == SDL_KEYDOWN as u32 => {
                    let key_event = sdl_event.key;
                    let keycode = match key_event.keysym.sym {
                        x if x == SDLK_LALT as i32 => Some(Keycode::LAlt),
                        x if x == SDLK_RALT as i32 => Some(Keycode::RAlt),
                        x if x == SDLK_ESCAPE as i32 => Some(Keycode::Escape),
                        x if x == SDLK_SPACE as i32 => Some(Keycode::Space),
                        _ => None,
                    };
                    keycode.map(RawEvent::KeyDown).unwrap_or(RawEvent::Other)
                }
                _ => RawEvent::Other,
            };
            events.push(raw_event);
            // Remove the event from queue
            SDL_PeepEvents(&mut sdl_event, 1, SDL_GETEVENT, 0, u32::MAX);
        }
    }
    events
}

#[derive(Parser, Debug, Clone)]
#[command(name = "Chauffage Collectif", about = "Simulate Chauffage Collectif")]
struct Args {
    #[arg(long, default_value = "30")]
    height: usize,
    #[arg(long, default_value = "40")]
    width: usize,
    #[arg(long, default_value = "25")]
    pixel_size: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_auto_resize_pixels: bool,
    #[arg(long, default_value = "25")]
    iterations_per_cycle: usize,
    #[arg(long, default_value = "10")]
    max_iteration: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_wait_time: bool,
    #[arg(long, default_value = "2")]
    wait_time: u64,
    #[arg(long, default_value = "5")]
    fps: f32,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_ident: bool,
    #[arg(long, default_value = "4")]
    ident_size_spaces: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_save_data: bool,
    #[arg(long, default_value = "data.json")]
    data_save_name: String,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_display_percentage: bool,
    #[arg(long, default_value = "2")]
    percentage_precision: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_gray_colors: bool,
    #[arg(long, default_value = "2")]
    display_temp_precision: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_display_temp: bool,
    #[arg(long, default_value = "50")]
    display_max_temp: f32,
    #[arg(long, default_value = "0")]
    display_min_temp: f32,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_limit_fps: bool,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_limit_display_fps_to_screen_fps: bool,
    #[arg(long, default_value = "30")]
    display_fps: f32,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    do_display: bool,
    #[arg(long)]
    load_grid_from_file: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct GeneralInfo {
    height: usize,
    width: usize,
    pixel_size: usize,
    iterations_per_cycle: usize,
    max_iteration: usize,
    do_auto_resize_pixels: bool,
    do_wait_time: bool,
    wait_time: u64,
    fps: f32,
    do_limit_display_fps_to_screen_fps: bool,
    display_fps: f32,
    total_time: TimeData,
    total_iterations: usize,
    total_iterations_per_seconds: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct TimeData {
    time_ns: u64,
    time_s: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct GridAverageFinal {
    borders: f64,
    interior: f64,
    difference: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct CycleData {
    iterations: usize,
    size: (usize, usize),
    time: TimeData,
    iterations_per_seconds: f64,
    grid_average_final: GridAverageFinal,
    initial_grid: Vec<Vec<u8>>,
    grid_list: Vec<Vec<Vec<u8>>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct AllData {
    general_info: GeneralInfo,
    #[serde(flatten)]
    cycles: HashMap<String, CycleData>,
}

fn transpose_grid(grid: &[Vec<u8>]) -> Vec<Vec<u8>> {
    if grid.is_empty() {
        return vec![];
    }
    let cols = grid[0].len();
    if !grid.iter().all(|row| row.len() == cols) {
        panic!("Loaded grid must be rectangular.");
    }
    (0..cols)
        .map(|c| grid.iter().map(|row| row[c]).collect())
        .collect()
}

fn update_grid(grid: &[Vec<f32>]) -> Vec<Vec<f32>> {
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

#[allow(dead_code)]
fn format_seconds(seconds: f64) -> String {
    let secs = seconds.round() as i64;
    let hrs = secs / 3600;
    let mins = (secs % 3600) / 60;
    let secs = secs % 60;
    if hrs > 0 {
        format!("{}h {:02}m {:02}s", hrs, mins, secs)
    } else if mins > 0 {
        format!("{}m {:02}s", mins, secs)
    } else {
        format!("{}s", secs)
    }
}

fn display_caption(
    iterations_counts: usize,
    max_iteration: usize,
    iterations: usize,
    iterations_per_cycle: usize,
    do_display_percentage: bool,
    percentage_precision: usize,
    do_display_temp: bool,
    display_temp_precision: usize,
    display_max_temp: f32,
    display_min_temp: f32,
    simulating: bool,
    mouse_value: Option<u8>,
) -> String {
    let iteration_display = if iterations > 0 { iterations - 1 } else { 0 };

    let percentage_str = if do_display_percentage {
        let percentage = if iterations_per_cycle > 0 {
            (iterations as f64 / iterations_per_cycle as f64) * 100.0
        } else {
            0.0
        };
        let total_iterations = (max_iteration * iterations_per_cycle) as f64;
        let global_percentage = if total_iterations > 0.0 {
            ((iterations + iterations_per_cycle * (iterations_counts - 1)) as f64
                / total_iterations)
                * 100.0
        } else {
            0.0
        };
        let percentage_rounded = format!("{:.prec$}", percentage, prec = percentage_precision);
        let global_percentage_rounded =
            format!("{:.prec$}", global_percentage, prec = percentage_precision);
        format!(
            " - Cycle : {}% - Total : {}%",
            percentage_rounded, global_percentage_rounded
        )
    } else {
        String::new()
    };

    let paused_text = if !simulating { " - (PAUSED)" } else { "" };

    let pixel_text = if do_display_temp {
        if let Some(val) = mouse_value {
            let display_value =
                (val as f32) * (display_max_temp - display_min_temp) / 255.0 + display_min_temp;
            format!(
                " - Pixel sous souris : {:06.prec$}°C",
                display_value,
                prec = display_temp_precision
            )
        } else {
            " - Pixel sous souris : XXX.XX°C".to_string()
        }
    } else {
        String::new()
    };

    format!(
        "Chauffage collectif - Cycle {} / {} - Itération {} / {}{}{}{}",
        iterations_counts,
        max_iteration,
        iteration_display,
        iterations_per_cycle,
        percentage_str,
        pixel_text,
        paused_text
    )
}

fn check_json_is_valid(json_file: &str) -> Result<()> {
    let content = fs::read_to_string(json_file)?;
    serde_json::from_str::<serde_json::Value>(&content)?;
    Ok(())
}

fn save_data(args: &Args, all_data: &mut AllData) -> Result<()> {
    if !args.do_save_data {
        return Ok(());
    }

    let mut data_to_save = all_data.clone();

    for cycle_data in data_to_save.cycles.values_mut() {
        cycle_data.initial_grid = transpose_grid(&cycle_data.initial_grid);
        cycle_data.grid_list = cycle_data
            .grid_list
            .iter()
            .map(|g| transpose_grid(g))
            .collect();
    }

    let json_str = if args.do_ident {
        serde_json::to_string_pretty(&data_to_save)?
    } else {
        serde_json::to_string(&data_to_save)?
    };

    fs::write(&args.data_save_name, json_str)?;
    Ok(())
}

fn run_simulation(args: &Args) -> Result<()> {
    sdl2::hint::set("SDL_VIDEO_CENTERED", "1");
    let sdl_context =
        sdl2::init().map_err(|e| anyhow::anyhow!("Failed to initialize SDL2: {}", e))?;
    let video_subsystem = sdl_context
        .video()
        .map_err(|e| anyhow::anyhow!("Failed to get video subsystem: {}", e))?;

    let mut width = args.width;
    let mut height = args.height;
    let mut pixel_size = args.pixel_size;

    let screen_info = video_subsystem
        .current_display_mode(0)
        .map_err(|e| anyhow::anyhow!("Failed to get display mode: {}", e))?;

    if args.do_auto_resize_pixels && cfg!(target_os = "windows") {
        // On Windows, we can get the work area
        let available_width = screen_info.w as usize;
        let available_height = screen_info.h as usize;
        // Approximate window decorations
        let hor_dec = 16; // 2 * frame_width
        let ver_dec = 39; // caption_height + 2 * frame_height
        let usable_width = available_width.saturating_sub(hor_dec);
        let usable_height = available_height.saturating_sub(ver_dec);
        pixel_size = std::cmp::min(usable_width / width, usable_height / height);
    }

    let window = video_subsystem
        .window(
            "Chauffage collectif",
            (width * pixel_size) as u32,
            (height * pixel_size) as u32,
        )
        .resizable()
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to create window: {}", e))?;

    // Maximize on Windows
    #[cfg(target_os = "windows")]
    {
        use sdl2::sys::wm::{SDL_GetWindowWMInfo, SDL_SYSWM_WINDOWS};
        use sdl2::sys::SDL_SysWMinfo;
        use std::mem;
        let mut info: SDL_SysWMinfo = unsafe { mem::zeroed() };
        info.version.major = 2;
        info.version.minor = 0;
        info.version.patch = 0;
        unsafe {
            let window_ptr = window.subsystem_window();
            if SDL_GetWindowWMInfo(window_ptr, &mut info) == 1 {
                if info.subsystem == SDL_SYSWM_WINDOWS {
                    use winapi::um::winuser::{ShowWindow, SW_MAXIMIZE};
                    ShowWindow(info.info.win.window, SW_MAXIMIZE);
                }
            }
        }
    }

    let mut window_ref = window.clone();
    let mut canvas = window
        .into_canvas()
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to create canvas: {}", e))?;
    let window_size = canvas.window().size();
    let window_width = window_size.0 as usize;
    let window_height = window_size.1 as usize;

    let mut event_pump = sdl_context
        .event_pump()
        .map_err(|e| anyhow::anyhow!("Failed to get event pump: {}", e))?;

    let display_fps = if args.do_limit_display_fps_to_screen_fps {
        canvas
            .window()
            .display_mode()
            .map(|dm| dm.refresh_rate as f32)
            .unwrap_or(60.0)
    } else {
        args.display_fps
    };
    let display_fps = if display_fps <= 0.0 {
        60.0
    } else {
        display_fps
    };
    println!("Screen refresh rate: {}Hz\n", display_fps);

    // Color lookups
    let gray_color_lookup: Vec<Color> = (0..=255).map(|i| Color::RGB(i, i, i)).collect();
    let heat_color_lookup: Vec<Color> = (0..=255).map(|i| Color::RGB(i, 0, 255 - i)).collect();

    let mut running = true;
    let mut simulating = true;
    let mut iterations_counts = 0;
    let mut mouse_value: Option<u8> = None;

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

    let iterations_per_cycle = args.iterations_per_cycle;
    let max_iteration = args.max_iteration;
    let wait_time = args.wait_time;

    while iterations_counts < max_iteration && running {
        iterations_counts += 1;
        let mut iterations = 0;

        // Initialize grid
        let load_file = args.load_grid_from_file.as_deref().filter(|s| !s.eq_ignore_ascii_case("none"));
        let mut grid: Vec<Vec<f32>> = if let Some(load_file) = load_file {
            println!("Initial data loaded from file: {}", load_file);
            let content = fs::read_to_string(load_file)
                .map_err(|e| anyhow::anyhow!("Failed to read load file: {}", e))?;
            let loaded: serde_json::Value = serde_json::from_str(&content)
                .map_err(|e| anyhow::anyhow!("Failed to parse JSON: {}", e))?;
            if let Some(initial_grid) = loaded.get("initial_grid") {
                let grid_u8: Vec<Vec<u8>> = serde_json::from_value(initial_grid.clone())
                    .map_err(|e| anyhow::anyhow!("Failed to parse initial_grid: {}", e))?;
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
            let mut rng = thread_rng();
            (0..width)
                .map(|_| (0..height).map(|_| rng.gen_range(0..=255) as f32).collect())
                .collect()
        };

        let mut grid_list: Vec<Vec<Vec<u8>>> = Vec::new();
        let cycle_start_time = Instant::now();
        let mut actual_time_ns = 0u64;

        window_ref
            .set_title(&display_caption(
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

        update_display(
            &mut canvas,
            &grid,
            pixel_size,
            window_width,
            window_height,
            args.do_gray_colors,
            &gray_color_lookup,
            &heat_color_lookup,
            true,
        );

        if args.do_wait_time {
            std::thread::sleep(Duration::from_secs(wait_time));
        }

        let mut last_screen_update = Instant::now();
        let mut dt = 0.0f32;

        while iterations < iterations_per_cycle && running {
            if simulating {
                for event in poll_raw_events(&mut event_pump) {
                    match event {
                        RawEvent::Quit => running = false,
                        RawEvent::KeyDown(Keycode::LAlt | Keycode::RAlt) => {
                            actual_time_ns += cycle_start_time.elapsed().as_nanos() as u64;
                            simulating = !simulating;
                        }
                        RawEvent::KeyDown(Keycode::Escape) => running = false,
                        _ => {}
                    }
                }

                let now = Instant::now();
                dt += now.duration_since(last_screen_update).as_secs_f32();
                last_screen_update = now;

                grid = update_grid(&grid);
                iterations += 1;

                if args.do_display && (dt >= 1.0 / display_fps || iterations == 1) {
                    update_display(
                        &mut canvas,
                        &grid,
                        pixel_size,
                        window_width,
                        window_height,
                        args.do_gray_colors,
                        &gray_color_lookup,
                        &heat_color_lookup,
                        false,
                    );
                    window_ref
                        .set_title(&display_caption(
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

                if args.do_save_data {
                    let grid_u8: Vec<Vec<u8>> = grid
                        .iter()
                        .map(|col| col.iter().map(|&v| v.clamp(0.0, 255.0) as u8).collect())
                        .collect();
                    grid_list.push(grid_u8);
                }

                if args.do_limit_fps {
                    std::thread::sleep(Duration::from_secs_f32(1.0 / args.fps));
                }
            } else {
                for event in poll_raw_events(&mut event_pump) {
                    match event {
                        RawEvent::Quit => running = false,
                        RawEvent::KeyDown(Keycode::LAlt | Keycode::RAlt) => {
                            simulating = !simulating;
                        }
                        RawEvent::KeyDown(Keycode::Escape) => running = false,
                        RawEvent::KeyDown(Keycode::Space) => {
                            grid = update_grid(&grid);
                            iterations += 1;
                            update_display(
                                &mut canvas,
                                &grid,
                                pixel_size,
                                window_width,
                                window_height,
                                args.do_gray_colors,
                                &gray_color_lookup,
                                &heat_color_lookup,
                                false,
                            );
                            if args.do_save_data {
                                let grid_u8: Vec<Vec<u8>> = grid
                                    .iter()
                                    .map(|col| {
                                        col.iter().map(|&v| v.clamp(0.0, 255.0) as u8).collect()
                                    })
                                    .collect();
                                grid_list.push(grid_u8);
                            }
                        }
                        _ => {}
                    }
                }

                let mouse_state = event_pump.mouse_state();
                let mx = mouse_state.x();
                let my = mouse_state.y();
                let start_pos_h = (window_height - height * pixel_size) / 2;
                let start_pos_w = (window_width - width * pixel_size) / 2;
                let cursor_x = mx.saturating_sub(start_pos_w as i32) / pixel_size as i32;
                let cursor_y = my.saturating_sub(start_pos_h as i32) / pixel_size as i32;

                if cursor_x >= 0
                    && cursor_x < width as i32
                    && cursor_y >= 0
                    && cursor_y < height as i32
                {
                    let val = grid[cursor_x as usize][cursor_y as usize].clamp(0.0, 255.0) as u8;
                    mouse_value = Some(val);
                } else {
                    mouse_value = None;
                }

                window_ref
                    .set_title(&display_caption(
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

                std::thread::sleep(Duration::from_millis(8)); // ~120 FPS
            }
        }

        actual_time_ns += cycle_start_time.elapsed().as_nanos() as u64;
        let actual_time_s = actual_time_ns as f64 / 1_000_000_000.0;

        println!("Cycle {}:", iterations_counts);
        println!("    Itérations effectuées : {}.", iterations);
        println!("    Temps écoulé : {:.2}s.", actual_time_s);
        println!(
            "    Itérations /s : {:.2}",
            iterations as f64 / actual_time_s
        );

        // Calculate averages
        let mut borders_total = 0.0f64;
        let mut interior_total = 0.0f64;
        for l in 0..height {
            for c in 0..width {
                let val = grid[c][l] as f64;
                if l == 0 || l == height - 1 || c == 0 || c == width - 1 {
                    borders_total += val;
                } else {
                    interior_total += val;
                }
            }
        }
        let borders_count = (2 * width + 2 * (height - 2)) as f64;
        let interior_count = ((width - 2) * (height - 2)) as f64;
        let borders_average = if borders_count > 0.0 {
            borders_total / borders_count
        } else {
            0.0
        };
        let interior_average = if interior_count > 0.0 {
            interior_total / interior_count
        } else {
            0.0
        };
        let difference = (borders_average - interior_average).abs();

        println!(
            "    Température moyenne bordures : {:.2}°C.",
            borders_average
        );
        println!(
            "    Température moyenne intérieur : {:.2}°C.",
            interior_average
        );
        println!("    Différence de température : {:.2}°C.\n", difference);

        let initial_grid_u8: Vec<Vec<u8>> = grid
            .iter()
            .map(|col| col.iter().map(|&v| v.clamp(0.0, 255.0) as u8).collect())
            .collect();

        let cycle_data = CycleData {
            iterations,
            size: (height, width),
            time: TimeData {
                time_ns: actual_time_ns,
                time_s: actual_time_s,
            },
            iterations_per_seconds: (iterations as f64 / actual_time_s).round() as f64,
            grid_average_final: GridAverageFinal {
                borders: borders_average,
                interior: interior_average,
                difference,
            },
            initial_grid: transpose_grid(&initial_grid_u8),
            grid_list: grid_list.iter().map(|g| transpose_grid(g)).collect(),
        };

        all_data
            .cycles
            .insert(format!("iteration_{}", iterations_counts), cycle_data);
    }

    // Calculate totals
    let total_time_ns: u64 = all_data.cycles.values().map(|c| c.time.time_ns).sum();
    let total_iterations: usize = all_data.cycles.values().map(|c| c.iterations).sum();
    let total_time_s = total_time_ns as f64 / 1_000_000_000.0;
    let total_iterations_per_seconds = if total_time_ns > 0 {
        total_iterations as f64 / total_time_s
    } else {
        0.0
    };

    println!("\n\nSimulation terminée.");
    println!(
        "    Données sauvegardées dans le fichier : '{}'.",
        args.data_save_name
    );
    println!("    Itérations totales effectuées : {}.", total_iterations);
    println!("    Temps total écoulé : {:.2}s.", total_time_s);
    println!(
        "    Itérations totales /s : {:.2}",
        total_iterations_per_seconds
    );
    if args.do_limit_fps {
        println!("        Objectif : {:.2} itérations /s.", args.fps);
        println!(
            "        Ecart : {:.2} itérations /s.",
            (total_iterations_per_seconds - args.fps as f64).abs()
        );
    }
    println!("    Taille de la grille : {} x {} pixels.", width, height);

    all_data.general_info.total_time = TimeData {
        time_ns: total_time_ns,
        time_s: total_time_s,
    };
    all_data.general_info.total_iterations = total_iterations;
    all_data.general_info.total_iterations_per_seconds = total_iterations_per_seconds;

    save_data(args, &mut all_data)?;

    println!("\n\n");
    if !args.do_save_data {
        println!("Données non sauvegardées car l'option '--do_save_data' est désactivée.");
    } else {
        loop {
            match check_json_is_valid(&args.data_save_name) {
                Ok(_) => {
                    let abs_path = std::fs::canonicalize(&args.data_save_name)
                        .unwrap_or_else(|_| std::path::PathBuf::from(&args.data_save_name));
                    println!(
                        "Données correctement sauvegardées dans '{}'.",
                        abs_path.display()
                    );
                    break;
                }
                Err(e) => {
                    println!("Erreur lors de la sauvegarde : {}", e);
                    std::thread::sleep(Duration::from_millis(500));
                    save_data(args, &mut all_data)?;
                }
            }
        }
    }

    println!("\n\nLibération de la mémoire...");
    println!("Arrêt...");

    Ok(())
}

fn update_display(
    canvas: &mut Canvas<Window>,
    grid: &[Vec<f32>],
    pixel_size: usize,
    window_width: usize,
    window_height: usize,
    do_gray_colors: bool,
    gray_color_lookup: &[Color],
    heat_color_lookup: &[Color],
    initial: bool,
) {
    let width = grid.len();
    let height = grid[0].len();

    let start_pos_h = (window_height - height * pixel_size) / 2;
    let start_pos_w = (window_width - width * pixel_size) / 2;

    let color_lookup = if do_gray_colors {
        gray_color_lookup
    } else {
        heat_color_lookup
    };

    if initial {
        canvas.set_draw_color(Color::RGB(255, 255, 255));
        canvas.clear();
    }

    for c in 0..width {
        for l in 0..height {
            let val = grid[c][l].clamp(0.0, 255.0) as usize;
            let color = color_lookup[val.min(255)];
            canvas.set_draw_color(color);
            let x = start_pos_w + c * pixel_size;
            let y = start_pos_h + l * pixel_size;
            let _ = canvas.fill_rect(Rect::new(
                x as i32,
                y as i32,
                pixel_size as u32,
                pixel_size as u32,
            ));
        }
    }

    canvas.present();
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Clear screen
    print!("\x1B[2J\x1B[1;1H");

    run_simulation(&args)
}
