use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Copy, ExternalLink};
use shadcn_dioxus::icons::{CircleCheck, TriangleAlert};
use shadcn_dioxus::{
    Alert, AlertDescription, AlertTitle, AlertVariant, Badge, BadgeVariant, Button, ButtonSize,
    ButtonVariant, Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader,
    CardTitle, Input, Label, Progress, Slider, SliderValue, Switch, Tabs, TabsContent, TabsList,
    TabsTrigger,
};
use shadcn_dioxus_schema::{
    FONTS, FONT_HEADINGS, ICON_LIBRARIES, MENU_ACCENTS, MENU_COLORS, PresetConfig, RADII,
    STYLE_METADATA, all_themes, base_color_names,
};

use crate::components::PageHead;
use crate::design_system::{PresetScope, copy_text_to_clipboard, use_design_system};

const INITIAL_LCG_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

fn lcg_next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

fn lcg_index(state: &mut u64, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    ((lcg_next(state) >> 32) as usize) % len
}

fn format_token_label(token: &str) -> String {
    if token == "inherit" {
        return "Inherit (Body Font)".to_string();
    }
    token
        .split('-')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn theme_swatch_var(theme_name: &str, var_key: &str) -> &'static str {
    all_themes()
        .iter()
        .find(|t| t.name == theme_name)
        .and_then(|t| {
            t.light
                .iter()
                .find(|&&(k, _)| k == var_key)
                .map(|&(_, v)| v)
        })
        .unwrap_or("oklch(0.556 0 0)")
}

/// Interactive Preset Studio at `/create`.
#[component]
pub fn Create() -> Element {
    let mut ds = use_design_system();
    let mut lcg_seed = use_signal(|| INITIAL_LCG_SEED);
    let mut copied_slot = use_signal(|| Option::<&'static str>::None);
    let mut copy_seq = use_signal(|| 0u64);

    // Interactive preview state
    let mut notifications_enabled = use_signal(|| true);
    let mut completion = use_signal(|| 68.0_f64);
    let mut preview_email = use_signal(|| "dev@shadcn-dioxus.com".to_string());

    let cfg = ds.current();
    let code = ds.code();
    let canonical_base = if cfg.base_color == "gray" {
        "neutral"
    } else {
        cfg.base_color.as_str()
    };
    let active_chart_color = cfg
        .chart_color
        .as_deref()
        .or_else(|| shadcn_dioxus_schema::v1_chart_color_for_base(&cfg.base_color))
        .or_else(|| shadcn_dioxus_schema::v1_chart_color_for_base(canonical_base))
        .unwrap_or(cfg.theme.as_str())
        .to_string();

    let cli_preset_cmd = format!("shadcn-dioxus init --preset {code}");
    let cli_url_cmd = format!(
        "shadcn-dioxus init {}/init?preset={code}",
        crate::docs_data::SITE_ORIGIN
    );
    let preview_href = format!("/preview/button-demo?preset={code}");
    let current_copied = copied_slot();

    let cli_preset_for_copy = cli_preset_cmd.clone();
    let cli_url_for_copy = cli_url_cmd.clone();

    let on_randomize = move |_| {
        let mut seed = lcg_seed();
        let base_colors = base_color_names();
        let themes = all_themes();

        let next = PresetConfig {
            style: STYLE_METADATA[lcg_index(&mut seed, STYLE_METADATA.len())]
                .name
                .to_string(),
            base_color: base_colors[lcg_index(&mut seed, base_colors.len())].to_string(),
            theme: themes[lcg_index(&mut seed, themes.len())].name.to_string(),
            chart_color: Some(themes[lcg_index(&mut seed, themes.len())].name.to_string()),
            font: FONTS[lcg_index(&mut seed, FONTS.len())].to_string(),
            font_heading: FONT_HEADINGS[lcg_index(&mut seed, FONT_HEADINGS.len())].to_string(),
            radius: RADII[lcg_index(&mut seed, RADII.len())].to_string(),
            menu_color: MENU_COLORS[lcg_index(&mut seed, MENU_COLORS.len())].to_string(),
            menu_accent: MENU_ACCENTS[lcg_index(&mut seed, MENU_ACCENTS.len())].to_string(),
            icon_library: ICON_LIBRARIES[lcg_index(&mut seed, ICON_LIBRARIES.len())].to_string(),
        };
        lcg_seed.set(seed);
        ds.set(next.clone());
        ds.sync_url(&next);
    };

    let on_reset = move |_| {
        ds.reset();
        let default_cfg = PresetConfig::default();
        ds.sync_url(&default_cfg);
    };

    let completion_pct = completion();

    rsx! {
        PageHead {
            title: "Create — shadcn-dioxus".to_string(),
            description: "Interactive Preset Studio for shadcn-dioxus styles, themes, fonts, and radii.".to_string(),
            canonical_path: Some("/create".to_string()),
        }
        PresetScope {
            portal_id: "preset-portal",
            class: "flex min-h-0 flex-1 flex-col",
            div {
                "data-slot": "designer",
                class: "min-h-0 flex-1 overflow-y-auto",
            div {
                class: "container-wrapper py-8",
                div {
                    class: "container",
                    div {
                        class: "min-w-0 space-y-8",

            // Top Studio Header & Toolbar
            header {
                class: "space-y-5 border-b border-border pb-6",
                div {
                    class: "flex flex-col justify-between gap-4 xl:flex-row xl:items-end",
                    div {
                        class: "space-y-1.5",
                        div {
                            class: "flex flex-wrap items-center gap-2.5",
                            h1 {
                                class: "text-3xl font-semibold tracking-tight text-foreground sm:text-4xl",
                                "Create Preset"
                            }
                            span {
                                class: "inline-flex items-center rounded-md border border-border bg-muted px-2.5 py-0.5 font-mono text-xs font-semibold text-foreground",
                                "data-preset-code": "{code}",
                                "{code}"
                            }
                        }
                        p {
                            class: "max-w-2xl text-sm leading-6 text-muted-foreground",
                            "Configure all V2 design system axes in real time. Every selection updates the live preview and URL preset code with zero page reload."
                        }
                    }

                    div {
                        class: "flex flex-wrap items-center gap-2",
                        button {
                            r#type: "button",
                            "data-action": "randomize",
                            onclick: on_randomize,
                            class: "inline-flex h-9 items-center gap-1.5 rounded-md border border-input bg-card px-3.5 text-xs font-medium text-foreground shadow-xs transition-colors hover:bg-accent hover:text-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Randomize"
                        }
                        button {
                            r#type: "button",
                            "data-action": "reset",
                            onclick: on_reset,
                            class: "inline-flex h-9 items-center gap-1.5 rounded-md border border-input bg-card px-3.5 text-xs font-medium text-muted-foreground shadow-xs transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Reset"
                        }
                        a {
                            href: "{preview_href}",
                            target: "_blank",
                            rel: "noreferrer",
                            class: "inline-flex h-9 items-center gap-1.5 rounded-md bg-primary px-3.5 text-xs font-semibold text-primary-foreground shadow-xs transition-opacity hover:opacity-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            span { "Open Full Preview" }
                            ExternalLink { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                        }
                    }
                }

                // Copyable CLI commands
                div {
                    class: "grid grid-cols-1 gap-3 xl:grid-cols-2",
                    div {
                        class: "flex items-center justify-between gap-2 rounded-lg border border-border bg-muted/40 px-3.5 py-2",
                        code {
                            class: "truncate font-mono text-xs text-foreground",
                            "{cli_preset_cmd}"
                        }
                        button {
                            r#type: "button",
                            onclick: move |_| {
                                copy_text_to_clipboard(&cli_preset_for_copy);
                                let next_seq = copy_seq().wrapping_add(1);
                                copy_seq.set(next_seq);
                                copied_slot.set(Some("preset"));
                                schedule_copied_slot_reset(copied_slot, copy_seq, next_seq);
                            },
                            class: "inline-flex h-7 shrink-0 items-center gap-1.5 rounded-md border border-input bg-background px-2.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground",
                            if current_copied == Some("preset") {
                                Check { class: "h-3.5 w-3.5 text-foreground", "aria-hidden": "true" }
                                span { "Copied" }
                            } else {
                                Copy { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                span { "Copy CLI" }
                            }
                        }
                    }
                    div {
                        class: "flex items-center justify-between gap-2 rounded-lg border border-border bg-muted/40 px-3.5 py-2",
                        code {
                            class: "truncate font-mono text-xs text-foreground",
                            "{cli_url_cmd}"
                        }
                        button {
                            r#type: "button",
                            onclick: move |_| {
                                copy_text_to_clipboard(&cli_url_for_copy);
                                let next_seq = copy_seq().wrapping_add(1);
                                copy_seq.set(next_seq);
                                copied_slot.set(Some("url"));
                                schedule_copied_slot_reset(copied_slot, copy_seq, next_seq);
                            },
                            class: "inline-flex h-7 shrink-0 items-center gap-1.5 rounded-md border border-input bg-background px-2.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground",
                            if current_copied == Some("url") {
                                Check { class: "h-3.5 w-3.5 text-foreground", "aria-hidden": "true" }
                                span { "Copied" }
                            } else {
                                Copy { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                span { "Copy URL" }
                            }
                        }
                    }
                }
            }

            // Main 2-column Studio Body: Controls + Live Preview Surface
            div {
                class: "grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,400px)_minmax(0,1fr)]",

                // Left Column: All 10 V2 PresetConfig Axes
                aside {
                    aria_label: "Preset configuration controls",
                    class: "space-y-6",

                    // 1. Style (8 via STYLE_METADATA)
                    section {
                        class: "space-y-2.5 rounded-lg border border-border bg-card p-4",
                        div {
                            class: "flex items-center justify-between",
                            h2 { class: "text-sm font-semibold text-foreground", "Style" }
                            span { class: "font-mono text-xs text-muted-foreground", "{cfg.style}" }
                        }
                        div {
                            class: "grid grid-cols-2 gap-2",
                            for meta in STYLE_METADATA.iter() {
                                {
                                    let selected = cfg.style == meta.name;
                                    let style_name = meta.name;
                                    let cls = if selected {
                                        "flex flex-col items-start rounded-md border border-primary bg-primary/5 p-2.5 text-left ring-1 ring-primary transition-colors"
                                    } else {
                                        "flex flex-col items-start rounded-md border border-border bg-background p-2.5 text-left transition-colors hover:bg-accent/50"
                                    };
                                    rsx! {
                                        button {
                                            key: "{meta.name}",
                                            r#type: "button",
                                            class: "{cls}",
                                            "aria-pressed": "{selected}",
                                            "data-axis": "style",
                                            "data-value": "{meta.name}",
                                            onclick: move |_| {
                                                let mut next = ds.current();
                                                next.style = style_name.to_string();
                                                ds.set(next.clone());
                                                ds.sync_url(&next);
                                            },
                                            span { class: "text-xs font-semibold text-foreground", "{meta.label}" }
                                            span { class: "mt-0.5 line-clamp-1 text-[11px] text-muted-foreground", "{meta.description}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // 2. Base Color (7 via base_color_names())
                    section {
                        class: "space-y-2.5 rounded-lg border border-border bg-card p-4",
                        div {
                            class: "flex items-center justify-between",
                            h2 { class: "text-sm font-semibold text-foreground", "Base Color" }
                            span { class: "font-mono text-xs text-muted-foreground", "{cfg.base_color}" }
                        }
                        div {
                            class: "flex flex-wrap gap-1.5",
                            for base in base_color_names().iter().copied() {
                                {
                                    let selected = cfg.base_color == base;
                                    let swatch = theme_swatch_var(base, "primary");
                                    let cls = pill_button_class(selected);
                                    rsx! {
                                        button {
                                            key: "{base}",
                                            r#type: "button",
                                            class: "{cls}",
                                            "aria-pressed": "{selected}",
                                            "data-axis": "base-color",
                                            "data-value": "{base}",
                                            onclick: move |_| {
                                                let mut next = ds.current();
                                                next.base_color = base.to_string();
                                                ds.set(next.clone());
                                                ds.sync_url(&next);
                                            },
                                            span {
                                                class: "h-3 w-3 rounded-full border border-black/15 dark:border-white/20",
                                                style: "background-color: {swatch};",
                                                "aria-hidden": "true",
                                            }
                                            span { "{format_token_label(base)}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // 3. Theme (24 via all_themes())
                    section {
                        class: "space-y-2.5 rounded-lg border border-border bg-card p-4",
                        div {
                            class: "flex items-center justify-between",
                            h2 { class: "text-sm font-semibold text-foreground", "Theme" }
                            span { class: "font-mono text-xs text-muted-foreground", "{cfg.theme}" }
                        }
                        div {
                            class: "flex flex-wrap gap-1.5",
                            for theme in all_themes().iter() {
                                {
                                    let selected = cfg.theme == theme.name;
                                    let theme_name = theme.name;
                                    let swatch = theme_swatch_var(theme.name, "primary");
                                    let cls = pill_button_class(selected);
                                    rsx! {
                                        button {
                                            key: "{theme.name}",
                                            r#type: "button",
                                            class: "{cls}",
                                            "aria-pressed": "{selected}",
                                            "data-axis": "theme",
                                            "data-value": "{theme.name}",
                                            onclick: move |_| {
                                                let mut next = ds.current();
                                                next.theme = theme_name.to_string();
                                                ds.set(next.clone());
                                                ds.sync_url(&next);
                                            },
                                            span {
                                                class: "h-3 w-3 rounded-full border border-black/15 dark:border-white/20",
                                                style: "background-color: {swatch};",
                                                "aria-hidden": "true",
                                            }
                                            span { "{theme.title}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // 4. Chart Color (24 via all_themes())
                    section {
                        class: "space-y-2.5 rounded-lg border border-border bg-card p-4",
                        div {
                            class: "flex items-center justify-between",
                            h2 { class: "text-sm font-semibold text-foreground", "Chart Color" }
                            span { class: "font-mono text-xs text-muted-foreground", "{active_chart_color}" }
                        }
                        div {
                            class: "flex flex-wrap gap-1.5",
                            for theme in all_themes().iter() {
                                {
                                    let selected = active_chart_color == theme.name;
                                    let chart_name = theme.name;
                                    let swatch = theme_swatch_var(theme.name, "chart-1");
                                    let cls = pill_button_class(selected);
                                    rsx! {
                                        button {
                                            key: "{theme.name}",
                                            r#type: "button",
                                            class: "{cls}",
                                            "aria-pressed": "{selected}",
                                            "data-axis": "chart-color",
                                            "data-value": "{theme.name}",
                                            onclick: move |_| {
                                                let mut next = ds.current();
                                                next.chart_color = Some(chart_name.to_string());
                                                ds.set(next.clone());
                                                ds.sync_url(&next);
                                            },
                                            span {
                                                class: "h-3 w-3 rounded-full border border-black/15 dark:border-white/20",
                                                style: "background-color: {swatch};",
                                                "aria-hidden": "true",
                                            }
                                            span { "{theme.title}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // 5 & 6. Body Font (26) + Heading Font (27)
                    section {
                        class: "space-y-4 rounded-lg border border-border bg-card p-4",
                        div {
                            class: "space-y-1.5",
                            div {
                                class: "flex items-center justify-between",
                                label {
                                    r#for: "studio-body-font",
                                    class: "text-sm font-semibold text-foreground",
                                    "Body Font"
                                }
                                span { class: "font-mono text-xs text-muted-foreground", "{cfg.font}" }
                            }
                            select {
                                id: "studio-body-font",
                                "data-axis": "font",
                                value: "{cfg.font}",
                                class: "h-9 w-full rounded-md border border-input bg-background px-3 text-xs font-medium text-foreground shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                                onchange: move |evt| {
                                    let val = evt.value();
                                    let mut next = ds.current();
                                    next.font = val;
                                    ds.set(next.clone());
                                    ds.sync_url(&next);
                                },
                                for font_name in FONTS.iter().copied() {
                                    option {
                                        key: "{font_name}",
                                        value: "{font_name}",
                                        selected: cfg.font == font_name,
                                        "{format_token_label(font_name)}"
                                    }
                                }
                            }
                        }

                        div {
                            class: "space-y-1.5",
                            div {
                                class: "flex items-center justify-between",
                                label {
                                    r#for: "studio-heading-font",
                                    class: "text-sm font-semibold text-foreground",
                                    "Heading Font"
                                }
                                span { class: "font-mono text-xs text-muted-foreground", "{cfg.font_heading}" }
                            }
                            select {
                                id: "studio-heading-font",
                                "data-axis": "font-heading",
                                value: "{cfg.font_heading}",
                                class: "h-9 w-full rounded-md border border-input bg-background px-3 text-xs font-medium text-foreground shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                                onchange: move |evt| {
                                    let val = evt.value();
                                    let mut next = ds.current();
                                    next.font_heading = val;
                                    ds.set(next.clone());
                                    ds.sync_url(&next);
                                },
                                for heading_name in FONT_HEADINGS.iter().copied() {
                                    option {
                                        key: "{heading_name}",
                                        value: "{heading_name}",
                                        selected: cfg.font_heading == heading_name,
                                        "{format_token_label(heading_name)}"
                                    }
                                }
                            }
                        }
                    }

                    // 7. Radius (5 via RADII)
                    section {
                        class: "space-y-2.5 rounded-lg border border-border bg-card p-4",
                        div {
                            class: "flex items-center justify-between",
                            h2 { class: "text-sm font-semibold text-foreground", "Radius" }
                            span { class: "font-mono text-xs text-muted-foreground", "{cfg.radius}" }
                        }
                        div {
                            class: "grid grid-cols-5 gap-1.5",
                            for r in RADII.iter().copied() {
                                {
                                    let selected = cfg.radius == r;
                                    let cls = segment_button_class(selected);
                                    rsx! {
                                        button {
                                            key: "{r}",
                                            r#type: "button",
                                            class: "{cls}",
                                            "aria-pressed": "{selected}",
                                            "data-axis": "radius",
                                            "data-value": "{r}",
                                            onclick: move |_| {
                                                let mut next = ds.current();
                                                next.radius = r.to_string();
                                                ds.set(next.clone());
                                                ds.sync_url(&next);
                                            },
                                            "{format_token_label(r)}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // 8 & 9. Menu Color (4) + Menu Accent (2)
                    section {
                        class: "space-y-4 rounded-lg border border-border bg-card p-4",
                        div {
                            class: "space-y-2",
                            div {
                                class: "flex items-center justify-between",
                                h2 { class: "text-sm font-semibold text-foreground", "Menu Color" }
                                span { class: "font-mono text-xs text-muted-foreground", "{cfg.menu_color}" }
                            }
                            div {
                                class: "grid grid-cols-2 gap-1.5",
                                for mc in MENU_COLORS.iter().copied() {
                                    {
                                        let selected = cfg.menu_color == mc;
                                        let cls = segment_button_class(selected);
                                        rsx! {
                                            button {
                                                key: "{mc}",
                                                r#type: "button",
                                                class: "{cls}",
                                                "aria-pressed": "{selected}",
                                                "data-axis": "menu-color",
                                                "data-value": "{mc}",
                                                onclick: move |_| {
                                                    let mut next = ds.current();
                                                    next.menu_color = mc.to_string();
                                                    ds.set(next.clone());
                                                    ds.sync_url(&next);
                                                },
                                                "{format_token_label(mc)}"
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div {
                            class: "space-y-2",
                            div {
                                class: "flex items-center justify-between",
                                h2 { class: "text-sm font-semibold text-foreground", "Menu Accent" }
                                span { class: "font-mono text-xs text-muted-foreground", "{cfg.menu_accent}" }
                            }
                            div {
                                class: "grid grid-cols-2 gap-1.5",
                                for ma in MENU_ACCENTS.iter().copied() {
                                    {
                                        let selected = cfg.menu_accent == ma;
                                        let cls = segment_button_class(selected);
                                        rsx! {
                                            button {
                                                key: "{ma}",
                                                r#type: "button",
                                                class: "{cls}",
                                                "aria-pressed": "{selected}",
                                                "data-axis": "menu-accent",
                                                "data-value": "{ma}",
                                                onclick: move |_| {
                                                    let mut next = ds.current();
                                                    next.menu_accent = ma.to_string();
                                                    ds.set(next.clone());
                                                    ds.sync_url(&next);
                                                },
                                                "{format_token_label(ma)}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // 10. Icon Library (5 via ICON_LIBRARIES)
                    section {
                        class: "space-y-2.5 rounded-lg border border-border bg-card p-4",
                        div {
                            class: "flex items-center justify-between",
                            h2 { class: "text-sm font-semibold text-foreground", "Icon Library" }
                            span { class: "font-mono text-xs text-muted-foreground", "{cfg.icon_library}" }
                        }
                        div {
                            class: "flex flex-wrap gap-1.5",
                            for icon_lib in ICON_LIBRARIES.iter().copied() {
                                {
                                    let selected = cfg.icon_library == icon_lib;
                                    let cls = pill_button_class(selected);
                                    rsx! {
                                        button {
                                            key: "{icon_lib}",
                                            r#type: "button",
                                            class: "{cls}",
                                            "aria-pressed": "{selected}",
                                            "data-axis": "icon-library",
                                            "data-value": "{icon_lib}",
                                            onclick: move |_| {
                                                let mut next = ds.current();
                                                next.icon_library = icon_lib.to_string();
                                                ds.set(next.clone());
                                                ds.sync_url(&next);
                                            },
                                            "{format_token_label(icon_lib)}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Right Column: Live Interactive Preview Surface
                section {
                    aria_label: "Live component preview surface",
                    class: "space-y-6",
                    "data-preview-surface": "true",
                    "data-preset-code": "{code}",
                    "data-preset-style": "{cfg.style}",

                    div {
                        class: "rounded-xl border border-border bg-card/50 p-6 shadow-xs",
                        div {
                            class: "mb-6 flex flex-wrap items-center justify-between gap-2 border-b border-border pb-4",
                            div {
                                h2 {
                                    class: "text-lg font-semibold tracking-tight text-foreground",
                                    "Live Preview Surface"
                                }
                                p {
                                    class: "text-xs text-muted-foreground",
                                    "Style: {cfg.style} · Theme: {cfg.theme} · Radius: {cfg.radius} · Font: {cfg.font}"
                                }
                            }
                            a {
                                href: "{preview_href}",
                                target: "_blank",
                                rel: "noreferrer",
                                class: "inline-flex items-center gap-1.5 text-xs font-medium text-muted-foreground underline-offset-4 transition-colors hover:text-foreground hover:underline",
                                span { "/preview/button-demo?preset={code}" }
                                ExternalLink { class: "h-3 w-3", "aria-hidden": "true" }
                            }
                        }

                        div {
                            class: "grid grid-cols-1 gap-6 xl:grid-cols-2",

                            // Card + Input + Switch + Badges + Buttons
                            Card {
                                class: "w-full",
                                has_footer: true,
                                CardHeader {
                                    has_action: true,
                                    has_description: true,
                                    CardTitle { "Workspace Settings" }
                                    CardDescription { "Manage tokens, alerts, and deployment defaults." }
                                    CardAction {
                                        Badge {
                                            variant: BadgeVariant::Secondary,
                                            "{cfg.style}"
                                        }
                                    }
                                }
                                CardContent {
                                    div {
                                        class: "space-y-4",
                                        div {
                                            class: "grid gap-1.5",
                                            Label {
                                                r#for: "studio-preview-email",
                                                "Notification email"
                                            }
                                            Input {
                                                id: "studio-preview-email",
                                                r#type: "email",
                                                value: "{preview_email}",
                                                oninput: move |evt: FormEvent| preview_email.set(evt.value()),
                                            }
                                        }
                                        div {
                                            class: "flex items-center justify-between rounded-md border border-border p-3",
                                            div {
                                                class: "space-y-0.5",
                                                Label {
                                                    r#for: "studio-preview-switch",
                                                    "Release notifications"
                                                }
                                                p {
                                                    class: "text-xs text-muted-foreground",
                                                    if notifications_enabled() {
                                                        "Enabled for production deploys."
                                                    } else {
                                                        "Notifications are muted."
                                                    }
                                                }
                                            }
                                            Switch {
                                                id: "studio-preview-switch",
                                                checked: Some(notifications_enabled()),
                                                on_checked_change: move |next| notifications_enabled.set(next),
                                            }
                                        }
                                        div {
                                            class: "flex flex-wrap items-center gap-2",
                                            Badge { variant: BadgeVariant::Default, "Primary" }
                                            Badge { variant: BadgeVariant::Secondary, "Secondary" }
                                            Badge { variant: BadgeVariant::Outline, "Outline" }
                                            Badge { variant: BadgeVariant::Destructive, "Destructive" }
                                        }
                                    }
                                }
                                CardFooter {
                                    class: "justify-between gap-2",
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        "Cancel"
                                    }
                                    Button {
                                        variant: ButtonVariant::Default,
                                        size: ButtonSize::Sm,
                                        "Save Changes"
                                    }
                                }
                            }

                            // Tabs + Slider + Progress + Chart Swatches
                            div {
                                class: "space-y-5",
                                Tabs {
                                    default_value: "buttons",
                                    class: "w-full",
                                    TabsList {
                                        TabsTrigger { value: "buttons", "Buttons" }
                                        TabsTrigger { value: "metrics", "Progress & Slider" }
                                        TabsTrigger { value: "charts", "Chart Tokens" }
                                    }
                                    TabsContent {
                                        value: "buttons",
                                        class: "mt-3 rounded-lg border border-border bg-background p-4",
                                        div {
                                            class: "flex flex-wrap items-center gap-2",
                                            Button { variant: ButtonVariant::Default, "Default" }
                                            Button { variant: ButtonVariant::Secondary, "Secondary" }
                                            Button { variant: ButtonVariant::Outline, "Outline" }
                                            Button { variant: ButtonVariant::Ghost, "Ghost" }
                                            Button { variant: ButtonVariant::Destructive, "Destructive" }
                                            Button { variant: ButtonVariant::Link, "Link" }
                                        }
                                    }
                                    TabsContent {
                                        value: "metrics",
                                        class: "mt-3 space-y-4 rounded-lg border border-border bg-background p-4",
                                        div {
                                            class: "space-y-2",
                                            div {
                                                class: "flex items-center justify-between text-xs",
                                                span { class: "font-medium text-foreground", "Rollout progress" }
                                                span { class: "font-mono text-muted-foreground", "{completion_pct:.0}%" }
                                            }
                                            Progress {
                                                value: Some(completion_pct),
                                                class: "w-full",
                                            }
                                        }
                                        div {
                                            class: "space-y-2",
                                            div {
                                                class: "flex items-center justify-between text-xs",
                                                span { class: "font-medium text-foreground", "Target threshold" }
                                                span { class: "font-mono text-muted-foreground", "{completion_pct:.0}%" }
                                            }
                                            Slider {
                                                value: Some(SliderValue::Single(completion_pct)),
                                                on_value_change: move |next| {
                                                    if let SliderValue::Single(v) = next {
                                                        completion.set(v);
                                                    }
                                                },
                                                min: 0.0,
                                                max: 100.0,
                                                step: 1.0,
                                            }
                                        }
                                    }
                                    TabsContent {
                                        value: "charts",
                                        class: "mt-3 space-y-3 rounded-lg border border-border bg-background p-4",
                                        p {
                                            class: "text-xs text-muted-foreground",
                                            "Active chart palette ({active_chart_color}):"
                                        }
                                        div {
                                            class: "grid grid-cols-5 gap-2",
                                            for idx in 1..=5 {
                                                div {
                                                    key: "chart-{idx}",
                                                    class: "space-y-1 text-center",
                                                    div {
                                                        class: "h-12 w-full rounded-md border border-black/10 dark:border-white/10",
                                                        style: "background-color: var(--chart-{idx});",
                                                    }
                                                    span {
                                                        class: "font-mono text-[10px] text-muted-foreground",
                                                        "chart-{idx}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // Alerts
                                div {
                                    class: "space-y-3",
                                    Alert {
                                        has_icon: true,
                                        CircleCheck {}
                                        AlertTitle { "Preset synchronized" }
                                        AlertDescription {
                                            "Active code {code} is live across all CSS variables and style classes."
                                        }
                                    }
                                    Alert {
                                        variant: AlertVariant::Destructive,
                                        has_icon: true,
                                        TriangleAlert {}
                                        AlertTitle { "Destructive token preview" }
                                        AlertDescription {
                                            "Verify contrast and border tokens in both light and dark modes."
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
                    }
                }
            }
        }
        }
    }
}

fn pill_button_class(selected: bool) -> &'static str {
    if selected {
        "inline-flex h-7 items-center gap-1.5 rounded-full border border-primary bg-primary px-2.5 text-xs font-medium text-primary-foreground shadow-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    } else {
        "inline-flex h-7 items-center gap-1.5 rounded-full border border-input bg-background px-2.5 text-xs font-medium text-foreground transition-colors hover:bg-accent hover:text-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    }
}

fn segment_button_class(selected: bool) -> &'static str {
    if selected {
        "inline-flex h-8 items-center justify-center rounded-md border border-primary bg-primary px-2 text-xs font-medium text-primary-foreground shadow-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    } else {
        "inline-flex h-8 items-center justify-center rounded-md border border-input bg-background px-2 text-xs font-medium text-foreground transition-colors hover:bg-accent hover:text-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    }
}

fn schedule_copied_slot_reset(
    copied_slot: Signal<Option<&'static str>>,
    copy_seq: Signal<u64>,
    expected_seq: u64,
) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, closure::Closure};

        if let Some(window) = web_sys::window() {
            let mut slot_sig = copied_slot;
            let seq_sig = copy_seq;
            let cb = Closure::once_into_js(move || {
                if seq_sig.try_read().is_ok_and(|s| *s == expected_seq) {
                    let _ = slot_sig.try_write().map(|mut s| *s = None);
                }
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                1800,
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (copied_slot, copy_seq, expected_seq);
    }
}
