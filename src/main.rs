mod cli;
mod config;
mod modules;
mod render;
mod live;

use clap::Parser;

fn main() {
    // 1. Parse CLI arguments and load ~/.config/pulsefetch/config.toml
    let args = cli::Cli::parse();
    let cfg = config::Config::load();

    // 2. Merge precedence: CLI flags override config file values
    let cli_theme_override = args.theme.is_some();
    let active_theme = args.theme.unwrap_or(cfg.theme);
    let no_color = args.no_color || cfg.no_color;
    let show_bars = !args.no_bars && cfg.show_bars;
    let ascii = args.ascii || cfg.ascii_icons;
    let logo_file = args.logo_file.or(cfg.logo_path);
    let custom_theme = if cli_theme_override {
        None
    } else {
        cfg.custom_theme.as_ref()
    };

    // If `--live` is passed, launch the real-time TUI dashboard and exit when the user quits
    if args.live {
        let live_opts = live::LiveOptions {
            wanted_modules: &cfg.modules,
            disks: &cfg.disks,
            initial_theme: &active_theme,
            custom_theme,
            logo_override: args.logo.as_deref(),
            logo_file: logo_file.as_deref(),
            no_color,
            initial_show_logo: !args.no_logo,
            initial_show_bars: show_bars,
            ascii,
            interval_ms: args.interval,
        };
        if let Err(err) = live::run(&live_opts) {
            eprintln!("pulsefetch: live mode error: {err}");
        }
        return;
    }

    // 3. Collect all system metrics in parallel
    let all_data = modules::collect_all(&cfg.disks);

    // 4. Filter and order modules based on `cfg.modules` (case-insensitive)
    let data: Vec<_> = cfg
        .modules
        .iter()
        .flat_map(|wanted| {
            all_data
                .iter()
                .filter(move |item| item.key.eq_ignore_ascii_case(wanted))
                .cloned()
        })
        .collect();

    // 5. Handle JSON output or render the Bento card
    if args.json {
        let json = serde_json::to_string_pretty(&data).expect("failed to serialize JSON");
        println!("{json}");
        return;
    }

    // Use `--logo` if provided, otherwise auto-detect from the OS probe
    let os_name = args.logo.as_deref().unwrap_or_else(|| {
        all_data
            .iter()
            .find(|item| item.key.eq_ignore_ascii_case("OS"))
            .map(|item| item.value.as_str())
            .unwrap_or("Linux")
    });

    let render_opts = render::RenderOptions {
        os_name,
        logo_file: logo_file.as_deref(),
        theme_name: &active_theme,
        custom_theme,
        no_color,
        show_logo: !args.no_logo,
        show_bars,
        ascii,
    };
    render::render_card(&data, &render_opts);
}
