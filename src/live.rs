use crate::config::CustomTheme;
use crate::{modules, render};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{
        disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use owo_colors::OwoColorize;
use std::io::{self, Write};
use std::time::{Duration, Instant};

const THEMES: &[&str] = &["default", "catppuccin", "tokyonight", "gruvbox"];

/// RAII guard that guarantees the terminal is restored to normal mode
/// even if an error occurs inside the live loop.
struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen, Hide)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

/// Configuration for the interactive `--live` TUI dashboard.
pub struct LiveOptions<'a> {
    pub wanted_modules: &'a [String],
    pub disks: &'a [String],
    pub initial_theme: &'a str,
    pub custom_theme: Option<&'a CustomTheme>,
    pub logo_override: Option<&'a str>,
    pub logo_file: Option<&'a str>,
    pub no_color: bool,
    pub initial_show_logo: bool,
    pub initial_show_bars: bool,
    pub ascii: bool,
    pub interval_ms: u64,
}

/// Runs `pulsefetch` as an interactive, real-time TUI dashboard.
pub fn run(opts: &LiveOptions<'_>) -> io::Result<()> {
    let _guard = TerminalGuard::enter()?;

    let mut use_custom = opts.custom_theme.is_some();
    let mut theme_idx = THEMES
        .iter()
        .position(|&t| t.eq_ignore_ascii_case(opts.initial_theme))
        .unwrap_or(0);
    let mut show_logo = opts.initial_show_logo;
    let mut show_bars = opts.initial_show_bars;
    let refresh_every = Duration::from_millis(opts.interval_ms.max(200));

    loop {
        let frame_start = Instant::now();
        let active_custom = if use_custom { opts.custom_theme } else { None };
        let active_theme = THEMES[theme_idx];
        let theme_label = if use_custom {
            opts.custom_theme
                .and_then(|c| c.name.as_deref())
                .unwrap_or("custom")
        } else {
            active_theme
        };

        // 1. Collect fresh system metrics in parallel
        let all_data = modules::collect_all(opts.disks);
        let os_name = opts.logo_override.unwrap_or_else(|| {
            all_data
                .iter()
                .find(|item| item.key.eq_ignore_ascii_case("OS"))
                .map(|item| item.value.as_str())
                .unwrap_or("Linux")
        });

        let data: Vec<_> = opts
            .wanted_modules
            .iter()
            .flat_map(|wanted| {
                all_data
                    .iter()
                    .filter(move |item| item.key.eq_ignore_ascii_case(wanted))
                    .cloned()
            })
            .collect();

        // 2. Render frame in place from top-left (0, 0)
        let render_opts = render::RenderOptions {
            os_name,
            logo_file: opts.logo_file,
            theme_name: active_theme,
            custom_theme: active_custom,
            no_color: opts.no_color,
            show_logo,
            show_bars,
            ascii: opts.ascii,
        };
        let lines = render::build_output_lines(&data, &render_opts);

        let mut stdout = io::stdout();
        execute!(stdout, MoveTo(0, 0), Clear(ClearType::All))?;

        for line in &lines {
            write!(stdout, "{line}\r\n")?;
        }

        // 3. Draw a subtle status bar with keyboard shortcuts underneath
        let help_text = format!(
            "  [q/Esc] quit   [t] theme ({theme_label})   [b] toggle bars   [l] toggle logo   [refresh: {}ms]",
            refresh_every.as_millis()
        );
        if opts.no_color {
            write!(stdout, "\r\n{help_text}\r\n")?;
        } else {
            write!(stdout, "\r\n{}\r\n", help_text.dimmed())?;
        }
        stdout.flush()?;

        // 4. Poll for keypresses until the next refresh tick so controls feel instant
        while let Some(remaining) = refresh_every.checked_sub(frame_start.elapsed()) {
            if event::poll(remaining)? {
                if let Event::Key(key) = event::read()? {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(())
                        }
                        KeyCode::Char('t') => {
                            if use_custom {
                                use_custom = false;
                                theme_idx = 0;
                            } else if theme_idx + 1 >= THEMES.len() && opts.custom_theme.is_some()
                            {
                                use_custom = true;
                            } else {
                                theme_idx = (theme_idx + 1) % THEMES.len();
                            }
                            break;
                        }
                        KeyCode::Char('b') => {
                            show_bars = !show_bars;
                            break;
                        }
                        KeyCode::Char('l') => {
                            show_logo = !show_logo;
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
