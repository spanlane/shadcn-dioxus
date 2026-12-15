use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Copy};
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription,
    CardHeader, CardTitle, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
    Separator, Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow,
};
use shadcn_dioxus_schema::{FONT_HEADINGS, FONTS, font_css_family};

use crate::components::PageHead;
use crate::design_system::{PresetScope, copy_text_to_clipboard, use_design_system};

const BASE_SIZES: &[u32] = &[14, 15, 16, 18];
const LEADINGS: &[&str] = &["1.5", "1.6", "1.75", "1.9"];
const TRACKINGS: &[(&str, &str)] = &[
    ("-0.025em", "Tight (-0.025em)"),
    ("0em", "Normal (0em)"),
    ("0.025em", "Wide (0.025em)"),
];
const MEASURES: &[u32] = &[60, 70, 80, 90];

fn format_font_label(token: &str) -> String {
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

fn build_typeset_css(
    body_font: &str,
    heading_font: &str,
    base_size: u32,
    leading: &str,
    tracking: &str,
    measure: u32,
) -> String {
    let body_stack = font_css_family(body_font);
    let heading_stack = if heading_font == "inherit" {
        "var(--font-sans)".to_string()
    } else {
        font_css_family(heading_font).to_string()
    };

    format!(
        ":root {{\n  --font-sans: {body_stack};\n  --font-heading: {heading_stack};\n}}\n\n\
         .prose-specimen {{\n  font-family: var(--font-sans);\n  font-size: {base_size}px;\n  line-height: {leading};\n  letter-spacing: {tracking};\n  max-width: {measure}ch;\n}}\n\n\
         .prose-specimen :is(h1, h2, h3, h4) {{\n  font-family: var(--font-heading);\n}}"
    )
}

/// Interactive typography playground at `/typeset`.
#[component]
pub fn Typeset() -> Element {
    let mut ds = use_design_system();
    let initial_cfg = ds.current();
    let initial_body = initial_cfg.font.clone();
    let initial_heading = initial_cfg.font_heading.clone();

    let mut body_font = use_signal(move || initial_body);
    let mut heading_font = use_signal(move || initial_heading);
    let mut base_size = use_signal(|| 16u32);
    let mut leading = use_signal(|| "1.6".to_string());
    let mut tracking = use_signal(|| "0em".to_string());
    let mut measure = use_signal(|| 70u32);
    let mut applied = use_signal(|| false);
    let mut copied_css = use_signal(|| false);

    let active_body = body_font();
    let active_heading = heading_font();
    let active_size = base_size();
    let active_leading = leading();
    let active_tracking = tracking();
    let active_measure = measure();

    let body_stack = font_css_family(&active_body);
    let heading_stack = if active_heading == "inherit" {
        body_stack
    } else {
        font_css_family(&active_heading)
    };

    let specimen_style = format!(
        "font-family: {body_stack}; font-size: {active_size}px; line-height: {active_leading}; letter-spacing: {active_tracking}; max-width: {active_measure}ch;"
    );
    let heading_style = format!("font-family: {heading_stack};");
    let generated_css = build_typeset_css(
        &active_body,
        &active_heading,
        active_size,
        &active_leading,
        &active_tracking,
        active_measure,
    );
    let css_for_copy = generated_css.clone();

    rsx! {
        PageHead {
            title: "Typeset — shadcn-dioxus".to_string(),
            description: "Interactive typography playground for body and heading fonts, scale, leading, tracking, and line measure.".to_string(),
            canonical_path: Some("/typeset".to_string()),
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
                        class: "min-w-0 space-y-6",

            // Page header
            header {
                class: "flex flex-col gap-4 border-b border-border pb-6 sm:flex-row sm:items-end sm:justify-between",
                div {
                    class: "space-y-2",
                    div {
                        class: "flex items-center gap-2",
                        h1 {
                            class: "text-3xl font-semibold tracking-tight text-foreground sm:text-4xl",
                            "Typeset"
                        }
                        Badge { variant: BadgeVariant::Secondary, "{FONTS.len()} Body · {FONT_HEADINGS.len()} Heading" }
                    }
                    p {
                        class: "max-w-2xl text-sm leading-6 text-muted-foreground sm:text-base",
                        "Tune editorial typography tokens live, inspect headings, lists, code, and tables, then apply your chosen fonts across the entire site."
                    }
                }
                div {
                    class: "flex flex-wrap items-center gap-2",
                    Button {
                        variant: ButtonVariant::Default,
                        size: ButtonSize::Sm,
                        on_click: move |_| {
                            let next_body = body_font();
                            let next_heading = heading_font();
                            ds.update(|cfg| {
                                cfg.font = next_body;
                                cfg.font_heading = next_heading;
                            });
                            ds.sync_url(&ds.current());
                            applied.set(true);
                        },
                        if applied() { "Applied to Site" } else { "Apply Fonts to Site" }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: move |_| {
                            body_font.set(FONTS[0].to_string());
                            heading_font.set(FONT_HEADINGS[0].to_string());
                            base_size.set(16);
                            leading.set("1.6".to_string());
                            tracking.set("0em".to_string());
                            measure.set(70);
                            applied.set(false);
                            copied_css.set(false);
                        },
                        "Reset"
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: move |_| {
                            copy_text_to_clipboard(&css_for_copy);
                            copied_css.set(true);
                        },
                        if copied_css() {
                            Check { class: "mr-1.5 size-3.5", "aria-hidden": "true" }
                            "Copied CSS"
                        } else {
                            Copy { class: "mr-1.5 size-3.5", "aria-hidden": "true" }
                            "Copy CSS"
                        }
                    }
                }
            }

            // Two-column layout: controls + live editorial specimen
            div {
                class: "grid gap-6 lg:grid-cols-[320px_1fr]",

                // Controls column
                Card {
                    class: "h-fit",
                    CardHeader {
                        has_description: true,
                        CardTitle { "Typography Controls" }
                        CardDescription { "Adjust font families and rhythmic proportions." }
                    }
                    CardContent {
                        class: "space-y-5",

                        // Body font (26)
                        div {
                            class: "space-y-2",
                            label {
                                class: "text-xs font-medium text-foreground",
                                "Body Font ({FONTS.len()})"
                            }
                            Select {
                                value: Some(active_body.clone()),
                                on_value_change: move |next: Option<String>| {
                                    if let Some(f) = next {
                                        body_font.set(f);
                                        applied.set(false);
                                        copied_css.set(false);
                                    }
                                },
                                SelectTrigger {
                                    class: "w-full",
                                    SelectValue { placeholder: "Choose body font" }
                                }
                                SelectContent {
                                    for font in FONTS {
                                        SelectItem {
                                            key: "body-{font}",
                                            value: (*font).to_string(),
                                            "{format_font_label(font)}"
                                        }
                                    }
                                }
                            }
                        }

                        // Heading font (27)
                        div {
                            class: "space-y-2",
                            label {
                                class: "text-xs font-medium text-foreground",
                                "Heading Font ({FONT_HEADINGS.len()})"
                            }
                            Select {
                                value: Some(active_heading.clone()),
                                on_value_change: move |next: Option<String>| {
                                    if let Some(f) = next {
                                        heading_font.set(f);
                                        applied.set(false);
                                        copied_css.set(false);
                                    }
                                },
                                SelectTrigger {
                                    class: "w-full",
                                    SelectValue { placeholder: "Choose heading font" }
                                }
                                SelectContent {
                                    for font in FONT_HEADINGS {
                                        SelectItem {
                                            key: "heading-{font}",
                                            value: (*font).to_string(),
                                            "{format_font_label(font)}"
                                        }
                                    }
                                }
                            }
                        }

                        Separator {}

                        // Base Size
                        div {
                            class: "space-y-2",
                            div {
                                class: "flex items-center justify-between text-xs",
                                span { class: "font-medium text-foreground", "Base Size" }
                                span { class: "font-mono text-muted-foreground", "{active_size}px" }
                            }
                            div {
                                class: "grid grid-cols-4 gap-1.5",
                                for sz in BASE_SIZES.iter().copied() {
                                    Button {
                                        key: "size-{sz}",
                                        variant: if sz == active_size { ButtonVariant::Default } else { ButtonVariant::Outline },
                                        size: ButtonSize::Sm,
                                        on_click: move |_| {
                                            base_size.set(sz);
                                            copied_css.set(false);
                                        },
                                        "{sz}px"
                                    }
                                }
                            }
                        }

                        // Leading
                        div {
                            class: "space-y-2",
                            div {
                                class: "flex items-center justify-between text-xs",
                                span { class: "font-medium text-foreground", "Leading" }
                                span { class: "font-mono text-muted-foreground", "{active_leading}" }
                            }
                            div {
                                class: "grid grid-cols-4 gap-1.5",
                                for item in LEADINGS.iter().copied() {
                                    Button {
                                        key: "leading-{item}",
                                        variant: if item == active_leading.as_str() { ButtonVariant::Default } else { ButtonVariant::Outline },
                                        size: ButtonSize::Sm,
                                        on_click: move |_| {
                                            leading.set(item.to_string());
                                            copied_css.set(false);
                                        },
                                        "{item}"
                                    }
                                }
                            }
                        }

                        // Tracking
                        div {
                            class: "space-y-2",
                            div {
                                class: "flex items-center justify-between text-xs",
                                span { class: "font-medium text-foreground", "Tracking" }
                                span { class: "font-mono text-muted-foreground", "{active_tracking}" }
                            }
                            div {
                                class: "grid grid-cols-3 gap-1.5",
                                for (val, label) in TRACKINGS.iter().copied() {
                                    Button {
                                        key: "tracking-{val}",
                                        variant: if val == active_tracking.as_str() { ButtonVariant::Default } else { ButtonVariant::Outline },
                                        size: ButtonSize::Sm,
                                        "aria-label": "{label}",
                                        on_click: move |_| {
                                            tracking.set(val.to_string());
                                            copied_css.set(false);
                                        },
                                        "{val}"
                                    }
                                }
                            }
                        }

                        // Measure
                        div {
                            class: "space-y-2",
                            div {
                                class: "flex items-center justify-between text-xs",
                                span { class: "font-medium text-foreground", "Measure" }
                                span { class: "font-mono text-muted-foreground", "{active_measure}ch" }
                            }
                            div {
                                class: "grid grid-cols-4 gap-1.5",
                                for m in MEASURES.iter().copied() {
                                    Button {
                                        key: "measure-{m}",
                                        variant: if m == active_measure { ButtonVariant::Default } else { ButtonVariant::Outline },
                                        size: ButtonSize::Sm,
                                        on_click: move |_| {
                                            measure.set(m);
                                            copied_css.set(false);
                                        },
                                        "{m}ch"
                                    }
                                }
                            }
                        }

                        Separator {}

                        // Live CSS preview
                        div {
                            class: "space-y-2",
                            span { class: "text-xs font-medium text-foreground", "Generated CSS" }
                            pre {
                                class: "overflow-x-auto rounded-md bg-muted/60 p-3 font-mono text-[11px] leading-relaxed text-foreground",
                                "{generated_css}"
                            }
                        }
                    }
                }

                // Editorial specimen
                Card {
                    CardHeader {
                        has_description: true,
                        CardTitle { "Live Editorial Specimen" }
                        CardDescription {
                            "Body: {format_font_label(&active_body)} · Heading: {format_font_label(&active_heading)} · {active_size}px / {active_leading} · {active_measure}ch"
                        }
                    }
                    CardContent {
                        article {
                            class: "mx-auto space-y-6 text-foreground",
                            style: "{specimen_style}",
                            "data-typeset-specimen": "true",

                            div {
                                class: "space-y-3",
                                h1 {
                                    class: "text-4xl font-bold tracking-tight text-foreground",
                                    style: "{heading_style}",
                                    "The Craft of Composable Interfaces"
                                }
                                p {
                                    class: "text-lg text-muted-foreground",
                                    "Good typography turns dense software documentation and dashboards into calm, scannable systems where hierarchy communicates intent before a single control is clicked."
                                }
                            }

                            p {
                                "Design systems rarely fail from a lack of components; they drift when spacing, line measure, and type pairings lose rhythm across pages. By pairing semantic CSS custom properties with deterministic Rust components, every surface inherits the exact same baseline."
                            }

                            h2 {
                                class: "border-b border-border pb-2 text-2xl font-semibold tracking-tight text-foreground",
                                style: "{heading_style}",
                                "Vertical Rhythm and Line Measure"
                            }

                            p {
                                "Readable prose balances character count per line with generous leading. Keep body copy between "
                                code {
                                    class: "rounded bg-muted px-1.5 py-0.5 font-mono text-[0.875em]",
                                    "60ch"
                                }
                                " and "
                                code {
                                    class: "rounded bg-muted px-1.5 py-0.5 font-mono text-[0.875em]",
                                    "75ch"
                                }
                                " so the reader's eye returns smoothly to the start of the next line."
                            }

                            blockquote {
                                class: "border-l-2 border-primary pl-4 italic text-muted-foreground",
                                "\"Typography exists to honor content. Like a clear glass vessel, its highest achievement is making structure effortless to perceive.\""
                            }

                            h3 {
                                class: "text-xl font-semibold tracking-tight text-foreground",
                                style: "{heading_style}",
                                "Tokenizing Styles Across Runtimes"
                            }

                            ul {
                                class: "list-disc space-y-1.5 pl-6",
                                li { "Single source of truth for 26 Google Fonts and 8 visual style presets." }
                                li { "Perceptually uniform OKLCH color palettes across light and dark modes." }
                                li { "Zero-JS static rendering parity between SSR, Web WASM, and Blitz Native." }
                            }

                            h4 {
                                class: "text-base font-semibold tracking-tight text-foreground",
                                style: "{heading_style}",
                                "Implementation Checklist"
                            }

                            ol {
                                class: "list-decimal space-y-1.5 pl-6",
                                li { "Select a body family suited for extended technical reading." }
                                li { "Pair a contrasting display or serif heading family if editorial voice is desired." }
                                li { "Verify code blocks and data tables preserve tabular numeric alignment." }
                            }

                            pre {
                                class: "overflow-x-auto rounded-lg border border-border bg-muted/50 p-4 font-mono text-xs leading-relaxed text-foreground",
                                code {
                                    "let preset = PresetConfig {{\n    font: \"{active_body}\".into(),\n    font_heading: \"{active_heading}\".into(),\n    ..PresetConfig::default()\n}};"
                                }
                            }

                            Table {
                                TableCaption { "Typographic scale reference for active specimen tokens." }
                                TableHeader {
                                    TableRow {
                                        TableHead { "Role" }
                                        TableHead { "Token" }
                                        TableHead { "Resolved Value" }
                                    }
                                }
                                TableBody {
                                    TableRow {
                                        TableCell { class: "font-medium", "Body Font" }
                                        TableCell { class: "font-mono text-xs", "--font-sans" }
                                        TableCell { "{format_font_label(&active_body)}" }
                                    }
                                    TableRow {
                                        TableCell { class: "font-medium", "Heading Font" }
                                        TableCell { class: "font-mono text-xs", "--font-heading" }
                                        TableCell { "{format_font_label(&active_heading)}" }
                                    }
                                    TableRow {
                                        TableCell { class: "font-medium", "Base Size" }
                                        TableCell { class: "font-mono text-xs", "font-size" }
                                        TableCell { class: "font-mono", "{active_size}px" }
                                    }
                                    TableRow {
                                        TableCell { class: "font-medium", "Leading" }
                                        TableCell { class: "font-mono text-xs", "line-height" }
                                        TableCell { class: "font-mono", "{active_leading}" }
                                    }
                                    TableRow {
                                        TableCell { class: "font-medium", "Tracking" }
                                        TableCell { class: "font-mono text-xs", "letter-spacing" }
                                        TableCell { class: "font-mono", "{active_tracking}" }
                                    }
                                    TableRow {
                                        TableCell { class: "font-medium", "Measure" }
                                        TableCell { class: "font-mono text-xs", "max-width" }
                                        TableCell { class: "font-mono", "{active_measure}ch" }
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
