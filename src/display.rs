use crate::grid::Grid;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

/// Precomputed color lookups for performance
pub struct ColorLookups {
    pub gray: Vec<Color>,
    pub heat: Vec<Color>,
}

impl ColorLookups {
    pub fn new() -> Self {
        Self {
            gray: (0..=255).map(|i| Color::RGB(i, i, i)).collect(),
            heat: (0..=255).map(|i| Color::RGB(i, 0, 255 - i)).collect(),
        }
    }
}

/// Formats seconds into human-readable string (h m s)
#[allow(dead_code)]
pub fn format_seconds(seconds: f64) -> String {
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

/// Generates the window title with cycle/iteration info
pub fn display_caption(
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
        paused_text,
        pixel_text
    )
}

/// Updates the display with the current grid state
pub fn update_display(
    canvas: &mut Canvas<Window>,
    grid: &Grid,
    pixel_size: usize,
    _window_width: u32,
    _window_height: u32,
    do_gray_colors: bool,
    color_lookups: &ColorLookups,
    clear: bool,
) {
    if clear {
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();
    }

    let width = grid.width;
    let height = grid.height;
    let color_lookup = if do_gray_colors {
        &color_lookups.gray
    } else {
        &color_lookups.heat
    };

    for c in 0..width {
        let col = grid.column(c);
        for l in 0..height {
            let val = col[l].clamp(0.0, 255.0) as usize;
            let color = color_lookup[val.min(255)];
            canvas.set_draw_color(color);
            let x = (c * pixel_size) as i32;
            let y = (l * pixel_size) as i32;
            let _ = canvas.fill_rect(Rect::new(
                x,
                y,
                pixel_size as u32,
                pixel_size as u32,
            ));
        }
    }
    canvas.present();
}