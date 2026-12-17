use crate::modules::ModuleData;
use owo_colors::{OwoColorize, Rgb};

/// Holds the RGB color palette for a theme.
/// Using `Rgb(u8, u8, u8)` gives us full 24-bit TrueColor in modern terminals.
#[derive(Clone, Copy)]
pub struct Theme {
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
                grad_start: Rgb(203, 166, 247), // Mauve
                grad_end: Rgb(137, 180, 250),   // Blue
                border: Rgb(108, 112, 134),     // Overlay0
                key: Rgb(148, 226, 213),        // Teal
                value: Rgb(205, 214, 244),      // Text
            },
            "tokyonight" => Self {
                grad_start: Rgb(122, 162, 247), // Blue
                grad_end: Rgb(187, 154, 247),   // Purple
                border: Rgb(86, 95, 137),       // Comment
                key: Rgb(125, 207, 255),        // Cyan
                value: Rgb(192, 202, 245),      // Foreground
            },
            "gruvbox" => Self {
                grad_start: Rgb(254, 128, 25),  // Orange
                grad_end: Rgb(250, 189, 47),    // Yellow
                border: Rgb(146, 131, 116),     // Gray
                key: Rgb(184, 187, 38),         // Green
                value: Rgb(235, 219, 178),      // Foreground
            },
            // Default cyberpunk cyan-to-magenta palette
            _ => Self {
                grad_start: Rgb(0, 245, 212),   // Neon Mint
                grad_end: Rgb(155, 93, 229),    // Electric Purple
                border: Rgb(90, 98, 115),       // Muted Slate
                key: Rgb(0, 187, 249),          // Bright Cyan
                value: Rgb(238, 240, 242),      // Soft White
            },
        }
    }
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
fn icon_for(key: &str, value: &str) -> &'static str {
    match key {
        "Host" => "󰌢",   // Computer/Host icon
        "OS" => {
            let os = value.to_lowercase();
            if os.contains("ubuntu") {
                "" // Ubuntu
            } else if os.contains("arch") {
                "󰣇" // Arch Linux
            } else if os.contains("fedora") {
                "" // Fedora
            } else if os.contains("debian") {
                "" // Debian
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
        "Shell" => "",  // Terminal/Shell icon
        "CPU" => "",    // Chip icon
        "GPU" => "󰢮",    // Graphics card icon
        "Memory" => "", // RAM icon
        "Disk" => "󰋊",   // Hard drive icon
        _ => "•",
    }
}

/// Renders all collected `ModuleData` inside a dynamically sized Bento-style card.
pub fn render_card(data: &[ModuleData], theme_name: &str, no_color: bool) {
    let theme = Theme::from_name(theme_name);

    // Format a title showing the tool name and active theme
    let title = format!(" pulsefetch • {} ", theme_name);

    // Calculate the widest content line so the box fits all values without wrapping.
    // Layout per row: "  <icon>  <key padded to 8>  <value>  "
    // Icon (1) + spaces (2) + key (8) + separator (2) + value.len()
    let max_content_width = data
        .iter()
        .map(|item| 1 + 2 + 8 + 2 + item.value.chars().count())
        .max()
        .unwrap_or(30)
        .max(title.chars().count() + 4);

    // Inner width includes 2 spaces of left/right padding
    let inner_width = max_content_width + 4;

    // Build top border: ╭─ pulsefetch • default ──────────╮
    let title_len = title.chars().count();
    let right_dashes = inner_width.saturating_sub(title_len + 1);
    let top_left = "╭─";
    let top_right = format!("{}╮", "─".repeat(right_dashes));

    if no_color {
        println!("{top_left}{title}{top_right}");
    } else {
        println!(
            "{}{}{}",
            top_left.color(theme.border),
            gradient_text(&title, theme.grad_start, theme.grad_end, no_color),
            top_right.color(theme.border)
        );
    }

    // Helper closure to style the vertical border character `│`
    let v_bar = if no_color {
        "│".to_string()
    } else {
        format!("{}", "│".color(theme.border))
    };

    // Print each system info row inside the card
    for item in data {
        let icon = icon_for(&item.key, &item.value);
        let visible_len = 1 + 2 + 8 + 2 + item.value.chars().count();
        // Calculate trailing spaces needed to align the right border cleanly
        let pad_right = inner_width.saturating_sub(visible_len + 2);

        if no_color {
            println!(
                "{v_bar}  {icon}  {:<8}  {}{} {v_bar}",
                item.key,
                item.value,
                " ".repeat(pad_right.saturating_sub(1))
            );
        } else {
            println!(
                "{v_bar}  {}  {}  {}{} {v_bar}",
                icon.color(theme.key),
                format!("{:<8}", item.key).color(theme.key).bold(),
                item.value.color(theme.value),
                " ".repeat(pad_right.saturating_sub(1))
            );
        }
    }

    // Build bottom border: ╰────────────────────────────────╯
    let bottom = format!("╰{}╯", "─".repeat(inner_width));
    if no_color {
        println!("{bottom}");
    } else {
        println!("{}", bottom.color(theme.border));
    }
}
