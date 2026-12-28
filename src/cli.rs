// Import the `Parser` trait from `clap`.
// This enables the `#[derive(Parser)]` macro to auto-generate CLI parsing logic.
use clap::Parser;

/// Defines all command-line flags and options accepted by `pulsefetch`.
///
/// - `Parser`: Generates `Cli::parse()`, `--help`, and `--version` automatically.
/// - `Debug`: Allows printing this struct with `{:?}` during debugging.
#[derive(Parser, Debug)]
#[command(
    name = "pulsefetch",
    version, // Automatically pulls the version number from `Cargo.toml`
    about = "A modern, blazing-fast, and customizable system information tool"
)]
pub struct Cli {
    /// Output system information as JSON.
    ///
    /// - Doc comments (`///`) on fields automatically become the flag's description in `--help`.
    /// - `#[arg(long)]` creates a `--json` boolean flag (false by default, true if passed).
    #[arg(long)]
    pub json: bool,

    /// Disable ANSI colors.
    ///
    /// Useful when piping output to a file or running in terminals without color support.
    #[arg(long)]
    pub no_color: bool,

    /// Color theme to use (default, catppuccin, tokyonight, gruvbox).
    ///
    /// - `short`: Allows `-t <theme>`
    /// - `long`: Allows `--theme <theme>`
    #[arg(short, long)]
    pub theme: Option<String>,

    /// Hide the side-by-side ASCII distro logo
    #[arg(long)]
    pub no_logo: bool,

    /// Run in live-updating TUI dashboard mode
    #[arg(long)]
    pub live: bool,

    /// Refresh interval in milliseconds for --live mode
    #[arg(short, long, default_value_t = 1000)]
    pub interval: u64,

    /// Override the ASCII logo (ubuntu, arch, fedora, debian, manjaro, mint, macos, windows)
    #[arg(long)]
    pub logo: Option<String>,

    /// Hide inline usage progress bars for Memory, Swap, and Disk
    #[arg(long)]
    pub no_bars: bool,

    /// Use pure ASCII icons, borders, and progress bars (no Nerd Font required)
    #[arg(long)]
    pub ascii: bool,

    /// Path to a custom ASCII/text art file to use as the logo
    #[arg(long)]
    pub logo_file: Option<String>,
}
