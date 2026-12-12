mod args;
mod data;
mod display;
mod events;
mod grid;
mod simulation;

use anyhow::Result;
use args::Args;
use clap::Parser;
use display::ColorLookups;
use simulation::save_data;

#[cfg(target_os = "windows")]
fn maximize_window(window: &Window) {
    use sdl2::sys::SDL_SysWMinfo;
    use sdl2::sys::{SDL_GetWindowWMInfo, SDL_SYSWM_WINDOWS};
    use std::mem;
    use winapi::um::winuser::{ShowWindow, SW_MAXIMIZE};

    unsafe {
        let mut info: SDL_SysWMinfo = mem::zeroed();
        SDL_GetWindowWMInfo(window.raw(), &mut info);
        if info.subsystem == SDL_SYSWM_WINDOWS {
            let hwnd = info.info.win.window as *mut winapi::ctypes::c_void;
            ShowWindow(hwnd, SW_MAXIMIZE);
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Clear screen
    print!("\x1B[2J\x1B[1;1H");

    let sdl_context = sdl2::init().map_err(|e| anyhow::anyhow!(e))?;
    let video_subsystem = sdl_context.video().map_err(|e| anyhow::anyhow!(e))?;

    let window_width = (args.width * args.pixel_size) as u32;
    let window_height = (args.height * args.pixel_size) as u32;

    let window = video_subsystem
        .window("Chauffage Collectif", window_width, window_height)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| anyhow::anyhow!(e))?;

    #[cfg(target_os = "windows")]
    {
        if args.do_auto_resize_pixels {
            maximize_window(&window);
            std::thread::sleep(std::time::Duration::from_millis(100));
            let size = window.size();
            window_width = size.0;
            window_height = size.1;
        }
    }

    let mut canvas = window
        .into_canvas()
        .build()
        .map_err(|e| anyhow::anyhow!(e))?;
    let mut window_ref = canvas.window().clone();
    let mut event_pump = sdl_context.event_pump().map_err(|e| anyhow::anyhow!(e))?;

    // Get display refresh rate
    let display_mode = video_subsystem
        .current_display_mode(0)
        .map_err(|e| anyhow::anyhow!(e))?;
    let display_fps = if args.do_limit_display_fps_to_screen_fps {
        display_mode.refresh_rate as f32
    } else {
        args.display_fps
    };
    println!("Screen refresh rate: {}Hz", display_fps);
    println!();

    let color_lookups = ColorLookups::new();

    let all_data = simulation::run_simulation(
        &args,
        &mut canvas,
        &mut window_ref,
        window_width,
        window_height,
        &mut event_pump,
        &color_lookups,
    )?;

    if args.do_save_data {
        save_data(
            &all_data,
            &args.data_save_name,
            args.do_ident,
            args.ident_size_spaces,
        )?;
    } else {
        println!();
        println!("Données non sauvegardées car l'option '--do-save-data' est désactivée.");
    }

    println!();
    println!("Libération de la mémoire...");
    println!("Arrêt...");
    Ok(())
}
