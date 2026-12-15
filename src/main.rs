// Declare our project's internal modules so the Rust compiler includes them.
// Each corresponds to `src/<name>.rs` or `src/<name>/mod.rs`.
mod cli;
mod config;
mod modules;
mod render;

// Bring `Parser` into scope so we can call `cli::Cli::parse()`.
use clap::Parser;
// Bring `OwoColorize` into scope to add `.cyan()`, `.bold()`, etc. to strings.
use owo_colors::OwoColorize;

fn main() {
    // Parse command-line arguments passed by the user (exits automatically on `--help` or invalid flags).
    let args = cli::Cli::parse();

    // Run all hardware/OS probes in parallel and collect the results.
    let data = modules::collect_all();

    // If `--json` was passed, serialize the `Vec<ModuleData>` to pretty-printed JSON and exit early.
    if args.json {
        let json = serde_json::to_string_pretty(&data).expect("failed to serialize JSON");
        println!("{json}");
        return;
    }

    // Otherwise, print each probed item in a clean two-column layout.
    // `{:<8}` left-aligns the key and pads it to a minimum width of 8 characters.
    for item in data {
        if args.no_color {
            println!("{:<8} {}", item.key, item.value);
        } else {
            println!("{:<8} {}", item.key.cyan().bold(), item.value);
        }
    }
}
