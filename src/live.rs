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

/// Runs `pulsefetch` as an interactive, real-time TUI dashboard.
pub fn run(
    wanted_modules: &[String],
    initial_theme: &str,
    no_color: bool,
    initial_show_logo: bool,
    interval_ms: u64,
) -> io::Result<()> {
    let _guard = TerminalGuard::enter()?;

    let mut theme_idx = THEMES
        .iter()
        .position(|&t| t.eq_ignore_ascii_case(initial_theme))
        .unwrap_or(0);
    let mut show_logo = initial_show_logo;
    let refresh_every = Duration::from_millis(interval_ms.max(200));

    loop {
        let frame_start = Instant::now();
        let active_theme = THEMES[theme_idx];

        // 1. Collect fresh system metrics in parallel
        let all_data = modules::collect_all();
        let os_name = all_data
            .iter()
            .find(|item| item.key.eq_ignore_ascii_case("OS"))
            .map(|item| item.value.as_str())
            .unwrap_or("Linux");

        let data: Vec<_> = wanted_modules
            .iter()
            .filter_map(|wanted| {
                all_data
                    .iter()
                    .find(|item| item.key.eq_ignore_ascii_case(wanted))
                    .cloned()
            })
            .collect();

        // 2. Render frame in place from top-left (0, 0)
        let lines = render::build_output_lines(&data, os_name, active_theme, no_color, show_logo);
        let mut stdout = io::stdout();
        execute!(stdout, MoveTo(0, 0), Clear(ClearType::All))?;

        for line in &lines {
            write!(stdout, "{line}\r\n")?;
        }

        // 3. Draw a subtle status bar with keyboard shortcuts underneath
        let help_text = format!(
            "  [q/Esc] quit   [t] theme ({active_theme})   [l] toggle logo   [refresh: {}ms]",
            refresh_every.as_millis()
        );
        if no_color {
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
                            theme_idx = (theme_idx + 1) % THEMES.len();
                            break; // Re-render immediately on theme switch
                        }
                        KeyCode::Char('l') => {
                            show_logo = !show_logo;
                            break; // Re-render immediately on logo toggle
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
