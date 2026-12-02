use std::process::Command;

use anyhow::{Context, Result, anyhow, bail};
use serde::Serialize;
use shadcn_dioxus_schema::preset::{
    BASE_COLORS, CHART_COLORS, FONT_HEADINGS, FONTS, ICON_LIBRARIES, MENU_ACCENTS, MENU_COLORS,
    RADII, STYLES, THEMES,
};
use shadcn_dioxus_schema::{
    PresetConfig, ResolvedThemeVars, decode_preset, encode_preset, google_fonts_url,
    resolve_theme_vars, v1_chart_color_for_base,
};

use crate::cli::{
    PresetArgs, PresetCommand, PresetDecodeArgs, PresetEncodeArgs, PresetOpenArgs,
    PresetResolveArgs, PresetUrlArgs, PresetUrlFormat,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PresetDecodeOutput {
    code: String,
    version: &'static str,
    canonical_code: String,
    derived: Vec<String>,
    url: String,
    style: String,
    base_color: String,
    theme: String,
    chart_color: String,
    icon_library: String,
    font: String,
    font_heading: String,
    radius: String,
    menu_accent: String,
    menu_color: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PresetResolveOutput {
    code: String,
    config: PresetConfig,
    css_vars: ResolvedThemeVars,
    google_fonts_url: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PresetEncodeOutput {
    code: String,
    config: PresetConfig,
}

/// Executes `shadcn-dioxus preset <subcommand>`.
pub fn run(args: PresetArgs) -> Result<()> {
    match args.command {
        PresetCommand::Decode(sub) => run_decode(sub),
        PresetCommand::Resolve(sub) => run_resolve(sub),
        PresetCommand::Encode(sub) => run_encode(sub),
        PresetCommand::Url(sub) => run_url(sub),
        PresetCommand::Open(sub) => run_open(sub),
    }
}

fn run_decode(args: PresetDecodeArgs) -> Result<()> {
    let mut cfg = decode_preset(&args.code)
        .ok_or_else(|| anyhow!("invalid preset code `{}`", args.code))?;

    let is_v1 = args.code.starts_with('a');
    let version = if is_v1 { "v1" } else { "v2" };
    let mut derived = Vec::new();

    let chart_color = if is_v1 {
        let canonical_base = if cfg.base_color == "gray" {
            "neutral"
        } else {
            cfg.base_color.as_str()
        };
        let derived_chart = v1_chart_color_for_base(&cfg.base_color)
            .or_else(|| v1_chart_color_for_base(canonical_base))
            .unwrap_or(&cfg.theme)
            .to_string();
        cfg.chart_color = Some(derived_chart.clone());
        derived.push("chartColor".to_string());
        derived_chart
    } else {
        cfg.chart_color
            .clone()
            .unwrap_or_else(|| cfg.theme.clone())
    };

    let canonical_code = encode_preset(&cfg);
    let base = args.base_url.trim_end_matches('/');
    let url = format!("{base}/create?preset={canonical_code}");

    let output = PresetDecodeOutput {
        code: args.code,
        version,
        canonical_code,
        derived,
        url,
        style: cfg.style,
        base_color: cfg.base_color,
        theme: cfg.theme,
        chart_color,
        icon_library: cfg.icon_library,
        font: cfg.font,
        font_heading: cfg.font_heading,
        radius: cfg.radius,
        menu_accent: cfg.menu_accent,
        menu_color: cfg.menu_color,
    };

    if args.json {
        let json =
            serde_json::to_string_pretty(&output).context("failed to serialize decoded preset")?;
        println!("{json}");
        return Ok(());
    }

    println!("Preset {}", output.code);
    println!("  version:       {}", output.version);
    println!("  canonicalCode: {}", output.canonical_code);
    println!("  style:         {}", output.style);
    println!("  baseColor:     {}", output.base_color);
    println!("  theme:         {}", output.theme);
    println!("  chartColor:    {}", output.chart_color);
    println!("  iconLibrary:   {}", output.icon_library);
    println!("  font:          {}", output.font);
    println!("  fontHeading:   {}", output.font_heading);
    println!("  radius:        {}", output.radius);
    println!("  menuAccent:    {}", output.menu_accent);
    println!("  menuColor:     {}", output.menu_color);
    if !output.derived.is_empty() {
        println!("  derived:       {}", output.derived.join(", "));
    }
    println!("  url:           {}", output.url);

    Ok(())
}

fn run_resolve(args: PresetResolveArgs) -> Result<()> {
    let cfg = decode_preset(&args.code)
        .ok_or_else(|| anyhow!("invalid preset code `{}`", args.code))?;
    let css_vars = resolve_theme_vars(&cfg);
    let google_fonts = google_fonts_url(&cfg.font, &cfg.font_heading);

    if args.json {
        let output = PresetResolveOutput {
            code: args.code,
            config: cfg,
            css_vars,
            google_fonts_url: google_fonts,
        };
        let json =
            serde_json::to_string_pretty(&output).context("failed to serialize resolved preset")?;
        println!("{json}");
        return Ok(());
    }

    println!("Resolved preset {}", args.code);
    if let Some(url) = &google_fonts {
        println!("  googleFontsUrl: {url}");
    }
    println!("  @theme inline ({} var(s)):", css_vars.theme.len());
    for (k, v) in &css_vars.theme {
        println!("    {k}: {v};");
    }
    println!("  :root ({} var(s)):", css_vars.light.len());
    for (k, v) in &css_vars.light {
        println!("    --{k}: {v};");
    }
    println!("  .dark ({} var(s)):", css_vars.dark.len());
    for (k, v) in &css_vars.dark {
        println!("    --{k}: {v};");
    }

    Ok(())
}

fn run_encode(args: PresetEncodeArgs) -> Result<()> {
    let defaults = PresetConfig::default();

    let style = validate_optional("--style", args.style.as_deref(), STYLES, &defaults.style)?;
    let base_color = validate_optional(
        "--base-color",
        args.base_color.as_deref(),
        BASE_COLORS,
        &defaults.base_color,
    )?;
    let theme = validate_optional("--theme", args.theme.as_deref(), THEMES, &defaults.theme)?;
    let default_chart = defaults
        .chart_color
        .as_deref()
        .unwrap_or(CHART_COLORS[0]);
    let chart_color = validate_optional(
        "--chart-color",
        args.chart_color.as_deref(),
        CHART_COLORS,
        default_chart,
    )?;
    let icon_library = validate_optional(
        "--icon-library",
        args.icon_library.as_deref(),
        ICON_LIBRARIES,
        &defaults.icon_library,
    )?;
    let font = validate_optional("--font", args.font.as_deref(), FONTS, &defaults.font)?;
    let font_heading = validate_optional(
        "--font-heading",
        args.font_heading.as_deref(),
        FONT_HEADINGS,
        &defaults.font_heading,
    )?;
    let radius = validate_optional("--radius", args.radius.as_deref(), RADII, &defaults.radius)?;
    let menu_accent = validate_optional(
        "--menu-accent",
        args.menu_accent.as_deref(),
        MENU_ACCENTS,
        &defaults.menu_accent,
    )?;
    let menu_color = validate_optional(
        "--menu-color",
        args.menu_color.as_deref(),
        MENU_COLORS,
        &defaults.menu_color,
    )?;

    let config = PresetConfig {
        style,
        base_color,
        theme,
        chart_color: Some(chart_color),
        icon_library,
        font,
        font_heading,
        radius,
        menu_accent,
        menu_color,
    };

    let code = encode_preset(&config);

    if args.json {
        let output = PresetEncodeOutput { code, config };
        let json =
            serde_json::to_string_pretty(&output).context("failed to serialize encoded preset")?;
        println!("{json}");
    } else {
        println!("{code}");
    }

    Ok(())
}

fn run_url(args: PresetUrlArgs) -> Result<()> {
    if decode_preset(&args.code).is_none() {
        bail!("invalid preset code `{}`", args.code);
    }

    let base = args.base_url.trim_end_matches('/');
    let url = match args.format {
        PresetUrlFormat::Studio => format!("{base}/create?preset={}", args.code),
        PresetUrlFormat::Init => format!("{base}/init?preset={}", args.code),
        PresetUrlFormat::Md => format!("{base}/init.md?preset={}", args.code),
    };
    println!("{url}");
    Ok(())
}

fn run_open(args: PresetOpenArgs) -> Result<()> {
    if decode_preset(&args.code).is_none() {
        bail!("invalid preset code `{}`", args.code);
    }

    let base = args.base_url.trim_end_matches('/');
    let url = format!("{base}/create?preset={}", args.code);
    println!("{url}");

    if !args.print_only {
        spawn_browser(&url)?;
    }

    Ok(())
}

fn validate_optional(
    flag: &str,
    provided: Option<&str>,
    allowed: &[&str],
    default: &str,
) -> Result<String> {
    match provided {
        None => Ok(default.to_string()),
        Some(raw) => {
            let value = raw.trim();
            if allowed.contains(&value) {
                Ok(value.to_string())
            } else {
                bail!(
                    "invalid value `{value}` for {flag} (expected one of: {})",
                    allowed.join(", ")
                );
            }
        }
    }
}

fn spawn_browser(url: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(url);
        c
    };

    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };

    cmd.spawn()
        .with_context(|| format!("failed to open browser for `{url}`"))?;
    Ok(())
}
