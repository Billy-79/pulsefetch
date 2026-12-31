use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;

/// Optional user-defined 24-bit TrueColor palette from `[custom_theme]` in `config.toml`.
#[derive(Debug, Clone, Deserialize)]
pub struct CustomTheme {
    pub name: Option<String>,
    pub grad_start: String,
    pub grad_end: String,
    pub border: String,
    pub key: String,
    pub value: String,
}

/// Represents the user's configuration loaded from `~/.config/pulsefetch/config.toml`.
///
/// - `Deserialize` allows `toml::from_str` to populate this struct automatically.
/// - `#[serde(default)]` means any omitted field in the TOML file falls back to `Default::default()`.
#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Default color theme (e.g., "default", "catppuccin", "tokyonight", "gruvbox").
    pub theme: String,
    /// Whether to disable ANSI colors by default.
    pub no_color: bool,
    /// Ordered list of modules to display (lets users hide or reorder rows).
    pub modules: Vec<String>,
    /// Optional custom hex color palette.
    pub custom_theme: Option<CustomTheme>,
    /// Whether to display inline usage progress bars for Memory, Swap, and Disk.
    pub show_bars: bool,
    /// Whether to use pure ASCII icons, borders, and bars instead of Nerd Fonts/Unicode.
    pub ascii_icons: bool,
    /// Optional path to a custom ASCII logo text file (supports `~/`).
    pub logo_path: Option<String>,
    /// Optional list of mount points to display (e.g., `["/", "/mnt/data"]`).
    /// When empty (default), auto-detects `/` plus additional physical partitions.
    pub disks: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "default".to_string(),
            custom_theme: None,
            no_color: false,
            show_bars: true,
            ascii_icons: false,
            logo_path: None,
            disks: Vec::new(),
            modules: vec![
                "Host".into(),
                "OS".into(),
                "Kernel".into(),
                "Uptime".into(),
                "Packages".into(),
                "Shell".into(),
                "Display".into(),
                "DE".into(),
                "WM".into(),
                "Terminal".into(),
                "CPU".into(),
                "CPU Load".into(),
                "GPU".into(),
                "Temps".into(),
                "Memory".into(),
                "Swap".into(),
                "Disk".into(),
                "Local IP".into(),
                "Wi-Fi".into(),
                "Network".into(),
                "Battery".into(),
                "Media".into(),
                "Locale".into(),
            ],
        }
    }
}

impl Config {
    /// Resolves the config file path (`$XDG_CONFIG_HOME/pulsefetch/config.toml`
    /// or `$HOME/.config/pulsefetch/config.toml`).
    pub fn path() -> Option<PathBuf> {
        if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
            return Some(PathBuf::from(xdg).join("pulsefetch/config.toml"));
        }
        env::var("HOME")
            .ok()
            .map(|home| PathBuf::from(home).join(".config/pulsefetch/config.toml"))
    }

    /// Loads the TOML config file if it exists; otherwise returns `Config::default()`.
    /// If the file has a syntax error, prints a clear warning to `stderr` and falls back to defaults.
    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };

        let Ok(contents) = fs::read_to_string(&path) else {
            // File doesn't exist yet—silently use defaults.
            return Self::default();
        };

        match toml::from_str::<Config>(&contents) {
            Ok(cfg) => cfg,
            Err(err) => {
                eprintln!(
                    "pulsefetch: warning: failed to parse {}: {err}",
                    path.display()
                );
                Self::default()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_values() {
        let cfg = Config::default();
        assert_eq!(cfg.theme, "default");
        assert!(!cfg.no_color);
        assert!(cfg.show_bars);
        assert!(!cfg.ascii_icons);
        assert!(cfg.logo_path.is_none());
        assert!(cfg.custom_theme.is_none());
        assert!(cfg.modules.iter().any(|m| m == "CPU Load"));
        assert!(cfg.modules.iter().any(|m| m == "Temps"));
        assert!(cfg.modules.iter().any(|m| m == "Media"));
        assert!(cfg.modules.iter().any(|m| m == "Wi-Fi"));
        assert!(cfg.modules.iter().any(|m| m == "Network"));
        assert!(cfg.disks.is_empty());
    }

    #[test]
    fn partial_toml_uses_defaults() {
        let toml_str = r#"
            theme = "gruvbox"
            ascii_icons = true
            logo_path = "~/art/logo.txt"
        "#;

        let cfg: Config = toml::from_str(toml_str).expect("valid TOML should parse");
        assert_eq!(cfg.theme, "gruvbox");
        assert!(cfg.ascii_icons);
        assert_eq!(cfg.logo_path.as_deref(), Some("~/art/logo.txt"));
        // Omitted fields fall back to Default
        assert!(cfg.show_bars);
        assert!(!cfg.no_color);
        assert_eq!(cfg.modules.len(), Config::default().modules.len());
    }

    #[test]
    fn custom_theme_deserialization() {
        let toml_str = r##"
            [custom_theme]
            name = "dracula"
            grad_start = "#ff79c6"
            grad_end = "#8be9fd"
            border = "#6272a4"
            key = "#50fa7b"
            value = "#f8f8f2"
        "##;

        let cfg: Config = toml::from_str(toml_str).expect("valid custom_theme should parse");
        let custom = cfg.custom_theme.expect("custom_theme should be Some");
        assert_eq!(custom.name.as_deref(), Some("dracula"));
        assert_eq!(custom.grad_start, "#ff79c6");
    }
}
