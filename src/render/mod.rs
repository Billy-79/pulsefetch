mod logo;
use crate::modules::ModuleData;
use owo_colors::{OwoColorize, Rgb};
use crate::config::CustomTheme;

/// Holds the RGB color palette for a theme.
/// Using `Rgb(u8, u8, u8)` gives us full 24-bit TrueColor in modern terminals.
#[derive(Clone)]
pub struct Theme {
    /// Canonical name of the active theme (used in the card header).
    pub name: String,
    /// Start color for the header gradient (left side).
    pub grad_start: Rgb,
    /// End color for the header gradient (right side).
    pub grad_end: Rgb,
    /// Color used for the rounded box borders.
    pub border: Rgb,
    /// Color used for module icons and keys (e.g., "OS", "CPU").
    pub key: Rgb,
    /// Color used for the system values.
    pub value: Rgb,
}

impl Theme {
    /// Selects a built-in color palette based on the `--theme` CLI argument.
    pub fn from_name(name: &str) -> Self {
        match name.to_lowercase().as_str() {
            "catppuccin" => Self {
                name: "catppuccin".into(),
                grad_start: Rgb(203, 166, 247), // Mauve
                grad_end: Rgb(137, 180, 250),   // Blue
                border: Rgb(108, 112, 134),     // Overlay0
                key: Rgb(148, 226, 213),        // Teal
                value: Rgb(205, 214, 244),      // Text
            },
            "tokyonight" => Self {
                name: "tokyonight".into(),
                grad_start: Rgb(122, 162, 247), // Blue
                grad_end: Rgb(187, 154, 247),   // Purple
                border: Rgb(86, 95, 137),       // Comment
                key: Rgb(125, 207, 255),        // Cyan
                value: Rgb(192, 202, 245),      // Foreground
            },
            "gruvbox" => Self {
                name: "gruvbox".into(),
                grad_start: Rgb(254, 128, 25),  // Orange
                grad_end: Rgb(250, 189, 47),    // Yellow
                border: Rgb(146, 131, 116),     // Gray
                key: Rgb(184, 187, 38),         // Green
                value: Rgb(235, 219, 178),      // Foreground
            },
            // Default cyberpunk cyan-to-magenta palette
            _ => Self {
                name: "default".into(),
                grad_start: Rgb(0, 245, 212),   // Neon Mint
                grad_end: Rgb(155, 93, 229),    // Electric Purple
                border: Rgb(90, 98, 115),       // Muted Slate
                key: Rgb(0, 187, 249),          // Bright Cyan
                value: Rgb(238, 240, 242),      // Soft White
            },
        }
    }
    /// Builds a `Theme` from a `[custom_theme]` hex palette in `config.toml`.
    /// Returns `None` if any hex string is invalid.
    pub fn from_custom(custom: &CustomTheme) -> Option<Self> {
        Some(Self {
            name: custom.name.clone().unwrap_or_else(|| "custom".into()),
            grad_start: parse_hex(&custom.grad_start)?,
            grad_end: parse_hex(&custom.grad_end)?,
            border: parse_hex(&custom.border)?,
            key: parse_hex(&custom.key)?,
            value: parse_hex(&custom.value)?,
        })
    }
}

/// Parses a `#RRGGBB` or `RRGGBB` hex string into an `Rgb` color.
fn parse_hex(hex: &str) -> Option<Rgb> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(Rgb(r, g, b))
}

/// Linearly interpolates between two RGB colors across the characters of `text`.
///
/// For each character at index `i`, we compute a ratio `t` from `0.0` (start) to `1.0` (end)
/// and blend the R, G, and B channels smoothly.
fn gradient_text(text: &str, start: Rgb, end: Rgb, no_color: bool) -> String {
    if no_color {
        return text.to_string();
    }

    let chars: Vec<char> = text.chars().collect();
    let len = chars.len().max(1);
    let mut out = String::new();

    for (i, ch) in chars.iter().enumerate() {
        // Compute normalized position t in [0.0, 1.0]
        let t = if len > 1 {
            i as f32 / (len - 1) as f32
        } else {
            0.0
        };

        // Blend each color channel linearly: start + (end - start) * t
        let r = (start.0 as f32 + (end.0 as f32 - start.0 as f32) * t).round() as u8;
        let g = (start.1 as f32 + (end.1 as f32 - start.1 as f32) * t).round() as u8;
        let b = (start.2 as f32 + (end.2 as f32 - start.2 as f32) * t).round() as u8;

        out.push_str(&format!("{}", ch.color(Rgb(r, g, b)).bold()));
    }

    out
}

/// Maps each module key (and OS value) to a Nerd Font icon.
fn icon_for(key: &str, value: &str, ascii: bool) -> &'static str {
    if ascii {
        return match key {
            "Host" => "@",
            "OS" => "*",
            "Kernel" => "#",
            "Uptime" => "+",
            "Packages" => "&",
            "Shell" => "$",
            "Display" => "=",
            "DE" | "WM" => ":",
            "Terminal" => ">",
            "CPU" | "CPU Load" | "GPU" => "%",
            "Temps" => "^",
            "Memory" | "Swap" | "Disk" => "/",
            "Local IP" | "Wi-Fi" | "Network" => "~",
            "Battery" => "!",
            "Media" => "d",
            "Locale" => "?",
            _ => "-",
        };
    }

    match key {
        "Host" => "󰌢",   // Computer/Host icon
        "OS" => {
            let os = value.to_lowercase();
            if os.contains("ubuntu") {
                "" // Ubuntu
            } else if os.contains("omarchy") || os.contains("cachy") || os.contains("arch") {
                "󰣇" // Arch Linux (and Arch-based distros without dedicated NF glyphs)
            } else if os.contains("bazzite") || os.contains("fedora") {
                "" // Fedora (and Fedora-based Bazzite)
            } else if os.contains("debian") {
                "" // Debian
            } else if os.contains("manjaro") {
                "" // Manjaro
            } else if os.contains("mint") {
                "" // Linux Mint
            } else if os.contains("pop") {
                "" // Pop!_OS
            } else if os.contains("suse") {
                "" // openSUSE
            } else if os.contains("endeavour") {
                "" // EndeavourOS
            } else if os.contains("alpine") {
                "" // Alpine Linux
            } else if os.contains("alma") {
                "" // AlmaLinux
            } else if os.contains("mx") {
                "" // MX Linux
            } else if os.contains("rocky") {
                "" // Rocky Linux
            } else if os.contains("zorin") {
                "" // Zorin OS
            } else if os.contains("elementary") {
                "" // elementary OS
            } else if os.contains("raspberry") || os.contains("raspbian") {
                "" // Raspberry Pi OS
            } else if os.contains("nix") {
                "" // NixOS
            } else if os.contains("macos") || os.contains("darwin") {
                "" // macOS
            } else if os.contains("windows") {
                "" // Windows
            } else {
                "" // Generic Linux Tux
            }
        }
        "Kernel" => "", // Gear icon
        "Uptime" => "󰅐", // Clock icon
        "Packages" => "󰏖", // Package box icon
        "Shell" => "",  // Terminal/Shell icon
        "Display" => "󰍹",  // Monitor icon
        "DE" => "󰧨",       // Desktop icon
        "WM" => "",       // Window icon
        "Terminal" => "", // Terminal icon
        "CPU" => "",    // Chip icon
        "CPU Load" => "󰓅", // Gauge/speedometer icon
        "Temps" => "",    // Thermometer icon
        "GPU" => "󰢮",    // Graphics card icon
        "Memory" => "", // RAM icon
        "Swap" => "󰾴",     // Swap/Exchange icon
        "Disk" => "󰋊",   // Hard drive icon
        "Local IP" => "󰩟",
        "Wi-Fi" => "",    // Wi-Fi signal icon
        "Network" => "",  // RX/TX exchange arrows
        "Battery" => "󰁹",
        "Media" => "󰎆",    // Music note icon
        "Locale" => "󰗊",   // Language/Locale icon
        _ => "•",
    }
}

/// Extracts the `(N%)` percentage from Memory, Swap, or Disk module values.
fn bar_percentage(item: &ModuleData) -> Option<u8> {
    if item.key == "CPU Load" {
        return item
            .value
            .trim_end_matches('%')
            .trim()
            .parse::<f32>()
            .ok()
            .map(|v| v.round().clamp(0.0, 100.0) as u8);
    }

    if !matches!(item.key.as_str(), "Memory" | "Swap" | "Disk") {
        return None;
    }
    let start = item.value.find('(')?;
    let end = item.value[start..].find("%)")? + start;
    item.value[start + 1..end].trim().parse::<u8>().ok()
}

/// Renders a 10-cell Unicode progress bar (`██░░░░░░░░`).
fn render_bar(pct: u8, theme: &Theme, no_color: bool, ascii: bool) -> String {
    let filled = ((pct.min(100) as usize) * 10 + 50) / 100;
    let empty = 10 - filled;
    let (fill_ch, empty_ch) = if ascii { ("#", "-") } else { ("█", "░") };

    if no_color {
        format!("{}{}", fill_ch.repeat(filled), empty_ch.repeat(empty))
    } else {
        format!(
            "{}{}",
            fill_ch.repeat(filled).color(theme.key),
            empty_ch.repeat(empty).color(theme.border)
        )
    }
}

/// Builds the Bento-style card as a list of formatted lines (ready to print solo or next to a logo).
fn build_card_lines(
    data: &[ModuleData], 
    theme: &Theme, 
    no_color: bool, 
    show_bars: bool,
    ascii: bool,
) -> Vec<String> {
    let sep = if ascii { "-" } else { "•" };
    let title = format!(" pulsefetch {sep} {} ", theme.name);

    let max_content_width = data
        .iter()
        .map(|item| {
            let extra = if show_bars && bar_percentage(item).is_some() { 12 } else { 0 };
            1 + 2 + 8 + 2 + item.value.chars().count() + extra
        })
        .max()
        .unwrap_or(30)
        .max(title.chars().count() + 4);

    let inner_width = max_content_width + 4;
    let mut lines = Vec::with_capacity(data.len() + 2);

    let (top_left, h_bar, top_right_ch, v_ch, bot_left, bot_right) = if ascii {
        ("+-", "-", "+", "|", "+", "+")
    } else {
        ("╭─", "─", "╮", "│", "╰", "╯")
    };

    // Top border
    let title_len = title.chars().count();
    let right_dashes = inner_width.saturating_sub(title_len + 1);
    let top_right = format!("{}{top_right_ch}", h_bar.repeat(right_dashes));

    if no_color {
        lines.push(format!("{top_left}{title}{top_right}"));
    } else {
        lines.push(format!(
            "{}{}{}",
            top_left.color(theme.border),
            gradient_text(&title, theme.grad_start, theme.grad_end, no_color),
            top_right.color(theme.border)
        ));
    }

    // Vertical border
    let v_bar = if no_color {
        v_ch.to_string()
    } else {
        format!("{}", v_ch.color(theme.border))
    };

    // Content rows
    for item in data {
        let icon = icon_for(&item.key, &item.value, ascii);
        let bar_pct = if show_bars { bar_percentage(item) } else { None };
        let extra = if bar_pct.is_some() { 12 } else { 0 };
        let visible_len = 1 + 2 + 8 + 2 + item.value.chars().count() + extra;
        let pad_right = inner_width.saturating_sub(visible_len + 2);
        let bar_suffix = match bar_pct {
            Some(pct) => format!("  {}", render_bar(pct, theme, no_color, ascii)),
            None => String::new(),
        };

        if no_color {
            lines.push(format!(
                "{v_bar}  {icon}  {:<8}  {}{bar_suffix}{} {v_bar}",
                item.key,
                item.value,
                " ".repeat(pad_right.saturating_sub(1))
            ));
        } else {
            lines.push(format!(
                "{v_bar}  {}  {}  {}{bar_suffix}{} {v_bar}",
                icon.color(theme.key),
                format!("{:<8}", item.key).color(theme.key).bold(),
                item.value.color(theme.value),
                " ".repeat(pad_right.saturating_sub(1))
            ));
        }
    }

    if !no_color {
        // Blank separator line above the swatches
        let blank = " ".repeat(inner_width);
        lines.push(format!("{v_bar}{blank}{v_bar}"));

        for swatch_row in build_color_swatch_rows(inner_width) {
            lines.push(format!("{v_bar}{swatch_row}{v_bar}"));
        }
    }

    // Bottom border
    let bottom = format!("{bot_left}{}{bot_right}", h_bar.repeat(inner_width));
    if no_color {
        lines.push(bottom);
    } else {
        lines.push(format!("{}", bottom.color(theme.border)));
    }

    lines
}

/// Builds two rows of 8 ANSI color blocks (standard 0..7 and bright 8..15)
/// padded to match the Bento card's inner width.
fn build_color_swatch_rows(inner_width: usize) -> [String; 2] {
    let mut row1 = String::from("  "); // 2-space left margin inside card
    let mut row2 = String::from("  ");

    for code in 0..8 {
        row1.push_str(&format!("\x1b[4{code}m   \x1b[0m"));
        row2.push_str(&format!("\x1b[10{code}m   \x1b[0m"));
    }

    // Visible width = 2 (left margin) + 8 * 3 (swatches) = 26 columns
    let pad = " ".repeat(inner_width.saturating_sub(26));
    row1.push_str(&pad);
    row2.push_str(&pad);

    [row1, row2]
}

/// Builds the final rendered lines (Bento card + optional side-by-side logo).
/// Returning a `Vec<String>` lets both static mode and `--live` raw-terminal mode share the exact same layout.
pub fn build_output_lines(
    data: &[ModuleData],
    os_name: &str,
    logo_file: Option<&str>,
    theme_name: &str,
    custom_theme: Option<&CustomTheme>,
    no_color: bool,
    show_logo: bool,
    show_bars: bool,
    ascii: bool,
) -> Vec<String> {
    let theme = custom_theme
        .and_then(Theme::from_custom)
        .unwrap_or_else(|| Theme::from_name(theme_name));
    build_output_lines_with_theme(data, os_name, logo_file, theme, no_color, show_logo, show_bars, ascii)
}

fn build_output_lines_with_theme(
    data: &[ModuleData],
    os_name: &str,
    logo_file: Option<&str>,
    theme: Theme,
    no_color: bool,
    show_logo: bool,
    show_bars: bool,
    ascii: bool,
) -> Vec<String> {
    let card_lines = build_card_lines(data, &theme, no_color, show_bars, ascii);

    if !show_logo {
        return card_lines;
    }

    let (logo_lines, logo_width) = logo_file
        .and_then(|path| logo::render_logo_file(path, &theme, no_color))
        .unwrap_or_else(|| logo::render_logo(os_name, theme, no_color));
    
    let total_rows = logo_lines.len().max(card_lines.len());

    let logo_offset = (total_rows - logo_lines.len()) / 2;
    let card_offset = (total_rows - card_lines.len()) / 2;
    let empty_logo = " ".repeat(logo_width);
    let gap = "   ";

    let mut output = Vec::with_capacity(total_rows);
    for row in 0..total_rows {
        let left = if row >= logo_offset && row < logo_offset + logo_lines.len() {
            &logo_lines[row - logo_offset]
        } else {
            &empty_logo
        };

        let right = if row >= card_offset && row < card_offset + card_lines.len() {
            card_lines[row - card_offset].as_str()
        } else {
            ""
        };

        output.push(format!("{left}{gap}{right}"));
    }

    output
}

/// Prints the Bento card (and optional logo) to stdout in standard static mode.
pub fn render_card(
    data: &[ModuleData],
    os_name: &str,
    logo_file: Option<&str>,
    theme_name: &str,
    custom_theme: Option<&CustomTheme>,
    no_color: bool,
    show_logo: bool,
    show_bars: bool,
    ascii:bool,
) {
    let theme = custom_theme
        .and_then(Theme::from_custom)
        .unwrap_or_else(|| Theme::from_name(theme_name));

    for line in build_output_lines_with_theme(
        data, 
        os_name,
        logo_file,
        theme, 
        no_color, 
        show_logo, 
        show_bars,
        ascii,
    ) {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_valid_and_invalid() {
        let rgb = parse_hex("#ff79c6").map(|c| (c.0, c.1, c.2));
        assert_eq!(rgb, Some((255, 121, 198)));

        // Without leading '#' and with surrounding whitespace
        let rgb_no_hash = parse_hex("  8be9fd ").map(|c| (c.0, c.1, c.2));
        assert_eq!(rgb_no_hash, Some((139, 233, 253)));

        // Invalid inputs
        assert!(parse_hex("#fff").is_none());
        assert!(parse_hex("#zzzzzz").is_none());
        assert!(parse_hex("").is_none());
    }

    #[test]
    fn bar_percentage_extraction() {
        let mem = ModuleData {
            key: "Memory".into(),
            value: "2.39 GiB / 15.02 GiB (16%)".into(),
        };
        assert_eq!(bar_percentage(&mem), Some(16));

        let disk = ModuleData {
            key: "Disk".into(),
            value: "52.04 GiB / 454.37 GiB (11%) - ext4".into(),
        };
        assert_eq!(bar_percentage(&disk), Some(11));

        let cpu_load = ModuleData {
            key: "CPU Load".into(),
            value: "42.6%".into(),
        };
        assert_eq!(bar_percentage(&cpu_load), Some(43));

        // Non-bar modules should return None
        let host = ModuleData {
            key: "Host".into(),
            value: "billy@Ubuntu".into(),
        };
        assert_eq!(bar_percentage(&host), None);
    }

    #[test]
    fn render_bar_unicode_and_ascii() {
        let theme = Theme::from_name("default");
        assert_eq!(render_bar(50, &theme, true, false), "█████░░░░░");
        assert_eq!(render_bar(50, &theme, true, true), "#####-----");
        assert_eq!(render_bar(0, &theme, true, true), "----------");
        assert_eq!(render_bar(100, &theme, true, true), "##########");
    }

    #[test]
    fn ascii_icons_are_pure_ascii() {
        let cfg = crate::config::Config::default();
        for key in cfg.modules.iter().map(String::as_str).chain(["Unknown"]) {
            let icon = icon_for(key, "Ubuntu", true);
            assert!(icon.is_ascii(), "expected ASCII icon for {key}");
            assert_eq!(icon.len(), 1, "expected 1-char ASCII icon for {key}");
        }
    }
}
