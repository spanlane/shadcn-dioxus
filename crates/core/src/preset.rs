use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Base62 alphabet (`0-9A-Za-z`) used by `shadcn` preset codes.
pub const BASE62_ALPHABET: &[u8; 62] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// Supported preset bases (`radix`, `base`, `aria`).
pub const PRESET_BASES: &[&str] = &["radix", "base", "aria"];

/// Ordered menu color lookup table (4 entries, 3 bits).
pub const MENU_COLORS: &[&str] = &[
    "default",
    "inverted",
    "default-translucent",
    "inverted-translucent",
];

/// Ordered menu accent lookup table (2 entries, 3 bits).
pub const MENU_ACCENTS: &[&str] = &["subtle", "bold"];

/// Ordered radius lookup table (5 entries, 4 bits).
pub const RADII: &[&str] = &["default", "none", "small", "medium", "large"];

/// Ordered body font lookup table (26 entries, 6 bits).
pub const FONTS: &[&str] = &[
    "inter",
    "noto-sans",
    "nunito-sans",
    "figtree",
    "roboto",
    "raleway",
    "dm-sans",
    "public-sans",
    "outfit",
    "jetbrains-mono",
    "geist",
    "geist-mono",
    "lora",
    "merriweather",
    "playfair-display",
    "noto-serif",
    "roboto-slab",
    "oxanium",
    "manrope",
    "space-grotesk",
    "montserrat",
    "ibm-plex-sans",
    "source-sans-3",
    "instrument-sans",
    "eb-garamond",
    "instrument-serif",
];

/// Ordered heading font lookup table (27 entries, 5 bits: `"inherit"` + `FONTS`).
pub const FONT_HEADINGS: &[&str] = &[
    "inherit",
    "inter",
    "noto-sans",
    "nunito-sans",
    "figtree",
    "roboto",
    "raleway",
    "dm-sans",
    "public-sans",
    "outfit",
    "jetbrains-mono",
    "geist",
    "geist-mono",
    "lora",
    "merriweather",
    "playfair-display",
    "noto-serif",
    "roboto-slab",
    "oxanium",
    "manrope",
    "space-grotesk",
    "montserrat",
    "ibm-plex-sans",
    "source-sans-3",
    "instrument-sans",
    "eb-garamond",
    "instrument-serif",
];

/// Ordered icon library lookup table (5 entries, 6 bits).
pub const ICON_LIBRARIES: &[&str] = &["lucide", "hugeicons", "tabler", "phosphor", "remixicon"];

/// Ordered theme lookup table (25 entries, 6 bits).
pub const THEMES: &[&str] = &[
    "neutral", "stone", "zinc", "gray", "amber", "blue", "cyan", "emerald", "fuchsia", "green",
    "indigo", "lime", "orange", "pink", "purple", "red", "rose", "sky", "teal", "violet", "yellow",
    "mauve", "olive", "mist", "taupe",
];

/// Ordered chart color lookup table (25 entries, 6 bits; identical to `THEMES`).
pub const CHART_COLORS: &[&str] = THEMES;

/// Ordered base color lookup table (8 entries, 6 bits).
pub const BASE_COLORS: &[&str] = &[
    "neutral", "stone", "zinc", "gray", "mauve", "olive", "mist", "taupe",
];

/// Ordered style lookup table (8 entries, 6 bits).
pub const STYLES: &[&str] = &[
    "nova", "vega", "maia", "lyra", "mira", "luma", "sera", "rhea",
];

/// V1 chart color compatibility map for base-color themes.
pub const V1_CHART_COLOR_MAP: &[(&str, &str)] = &[
    ("neutral", "blue"),
    ("stone", "lime"),
    ("zinc", "amber"),
    ("mauve", "emerald"),
    ("olive", "violet"),
    ("mist", "rose"),
    ("taupe", "cyan"),
];

/// Looks up the V1 compatibility chart color for a base-color theme name.
pub fn v1_chart_color_for_base(base_color: &str) -> Option<&'static str> {
    V1_CHART_COLOR_MAP
        .iter()
        .find_map(|&(k, v)| (k == base_color).then_some(v))
}

/// Returns `true` if `value` is a recognized preset base (`radix`, `base`, `aria`).
pub fn is_preset_base(value: &str) -> bool {
    PRESET_BASES.contains(&value)
}

/// Splits a prefixed preset style such as `"radix-nova"` into `(Some("radix"), Some("nova"))`.
pub fn parse_preset_style(style: Option<&str>) -> (Option<&'static str>, Option<&str>) {
    let Some(style) = style else {
        return (None, None);
    };
    for &base in PRESET_BASES {
        if let Some(rest) = style
            .strip_prefix(base)
            .and_then(|s| s.strip_prefix('-'))
        {
            return (Some(base), Some(rest));
        }
    }
    (None, Some(style))
}

/// Bit-packed design system preset configuration (V1 40-bit & V2 51-bit).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct PresetConfig {
    pub style: String,
    pub base_color: String,
    pub theme: String,
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub chart_color: Option<String>,
    pub icon_library: String,
    pub font: String,
    pub font_heading: String,
    pub radius: String,
    pub menu_accent: String,
    pub menu_color: String,
}

impl Default for PresetConfig {
    fn default() -> Self {
        Self {
            style: STYLES[0].to_string(),
            base_color: BASE_COLORS[0].to_string(),
            theme: THEMES[0].to_string(),
            chart_color: Some(CHART_COLORS[0].to_string()),
            icon_library: ICON_LIBRARIES[0].to_string(),
            font: FONTS[0].to_string(),
            font_heading: FONT_HEADINGS[0].to_string(),
            radius: RADII[0].to_string(),
            menu_accent: MENU_ACCENTS[0].to_string(),
            menu_color: MENU_COLORS[0].to_string(),
        }
    }
}

/// Encodes a non-negative integer into Base62 (`0-9A-Za-z`).
pub fn to_base62(mut num: u64) -> String {
    if num == 0 {
        return "0".to_string();
    }
    let mut buf = Vec::with_capacity(11);
    while num > 0 {
        buf.push(BASE62_ALPHABET[(num % 62) as usize]);
        num /= 62;
    }
    buf.reverse();
    String::from_utf8(buf).expect("BASE62_ALPHABET is valid ASCII")
}

/// Decodes a Base62 (`0-9A-Za-z`) string into `u64`, returning `None` on invalid chars or overflow.
pub fn from_base62(input: &str) -> Option<u64> {
    if input.is_empty() {
        return None;
    }
    let mut result: u64 = 0;
    for &b in input.as_bytes() {
        let digit = base62_digit(b)?;
        result = result.checked_mul(62)?.checked_add(digit as u64)?;
    }
    Some(result)
}

/// Returns `true` if `value` is a syntactically valid V1 (`a*`) or V2 (`b*`) preset code.
pub fn is_preset_code(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 2 || bytes.len() > 10 {
        return false;
    }
    if !matches!(bytes[0], b'a' | b'b') {
        return false;
    }
    bytes[1..].iter().all(|&b| base62_digit(b).is_some())
}

/// Returns `true` if `code` decodes into a valid `PresetConfig`.
pub fn is_valid_preset(code: &str) -> bool {
    decode_preset(code).is_some()
}

/// Encodes a `PresetConfig` into a V2 (`"b"`) 51-bit Base62 preset code.
pub fn encode_preset(config: &PresetConfig) -> String {
    let mut bits: u64 = 0;
    bits |= lookup_index(MENU_COLORS, &config.menu_color) << 0;
    bits |= lookup_index(MENU_ACCENTS, &config.menu_accent) << 3;
    bits |= lookup_index(RADII, &config.radius) << 6;
    bits |= lookup_index(FONTS, &config.font) << 10;
    bits |= lookup_index(ICON_LIBRARIES, &config.icon_library) << 16;
    bits |= lookup_index(THEMES, &config.theme) << 22;
    bits |= lookup_index(BASE_COLORS, &config.base_color) << 28;
    bits |= lookup_index(STYLES, &config.style) << 34;
    let chart_color = config.chart_color.as_deref().unwrap_or(CHART_COLORS[0]);
    bits |= lookup_index(CHART_COLORS, chart_color) << 40;
    bits |= lookup_index(FONT_HEADINGS, &config.font_heading) << 46;

    format!("b{}", to_base62(bits))
}

/// Decodes a V1 (`"a"`, 40-bit) or V2 (`"b"`, 51-bit) Base62 preset code.
///
/// Out-of-range bit indices fall back to index `0` of the corresponding lookup table.
pub fn decode_preset(code: &str) -> Option<PresetConfig> {
    let bytes = code.as_bytes();
    if bytes.len() < 2 {
        return None;
    }

    let version = bytes[0];
    if !matches!(version, b'a' | b'b') {
        return None;
    }

    let bits = from_base62(&code[1..])?;

    let menu_color = decode_field(bits, 0, 3, MENU_COLORS);
    let menu_accent = decode_field(bits, 3, 3, MENU_ACCENTS);
    let radius = decode_field(bits, 6, 4, RADII);
    let font = decode_field(bits, 10, 6, FONTS);
    let icon_library = decode_field(bits, 16, 6, ICON_LIBRARIES);
    let theme = decode_field(bits, 22, 6, THEMES);
    let base_color = decode_field(bits, 28, 6, BASE_COLORS);
    let style = decode_field(bits, 34, 6, STYLES);

    let (chart_color, font_heading) = if version == b'a' {
        (None, "inherit".to_string())
    } else {
        (
            Some(decode_field(bits, 40, 6, CHART_COLORS)),
            decode_field(bits, 46, 5, FONT_HEADINGS),
        )
    };

    Some(PresetConfig {
        style,
        base_color,
        theme,
        chart_color,
        icon_library,
        font,
        font_heading,
        radius,
        menu_accent,
        menu_color,
    })
}

fn base62_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'Z' => Some(b - b'A' + 10),
        b'a'..=b'z' => Some(b - b'a' + 36),
        _ => None,
    }
}

fn lookup_index(table: &[&str], value: &str) -> u64 {
    table.iter().position(|&v| v == value).unwrap_or(0) as u64
}

fn decode_field(bits: u64, offset: u32, width: u32, table: &[&str]) -> String {
    let mask = (1u64 << width) - 1;
    let idx = ((bits >> offset) & mask) as usize;
    table.get(idx).copied().unwrap_or(table[0]).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_v1_and_v2_roundtrip_and_fallbacks() {
        for code in ["b0", "b4rvdY0k5R", "b4xFeBLg4O", "b4DyUxJfIn"] {
            assert!(is_preset_code(code), "expected valid preset code: {code}");
            let decoded = decode_preset(code).expect("decode V2 preset");
            assert_eq!(encode_preset(&decoded), code);
        }

        let b0 = decode_preset("b0").unwrap();
        assert_eq!(b0, PresetConfig::default());

        for code in ["a0", "aurkBCL"] {
            assert!(is_preset_code(code));
            let decoded = decode_preset(code).expect("decode V1 preset");
            assert_eq!(decoded.chart_color, None);
            assert_eq!(decoded.font_heading, "inherit");
        }

        assert_eq!(v1_chart_color_for_base("neutral"), Some("blue"));
        assert_eq!(v1_chart_color_for_base("taupe"), Some("cyan"));
        assert_eq!(v1_chart_color_for_base("blue"), None);

        let fallback = decode_preset("b7").unwrap();
        assert_eq!(fallback.menu_color, "default");

        assert!(!is_preset_code(""));
        assert!(!is_preset_code("b"));
        assert!(!is_preset_code("c0"));
        assert!(decode_preset("c123").is_none());
        assert!(decode_preset("b!@#").is_none());
    }
}
