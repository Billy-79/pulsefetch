use crate::render::Theme;
use owo_colors::{OwoColorize, Rgb};

/// Returns raw ASCII art lines matching the detected OS name.
/// Each logo is ~9-11 lines tall so it balances nicely next to our 9-row Bento card.
pub fn raw_logo_for(os_name: &str) -> &'static [&'static str] {
    let os = os_name.to_lowercase();

    if os.contains("ubuntu") {
        &[
            "            .-/+oossssoo+/-.            ",
            "        `:+ssssssssssssssssss+:`        ",
            "      -+ssssssssssssssssssyyssss+-      ",
            "    .ossssssssssssssssssdMMMNysssso.    ",
            "   /ssssssssssshdmmNNmmyNMMMMhssssss/   ",
            "  +ssssssssshmydMMMMMMMNddddyssssssss+  ",
            " /sssssssshNMMMyhhyyyyhmNMMMNhssssssss/ ",
            ".ssssssssdMMMNhsssssssssshNMMMdssssssss.",
            "+sssshhhyNMMNyssssssssssssyNMMMysssssss+",
            ".ssssssssdMMMNhsssssssssshNMMMdssssssss.",
            " /sssssssshNMMMyhhyyyyhdNMMMNhssssssss/ ",
        ]
    } else if os.contains("arch") {
        &[
            "                   -`                   ",
            "                  .o+`                  ",
            "                 `ooo/                  ",
            "                `+oooo:                 ",
            "               `+oooooo:                ",
            "               -+oooooo+:               ",
            "             `/:-:++oooo+:              ",
            "            `/++++/+++++++:             ",
            "           `/++++++++++++++:            ",
            "          `/+++ooooooooooooo/`          ",
            "         ./ooosssso++osssssso+`         ",
        ]
    } else if os.contains("fedora") {
        &[
            "             .',;::::;,'.             ",
            "         .';:cccccccccccc:;,.         ",
            "      .;cccccccccccccccccccccc;.      ",
            "    .:cccccccccccccccccccccccccc:.    ",
            "  .;ccccccccccccc;.:dddl:.;ccccccc;.  ",
            " .:ccccccccccccc;OWMKOOXMWd;ccccccc:. ",
            ".:ccccccccccccc;KMMc;cc;xMMc;ccccccc:.",
            ",cccccccccccccc;MMM.;cc;;WW:;cccccccc,",
            ":cccccccccccccc;MMM.;cccccccccccccccc:",
            ":ccccccc;oxOOOo;MMM0OOk.;cccccccccccc:",
            "cccccc;0MMKxdd:;MMMkddc.;cccccccccccc;",
        ]
    } else {
        // Default Pulsefetch stylized lightning/pulse emblem
        &[
            "       ██████████████       ",
            "     ██              ██     ",
            "   ██       ████       ██   ",
            "  ██      ██    ██      ██  ",
            " ██     ██        ██     ██ ",
            " ██   ██   ██████   ██   ██ ",
            " ██     ██        ██     ██ ",
            "  ██      ██    ██      ██  ",
            "   ██       ████       ██   ",
            "     ██              ██     ",
            "       ██████████████       ",
        ]
    }
}

/// Applies a smooth 2D diagonal TrueColor gradient across all lines of the ASCII logo.
///
/// Returns `(styled_lines, visual_width)` where `visual_width` is the raw character
/// width of the widest line (excluding invisible ANSI color codes) so the caller can
/// pad empty rows cleanly.
pub fn render_logo(os_name: &str, theme: Theme, no_color: bool) -> (Vec<String>, usize) {
    let raw_lines = raw_logo_for(os_name);

    // Measure the widest line in plain characters before adding ANSI escape sequences.
    let width = raw_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    let height = raw_lines.len().max(1);

    let mut styled = Vec::with_capacity(raw_lines.len());

    for (row_idx, line) in raw_lines.iter().enumerate() {
        // Pad every line to `width` so all rows align flush on the right.
        let padded = format!("{line:<width$}");

        if no_color {
            styled.push(padded);
            continue;
        }

        let mut colored_line = String::new();
        for (col_idx, ch) in padded.chars().enumerate() {
            if ch == ' ' {
                // Keep spaces uncolored to avoid unnecessary ANSI sequences.
                colored_line.push(' ');
                continue;
            }

            // Compute a diagonal blend factor `t` in [0.0, 1.0] combining row and column.
            let tx = if width > 1 {
                col_idx as f32 / (width - 1) as f32
            } else {
                0.0
            };
            let ty = if height > 1 {
                row_idx as f32 / (height - 1) as f32
            } else {
                0.0
            };
            let t = (tx * 0.65 + ty * 0.35).clamp(0.0, 1.0);

            // Linearly interpolate RGB channels from `grad_start` to `grad_end`.
            let r = (theme.grad_start.0 as f32
                + (theme.grad_end.0 as f32 - theme.grad_start.0 as f32) * t)
                .round() as u8;
            let g = (theme.grad_start.1 as f32
                + (theme.grad_end.1 as f32 - theme.grad_start.1 as f32) * t)
                .round() as u8;
            let b = (theme.grad_start.2 as f32
                + (theme.grad_end.2 as f32 - theme.grad_start.2 as f32) * t)
                .round() as u8;

            colored_line.push_str(&format!("{}", ch.color(Rgb(r, g, b)).bold()));
        }

        styled.push(colored_line);
    }

    (styled, width)
}
