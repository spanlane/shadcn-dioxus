use dioxus::prelude::*;
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription,
    CardHeader, CardTitle, Select, SelectContent, SelectGroup, SelectItem, SelectLabel,
    SelectTrigger, SelectValue, Separator, Slider, SliderValue, Tabs, TabsContent, TabsList,
    TabsTrigger, Textarea,
};

use crate::design_system::copy_text_to_clipboard;

const DEFAULT_PROMPT: &str = "Write a concise release note introducing pure-Rust SVG charts and OKLCH design system presets for a Dioxus UI kit.";

fn extract_slider_scalar(val: SliderValue, fallback: f64) -> f64 {
    match val {
        SliderValue::Single(v) => v,
        SliderValue::Multiple(vs) => vs.first().copied().unwrap_or(fallback),
    }
}

fn generate_deterministic_completion(
    model: &str,
    mode: &str,
    prompt: &str,
    temperature: f64,
    max_length: f64,
    top_p: f64,
) -> String {
    let trimmed = prompt.trim();
    let word_count = trimmed.split_whitespace().count();
    let tone = if temperature < 0.35 {
        "precise, formal"
    } else if temperature < 0.75 {
        "balanced, clear"
    } else {
        "expressive, exploratory"
    };
    let mode_summary = match mode {
        "insert" => "Inserted inline continuation at the target cursor marker.",
        "edit" => "Refined clarity, tightened phrasing, and preserved technical terminology.",
        _ => "Generated structured completion from prompt context.",
    };

    format!(
        "[{model} · mode={mode} · temp={temperature:.2} · max_tokens={:.0} · top_p={top_p:.2}]\n\
         {mode_summary}\n\n\
         Summary ({tone} tone, {word_count} input words):\n\
         - Pure-Rust SVG charts (Area, Bar, Line, Pie, Radar, Radial) render identically across SSR, Web, and Blitz Native.\n\
         - V2 Base62 presets encode 8 visual styles, 24 OKLCH palettes, and 26 Google Font families in a single shareable token.\n\
         - Copy-own registry modules remain zero-JS where possible and fully keyboard accessible.",
        max_length
    )
}

/// Full-page AI prompt playground showcase.
#[component]
pub fn PlaygroundExample() -> Element {
    let mut model = use_signal(|| "claude-3-7-sonnet".to_string());
    let mut mode = use_signal(|| "complete".to_string());
    let mut prompt = use_signal(|| DEFAULT_PROMPT.to_string());
    let mut temperature = use_signal(|| 0.55_f64);
    let mut max_length = use_signal(|| 512.0_f64);
    let mut top_p = use_signal(|| 0.90_f64);
    let mut output = use_signal(|| {
        generate_deterministic_completion(
            "claude-3-7-sonnet",
            "complete",
            DEFAULT_PROMPT,
            0.55,
            512.0,
            0.90,
        )
    });
    let mut copied = use_signal(|| false);

    let active_model = model();
    let active_mode = mode();
    let active_temp = temperature();
    let active_max_len = max_length();
    let active_top_p = top_p();
    let current_output = output();

    rsx! {
        div {
            class: "space-y-6 rounded-xl border border-border bg-background p-4 shadow-xs sm:p-6",
            "data-example": "playground",

            // Header bar
            div {
                class: "flex flex-col gap-3 border-b border-border pb-4 sm:flex-row sm:items-center sm:justify-between",
                div {
                    class: "flex items-center gap-2.5",
                    h2 {
                        class: "text-xl font-semibold tracking-tight text-foreground",
                        "Playground"
                    }
                    Badge {
                        variant: BadgeVariant::Secondary,
                        "Deterministic Mock"
                    }
                }
                div {
                    class: "flex flex-wrap items-center gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: move |_| {
                            model.set("claude-3-7-sonnet".to_string());
                            mode.set("complete".to_string());
                            prompt.set(DEFAULT_PROMPT.to_string());
                            temperature.set(0.55);
                            max_length.set(512.0);
                            top_p.set(0.90);
                            output.set(generate_deterministic_completion(
                                "claude-3-7-sonnet",
                                "complete",
                                DEFAULT_PROMPT,
                                0.55,
                                512.0,
                                0.90,
                            ));
                            copied.set(false);
                        },
                        "Reset"
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: move |_| {
                            copy_text_to_clipboard(&output());
                            copied.set(true);
                        },
                        if copied() { "Copied Output" } else { "Copy Output" }
                    }
                }
            }

            // Main 2-column grid
            div {
                class: "grid gap-6 lg:grid-cols-[1fr_280px]",

                // Left editor & completion surface
                div {
                    class: "space-y-4",
                    Tabs {
                        value: Some(active_mode.clone()),
                        on_value_change: move |next: String| mode.set(next),
                        class: "space-y-4",
                        TabsList {
                            TabsTrigger { value: "complete", "Complete" }
                            TabsTrigger { value: "insert", "Insert" }
                            TabsTrigger { value: "edit", "Edit" }
                        }

                        TabsContent {
                            value: "complete",
                            p {
                                class: "text-xs text-muted-foreground",
                                "Complete mode generates a continuation directly from the prompt below."
                            }
                        }
                        TabsContent {
                            value: "insert",
                            p {
                                class: "text-xs text-muted-foreground",
                                "Insert mode fills text between surrounding context blocks."
                            }
                        }
                        TabsContent {
                            value: "edit",
                            p {
                                class: "text-xs text-muted-foreground",
                                "Edit mode rewrites the prompt according to temperature and token limits."
                            }
                        }
                    }

                    Textarea {
                        id: "playground-prompt",
                        rows: 8,
                        class: "min-h-[180px] font-mono text-sm",
                        placeholder: "Write a prompt or paste text to transform...",
                        value: "{prompt}",
                        oninput: move |evt: FormEvent| {
                            prompt.set(evt.value());
                            copied.set(false);
                        },
                    }

                    div {
                        class: "flex flex-wrap items-center justify-between gap-2",
                        span {
                            class: "text-xs text-muted-foreground",
                            "{prompt().len()} characters · Mode: {active_mode}"
                        }
                        Button {
                            variant: ButtonVariant::Default,
                            on_click: move |_| {
                                let res = generate_deterministic_completion(
                                    &model(),
                                    &mode(),
                                    &prompt(),
                                    temperature(),
                                    max_length(),
                                    top_p(),
                                );
                                output.set(res);
                                copied.set(false);
                            },
                            "Submit"
                        }
                    }

                    Card {
                        CardHeader {
                            has_description: true,
                            CardTitle { class: "text-sm", "Completion Output" }
                            CardDescription { "Deterministic response rendered from active parameters." }
                        }
                        CardContent {
                            pre {
                                class: "overflow-x-auto whitespace-pre-wrap rounded-md bg-muted/50 p-3 font-mono text-xs leading-relaxed text-foreground",
                                "{current_output}"
                            }
                        }
                    }
                }

                // Right parameter sidebar
                Card {
                    CardHeader {
                        has_description: true,
                        CardTitle { class: "text-base", "Parameters" }
                        CardDescription { "Tune model selection and sampling controls." }
                    }
                    CardContent {
                        class: "space-y-5",

                        // Model select
                        div {
                            class: "space-y-2",
                            label {
                                class: "text-xs font-medium text-foreground",
                                "Model"
                            }
                            Select {
                                value: Some(active_model.clone()),
                                on_value_change: move |next: Option<String>| {
                                    if let Some(m) = next {
                                        model.set(m);
                                    }
                                },
                                SelectTrigger {
                                    class: "w-full",
                                    SelectValue { placeholder: "Select a model" }
                                }
                                SelectContent {
                                    SelectGroup {
                                        SelectLabel { "Flagship" }
                                        SelectItem { value: "claude-3-7-sonnet", "Claude 3.7 Sonnet" }
                                        SelectItem { value: "gemini-2-5-pro", "Gemini 2.5 Pro" }
                                        SelectItem { value: "gpt-4-1", "GPT-4.1" }
                                    }
                                    SelectGroup {
                                        SelectLabel { "Fast" }
                                        SelectItem { value: "gemini-2-5-flash", "Gemini 2.5 Flash" }
                                        SelectItem { value: "gpt-4-1-mini", "GPT-4.1 Mini" }
                                    }
                                }
                            }
                        }

                        Separator {}

                        // Temperature slider
                        div {
                            class: "space-y-2.5",
                            div {
                                class: "flex items-center justify-between text-xs",
                                span { class: "font-medium text-foreground", "Temperature" }
                                span { class: "font-mono text-muted-foreground tabular-nums", "{active_temp:.2}" }
                            }
                            Slider {
                                value: Some(SliderValue::Single(active_temp)),
                                min: 0.0,
                                max: 1.0,
                                step: 0.05,
                                on_value_change: move |val: SliderValue| {
                                    temperature.set(extract_slider_scalar(val, 0.55));
                                },
                            }
                        }

                        // Maximum length slider
                        div {
                            class: "space-y-2.5",
                            div {
                                class: "flex items-center justify-between text-xs",
                                span { class: "font-medium text-foreground", "Maximum Length" }
                                span { class: "font-mono text-muted-foreground tabular-nums", "{active_max_len:.0}" }
                            }
                            Slider {
                                value: Some(SliderValue::Single(active_max_len)),
                                min: 64.0,
                                max: 4096.0,
                                step: 64.0,
                                on_value_change: move |val: SliderValue| {
                                    max_length.set(extract_slider_scalar(val, 512.0));
                                },
                            }
                        }

                        // Top P slider
                        div {
                            class: "space-y-2.5",
                            div {
                                class: "flex items-center justify-between text-xs",
                                span { class: "font-medium text-foreground", "Top P" }
                                span { class: "font-mono text-muted-foreground tabular-nums", "{active_top_p:.2}" }
                            }
                            Slider {
                                value: Some(SliderValue::Single(active_top_p)),
                                min: 0.1,
                                max: 1.0,
                                step: 0.05,
                                on_value_change: move |val: SliderValue| {
                                    top_p.set(extract_slider_scalar(val, 0.90));
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
