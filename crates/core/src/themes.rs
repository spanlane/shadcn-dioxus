//! Canonical OKLCH themes, visual style metadata, `#![no_std]` OKLCH-to-sRGB
//! conversion, and 32-slot [`SemanticPalette`] resolution.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::preset::{PresetConfig, v1_chart_color_for_base};

/// Names of the 7 canonical base colors.
pub const BASE_COLOR_NAMES: &[&str] = &[
    "neutral", "stone", "zinc", "mauve", "olive", "mist", "taupe",
];

/// Default sRGB RGBA8 fallback for `destructive-foreground` (`oklch(0.985 0 0)`),
/// used whenever a [`ThemeDef`] omits the `destructive-foreground` key (`GAP-06`, `FM-B5`).
pub const DEFAULT_DESTRUCTIVE_FOREGROUND_RGBA8: [u8; 4] = [250, 250, 250, 255];

/// Static metadata for one of the 8 canonical shadcn visual styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct StyleMetadata {
    pub name: &'static str,
    pub label: &'static str,
    pub description: &'static str,
}

/// All 8 canonical styles with human-readable labels and descriptions.
pub const STYLE_METADATA: &[StyleMetadata] = &[
    StyleMetadata {
        name: "nova",
        label: "Nova",
        description: "Reduced padding and margins",
    },
    StyleMetadata {
        name: "vega",
        label: "Vega",
        description: "Clean, neutral, and familiar",
    },
    StyleMetadata {
        name: "maia",
        label: "Maia",
        description: "Rounded, with generous spacing.",
    },
    StyleMetadata {
        name: "lyra",
        label: "Lyra",
        description: "Boxy and sharp. For mono fonts.",
    },
    StyleMetadata {
        name: "mira",
        label: "Mira",
        description: "Made for compact interfaces.",
    },
    StyleMetadata {
        name: "luma",
        label: "Luma",
        description: "Fluid, luminous, and soft.",
    },
    StyleMetadata {
        name: "sera",
        label: "Sera",
        description: "Editorial and typographic.",
    },
    StyleMetadata {
        name: "rhea",
        label: "Rhea",
        description: "Like Luma but compact.",
    },
];

/// Canonical 32 semantic color token slots in deterministic order matching
/// [`ThemeDef`]'s 31 color keys plus [`SemanticToken::DestructiveForeground`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[repr(u8)]
pub enum SemanticToken {
    Background = 0,
    Foreground = 1,
    Card = 2,
    CardForeground = 3,
    Popover = 4,
    PopoverForeground = 5,
    Primary = 6,
    PrimaryForeground = 7,
    Secondary = 8,
    SecondaryForeground = 9,
    Muted = 10,
    MutedForeground = 11,
    Accent = 12,
    AccentForeground = 13,
    Destructive = 14,
    DestructiveForeground = 15,
    Border = 16,
    Input = 17,
    Ring = 18,
    Chart1 = 19,
    Chart2 = 20,
    Chart3 = 21,
    Chart4 = 22,
    Chart5 = 23,
    Sidebar = 24,
    SidebarForeground = 25,
    SidebarPrimary = 26,
    SidebarPrimaryForeground = 27,
    SidebarAccent = 28,
    SidebarAccentForeground = 29,
    SidebarBorder = 30,
    SidebarRing = 31,
}

impl SemanticToken {
    /// Total number of semantic color slots.
    pub const COUNT: usize = 32;

    /// All 32 semantic tokens in canonical index order.
    pub const ALL: [Self; Self::COUNT] = [
        Self::Background,
        Self::Foreground,
        Self::Card,
        Self::CardForeground,
        Self::Popover,
        Self::PopoverForeground,
        Self::Primary,
        Self::PrimaryForeground,
        Self::Secondary,
        Self::SecondaryForeground,
        Self::Muted,
        Self::MutedForeground,
        Self::Accent,
        Self::AccentForeground,
        Self::Destructive,
        Self::DestructiveForeground,
        Self::Border,
        Self::Input,
        Self::Ring,
        Self::Chart1,
        Self::Chart2,
        Self::Chart3,
        Self::Chart4,
        Self::Chart5,
        Self::Sidebar,
        Self::SidebarForeground,
        Self::SidebarPrimary,
        Self::SidebarPrimaryForeground,
        Self::SidebarAccent,
        Self::SidebarAccentForeground,
        Self::SidebarBorder,
        Self::SidebarRing,
    ];

    /// Zero-based index into [`SemanticPalette::colors`].
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Canonical CSS variable name without leading `--` (e.g. `"primary-foreground"`).
    #[must_use]
    pub const fn as_css_var_name(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Foreground => "foreground",
            Self::Card => "card",
            Self::CardForeground => "card-foreground",
            Self::Popover => "popover",
            Self::PopoverForeground => "popover-foreground",
            Self::Primary => "primary",
            Self::PrimaryForeground => "primary-foreground",
            Self::Secondary => "secondary",
            Self::SecondaryForeground => "secondary-foreground",
            Self::Muted => "muted",
            Self::MutedForeground => "muted-foreground",
            Self::Accent => "accent",
            Self::AccentForeground => "accent-foreground",
            Self::Destructive => "destructive",
            Self::DestructiveForeground => "destructive-foreground",
            Self::Border => "border",
            Self::Input => "input",
            Self::Ring => "ring",
            Self::Chart1 => "chart-1",
            Self::Chart2 => "chart-2",
            Self::Chart3 => "chart-3",
            Self::Chart4 => "chart-4",
            Self::Chart5 => "chart-5",
            Self::Sidebar => "sidebar",
            Self::SidebarForeground => "sidebar-foreground",
            Self::SidebarPrimary => "sidebar-primary",
            Self::SidebarPrimaryForeground => "sidebar-primary-foreground",
            Self::SidebarAccent => "sidebar-accent",
            Self::SidebarAccentForeground => "sidebar-accent-foreground",
            Self::SidebarBorder => "sidebar-border",
            Self::SidebarRing => "sidebar-ring",
        }
    }

    /// Parses a CSS variable key (with or without leading `--`) into a [`SemanticToken`].
    #[must_use]
    pub fn from_css_var_name(name: &str) -> Option<Self> {
        let key = name.strip_prefix("--").unwrap_or(name);
        match key {
            "background" => Some(Self::Background),
            "foreground" => Some(Self::Foreground),
            "card" => Some(Self::Card),
            "card-foreground" => Some(Self::CardForeground),
            "popover" => Some(Self::Popover),
            "popover-foreground" => Some(Self::PopoverForeground),
            "primary" => Some(Self::Primary),
            "primary-foreground" => Some(Self::PrimaryForeground),
            "secondary" => Some(Self::Secondary),
            "secondary-foreground" => Some(Self::SecondaryForeground),
            "muted" => Some(Self::Muted),
            "muted-foreground" => Some(Self::MutedForeground),
            "accent" => Some(Self::Accent),
            "accent-foreground" => Some(Self::AccentForeground),
            "destructive" => Some(Self::Destructive),
            "destructive-foreground" => Some(Self::DestructiveForeground),
            "border" => Some(Self::Border),
            "input" => Some(Self::Input),
            "ring" => Some(Self::Ring),
            "chart-1" => Some(Self::Chart1),
            "chart-2" => Some(Self::Chart2),
            "chart-3" => Some(Self::Chart3),
            "chart-4" => Some(Self::Chart4),
            "chart-5" => Some(Self::Chart5),
            "sidebar" => Some(Self::Sidebar),
            "sidebar-foreground" => Some(Self::SidebarForeground),
            "sidebar-primary" => Some(Self::SidebarPrimary),
            "sidebar-primary-foreground" => Some(Self::SidebarPrimaryForeground),
            "sidebar-accent" => Some(Self::SidebarAccent),
            "sidebar-accent-foreground" => Some(Self::SidebarAccentForeground),
            "sidebar-border" => Some(Self::SidebarBorder),
            "sidebar-ring" => Some(Self::SidebarRing),
            _ => None,
        }
    }
}

/// Resolved 32-slot sRGB RGBA8 palette for a theme in light or dark mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SemanticPalette {
    pub colors: [[u8; 4]; SemanticToken::COUNT],
    pub is_dark: bool,
}

impl SemanticPalette {
    /// Returns the sRGB RGBA8 color for `token`.
    #[must_use]
    pub const fn get(&self, token: SemanticToken) -> [u8; 4] {
        self.colors[token.index()]
    }

    /// Sets the sRGB RGBA8 color for `token`.
    pub fn set(&mut self, token: SemanticToken, rgba: [u8; 4]) {
        self.colors[token.index()] = rgba;
    }

    fn apply_entries(&mut self, entries: &[(&str, &str)]) {
        for &(k, v) in entries {
            if let Some(token) = SemanticToken::from_css_var_name(k)
                && let Some(rgba) = oklch_to_srgb_rgba8(v)
            {
                self.colors[token.index()] = rgba;
            }
        }
    }
}

/// Static definition of a theme or base color with authentic OKLCH light/dark CSS variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ThemeDef {
    pub name: &'static str,
    pub title: &'static str,
    pub light: &'static [(&'static str, &'static str)],
    pub dark: &'static [(&'static str, &'static str)],
}

impl ThemeDef {
    /// Converts a static slice of key-value pairs into an owned [`BTreeMap`].
    #[must_use]
    pub fn entries_to_map(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
        entries
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    /// Resolves this theme into a 32-slot [`SemanticPalette`] in light (`dark = false`)
    /// or dark (`dark = true`) mode.
    ///
    /// Accent themes (which only define override tokens such as `primary` and `chart-1..5`)
    /// inherit base surface tokens from `"neutral"`. Whenever `destructive-foreground` is
    /// omitted, it defaults to [`DEFAULT_DESTRUCTIVE_FOREGROUND_RGBA8`] (`[250, 250, 250, 255]`).
    #[must_use]
    pub fn resolve_palette(&self, dark: bool) -> SemanticPalette {
        let base = find_theme("neutral").expect("canonical 'neutral' base color must exist");
        self.resolve_palette_with_base(base, dark)
    }

    /// Resolves this theme overlaid on top of `base` into a 32-slot [`SemanticPalette`].
    #[must_use]
    pub fn resolve_palette_with_base(&self, base: &ThemeDef, dark: bool) -> SemanticPalette {
        let mut palette = SemanticPalette {
            colors: [[0, 0, 0, 255]; SemanticToken::COUNT],
            is_dark: dark,
        };
        palette.colors[SemanticToken::DestructiveForeground.index()] =
            DEFAULT_DESTRUCTIVE_FOREGROUND_RGBA8;

        let base_entries = if dark { base.dark } else { base.light };
        palette.apply_entries(base_entries);

        let self_entries = if dark { self.dark } else { self.light };
        palette.apply_entries(self_entries);

        palette
    }
}

/// Fully resolved CSS custom property maps for a [`PresetConfig`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ResolvedThemeVars {
    pub light: BTreeMap<String, String>,
    pub dark: BTreeMap<String, String>,
    pub theme: BTreeMap<String, String>,
}

/// Converts a CSS Color 4 `oklch(...)` string into clamped, rounded sRGB RGBA8.
///
/// Supports both bare `oklch(L C H)` and optional alpha `/ <pct|float>` syntax
/// (e.g., `oklch(1 0 0 / 10%)`, `oklch(0.7 0.15 220 / 0.5)`), percentage `L`/`C`,
/// `none` components, and `deg`/`rad`/`grad`/`turn` hue units.
///
/// Uses pure `#![no_std]` IEEE-754 `f64` Björn Ottosson OKLab -> linear sRGB ->
/// IEC 61966-2-1 sRGB gamma math with zero `std` dependencies.
#[must_use]
pub fn oklch_to_srgb_rgba8(css: &str) -> Option<[u8; 4]> {
    let trimmed = css.trim();
    let inner = trimmed
        .strip_prefix("oklch(")
        .and_then(|s| s.strip_suffix(')'))?
        .trim();

    let (channels_part, alpha_part) = match inner.split_once('/') {
        Some((lhs, rhs)) => {
            if rhs.contains('/') {
                return None;
            }
            (lhs.trim(), Some(rhs.trim()))
        }
        None => (inner, None),
    };

    let mut parts = channels_part.split_whitespace();
    let l_str = parts.next()?;
    let c_str = parts.next()?;
    let h_str = parts.next()?;
    if parts.next().is_some() {
        return None;
    }

    let l = parse_lightness(l_str)?;
    let c = parse_chroma(c_str)?;
    let h_deg = parse_hue_degrees(h_str)?;
    let alpha = match alpha_part {
        Some(a_str) => parse_alpha(a_str)?,
        None => 1.0,
    };

    if !l.is_finite() || !c.is_finite() || !h_deg.is_finite() || !alpha.is_finite() {
        return None;
    }

    let (sin_h, cos_h) = sin_cos_deg_f64(h_deg);
    let a = c * cos_h;
    let b = c * sin_h;

    // Björn Ottosson OKLab -> LMS cube roots
    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.2914855480 * b;

    let l3 = l_ * l_ * l_;
    let m3 = m_ * m_ * m_;
    let s3 = s_ * s_ * s_;

    // LMS -> linear sRGB
    let r_lin = 4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3;
    let g_lin = -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3;
    let b_lin = -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3;

    let r = unit_to_u8(linear_to_srgb(r_lin));
    let g = unit_to_u8(linear_to_srgb(g_lin));
    let b = unit_to_u8(linear_to_srgb(b_lin));
    let a_u8 = unit_to_u8(clamp01(alpha));

    Some([r, g, b, a_u8])
}

fn parse_lightness(s: &str) -> Option<f64> {
    if s == "none" {
        return Some(0.0);
    }
    if let Some(pct) = s.strip_suffix('%') {
        let v: f64 = pct.parse().ok()?;
        return Some(clamp01(v / 100.0));
    }
    let v: f64 = s.parse().ok()?;
    Some(clamp01(v))
}

fn parse_chroma(s: &str) -> Option<f64> {
    if s == "none" {
        return Some(0.0);
    }
    let v = if let Some(pct) = s.strip_suffix('%') {
        let p: f64 = pct.parse().ok()?;
        (p / 100.0) * 0.4
    } else {
        s.parse().ok()?
    };
    Some(if v < 0.0 { 0.0 } else { v })
}

fn parse_hue_degrees(s: &str) -> Option<f64> {
    if s == "none" {
        return Some(0.0);
    }
    if let Some(v) = s.strip_suffix("deg") {
        return v.parse().ok();
    }
    if let Some(v) = s.strip_suffix("grad") {
        let g: f64 = v.parse().ok()?;
        return Some(g * 0.9);
    }
    if let Some(v) = s.strip_suffix("rad") {
        let r: f64 = v.parse().ok()?;
        return Some(r * (180.0 / core::f64::consts::PI));
    }
    if let Some(v) = s.strip_suffix("turn") {
        let t: f64 = v.parse().ok()?;
        return Some(t * 360.0);
    }
    s.parse().ok()
}

fn parse_alpha(s: &str) -> Option<f64> {
    if s.is_empty() {
        return None;
    }
    if s == "none" {
        return Some(0.0);
    }
    if let Some(pct) = s.strip_suffix('%') {
        let p: f64 = pct.parse().ok()?;
        return Some(clamp01(p / 100.0));
    }
    let v: f64 = s.parse().ok()?;
    Some(clamp01(v))
}

#[inline]
fn clamp01(x: f64) -> f64 {
    if x <= 0.0 {
        0.0
    } else if x >= 1.0 {
        1.0
    } else {
        x
    }
}

#[inline]
fn unit_to_u8(x: f64) -> u8 {
    let clamped = clamp01(x);
    (clamped * 255.0 + 0.5) as u8
}

/// Pure `#![no_std]` `(sin(deg), cos(deg))` accurate to full IEEE-754 `f64` precision.
fn sin_cos_deg_f64(angle_deg: f64) -> (f64, f64) {
    let mut deg = angle_deg % 360.0;
    if deg < 0.0 {
        deg += 360.0;
    }
    let x = deg * (core::f64::consts::PI / 180.0);
    let q = ((x + core::f64::consts::FRAC_PI_4) / core::f64::consts::FRAC_PI_2) as u32;
    let r = x - (q as f64) * core::f64::consts::FRAC_PI_2;
    let r2 = r * r;

    // Horner-form Taylor series on |r| <= PI/4 (truncation error < 5e-17)
    let s = r
        * (1.0
            - r2 / 6.0
                * (1.0
                    - r2 / 20.0
                        * (1.0
                            - r2 / 42.0
                                * (1.0
                                    - r2 / 72.0
                                        * (1.0
                                            - r2 / 110.0
                                                * (1.0 - r2 / 156.0 * (1.0 - r2 / 210.0)))))));
    let c = 1.0
        - r2 / 2.0
            * (1.0
                - r2 / 12.0
                    * (1.0
                        - r2 / 30.0
                            * (1.0
                                - r2 / 56.0
                                    * (1.0
                                        - r2 / 90.0
                                            * (1.0
                                                - r2 / 132.0
                                                    * (1.0 - r2 / 182.0 * (1.0 - r2 / 240.0)))))));

    match q & 3 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// Pure `#![no_std]` Newton-Raphson `sqrt(x)` for `x > 0.0`.
fn sqrt_f64(x: f64) -> f64 {
    let mut y = f64::from_bits((x.to_bits() >> 1) + (0x3ff0_0000_0000_0000_u64 >> 1));
    for _ in 0..6 {
        y = 0.5 * (y + x / y);
    }
    y
}

/// Pure `#![no_std]` Newton-Raphson `cbrt(x)` for `x > 0.0`.
fn cbrt_f64(x: f64) -> f64 {
    let mut y = 1.0;
    for _ in 0..10 {
        y = (2.0 * y + x / (y * y)) / 3.0;
    }
    y
}

/// Pure `#![no_std]` IEC 61966-2-1 linear sRGB -> gamma-encoded sRGB transfer function.
///
/// Uses the exact identity `x^(1 / 2.4) = x^(5/12) = x^(1/4) * (x^(1/12))^2`.
fn linear_to_srgb(x: f64) -> f64 {
    let x = clamp01(x);
    if x <= 0.0031308 {
        12.92 * x
    } else {
        let s = sqrt_f64(x);
        let q = sqrt_f64(s);
        let r = cbrt_f64(q);
        1.055 * (q * r * r) - 0.055
    }
}

/// Returns the 7 canonical base color names.
pub fn base_color_names() -> &'static [&'static str] {
    BASE_COLOR_NAMES
}

/// Returns all 24 canonical theme definitions (7 base colors + 17 accent themes).
pub fn all_themes() -> &'static [ThemeDef] {
    THEMES
}

/// Looks up a theme or base color definition by name.
pub fn find_theme(name: &str) -> Option<&'static ThemeDef> {
    THEMES.iter().find(|t| t.name == name)
}

/// Maps a preset radius token to its CSS length value.
///
/// Returns `None` for `"default"` (preserving the base theme's `"0.625rem"`) or unknown tokens.
pub fn radius_css_value(radius: &str) -> Option<&'static str> {
    match radius {
        "none" => Some("0"),
        "small" => Some("0.45rem"),
        "medium" => Some("0.625rem"),
        "large" => Some("0.875rem"),
        _ => None,
    }
}

/// Returns the CSS `font-family` stack for a preset font key.
pub fn font_css_family(font: &str) -> &'static str {
    match font {
        "inter" => "'Inter', ui-sans-serif, system-ui, sans-serif",
        "noto-sans" => "'Noto Sans', ui-sans-serif, system-ui, sans-serif",
        "nunito-sans" => "'Nunito Sans', ui-sans-serif, system-ui, sans-serif",
        "figtree" => "'Figtree', ui-sans-serif, system-ui, sans-serif",
        "roboto" => "'Roboto', ui-sans-serif, system-ui, sans-serif",
        "raleway" => "'Raleway', ui-sans-serif, system-ui, sans-serif",
        "dm-sans" => "'DM Sans', ui-sans-serif, system-ui, sans-serif",
        "public-sans" => "'Public Sans', ui-sans-serif, system-ui, sans-serif",
        "outfit" => "'Outfit', ui-sans-serif, system-ui, sans-serif",
        "jetbrains-mono" => "'JetBrains Mono', ui-monospace, SFMono-Regular, monospace",
        "geist" => "'Geist', ui-sans-serif, system-ui, sans-serif",
        "geist-mono" => "'Geist Mono', ui-monospace, SFMono-Regular, monospace",
        "lora" => "'Lora', ui-serif, Georgia, serif",
        "merriweather" => "'Merriweather', ui-serif, Georgia, serif",
        "playfair-display" => "'Playfair Display', ui-serif, Georgia, serif",
        "noto-serif" => "'Noto Serif', ui-serif, Georgia, serif",
        "roboto-slab" => "'Roboto Slab', ui-serif, Georgia, serif",
        "oxanium" => "'Oxanium', ui-sans-serif, system-ui, sans-serif",
        "manrope" => "'Manrope', ui-sans-serif, system-ui, sans-serif",
        "space-grotesk" => "'Space Grotesk', ui-sans-serif, system-ui, sans-serif",
        "montserrat" => "'Montserrat', ui-sans-serif, system-ui, sans-serif",
        "ibm-plex-sans" => "'IBM Plex Sans', ui-sans-serif, system-ui, sans-serif",
        "source-sans-3" => "'Source Sans 3', ui-sans-serif, system-ui, sans-serif",
        "instrument-sans" => "'Instrument Sans', ui-sans-serif, system-ui, sans-serif",
        "eb-garamond" => "'EB Garamond', ui-serif, Georgia, serif",
        "instrument-serif" => "'Instrument Serif', ui-serif, Georgia, serif",
        _ => "'Inter', ui-sans-serif, system-ui, sans-serif",
    }
}

fn google_font_family_spec(font: &str) -> Option<&'static str> {
    match font {
        "inter" => Some("Inter:wght@100..900"),
        "noto-sans" => Some("Noto+Sans:wght@100..900"),
        "nunito-sans" => Some("Nunito+Sans:wght@200..1000"),
        "figtree" => Some("Figtree:wght@300..900"),
        "roboto" => Some("Roboto:wght@100..900"),
        "raleway" => Some("Raleway:wght@100..900"),
        "dm-sans" => Some("DM+Sans:wght@100..1000"),
        "public-sans" => Some("Public+Sans:wght@100..900"),
        "outfit" => Some("Outfit:wght@100..900"),
        "jetbrains-mono" => Some("JetBrains+Mono:wght@100..800"),
        "geist" => Some("Geist:wght@100..900"),
        "geist-mono" => Some("Geist+Mono:wght@100..900"),
        "lora" => Some("Lora:wght@400..700"),
        "merriweather" => Some("Merriweather:wght@300..900"),
        "playfair-display" => Some("Playfair+Display:wght@400..900"),
        "noto-serif" => Some("Noto+Serif:wght@100..900"),
        "roboto-slab" => Some("Roboto+Slab:wght@100..900"),
        "oxanium" => Some("Oxanium:wght@200..800"),
        "manrope" => Some("Manrope:wght@200..800"),
        "space-grotesk" => Some("Space+Grotesk:wght@300..700"),
        "montserrat" => Some("Montserrat:wght@100..900"),
        "ibm-plex-sans" => Some("IBM+Plex+Sans:wght@100..700"),
        "source-sans-3" => Some("Source+Sans+3:wght@200..900"),
        "instrument-sans" => Some("Instrument+Sans:wght@400..700"),
        "eb-garamond" => Some("EB+Garamond:wght@400..800"),
        "instrument-serif" => Some("Instrument+Serif:wght@400"),
        _ => None,
    }
}

/// Builds a Google Fonts CSS2 stylesheet URL for the active body and heading fonts.
///
/// Deduplicates identical body/heading fonts and skips `"inherit"` for `font_heading`.
/// Returns `None` if neither font key matches a known Google Font.
pub fn google_fonts_url(font: &str, font_heading: &str) -> Option<String> {
    let mut families: Vec<&'static str> = Vec::with_capacity(2);
    if let Some(spec) = google_font_family_spec(font) {
        families.push(spec);
    }
    if font_heading != "inherit"
        && font_heading != font
        && let Some(spec) = google_font_family_spec(font_heading)
        && !families.contains(&spec)
    {
        families.push(spec);
    }
    if families.is_empty() {
        return None;
    }
    let query = families
        .into_iter()
        .map(|spec| format!("family={spec}"))
        .collect::<Vec<_>>()
        .join("&");
    Some(format!(
        "https://fonts.googleapis.com/css2?{query}&display=swap"
    ))
}

fn canonicalize_theme_name(name: &str) -> &str {
    match name {
        "gray" => "neutral",
        other => other,
    }
}

/// Resolves complete light, dark, and theme CSS variable maps for a [`PresetConfig`].
pub fn resolve_theme_vars(config: &PresetConfig) -> ResolvedThemeVars {
    let canonical_base = canonicalize_theme_name(&config.base_color);
    let base_def = find_theme(canonical_base)
        .filter(|t| BASE_COLOR_NAMES.contains(&t.name))
        .or_else(|| find_theme("neutral"))
        .expect("canonical 'neutral' base color must exist");

    let mut light = ThemeDef::entries_to_map(base_def.light);
    let mut dark = ThemeDef::entries_to_map(base_def.dark);

    let canonical_theme = canonicalize_theme_name(&config.theme);
    if let Some(theme_def) = find_theme(canonical_theme) {
        for &(k, v) in theme_def.light {
            light.insert(k.to_string(), v.to_string());
        }
        for &(k, v) in theme_def.dark {
            dark.insert(k.to_string(), v.to_string());
        }
    }

    let chart_color_name = config
        .chart_color
        .as_deref()
        .or_else(|| v1_chart_color_for_base(&config.base_color))
        .or_else(|| v1_chart_color_for_base(canonical_base))
        .unwrap_or(&config.theme);
    let canonical_chart = canonicalize_theme_name(chart_color_name);
    if let Some(chart_def) = find_theme(canonical_chart) {
        for key in ["chart-1", "chart-2", "chart-3", "chart-4", "chart-5"] {
            if let Some(&(_, v)) = chart_def.light.iter().find(|&&(k, _)| k == key) {
                light.insert(key.to_string(), v.to_string());
            }
            if let Some(&(_, v)) = chart_def.dark.iter().find(|&&(k, _)| k == key) {
                dark.insert(key.to_string(), v.to_string());
            }
        }
    }

    if config.menu_accent == "bold" {
        if let Some(primary) = light.get("primary").cloned() {
            light.insert("accent".to_string(), primary);
        }
        if let Some(primary_fg) = light.get("primary-foreground").cloned() {
            light.insert("accent-foreground".to_string(), primary_fg);
        }
        if let Some(primary) = dark.get("primary").cloned() {
            dark.insert("accent".to_string(), primary);
        }
        if let Some(primary_fg) = dark.get("primary-foreground").cloned() {
            dark.insert("accent-foreground".to_string(), primary_fg);
        }
    }

    if let Some(radius_val) = radius_css_value(&config.radius) {
        light.insert("radius".to_string(), radius_val.to_string());
    }

    let mut theme = BTreeMap::new();
    theme.insert(
        "--font-sans".to_string(),
        font_css_family(&config.font).to_string(),
    );
    let heading_family = if config.font_heading.is_empty() || config.font_heading == "inherit" {
        "var(--font-sans)".to_string()
    } else {
        font_css_family(&config.font_heading).to_string()
    };
    theme.insert("--font-heading".to_string(), heading_family);

    ResolvedThemeVars { light, dark, theme }
}

/// Resolves a [`PresetConfig`] into a 32-slot [`SemanticPalette`] for light or dark mode.
#[must_use]
pub fn resolve_preset_palette(config: &PresetConfig, dark: bool) -> SemanticPalette {
    let vars = resolve_theme_vars(config);
    let map = if dark { &vars.dark } else { &vars.light };
    let mut palette = SemanticPalette {
        colors: [[0, 0, 0, 255]; SemanticToken::COUNT],
        is_dark: dark,
    };
    palette.colors[SemanticToken::DestructiveForeground.index()] =
        DEFAULT_DESTRUCTIVE_FOREGROUND_RGBA8;
    for (k, v) in map {
        if let Some(token) = SemanticToken::from_css_var_name(k)
            && let Some(rgba) = oklch_to_srgb_rgba8(v)
        {
            palette.colors[token.index()] = rgba;
        }
    }
    palette
}

/// Alias for [`THEMES`] re-exported at the crate root without colliding with `preset::THEMES`.
pub const THEME_DEFS: &[ThemeDef] = THEMES;

/// Authentic OKLCH light/dark CSS variable maps extracted from
/// `reference/shadcn-ui/apps/v4/registry/themes.ts`.
pub const THEMES: &[ThemeDef] = &[
    ThemeDef {
        name: "neutral",
        title: "Neutral",
        light: &[
            ("background", "oklch(1 0 0)"),
            ("foreground", "oklch(0.145 0 0)"),
            ("card", "oklch(1 0 0)"),
            ("card-foreground", "oklch(0.145 0 0)"),
            ("popover", "oklch(1 0 0)"),
            ("popover-foreground", "oklch(0.145 0 0)"),
            ("primary", "oklch(0.205 0 0)"),
            ("primary-foreground", "oklch(0.985 0 0)"),
            ("secondary", "oklch(0.97 0 0)"),
            ("secondary-foreground", "oklch(0.205 0 0)"),
            ("muted", "oklch(0.97 0 0)"),
            ("muted-foreground", "oklch(0.556 0 0)"),
            ("accent", "oklch(0.97 0 0)"),
            ("accent-foreground", "oklch(0.205 0 0)"),
            ("destructive", "oklch(0.577 0.245 27.325)"),
            ("border", "oklch(0.922 0 0)"),
            ("input", "oklch(0.922 0 0)"),
            ("ring", "oklch(0.708 0 0)"),
            ("chart-1", "oklch(0.87 0 0)"),
            ("chart-2", "oklch(0.556 0 0)"),
            ("chart-3", "oklch(0.439 0 0)"),
            ("chart-4", "oklch(0.371 0 0)"),
            ("chart-5", "oklch(0.269 0 0)"),
            ("radius", "0.625rem"),
            ("sidebar", "oklch(0.985 0 0)"),
            ("sidebar-foreground", "oklch(0.145 0 0)"),
            ("sidebar-primary", "oklch(0.205 0 0)"),
            ("sidebar-primary-foreground", "oklch(0.985 0 0)"),
            ("sidebar-accent", "oklch(0.97 0 0)"),
            ("sidebar-accent-foreground", "oklch(0.205 0 0)"),
            ("sidebar-border", "oklch(0.922 0 0)"),
            ("sidebar-ring", "oklch(0.708 0 0)"),
        ],
        dark: &[
            ("background", "oklch(0.145 0 0)"),
            ("foreground", "oklch(0.985 0 0)"),
            ("card", "oklch(0.205 0 0)"),
            ("card-foreground", "oklch(0.985 0 0)"),
            ("popover", "oklch(0.205 0 0)"),
            ("popover-foreground", "oklch(0.985 0 0)"),
            ("primary", "oklch(0.922 0 0)"),
            ("primary-foreground", "oklch(0.205 0 0)"),
            ("secondary", "oklch(0.269 0 0)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("muted", "oklch(0.269 0 0)"),
            ("muted-foreground", "oklch(0.708 0 0)"),
            ("accent", "oklch(0.269 0 0)"),
            ("accent-foreground", "oklch(0.985 0 0)"),
            ("destructive", "oklch(0.704 0.191 22.216)"),
            ("border", "oklch(1 0 0 / 10%)"),
            ("input", "oklch(1 0 0 / 15%)"),
            ("ring", "oklch(0.556 0 0)"),
            ("chart-1", "oklch(0.87 0 0)"),
            ("chart-2", "oklch(0.556 0 0)"),
            ("chart-3", "oklch(0.439 0 0)"),
            ("chart-4", "oklch(0.371 0 0)"),
            ("chart-5", "oklch(0.269 0 0)"),
            ("sidebar", "oklch(0.205 0 0)"),
            ("sidebar-foreground", "oklch(0.985 0 0)"),
            ("sidebar-primary", "oklch(0.488 0.243 264.376)"),
            ("sidebar-primary-foreground", "oklch(0.985 0 0)"),
            ("sidebar-accent", "oklch(0.269 0 0)"),
            ("sidebar-accent-foreground", "oklch(0.985 0 0)"),
            ("sidebar-border", "oklch(1 0 0 / 10%)"),
            ("sidebar-ring", "oklch(0.556 0 0)"),
        ],
    },
    ThemeDef {
        name: "stone",
        title: "Stone",
        light: &[
            ("background", "oklch(1 0 0)"),
            ("foreground", "oklch(0.147 0.004 49.25)"),
            ("card", "oklch(1 0 0)"),
            ("card-foreground", "oklch(0.147 0.004 49.25)"),
            ("popover", "oklch(1 0 0)"),
            ("popover-foreground", "oklch(0.147 0.004 49.25)"),
            ("primary", "oklch(0.216 0.006 56.043)"),
            ("primary-foreground", "oklch(0.985 0.001 106.423)"),
            ("secondary", "oklch(0.97 0.001 106.424)"),
            ("secondary-foreground", "oklch(0.216 0.006 56.043)"),
            ("muted", "oklch(0.97 0.001 106.424)"),
            ("muted-foreground", "oklch(0.553 0.013 58.071)"),
            ("accent", "oklch(0.97 0.001 106.424)"),
            ("accent-foreground", "oklch(0.216 0.006 56.043)"),
            ("destructive", "oklch(0.577 0.245 27.325)"),
            ("border", "oklch(0.923 0.003 48.717)"),
            ("input", "oklch(0.923 0.003 48.717)"),
            ("ring", "oklch(0.709 0.01 56.259)"),
            ("chart-1", "oklch(0.869 0.005 56.366)"),
            ("chart-2", "oklch(0.553 0.013 58.071)"),
            ("chart-3", "oklch(0.444 0.011 73.639)"),
            ("chart-4", "oklch(0.374 0.01 67.558)"),
            ("chart-5", "oklch(0.268 0.007 34.298)"),
            ("radius", "0.625rem"),
            ("sidebar", "oklch(0.985 0.001 106.423)"),
            ("sidebar-foreground", "oklch(0.147 0.004 49.25)"),
            ("sidebar-primary", "oklch(0.216 0.006 56.043)"),
            ("sidebar-primary-foreground", "oklch(0.985 0.001 106.423)"),
            ("sidebar-accent", "oklch(0.97 0.001 106.424)"),
            ("sidebar-accent-foreground", "oklch(0.216 0.006 56.043)"),
            ("sidebar-border", "oklch(0.923 0.003 48.717)"),
            ("sidebar-ring", "oklch(0.709 0.01 56.259)"),
        ],
        dark: &[
            ("background", "oklch(0.147 0.004 49.25)"),
            ("foreground", "oklch(0.985 0.001 106.423)"),
            ("card", "oklch(0.216 0.006 56.043)"),
            ("card-foreground", "oklch(0.985 0.001 106.423)"),
            ("popover", "oklch(0.216 0.006 56.043)"),
            ("popover-foreground", "oklch(0.985 0.001 106.423)"),
            ("primary", "oklch(0.923 0.003 48.717)"),
            ("primary-foreground", "oklch(0.216 0.006 56.043)"),
            ("secondary", "oklch(0.268 0.007 34.298)"),
            ("secondary-foreground", "oklch(0.985 0.001 106.423)"),
            ("muted", "oklch(0.268 0.007 34.298)"),
            ("muted-foreground", "oklch(0.709 0.01 56.259)"),
            ("accent", "oklch(0.268 0.007 34.298)"),
            ("accent-foreground", "oklch(0.985 0.001 106.423)"),
            ("destructive", "oklch(0.704 0.191 22.216)"),
            ("border", "oklch(1 0 0 / 10%)"),
            ("input", "oklch(1 0 0 / 15%)"),
            ("ring", "oklch(0.553 0.013 58.071)"),
            ("chart-1", "oklch(0.869 0.005 56.366)"),
            ("chart-2", "oklch(0.553 0.013 58.071)"),
            ("chart-3", "oklch(0.444 0.011 73.639)"),
            ("chart-4", "oklch(0.374 0.01 67.558)"),
            ("chart-5", "oklch(0.268 0.007 34.298)"),
            ("sidebar", "oklch(0.216 0.006 56.043)"),
            ("sidebar-foreground", "oklch(0.985 0.001 106.423)"),
            ("sidebar-primary", "oklch(0.488 0.243 264.376)"),
            ("sidebar-primary-foreground", "oklch(0.985 0.001 106.423)"),
            ("sidebar-accent", "oklch(0.268 0.007 34.298)"),
            ("sidebar-accent-foreground", "oklch(0.985 0.001 106.423)"),
            ("sidebar-border", "oklch(1 0 0 / 10%)"),
            ("sidebar-ring", "oklch(0.553 0.013 58.071)"),
        ],
    },
    ThemeDef {
        name: "zinc",
        title: "Zinc",
        light: &[
            ("background", "oklch(1 0 0)"),
            ("foreground", "oklch(0.141 0.005 285.823)"),
            ("card", "oklch(1 0 0)"),
            ("card-foreground", "oklch(0.141 0.005 285.823)"),
            ("popover", "oklch(1 0 0)"),
            ("popover-foreground", "oklch(0.141 0.005 285.823)"),
            ("primary", "oklch(0.21 0.006 285.885)"),
            ("primary-foreground", "oklch(0.985 0 0)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("muted", "oklch(0.967 0.001 286.375)"),
            ("muted-foreground", "oklch(0.552 0.016 285.938)"),
            ("accent", "oklch(0.967 0.001 286.375)"),
            ("accent-foreground", "oklch(0.21 0.006 285.885)"),
            ("destructive", "oklch(0.577 0.245 27.325)"),
            ("border", "oklch(0.92 0.004 286.32)"),
            ("input", "oklch(0.92 0.004 286.32)"),
            ("ring", "oklch(0.705 0.015 286.067)"),
            ("chart-1", "oklch(0.871 0.006 286.286)"),
            ("chart-2", "oklch(0.552 0.016 285.938)"),
            ("chart-3", "oklch(0.442 0.017 285.786)"),
            ("chart-4", "oklch(0.37 0.013 285.805)"),
            ("chart-5", "oklch(0.274 0.006 286.033)"),
            ("radius", "0.625rem"),
            ("sidebar", "oklch(0.985 0 0)"),
            ("sidebar-foreground", "oklch(0.141 0.005 285.823)"),
            ("sidebar-primary", "oklch(0.21 0.006 285.885)"),
            ("sidebar-primary-foreground", "oklch(0.985 0 0)"),
            ("sidebar-accent", "oklch(0.967 0.001 286.375)"),
            ("sidebar-accent-foreground", "oklch(0.21 0.006 285.885)"),
            ("sidebar-border", "oklch(0.92 0.004 286.32)"),
            ("sidebar-ring", "oklch(0.705 0.015 286.067)"),
        ],
        dark: &[
            ("background", "oklch(0.141 0.005 285.823)"),
            ("foreground", "oklch(0.985 0 0)"),
            ("card", "oklch(0.21 0.006 285.885)"),
            ("card-foreground", "oklch(0.985 0 0)"),
            ("popover", "oklch(0.21 0.006 285.885)"),
            ("popover-foreground", "oklch(0.985 0 0)"),
            ("primary", "oklch(0.92 0.004 286.32)"),
            ("primary-foreground", "oklch(0.21 0.006 285.885)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("muted", "oklch(0.274 0.006 286.033)"),
            ("muted-foreground", "oklch(0.705 0.015 286.067)"),
            ("accent", "oklch(0.274 0.006 286.033)"),
            ("accent-foreground", "oklch(0.985 0 0)"),
            ("destructive", "oklch(0.704 0.191 22.216)"),
            ("border", "oklch(1 0 0 / 10%)"),
            ("input", "oklch(1 0 0 / 15%)"),
            ("ring", "oklch(0.552 0.016 285.938)"),
            ("chart-1", "oklch(0.871 0.006 286.286)"),
            ("chart-2", "oklch(0.552 0.016 285.938)"),
            ("chart-3", "oklch(0.442 0.017 285.786)"),
            ("chart-4", "oklch(0.37 0.013 285.805)"),
            ("chart-5", "oklch(0.274 0.006 286.033)"),
            ("sidebar", "oklch(0.21 0.006 285.885)"),
            ("sidebar-foreground", "oklch(0.985 0 0)"),
            ("sidebar-primary", "oklch(0.488 0.243 264.376)"),
            ("sidebar-primary-foreground", "oklch(0.985 0 0)"),
            ("sidebar-accent", "oklch(0.274 0.006 286.033)"),
            ("sidebar-accent-foreground", "oklch(0.985 0 0)"),
            ("sidebar-border", "oklch(1 0 0 / 10%)"),
            ("sidebar-ring", "oklch(0.552 0.016 285.938)"),
        ],
    },
    ThemeDef {
        name: "mauve",
        title: "Mauve",
        light: &[
            ("background", "oklch(1 0 0)"),
            ("foreground", "oklch(0.145 0.008 326)"),
            ("card", "oklch(1 0 0)"),
            ("card-foreground", "oklch(0.145 0.008 326)"),
            ("popover", "oklch(1 0 0)"),
            ("popover-foreground", "oklch(0.145 0.008 326)"),
            ("primary", "oklch(0.212 0.019 322.12)"),
            ("primary-foreground", "oklch(0.985 0 0)"),
            ("secondary", "oklch(0.96 0.003 325.6)"),
            ("secondary-foreground", "oklch(0.212 0.019 322.12)"),
            ("muted", "oklch(0.96 0.003 325.6)"),
            ("muted-foreground", "oklch(0.542 0.034 322.5)"),
            ("accent", "oklch(0.96 0.003 325.6)"),
            ("accent-foreground", "oklch(0.212 0.019 322.12)"),
            ("destructive", "oklch(0.577 0.245 27.325)"),
            ("border", "oklch(0.922 0.005 325.62)"),
            ("input", "oklch(0.922 0.005 325.62)"),
            ("ring", "oklch(0.711 0.019 323.02)"),
            ("chart-1", "oklch(0.865 0.012 325.68)"),
            ("chart-2", "oklch(0.542 0.034 322.5)"),
            ("chart-3", "oklch(0.435 0.029 321.78)"),
            ("chart-4", "oklch(0.364 0.029 323.89)"),
            ("chart-5", "oklch(0.263 0.024 320.12)"),
            ("radius", "0.625rem"),
            ("sidebar", "oklch(0.985 0 0)"),
            ("sidebar-foreground", "oklch(0.145 0.008 326)"),
            ("sidebar-primary", "oklch(0.212 0.019 322.12)"),
            ("sidebar-primary-foreground", "oklch(0.985 0 0)"),
            ("sidebar-accent", "oklch(0.96 0.003 325.6)"),
            ("sidebar-accent-foreground", "oklch(0.212 0.019 322.12)"),
            ("sidebar-border", "oklch(0.922 0.005 325.62)"),
            ("sidebar-ring", "oklch(0.711 0.019 323.02)"),
        ],
        dark: &[
            ("background", "oklch(0.145 0.008 326)"),
            ("foreground", "oklch(0.985 0 0)"),
            ("card", "oklch(0.212 0.019 322.12)"),
            ("card-foreground", "oklch(0.985 0 0)"),
            ("popover", "oklch(0.212 0.019 322.12)"),
            ("popover-foreground", "oklch(0.985 0 0)"),
            ("primary", "oklch(0.922 0.005 325.62)"),
            ("primary-foreground", "oklch(0.212 0.019 322.12)"),
            ("secondary", "oklch(0.263 0.024 320.12)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("muted", "oklch(0.263 0.024 320.12)"),
            ("muted-foreground", "oklch(0.711 0.019 323.02)"),
            ("accent", "oklch(0.263 0.024 320.12)"),
            ("accent-foreground", "oklch(0.985 0 0)"),
            ("destructive", "oklch(0.704 0.191 22.216)"),
            ("border", "oklch(1 0 0 / 10%)"),
            ("input", "oklch(1 0 0 / 15%)"),
            ("ring", "oklch(0.542 0.034 322.5)"),
            ("chart-1", "oklch(0.865 0.012 325.68)"),
            ("chart-2", "oklch(0.542 0.034 322.5)"),
            ("chart-3", "oklch(0.435 0.029 321.78)"),
            ("chart-4", "oklch(0.364 0.029 323.89)"),
            ("chart-5", "oklch(0.263 0.024 320.12)"),
            ("sidebar", "oklch(0.212 0.019 322.12)"),
            ("sidebar-foreground", "oklch(0.985 0 0)"),
            ("sidebar-primary", "oklch(0.488 0.243 264.376)"),
            ("sidebar-primary-foreground", "oklch(0.985 0 0)"),
            ("sidebar-accent", "oklch(0.263 0.024 320.12)"),
            ("sidebar-accent-foreground", "oklch(0.985 0 0)"),
            ("sidebar-border", "oklch(1 0 0 / 10%)"),
            ("sidebar-ring", "oklch(0.542 0.034 322.5)"),
        ],
    },
    ThemeDef {
        name: "olive",
        title: "Olive",
        light: &[
            ("background", "oklch(1 0 0)"),
            ("foreground", "oklch(0.153 0.006 107.1)"),
            ("card", "oklch(1 0 0)"),
            ("card-foreground", "oklch(0.153 0.006 107.1)"),
            ("popover", "oklch(1 0 0)"),
            ("popover-foreground", "oklch(0.153 0.006 107.1)"),
            ("primary", "oklch(0.228 0.013 107.4)"),
            ("primary-foreground", "oklch(0.988 0.003 106.5)"),
            ("secondary", "oklch(0.966 0.005 106.5)"),
            ("secondary-foreground", "oklch(0.228 0.013 107.4)"),
            ("muted", "oklch(0.966 0.005 106.5)"),
            ("muted-foreground", "oklch(0.58 0.031 107.3)"),
            ("accent", "oklch(0.966 0.005 106.5)"),
            ("accent-foreground", "oklch(0.228 0.013 107.4)"),
            ("destructive", "oklch(0.577 0.245 27.325)"),
            ("border", "oklch(0.93 0.007 106.5)"),
            ("input", "oklch(0.93 0.007 106.5)"),
            ("ring", "oklch(0.737 0.021 106.9)"),
            ("chart-1", "oklch(0.88 0.011 106.6)"),
            ("chart-2", "oklch(0.58 0.031 107.3)"),
            ("chart-3", "oklch(0.466 0.025 107.3)"),
            ("chart-4", "oklch(0.394 0.023 107.4)"),
            ("chart-5", "oklch(0.286 0.016 107.4)"),
            ("radius", "0.625rem"),
            ("sidebar", "oklch(0.988 0.003 106.5)"),
            ("sidebar-foreground", "oklch(0.153 0.006 107.1)"),
            ("sidebar-primary", "oklch(0.228 0.013 107.4)"),
            ("sidebar-primary-foreground", "oklch(0.988 0.003 106.5)"),
            ("sidebar-accent", "oklch(0.966 0.005 106.5)"),
            ("sidebar-accent-foreground", "oklch(0.228 0.013 107.4)"),
            ("sidebar-border", "oklch(0.93 0.007 106.5)"),
            ("sidebar-ring", "oklch(0.737 0.021 106.9)"),
        ],
        dark: &[
            ("background", "oklch(0.153 0.006 107.1)"),
            ("foreground", "oklch(0.988 0.003 106.5)"),
            ("card", "oklch(0.228 0.013 107.4)"),
            ("card-foreground", "oklch(0.988 0.003 106.5)"),
            ("popover", "oklch(0.228 0.013 107.4)"),
            ("popover-foreground", "oklch(0.988 0.003 106.5)"),
            ("primary", "oklch(0.93 0.007 106.5)"),
            ("primary-foreground", "oklch(0.228 0.013 107.4)"),
            ("secondary", "oklch(0.286 0.016 107.4)"),
            ("secondary-foreground", "oklch(0.988 0.003 106.5)"),
            ("muted", "oklch(0.286 0.016 107.4)"),
            ("muted-foreground", "oklch(0.737 0.021 106.9)"),
            ("accent", "oklch(0.286 0.016 107.4)"),
            ("accent-foreground", "oklch(0.988 0.003 106.5)"),
            ("destructive", "oklch(0.704 0.191 22.216)"),
            ("border", "oklch(1 0 0 / 10%)"),
            ("input", "oklch(1 0 0 / 15%)"),
            ("ring", "oklch(0.58 0.031 107.3)"),
            ("chart-1", "oklch(0.88 0.011 106.6)"),
            ("chart-2", "oklch(0.58 0.031 107.3)"),
            ("chart-3", "oklch(0.466 0.025 107.3)"),
            ("chart-4", "oklch(0.394 0.023 107.4)"),
            ("chart-5", "oklch(0.286 0.016 107.4)"),
            ("sidebar", "oklch(0.228 0.013 107.4)"),
            ("sidebar-foreground", "oklch(0.988 0.003 106.5)"),
            ("sidebar-primary", "oklch(0.488 0.243 264.376)"),
            ("sidebar-primary-foreground", "oklch(0.988 0.003 106.5)"),
            ("sidebar-accent", "oklch(0.286 0.016 107.4)"),
            ("sidebar-accent-foreground", "oklch(0.988 0.003 106.5)"),
            ("sidebar-border", "oklch(1 0 0 / 10%)"),
            ("sidebar-ring", "oklch(0.58 0.031 107.3)"),
        ],
    },
    ThemeDef {
        name: "mist",
        title: "Mist",
        light: &[
            ("background", "oklch(1 0 0)"),
            ("foreground", "oklch(0.148 0.004 228.8)"),
            ("card", "oklch(1 0 0)"),
            ("card-foreground", "oklch(0.148 0.004 228.8)"),
            ("popover", "oklch(1 0 0)"),
            ("popover-foreground", "oklch(0.148 0.004 228.8)"),
            ("primary", "oklch(0.218 0.008 223.9)"),
            ("primary-foreground", "oklch(0.987 0.002 197.1)"),
            ("secondary", "oklch(0.963 0.002 197.1)"),
            ("secondary-foreground", "oklch(0.218 0.008 223.9)"),
            ("muted", "oklch(0.963 0.002 197.1)"),
            ("muted-foreground", "oklch(0.56 0.021 213.5)"),
            ("accent", "oklch(0.963 0.002 197.1)"),
            ("accent-foreground", "oklch(0.218 0.008 223.9)"),
            ("destructive", "oklch(0.577 0.245 27.325)"),
            ("border", "oklch(0.925 0.005 214.3)"),
            ("input", "oklch(0.925 0.005 214.3)"),
            ("ring", "oklch(0.723 0.014 214.4)"),
            ("chart-1", "oklch(0.872 0.007 219.6)"),
            ("chart-2", "oklch(0.56 0.021 213.5)"),
            ("chart-3", "oklch(0.45 0.017 213.2)"),
            ("chart-4", "oklch(0.378 0.015 216)"),
            ("chart-5", "oklch(0.275 0.011 216.9)"),
            ("radius", "0.625rem"),
            ("sidebar", "oklch(0.987 0.002 197.1)"),
            ("sidebar-foreground", "oklch(0.148 0.004 228.8)"),
            ("sidebar-primary", "oklch(0.218 0.008 223.9)"),
            ("sidebar-primary-foreground", "oklch(0.987 0.002 197.1)"),
            ("sidebar-accent", "oklch(0.963 0.002 197.1)"),
            ("sidebar-accent-foreground", "oklch(0.218 0.008 223.9)"),
            ("sidebar-border", "oklch(0.925 0.005 214.3)"),
            ("sidebar-ring", "oklch(0.723 0.014 214.4)"),
        ],
        dark: &[
            ("background", "oklch(0.148 0.004 228.8)"),
            ("foreground", "oklch(0.987 0.002 197.1)"),
            ("card", "oklch(0.218 0.008 223.9)"),
            ("card-foreground", "oklch(0.987 0.002 197.1)"),
            ("popover", "oklch(0.218 0.008 223.9)"),
            ("popover-foreground", "oklch(0.987 0.002 197.1)"),
            ("primary", "oklch(0.925 0.005 214.3)"),
            ("primary-foreground", "oklch(0.218 0.008 223.9)"),
            ("secondary", "oklch(0.275 0.011 216.9)"),
            ("secondary-foreground", "oklch(0.987 0.002 197.1)"),
            ("muted", "oklch(0.275 0.011 216.9)"),
            ("muted-foreground", "oklch(0.723 0.014 214.4)"),
            ("accent", "oklch(0.275 0.011 216.9)"),
            ("accent-foreground", "oklch(0.987 0.002 197.1)"),
            ("destructive", "oklch(0.704 0.191 22.216)"),
            ("border", "oklch(1 0 0 / 10%)"),
            ("input", "oklch(1 0 0 / 15%)"),
            ("ring", "oklch(0.56 0.021 213.5)"),
            ("chart-1", "oklch(0.872 0.007 219.6)"),
            ("chart-2", "oklch(0.56 0.021 213.5)"),
            ("chart-3", "oklch(0.45 0.017 213.2)"),
            ("chart-4", "oklch(0.378 0.015 216)"),
            ("chart-5", "oklch(0.275 0.011 216.9)"),
            ("sidebar", "oklch(0.218 0.008 223.9)"),
            ("sidebar-foreground", "oklch(0.987 0.002 197.1)"),
            ("sidebar-primary", "oklch(0.488 0.243 264.376)"),
            ("sidebar-primary-foreground", "oklch(0.987 0.002 197.1)"),
            ("sidebar-accent", "oklch(0.275 0.011 216.9)"),
            ("sidebar-accent-foreground", "oklch(0.987 0.002 197.1)"),
            ("sidebar-border", "oklch(1 0 0 / 10%)"),
            ("sidebar-ring", "oklch(0.56 0.021 213.5)"),
        ],
    },
    ThemeDef {
        name: "taupe",
        title: "Taupe",
        light: &[
            ("background", "oklch(1 0 0)"),
            ("foreground", "oklch(0.147 0.004 49.3)"),
            ("card", "oklch(1 0 0)"),
            ("card-foreground", "oklch(0.147 0.004 49.3)"),
            ("popover", "oklch(1 0 0)"),
            ("popover-foreground", "oklch(0.147 0.004 49.3)"),
            ("primary", "oklch(0.214 0.009 43.1)"),
            ("primary-foreground", "oklch(0.986 0.002 67.8)"),
            ("secondary", "oklch(0.96 0.002 17.2)"),
            ("secondary-foreground", "oklch(0.214 0.009 43.1)"),
            ("muted", "oklch(0.96 0.002 17.2)"),
            ("muted-foreground", "oklch(0.547 0.021 43.1)"),
            ("accent", "oklch(0.96 0.002 17.2)"),
            ("accent-foreground", "oklch(0.214 0.009 43.1)"),
            ("destructive", "oklch(0.577 0.245 27.325)"),
            ("border", "oklch(0.922 0.005 34.3)"),
            ("input", "oklch(0.922 0.005 34.3)"),
            ("ring", "oklch(0.714 0.014 41.2)"),
            ("chart-1", "oklch(0.868 0.007 39.5)"),
            ("chart-2", "oklch(0.547 0.021 43.1)"),
            ("chart-3", "oklch(0.438 0.017 39.3)"),
            ("chart-4", "oklch(0.367 0.016 35.7)"),
            ("chart-5", "oklch(0.268 0.011 36.5)"),
            ("radius", "0.625rem"),
            ("sidebar", "oklch(0.986 0.002 67.8)"),
            ("sidebar-foreground", "oklch(0.147 0.004 49.3)"),
            ("sidebar-primary", "oklch(0.214 0.009 43.1)"),
            ("sidebar-primary-foreground", "oklch(0.986 0.002 67.8)"),
            ("sidebar-accent", "oklch(0.96 0.002 17.2)"),
            ("sidebar-accent-foreground", "oklch(0.214 0.009 43.1)"),
            ("sidebar-border", "oklch(0.922 0.005 34.3)"),
            ("sidebar-ring", "oklch(0.714 0.014 41.2)"),
        ],
        dark: &[
            ("background", "oklch(0.147 0.004 49.3)"),
            ("foreground", "oklch(0.986 0.002 67.8)"),
            ("card", "oklch(0.214 0.009 43.1)"),
            ("card-foreground", "oklch(0.986 0.002 67.8)"),
            ("popover", "oklch(0.214 0.009 43.1)"),
            ("popover-foreground", "oklch(0.986 0.002 67.8)"),
            ("primary", "oklch(0.922 0.005 34.3)"),
            ("primary-foreground", "oklch(0.214 0.009 43.1)"),
            ("secondary", "oklch(0.268 0.011 36.5)"),
            ("secondary-foreground", "oklch(0.986 0.002 67.8)"),
            ("muted", "oklch(0.268 0.011 36.5)"),
            ("muted-foreground", "oklch(0.714 0.014 41.2)"),
            ("accent", "oklch(0.268 0.011 36.5)"),
            ("accent-foreground", "oklch(0.986 0.002 67.8)"),
            ("destructive", "oklch(0.704 0.191 22.216)"),
            ("border", "oklch(1 0 0 / 10%)"),
            ("input", "oklch(1 0 0 / 15%)"),
            ("ring", "oklch(0.547 0.021 43.1)"),
            ("chart-1", "oklch(0.868 0.007 39.5)"),
            ("chart-2", "oklch(0.547 0.021 43.1)"),
            ("chart-3", "oklch(0.438 0.017 39.3)"),
            ("chart-4", "oklch(0.367 0.016 35.7)"),
            ("chart-5", "oklch(0.268 0.011 36.5)"),
            ("sidebar", "oklch(0.214 0.009 43.1)"),
            ("sidebar-foreground", "oklch(0.986 0.002 67.8)"),
            ("sidebar-primary", "oklch(0.488 0.243 264.376)"),
            ("sidebar-primary-foreground", "oklch(0.986 0.002 67.8)"),
            ("sidebar-accent", "oklch(0.268 0.011 36.5)"),
            ("sidebar-accent-foreground", "oklch(0.986 0.002 67.8)"),
            ("sidebar-border", "oklch(1 0 0 / 10%)"),
            ("sidebar-ring", "oklch(0.547 0.021 43.1)"),
        ],
    },
    ThemeDef {
        name: "amber",
        title: "Amber",
        light: &[
            ("primary", "oklch(0.555 0.163 48.998)"),
            ("primary-foreground", "oklch(0.987 0.022 95.277)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.879 0.169 91.605)"),
            ("chart-2", "oklch(0.769 0.188 70.08)"),
            ("chart-3", "oklch(0.666 0.179 58.318)"),
            ("chart-4", "oklch(0.555 0.163 48.998)"),
            ("chart-5", "oklch(0.473 0.137 46.201)"),
            ("sidebar-primary", "oklch(0.666 0.179 58.318)"),
            ("sidebar-primary-foreground", "oklch(0.987 0.022 95.277)"),
        ],
        dark: &[
            ("primary", "oklch(0.473 0.137 46.201)"),
            ("primary-foreground", "oklch(0.987 0.022 95.277)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.879 0.169 91.605)"),
            ("chart-2", "oklch(0.769 0.188 70.08)"),
            ("chart-3", "oklch(0.666 0.179 58.318)"),
            ("chart-4", "oklch(0.555 0.163 48.998)"),
            ("chart-5", "oklch(0.473 0.137 46.201)"),
            ("sidebar-primary", "oklch(0.769 0.188 70.08)"),
            ("sidebar-primary-foreground", "oklch(0.279 0.077 45.635)"),
        ],
    },
    ThemeDef {
        name: "blue",
        title: "Blue",
        light: &[
            ("primary", "oklch(0.488 0.243 264.376)"),
            ("primary-foreground", "oklch(0.97 0.014 254.604)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.809 0.105 251.813)"),
            ("chart-2", "oklch(0.623 0.214 259.815)"),
            ("chart-3", "oklch(0.546 0.245 262.881)"),
            ("chart-4", "oklch(0.488 0.243 264.376)"),
            ("chart-5", "oklch(0.424 0.199 265.638)"),
            ("sidebar-primary", "oklch(0.546 0.245 262.881)"),
            ("sidebar-primary-foreground", "oklch(0.97 0.014 254.604)"),
        ],
        dark: &[
            ("primary", "oklch(0.424 0.199 265.638)"),
            ("primary-foreground", "oklch(0.97 0.014 254.604)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.809 0.105 251.813)"),
            ("chart-2", "oklch(0.623 0.214 259.815)"),
            ("chart-3", "oklch(0.546 0.245 262.881)"),
            ("chart-4", "oklch(0.488 0.243 264.376)"),
            ("chart-5", "oklch(0.424 0.199 265.638)"),
            ("sidebar-primary", "oklch(0.623 0.214 259.815)"),
            ("sidebar-primary-foreground", "oklch(0.97 0.014 254.604)"),
        ],
    },
    ThemeDef {
        name: "cyan",
        title: "Cyan",
        light: &[
            ("primary", "oklch(0.52 0.105 223.128)"),
            ("primary-foreground", "oklch(0.984 0.019 200.873)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.865 0.127 207.078)"),
            ("chart-2", "oklch(0.715 0.143 215.221)"),
            ("chart-3", "oklch(0.609 0.126 221.723)"),
            ("chart-4", "oklch(0.52 0.105 223.128)"),
            ("chart-5", "oklch(0.45 0.085 224.283)"),
            ("sidebar-primary", "oklch(0.609 0.126 221.723)"),
            ("sidebar-primary-foreground", "oklch(0.984 0.019 200.873)"),
        ],
        dark: &[
            ("primary", "oklch(0.45 0.085 224.283)"),
            ("primary-foreground", "oklch(0.984 0.019 200.873)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.865 0.127 207.078)"),
            ("chart-2", "oklch(0.715 0.143 215.221)"),
            ("chart-3", "oklch(0.609 0.126 221.723)"),
            ("chart-4", "oklch(0.52 0.105 223.128)"),
            ("chart-5", "oklch(0.45 0.085 224.283)"),
            ("sidebar-primary", "oklch(0.715 0.143 215.221)"),
            ("sidebar-primary-foreground", "oklch(0.302 0.056 229.695)"),
        ],
    },
    ThemeDef {
        name: "emerald",
        title: "Emerald",
        light: &[
            ("primary", "oklch(0.508 0.118 165.612)"),
            ("primary-foreground", "oklch(0.979 0.021 166.113)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.845 0.143 164.978)"),
            ("chart-2", "oklch(0.696 0.17 162.48)"),
            ("chart-3", "oklch(0.596 0.145 163.225)"),
            ("chart-4", "oklch(0.508 0.118 165.612)"),
            ("chart-5", "oklch(0.432 0.095 166.913)"),
            ("sidebar-primary", "oklch(0.596 0.145 163.225)"),
            ("sidebar-primary-foreground", "oklch(0.979 0.021 166.113)"),
        ],
        dark: &[
            ("primary", "oklch(0.432 0.095 166.913)"),
            ("primary-foreground", "oklch(0.979 0.021 166.113)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.845 0.143 164.978)"),
            ("chart-2", "oklch(0.696 0.17 162.48)"),
            ("chart-3", "oklch(0.596 0.145 163.225)"),
            ("chart-4", "oklch(0.508 0.118 165.612)"),
            ("chart-5", "oklch(0.432 0.095 166.913)"),
            ("sidebar-primary", "oklch(0.696 0.17 162.48)"),
            ("sidebar-primary-foreground", "oklch(0.262 0.051 172.552)"),
        ],
    },
    ThemeDef {
        name: "fuchsia",
        title: "Fuchsia",
        light: &[
            ("primary", "oklch(0.518 0.253 323.949)"),
            ("primary-foreground", "oklch(0.977 0.017 320.058)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.833 0.145 321.434)"),
            ("chart-2", "oklch(0.667 0.295 322.15)"),
            ("chart-3", "oklch(0.591 0.293 322.896)"),
            ("chart-4", "oklch(0.518 0.253 323.949)"),
            ("chart-5", "oklch(0.452 0.211 324.591)"),
            ("sidebar-primary", "oklch(0.591 0.293 322.896)"),
            ("sidebar-primary-foreground", "oklch(0.977 0.017 320.058)"),
        ],
        dark: &[
            ("primary", "oklch(0.452 0.211 324.591)"),
            ("primary-foreground", "oklch(0.977 0.017 320.058)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.833 0.145 321.434)"),
            ("chart-2", "oklch(0.667 0.295 322.15)"),
            ("chart-3", "oklch(0.591 0.293 322.896)"),
            ("chart-4", "oklch(0.518 0.253 323.949)"),
            ("chart-5", "oklch(0.452 0.211 324.591)"),
            ("sidebar-primary", "oklch(0.667 0.295 322.15)"),
            ("sidebar-primary-foreground", "oklch(0.977 0.017 320.058)"),
        ],
    },
    ThemeDef {
        name: "green",
        title: "Green",
        light: &[
            ("primary", "oklch(0.527 0.154 150.069)"),
            ("primary-foreground", "oklch(0.982 0.018 155.826)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.871 0.15 154.449)"),
            ("chart-2", "oklch(0.723 0.219 149.579)"),
            ("chart-3", "oklch(0.627 0.194 149.214)"),
            ("chart-4", "oklch(0.527 0.154 150.069)"),
            ("chart-5", "oklch(0.448 0.119 151.328)"),
            ("sidebar-primary", "oklch(0.627 0.194 149.214)"),
            ("sidebar-primary-foreground", "oklch(0.982 0.018 155.826)"),
        ],
        dark: &[
            ("primary", "oklch(0.448 0.119 151.328)"),
            ("primary-foreground", "oklch(0.982 0.018 155.826)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.871 0.15 154.449)"),
            ("chart-2", "oklch(0.723 0.219 149.579)"),
            ("chart-3", "oklch(0.627 0.194 149.214)"),
            ("chart-4", "oklch(0.527 0.154 150.069)"),
            ("chart-5", "oklch(0.448 0.119 151.328)"),
            ("sidebar-primary", "oklch(0.723 0.219 149.579)"),
            ("sidebar-primary-foreground", "oklch(0.982 0.018 155.826)"),
        ],
    },
    ThemeDef {
        name: "indigo",
        title: "Indigo",
        light: &[
            ("primary", "oklch(0.457 0.24 277.023)"),
            ("primary-foreground", "oklch(0.962 0.018 272.314)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.785 0.115 274.713)"),
            ("chart-2", "oklch(0.585 0.233 277.117)"),
            ("chart-3", "oklch(0.511 0.262 276.966)"),
            ("chart-4", "oklch(0.457 0.24 277.023)"),
            ("chart-5", "oklch(0.398 0.195 277.366)"),
            ("sidebar-primary", "oklch(0.511 0.262 276.966)"),
            ("sidebar-primary-foreground", "oklch(0.962 0.018 272.314)"),
        ],
        dark: &[
            ("primary", "oklch(0.398 0.195 277.366)"),
            ("primary-foreground", "oklch(0.962 0.018 272.314)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.785 0.115 274.713)"),
            ("chart-2", "oklch(0.585 0.233 277.117)"),
            ("chart-3", "oklch(0.511 0.262 276.966)"),
            ("chart-4", "oklch(0.457 0.24 277.023)"),
            ("chart-5", "oklch(0.398 0.195 277.366)"),
            ("sidebar-primary", "oklch(0.585 0.233 277.117)"),
            ("sidebar-primary-foreground", "oklch(0.962 0.018 272.314)"),
        ],
    },
    ThemeDef {
        name: "lime",
        title: "Lime",
        light: &[
            ("primary", "oklch(0.841 0.238 128.85)"),
            ("primary-foreground", "oklch(0.405 0.101 131.063)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.897 0.196 126.665)"),
            ("chart-2", "oklch(0.768 0.233 130.85)"),
            ("chart-3", "oklch(0.648 0.2 131.684)"),
            ("chart-4", "oklch(0.532 0.157 131.589)"),
            ("chart-5", "oklch(0.453 0.124 130.933)"),
            ("sidebar-primary", "oklch(0.648 0.2 131.684)"),
            ("sidebar-primary-foreground", "oklch(0.986 0.031 120.757)"),
        ],
        dark: &[
            ("primary", "oklch(0.768 0.233 130.85)"),
            ("primary-foreground", "oklch(0.405 0.101 131.063)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.897 0.196 126.665)"),
            ("chart-2", "oklch(0.768 0.233 130.85)"),
            ("chart-3", "oklch(0.648 0.2 131.684)"),
            ("chart-4", "oklch(0.532 0.157 131.589)"),
            ("chart-5", "oklch(0.453 0.124 130.933)"),
            ("sidebar-primary", "oklch(0.768 0.233 130.85)"),
            ("sidebar-primary-foreground", "oklch(0.274 0.072 132.109)"),
        ],
    },
    ThemeDef {
        name: "orange",
        title: "Orange",
        light: &[
            ("primary", "oklch(0.553 0.195 38.402)"),
            ("primary-foreground", "oklch(0.98 0.016 73.684)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.837 0.128 66.29)"),
            ("chart-2", "oklch(0.705 0.213 47.604)"),
            ("chart-3", "oklch(0.646 0.222 41.116)"),
            ("chart-4", "oklch(0.553 0.195 38.402)"),
            ("chart-5", "oklch(0.47 0.157 37.304)"),
            ("sidebar-primary", "oklch(0.646 0.222 41.116)"),
            ("sidebar-primary-foreground", "oklch(0.98 0.016 73.684)"),
        ],
        dark: &[
            ("primary", "oklch(0.47 0.157 37.304)"),
            ("primary-foreground", "oklch(0.98 0.016 73.684)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.837 0.128 66.29)"),
            ("chart-2", "oklch(0.705 0.213 47.604)"),
            ("chart-3", "oklch(0.646 0.222 41.116)"),
            ("chart-4", "oklch(0.553 0.195 38.402)"),
            ("chart-5", "oklch(0.47 0.157 37.304)"),
            ("sidebar-primary", "oklch(0.705 0.213 47.604)"),
            ("sidebar-primary-foreground", "oklch(0.98 0.016 73.684)"),
        ],
    },
    ThemeDef {
        name: "pink",
        title: "Pink",
        light: &[
            ("primary", "oklch(0.525 0.223 3.958)"),
            ("primary-foreground", "oklch(0.971 0.014 343.198)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.823 0.12 346.018)"),
            ("chart-2", "oklch(0.656 0.241 354.308)"),
            ("chart-3", "oklch(0.592 0.249 0.584)"),
            ("chart-4", "oklch(0.525 0.223 3.958)"),
            ("chart-5", "oklch(0.459 0.187 3.815)"),
            ("sidebar-primary", "oklch(0.592 0.249 0.584)"),
            ("sidebar-primary-foreground", "oklch(0.971 0.014 343.198)"),
        ],
        dark: &[
            ("primary", "oklch(0.459 0.187 3.815)"),
            ("primary-foreground", "oklch(0.971 0.014 343.198)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.823 0.12 346.018)"),
            ("chart-2", "oklch(0.656 0.241 354.308)"),
            ("chart-3", "oklch(0.592 0.249 0.584)"),
            ("chart-4", "oklch(0.525 0.223 3.958)"),
            ("chart-5", "oklch(0.459 0.187 3.815)"),
            ("sidebar-primary", "oklch(0.656 0.241 354.308)"),
            ("sidebar-primary-foreground", "oklch(0.971 0.014 343.198)"),
        ],
    },
    ThemeDef {
        name: "purple",
        title: "Purple",
        light: &[
            ("primary", "oklch(0.496 0.265 301.924)"),
            ("primary-foreground", "oklch(0.977 0.014 308.299)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.827 0.119 306.383)"),
            ("chart-2", "oklch(0.627 0.265 303.9)"),
            ("chart-3", "oklch(0.558 0.288 302.321)"),
            ("chart-4", "oklch(0.496 0.265 301.924)"),
            ("chart-5", "oklch(0.438 0.218 303.724)"),
            ("sidebar-primary", "oklch(0.558 0.288 302.321)"),
            ("sidebar-primary-foreground", "oklch(0.977 0.014 308.299)"),
        ],
        dark: &[
            ("primary", "oklch(0.438 0.218 303.724)"),
            ("primary-foreground", "oklch(0.977 0.014 308.299)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.827 0.119 306.383)"),
            ("chart-2", "oklch(0.627 0.265 303.9)"),
            ("chart-3", "oklch(0.558 0.288 302.321)"),
            ("chart-4", "oklch(0.496 0.265 301.924)"),
            ("chart-5", "oklch(0.438 0.218 303.724)"),
            ("sidebar-primary", "oklch(0.627 0.265 303.9)"),
            ("sidebar-primary-foreground", "oklch(0.977 0.014 308.299)"),
        ],
    },
    ThemeDef {
        name: "red",
        title: "Red",
        light: &[
            ("primary", "oklch(0.505 0.213 27.518)"),
            ("primary-foreground", "oklch(0.971 0.013 17.38)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.808 0.114 19.571)"),
            ("chart-2", "oklch(0.637 0.237 25.331)"),
            ("chart-3", "oklch(0.577 0.245 27.325)"),
            ("chart-4", "oklch(0.505 0.213 27.518)"),
            ("chart-5", "oklch(0.444 0.177 26.899)"),
            ("sidebar-primary", "oklch(0.577 0.245 27.325)"),
            ("sidebar-primary-foreground", "oklch(0.971 0.013 17.38)"),
        ],
        dark: &[
            ("primary", "oklch(0.444 0.177 26.899)"),
            ("primary-foreground", "oklch(0.971 0.013 17.38)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.808 0.114 19.571)"),
            ("chart-2", "oklch(0.637 0.237 25.331)"),
            ("chart-3", "oklch(0.577 0.245 27.325)"),
            ("chart-4", "oklch(0.505 0.213 27.518)"),
            ("chart-5", "oklch(0.444 0.177 26.899)"),
            ("sidebar-primary", "oklch(0.637 0.237 25.331)"),
            ("sidebar-primary-foreground", "oklch(0.971 0.013 17.38)"),
        ],
    },
    ThemeDef {
        name: "rose",
        title: "Rose",
        light: &[
            ("primary", "oklch(0.514 0.222 16.935)"),
            ("primary-foreground", "oklch(0.969 0.015 12.422)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.81 0.117 11.638)"),
            ("chart-2", "oklch(0.645 0.246 16.439)"),
            ("chart-3", "oklch(0.586 0.253 17.585)"),
            ("chart-4", "oklch(0.514 0.222 16.935)"),
            ("chart-5", "oklch(0.455 0.188 13.697)"),
            ("sidebar-primary", "oklch(0.586 0.253 17.585)"),
            ("sidebar-primary-foreground", "oklch(0.969 0.015 12.422)"),
        ],
        dark: &[
            ("primary", "oklch(0.455 0.188 13.697)"),
            ("primary-foreground", "oklch(0.969 0.015 12.422)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.81 0.117 11.638)"),
            ("chart-2", "oklch(0.645 0.246 16.439)"),
            ("chart-3", "oklch(0.586 0.253 17.585)"),
            ("chart-4", "oklch(0.514 0.222 16.935)"),
            ("chart-5", "oklch(0.455 0.188 13.697)"),
            ("sidebar", "oklch(0.21 0.006 285.885)"),
            ("sidebar-primary", "oklch(0.645 0.246 16.439)"),
            ("sidebar-primary-foreground", "oklch(0.969 0.015 12.422)"),
        ],
    },
    ThemeDef {
        name: "sky",
        title: "Sky",
        light: &[
            ("primary", "oklch(0.5 0.134 242.749)"),
            ("primary-foreground", "oklch(0.977 0.013 236.62)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.828 0.111 230.318)"),
            ("chart-2", "oklch(0.685 0.169 237.323)"),
            ("chart-3", "oklch(0.588 0.158 241.966)"),
            ("chart-4", "oklch(0.5 0.134 242.749)"),
            ("chart-5", "oklch(0.443 0.11 240.79)"),
            ("sidebar-primary", "oklch(0.588 0.158 241.966)"),
            ("sidebar-primary-foreground", "oklch(0.977 0.013 236.62)"),
        ],
        dark: &[
            ("primary", "oklch(0.443 0.11 240.79)"),
            ("primary-foreground", "oklch(0.977 0.013 236.62)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.828 0.111 230.318)"),
            ("chart-2", "oklch(0.685 0.169 237.323)"),
            ("chart-3", "oklch(0.588 0.158 241.966)"),
            ("chart-4", "oklch(0.5 0.134 242.749)"),
            ("chart-5", "oklch(0.443 0.11 240.79)"),
            ("sidebar-primary", "oklch(0.685 0.169 237.323)"),
            ("sidebar-primary-foreground", "oklch(0.293 0.066 243.157)"),
        ],
    },
    ThemeDef {
        name: "teal",
        title: "Teal",
        light: &[
            ("primary", "oklch(0.511 0.096 186.391)"),
            ("primary-foreground", "oklch(0.984 0.014 180.72)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.855 0.138 181.071)"),
            ("chart-2", "oklch(0.704 0.14 182.503)"),
            ("chart-3", "oklch(0.6 0.118 184.704)"),
            ("chart-4", "oklch(0.511 0.096 186.391)"),
            ("chart-5", "oklch(0.437 0.078 188.216)"),
            ("sidebar-primary", "oklch(0.6 0.118 184.704)"),
            ("sidebar-primary-foreground", "oklch(0.984 0.014 180.72)"),
        ],
        dark: &[
            ("primary", "oklch(0.437 0.078 188.216)"),
            ("primary-foreground", "oklch(0.984 0.014 180.72)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.855 0.138 181.071)"),
            ("chart-2", "oklch(0.704 0.14 182.503)"),
            ("chart-3", "oklch(0.6 0.118 184.704)"),
            ("chart-4", "oklch(0.511 0.096 186.391)"),
            ("chart-5", "oklch(0.437 0.078 188.216)"),
            ("sidebar-primary", "oklch(0.704 0.14 182.503)"),
            ("sidebar-primary-foreground", "oklch(0.277 0.046 192.524)"),
        ],
    },
    ThemeDef {
        name: "violet",
        title: "Violet",
        light: &[
            ("primary", "oklch(0.491 0.27 292.581)"),
            ("primary-foreground", "oklch(0.969 0.016 293.756)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.811 0.111 293.571)"),
            ("chart-2", "oklch(0.606 0.25 292.717)"),
            ("chart-3", "oklch(0.541 0.281 293.009)"),
            ("chart-4", "oklch(0.491 0.27 292.581)"),
            ("chart-5", "oklch(0.432 0.232 292.759)"),
            ("sidebar-primary", "oklch(0.541 0.281 293.009)"),
            ("sidebar-primary-foreground", "oklch(0.969 0.016 293.756)"),
        ],
        dark: &[
            ("primary", "oklch(0.432 0.232 292.759)"),
            ("primary-foreground", "oklch(0.969 0.016 293.756)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.811 0.111 293.571)"),
            ("chart-2", "oklch(0.606 0.25 292.717)"),
            ("chart-3", "oklch(0.541 0.281 293.009)"),
            ("chart-4", "oklch(0.491 0.27 292.581)"),
            ("chart-5", "oklch(0.432 0.232 292.759)"),
            ("sidebar-primary", "oklch(0.606 0.25 292.717)"),
            ("sidebar-primary-foreground", "oklch(0.969 0.016 293.756)"),
        ],
    },
    ThemeDef {
        name: "yellow",
        title: "Yellow",
        light: &[
            ("primary", "oklch(0.852 0.199 91.936)"),
            ("primary-foreground", "oklch(0.421 0.095 57.708)"),
            ("secondary", "oklch(0.967 0.001 286.375)"),
            ("secondary-foreground", "oklch(0.21 0.006 285.885)"),
            ("chart-1", "oklch(0.905 0.182 98.111)"),
            ("chart-2", "oklch(0.795 0.184 86.047)"),
            ("chart-3", "oklch(0.681 0.162 75.834)"),
            ("chart-4", "oklch(0.554 0.135 66.442)"),
            ("chart-5", "oklch(0.476 0.114 61.907)"),
            ("sidebar-primary", "oklch(0.681 0.162 75.834)"),
            ("sidebar-primary-foreground", "oklch(0.987 0.026 102.212)"),
        ],
        dark: &[
            ("primary", "oklch(0.795 0.184 86.047)"),
            ("primary-foreground", "oklch(0.421 0.095 57.708)"),
            ("secondary", "oklch(0.274 0.006 286.033)"),
            ("secondary-foreground", "oklch(0.985 0 0)"),
            ("chart-1", "oklch(0.905 0.182 98.111)"),
            ("chart-2", "oklch(0.795 0.184 86.047)"),
            ("chart-3", "oklch(0.681 0.162 75.834)"),
            ("chart-4", "oklch(0.554 0.135 66.442)"),
            ("chart-5", "oklch(0.476 0.114 61.907)"),
            ("sidebar-primary", "oklch(0.795 0.184 86.047)"),
            ("sidebar-primary-foreground", "oklch(0.987 0.026 102.212)"),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preset::{FONTS, STYLES};

    #[test]
    fn oklch_reference_vectors_match_within_one_lsb() {
        let cases: &[(&str, [u8; 4])] = &[
            ("oklch(0 0 0)", [0, 0, 0, 255]),
            ("oklch(1 0 0)", [255, 255, 255, 255]),
            ("oklch(0.985 0 0)", [250, 250, 250, 255]),
            ("oklch(0.145 0 0)", [10, 10, 10, 255]),
            ("oklch(0.577 0.245 27.325)", [231, 0, 11, 255]),
            ("oklch(1 0 0 / 10%)", [255, 255, 255, 26]),
            ("oklch(1 0 0 / 15%)", [255, 255, 255, 38]),
            ("oklch(0.7 0.15 220 / 0.5)", [0, 178, 222, 128]),
            ("oklch(100% 0 0 / 100%)", [255, 255, 255, 255]),
            ("oklch(0.7 0.15 220deg / 50%)", [0, 178, 222, 128]),
        ];
        for &(css, expected) in cases {
            let actual = oklch_to_srgb_rgba8(css)
                .unwrap_or_else(|| panic!("expected valid oklch parse for {css}"));
            for ch in 0..4 {
                let diff = actual[ch].abs_diff(expected[ch]);
                assert!(
                    diff <= 1,
                    "channel {ch} mismatch for {css}: actual={actual:?} expected={expected:?}"
                );
            }
        }

        // Invalid syntax rejected cleanly
        assert!(oklch_to_srgb_rgba8("rgb(0, 0, 0)").is_none());
        assert!(oklch_to_srgb_rgba8("oklch(0.5 0.2)").is_none());
        assert!(oklch_to_srgb_rgba8("oklch(0.5 0.2 120 / )").is_none());
        assert!(oklch_to_srgb_rgba8("oklch(0.5 0.2 120 / 10% / 20%)").is_none());
        assert!(oklch_to_srgb_rgba8("0.625rem").is_none());
    }

    #[test]
    fn all_theme_oklch_entries_and_alpha_variants_convert() {
        let mut parsed_count = 0usize;
        let mut alpha_count = 0usize;
        for theme in THEME_DEFS {
            for &(k, v) in theme.light.iter().chain(theme.dark.iter()) {
                if k == "radius" {
                    assert_eq!(v, "0.625rem");
                    continue;
                }
                let rgba = oklch_to_srgb_rgba8(v)
                    .unwrap_or_else(|| panic!("failed to convert {}:{} = {v}", theme.name, k));
                parsed_count += 1;
                if v.contains('/') {
                    alpha_count += 1;
                    assert!(rgba[3] < 255, "alpha entry {v} should have alpha < 255");
                } else {
                    assert_eq!(rgba[3], 255, "opaque entry {v} should have alpha == 255");
                }
            }
        }
        assert_eq!(parsed_count, 809, "all 809 OKLCH entries across 24 themes must convert");
        assert_eq!(alpha_count, 21, "all 21 alpha OKLCH entries across base dark themes must convert");
    }

    #[test]
    fn semantic_palette_resolves_32_slots_for_all_24_themes_light_and_dark() {
        assert_eq!(SemanticToken::COUNT, 32);
        assert_eq!(SemanticToken::ALL.len(), 32);
        for (idx, token) in SemanticToken::ALL.iter().enumerate() {
            assert_eq!(token.index(), idx);
            assert_eq!(SemanticToken::from_css_var_name(token.as_css_var_name()), Some(*token));
        }

        for theme in THEME_DEFS {
            for dark in [false, true] {
                let palette = theme.resolve_palette(dark);
                assert_eq!(palette.is_dark, dark);
                assert_eq!(
                    palette.get(SemanticToken::DestructiveForeground),
                    [250, 250, 250, 255],
                    "DestructiveForeground fallback failed for {} (dark={dark})",
                    theme.name
                );
                // Background & foreground must never be identical
                assert_ne!(
                    palette.get(SemanticToken::Background),
                    palette.get(SemanticToken::Foreground),
                    "background == foreground for {} (dark={dark})",
                    theme.name
                );
            }
        }
    }

    #[test]
    fn catalog_and_style_metadata_invariants() {
        assert_eq!(base_color_names().len(), 7);
        assert_eq!(all_themes().len(), 24);
        assert_eq!(THEME_DEFS.len(), 24);
        assert_eq!(STYLE_METADATA.len(), 8);
        assert_eq!(STYLE_METADATA.len(), STYLES.len());
        for &font in FONTS {
            assert!(!font_css_family(font).is_empty());
            assert!(google_fonts_url(font, "inherit").is_some());
        }
    }
}
