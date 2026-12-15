use dioxus::prelude::*;
use dioxus_icons::lucide::{
    ChartArea, ChartBarBig, ChartLine, ChartPie, Check, Copy, Hexagon, MousePointer2, Radar,
};
use monoxus::MonoxusConfig;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::overlay::PortalHost;
use shadcn_dioxus::utils::{cn, cn2};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Drawer, DrawerContent, DrawerDescription, DrawerHeader,
    DrawerTitle, DrawerTrigger, ScrollArea, ScrollAreaOrientation, Separator, SeparatorOrientation,
    Sheet, SheetContent, SheetDescription, SheetHeader, SheetSide, SheetTitle, SheetTrigger,
    Tooltip, TooltipContent, TooltipTrigger, button_variants, use_is_mobile,
};

use crate::charts::{charts_for_category, render_chart};
use crate::components::icons::LanguageIcon;
use crate::components::{
    ActiveTheme, Announcement, PageActions, PageHead, PageHeader, PageHeaderDescription,
    PageHeaderHeading, PageNav, ThemeSelector, copy_to_clipboard_with_fallback,
};
use crate::design_system::ExtraStyleSheet;
use crate::docs_data::{chart_source, highlighted_chart};
use crate::pages::NotFound;
use crate::routes::Route;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChartCategoryMeta {
    slug: &'static str,
    label: &'static str,
    title: &'static str,
    description: &'static str,
}

const CHART_CATEGORIES: &[ChartCategoryMeta] = &[
    ChartCategoryMeta {
        slug: "area",
        label: "Area Charts",
        title: "Area Charts",
        description: "Interactive, stacked, linear, step, gradient, and multi-axis SVG area charts.",
    },
    ChartCategoryMeta {
        slug: "bar",
        label: "Bar Charts",
        title: "Bar Charts",
        description: "Interactive, horizontal, grouped, stacked, labeled, active, and negative bar charts.",
    },
    ChartCategoryMeta {
        slug: "line",
        label: "Line Charts",
        title: "Line Charts",
        description: "Interactive, smooth, linear, step, dotted, custom-dot, and labeled line charts.",
    },
    ChartCategoryMeta {
        slug: "pie",
        label: "Pie Charts",
        title: "Pie Charts",
        description: "Simple, labeled, legend, donut, active, stacked multi-ring, and interactive pie charts.",
    },
    ChartCategoryMeta {
        slug: "radar",
        label: "Radar Charts",
        title: "Radar Charts",
        description: "Polygon, circle, filled, custom-grid, dotted, legend, icon, and radius-axis radar charts.",
    },
    ChartCategoryMeta {
        slug: "radial",
        label: "Radial Charts",
        title: "Radial Charts",
        description: "Simple, labeled, grid, centered text, shape, and stacked half-circle radial charts.",
    },
    ChartCategoryMeta {
        slug: "tooltip",
        label: "Tooltips",
        title: "Chart Tooltips",
        description: "Dot, line, none, custom label, formatter, icon, and advanced chart tooltips.",
    },
];

fn find_chart_category(slug: &str) -> Option<&'static ChartCategoryMeta> {
    CHART_CATEGORIES.iter().find(|c| c.slug == slug)
}

/// Redirects `/charts` to `/charts/area` on client navigation.
#[component]
pub fn ChartsIndex() -> Element {
    let navigator = use_navigator();

    use_effect(move || {
        navigator.replace(Route::ChartsCategory {
            chart_type: "area".to_string(),
        });
    });

    rsx! {}
}

/// Interactive chart gallery route at `/charts/:chart_type`.
#[component]
pub fn ChartsCategory(chart_type: String) -> Element {
    let Some(meta) = find_chart_category(&chart_type) else {
        return rsx! {
            NotFound {
                segments: vec!["charts".to_string(), chart_type],
            }
        };
    };

    let canonical = format!("/charts/{}", meta.slug);
    let primary_cta_class = button_variants(
        ButtonVariant::Default,
        ButtonSize::Default,
        Some("h-[35px]"),
    );
    let secondary_cta_class =
        button_variants(ButtonVariant::Secondary, ButtonSize::Default, None);
    let chart_list = charts_for_category(meta.slug);
    let non_hero = chart_list.iter().filter(|c| !c.full_width).count();
    let pad = (3 - (non_hero % 3)) % 3;
    let slot_count = chart_list.len() + pad;

    rsx! {
        PageHead {
            title: format!("{} — shadcn-dioxus", meta.title),
            description: meta.description.to_string(),
            canonical_path: Some(canonical),
        }
        ExtraStyleSheet { style: "luma".to_string() }
        ActiveTheme {}
        div {
            class: "flex flex-1 flex-col",
            PageHeader {
                Announcement {}
                PageHeaderHeading {
                    "Beautiful Charts & Graphs"
                }
                PageHeaderDescription {
                    "A collection of ready-to-use chart components built with chartoxus. From basic charts to rich data displays, copy and paste into your apps."
                }
                PageActions {
                    class: "style-luma",
                    a {
                        href: "#charts",
                        class: "{primary_cta_class}",
                        "data-slot": "button",
                        "Browse Charts"
                    }
                    Link {
                        to: Route::DocPageView {
                            slug: vec!["components".to_string(), "chart".to_string()],
                        },
                        class: "{secondary_cta_class}",
                        "data-slot": "button",
                        "Documentation"
                    }
                }
            }
            PageNav {
                id: "charts",
                class: "style-nova flex",
                ChartsNav {
                    active_slug: meta.slug,
                    class: "flex-1 overflow-hidden",
                }
                ThemeSelector { class: "mr-4 hidden md:flex" }
            }
            div {
                class: "container-wrapper flex-1",
                div {
                    class: "container pb-6",
                    section {
                        class: "style-nova theme-container",
                        MonoxusConfig {
                            default_portal_to: Some(PortalHost::named("charts-theme-portal")),
                            div {
                                class: "grid flex-1 gap-12 lg:gap-24",
                                h2 { class: "sr-only", "{meta.title}" }
                                div {
                                    class: "grid flex-1 scroll-mt-20 items-stretch gap-10 md:grid-cols-2 md:gap-6 lg:grid-cols-3 xl:gap-10",
                                    "data-chart-category": "{meta.slug}",
                                    for idx in 0..slot_count {
                                        if let Some(chart) = chart_list.get(idx) {
                                            ChartDisplay {
                                                key: "{chart.id}",
                                                chart_id: chart.id,
                                                class: if chart.full_width {
                                                    Some("md:col-span-2 lg:col-span-3".to_string())
                                                } else {
                                                    None
                                                },
                                            }
                                        } else {
                                            div {
                                                key: "empty-{idx}",
                                                class: "hidden aspect-square w-full rounded-lg border border-dashed xl:block",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div {
                id: "charts-theme-portal",
                class: "style-nova theme-container",
            }
        }
    }
}

#[component]
fn ChartsNav(active_slug: &'static str, #[props(default, into)] class: Option<String>) -> Element {
    let wrapper_class = cn(["relative overflow-hidden", class.as_deref().unwrap_or("")]);
    let link_class = "flex h-7 shrink-0 items-center justify-center px-4 text-center text-base font-medium text-muted-foreground transition-colors hover:text-primary data-[active=true]:text-primary";

    rsx! {
        div {
            class: "{wrapper_class}",
            ScrollArea {
                class: "max-w-[600px] lg:max-w-none",
                orientation: ScrollAreaOrientation::Both,
                scrollbar_x_class: "invisible",
                div {
                    class: "flex items-center",
                    for cat in CHART_CATEGORIES {
                        Link {
                            key: "{cat.slug}",
                            to: Route::ChartsCategory {
                                chart_type: cat.slug.to_string(),
                            },
                            class: "{link_class}",
                            "data-active": if cat.slug == active_slug { "true" } else { "false" },
                            "{cat.label}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ChartDisplay(
    chart_id: &'static str,
    #[props(default, into)] class: Option<String>,
) -> Element {
    let wrapper_class = cn2(
        "themes-wrapper group relative flex flex-col overflow-hidden rounded-xl transition-all duration-200 ease-in-out hover:z-30",
        class.as_deref(),
    );

    rsx! {
        div {
            class: "{wrapper_class}",
            "data-chart-display": "{chart_id}",
            ChartToolbar {
                chart_id: chart_id,
                class: "relative z-20 flex justify-end px-3 py-2.5",
            }
            div {
                class: "charts-gallery relative z-10 overflow-hidden rounded-xl bg-background md:min-h-[460px]",
                {render_chart(chart_id)}
            }
        }
    }
}

#[component]
fn ChartToolbar(
    chart_id: &'static str,
    #[props(default, into)] class: Option<String>,
) -> Element {
    let toolbar_class = cn2("flex items-center gap-2", class.as_deref());

    rsx! {
        div {
            class: "{toolbar_class}",
            div {
                class: "flex items-center gap-1.5 pl-1 text-[13px] text-muted-foreground [&>svg]:h-[0.9rem] [&>svg]:w-[0.9rem]",
                ChartTitle { chart_id: chart_id }
            }
            div {
                class: "ml-auto flex items-center gap-2 [&>form]:flex",
                ChartCopyButton {
                    chart_id: chart_id,
                    class: "[&_svg]:h-3 h-6 w-6 rounded-[6px] bg-transparent text-foreground shadow-none hover:bg-muted dark:text-foreground [&_svg]:w-3",
                }
                Separator {
                    orientation: SeparatorOrientation::Vertical,
                    class: "mx-0 hidden h-4! md:flex",
                }
                ChartCodeViewer { chart_id: chart_id }
            }
        }
    }
}

#[component]
fn ChartTitle(chart_id: &'static str) -> Element {
    if chart_id.contains("chart-line") {
        rsx! {
            ChartLine { "aria-hidden": "true" }
            "Line Chart"
        }
    } else if chart_id.contains("chart-bar") {
        rsx! {
            ChartBarBig { "aria-hidden": "true" }
            "Bar Chart"
        }
    } else if chart_id.contains("chart-pie") {
        rsx! {
            ChartPie { "aria-hidden": "true" }
            "Pie Chart"
        }
    } else if chart_id.contains("chart-area") {
        rsx! {
            ChartArea { "aria-hidden": "true" }
            "Area Chart"
        }
    } else if chart_id.contains("chart-radar") {
        rsx! {
            Hexagon { "aria-hidden": "true" }
            "Radar Chart"
        }
    } else if chart_id.contains("chart-radial") {
        rsx! {
            Radar { "aria-hidden": "true" }
            "Radial Chart"
        }
    } else if chart_id.contains("chart-tooltip") {
        rsx! {
            MousePointer2 { "aria-hidden": "true" }
            "Tooltip"
        }
    } else {
        rsx! { "{chart_id}" }
    }
}

fn schedule_chart_copy_reset(
    copied: Signal<bool>,
    generation: Signal<u64>,
    target_generation: u64,
) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, closure::Closure};

        if let Some(window) = web_sys::window() {
            let mut copied_sig = copied;
            let gen_sig = generation;
            let cb = Closure::once_into_js(move || {
                if gen_sig.try_read().is_ok_and(|g| *g == target_generation) {
                    let _ = copied_sig.try_write().map(|mut c| *c = false);
                }
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                2000,
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut copied_sig = copied;
        let gen_sig = generation;
        spawn(async move {
            futures_timer::Delay::new(std::time::Duration::from_millis(2000)).await;
            if gen_sig.try_read().is_ok_and(|g| *g == target_generation) {
                let _ = copied_sig.try_write().map(|mut c| *c = false);
            }
        });
    }
}

#[component]
fn ChartCopyButton(
    chart_id: &'static str,
    #[props(default, into)] class: Option<String>,
) -> Element {
    let mut copied = use_signal(|| false);
    let mut generation = use_signal(|| 0u64);
    let is_copied = copied();
    let button_class = cn2(
        "[&_svg]:h-3.5 h-7 w-7 rounded-[6px] [&_svg]:w-3.5",
        class.as_deref(),
    );

    rsx! {
        Tooltip {
            close_on_trigger_click: Some(false),
            TooltipTrigger {
                class: None,
                child: move |attrs| {
                    let merged_attrs = merge_props(
                        attrs,
                        vec![
                            Attribute::new("data-slot", "chart-copy-button", None, false),
                            Attribute::new(
                                "data-copied",
                                if is_copied { "true" } else { "false" },
                                None,
                                false,
                            ),
                        ],
                    );
                    rsx! {
                        Button {
                            size: ButtonSize::Icon,
                            variant: ButtonVariant::Ghost,
                            class: button_class.clone(),
                            attributes: merged_attrs,
                            on_click: move |_| {
                                let code = chart_source(chart_id).unwrap_or_default();
                                copy_to_clipboard_with_fallback(code);
                                copied.set(true);
                                let next_gen = generation.peek().wrapping_add(1);
                                generation.set(next_gen);
                                schedule_chart_copy_reset(copied, generation, next_gen);
                            },
                            span { class: "sr-only", "Copy" }
                            if is_copied {
                                Check { "aria-hidden": "true" }
                            } else {
                                Copy { "aria-hidden": "true" }
                            }
                        }
                    }
                },
            }
            TooltipContent {
                class: "bg-black text-white",
                {if is_copied { "Copied" } else { "Copy code" }}
            }
        }
    }
}

#[component]
fn ChartCodeViewerBody(chart_id: &'static str) -> Element {
    let highlighted = highlighted_chart(chart_id).unwrap_or_default();

    rsx! {
        div {
            class: "flex min-h-0 flex-1 flex-col gap-0",
            div {
                class: "charts-gallery chart-wrapper hidden theme-container sm:block [&_[data-chart]]:mx-auto [&_[data-chart]]:max-h-[35vh] [&>div]:rounded-none [&>div]:border-0 [&>div]:border-b [&>div]:shadow-none",
                {render_chart(chart_id)}
            }
            div {
                class: "flex min-w-0 flex-1 flex-col overflow-hidden p-4",
                figure {
                    "data-rehype-pretty-code-figure": "",
                    class: "mt-0 flex h-auto min-w-0 flex-1 flex-col overflow-hidden",
                    figcaption {
                        "data-language": "rust",
                        class: "flex h-12 shrink-0 items-center gap-2 border-b py-2 pr-2 pl-4 text-foreground [&>svg]:size-4 [&>svg]:text-foreground [&>svg]:opacity-70",
                        LanguageIcon {
                            lang: "rust".to_string(),
                            class: "size-4".to_string(),
                        }
                        "{chart_id}.rs"
                        div {
                            class: "ml-auto flex items-center gap-2",
                            ChartCopyButton { chart_id: chart_id }
                        }
                    }
                    div {
                        class: "no-scrollbar overflow-y-auto",
                        pre {
                            "data-not-typeset": "",
                            "data-language": "rust",
                            class: "no-scrollbar min-w-0 overflow-x-auto px-4 py-3.5 outline-none",
                            code {
                                "data-language": "rust",
                                class: "relative font-mono text-sm leading-relaxed",
                                dangerous_inner_html: "{highlighted}",
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ChartCodeViewer(chart_id: &'static str) -> Element {
    let is_mobile = use_is_mobile();

    if is_mobile() {
        rsx! {
            Drawer {
                DrawerTrigger {
                    child: move |attrs| rsx! {
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            class: "h-6 rounded-[6px] border bg-transparent px-2 text-xs text-foreground shadow-none hover:bg-muted dark:text-foreground",
                            attributes: attrs,
                            "View Code"
                        }
                    },
                }
                DrawerContent {
                    class: "flex max-h-[80vh] flex-col sm:max-h-[90vh] [&>div.bg-muted]:shrink-0",
                    DrawerHeader {
                        class: "sr-only",
                        DrawerTitle { "Code" }
                        DrawerDescription { "View the code for the chart." }
                    }
                    div {
                        class: "flex h-full flex-col overflow-auto",
                        ChartCodeViewerBody { chart_id: chart_id }
                    }
                }
            }
        }
    } else {
        rsx! {
            Sheet {
                SheetTrigger {
                    child: move |attrs| rsx! {
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            class: "h-6 rounded-[6px] border bg-transparent px-2 text-xs text-foreground shadow-none hover:bg-muted dark:text-foreground",
                            attributes: attrs,
                            "View Code"
                        }
                    },
                }
                SheetContent {
                    side: SheetSide::Right,
                    class: "flex flex-col gap-0 border-l-0 p-0 sm:max-w-sm md:w-[700px] md:max-w-[700px] dark:border-l",
                    SheetHeader {
                        class: "sr-only",
                        SheetTitle { "Code" }
                        SheetDescription { "View the code for the chart." }
                    }
                    ChartCodeViewerBody { chart_id: chart_id }
                }
            }
        }
    }
}
