use clap::ArgAction;
use clap::Parser;

pub fn parse_bool(s: &str) -> Result<bool, String> {
    match s.to_lowercase().as_str() {
        "yes" | "true" | "t" | "y" | "1" | "oui" => Ok(true),
        "no" | "false" | "f" | "n" | "0" | "non" => Ok(false),
        _ => Err(format!("Boolean value expected, got: {}", s)),
    }
}

#[derive(Parser, Debug, Clone)]
#[command(name = "Chauffage Collectif", about = "Simulate Chauffage Collectif")]
pub struct Args {
    #[arg(long, default_value = "30")]
    pub height: usize,
    #[arg(long, default_value = "40")]
    pub width: usize,
    #[arg(long, default_value = "25")]
    pub pixel_size: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_auto_resize_pixels: bool,
    #[arg(long, default_value = "25")]
    pub iterations_per_cycle: usize,
    #[arg(long, default_value = "10")]
    pub max_iteration: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_wait_time: bool,
    #[arg(long, default_value = "2")]
    pub wait_time: u64,
    #[arg(long, default_value = "5")]
    pub fps: f32,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_ident: bool,
    #[arg(long, default_value = "4")]
    pub ident_size_spaces: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_save_data: bool,
    #[arg(long, default_value = "data.json")]
    pub data_save_name: String,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_display_percentage: bool,
    #[arg(long, default_value = "2")]
    pub percentage_precision: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_gray_colors: bool,
    #[arg(long, default_value = "2")]
    pub display_temp_precision: usize,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_display_temp: bool,
    #[arg(long, default_value = "50")]
    pub display_max_temp: f32,
    #[arg(long, default_value = "0")]
    pub display_min_temp: f32,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_limit_fps: bool,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_limit_display_fps_to_screen_fps: bool,
    #[arg(long, default_value = "30")]
    pub display_fps: f32,
    #[arg(long, default_value = "true", value_parser = parse_bool, action = ArgAction::Set)]
    pub do_display: bool,
    #[arg(long)]
    pub load_grid_from_file: Option<String>,
}
