mod cli;
mod config;
mod modules;
mod render;

use clap::Parser;

fn main() {
    // Parse CLI flags (--json, --no-color, --theme)
    let args = cli::Cli::parse();

    // Collect all system metrics in parallel
    let data = modules::collect_all();

    // Handle machine-readable JSON output
    if args.json {
        let json = serde_json::to_string_pretty(&data).expect("failed to serialize JSON");
        println!("{json}");
        return;
    }

    // Render the modern Bento-style card with the selected theme
    render::render_card(&data, &args.theme, args.no_color);
}
