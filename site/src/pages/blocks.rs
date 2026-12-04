use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Copy, ExternalLink, FileCode, Terminal};
use shadcn_dioxus_schema::STYLES;

use crate::components::PageHead;
use crate::components::doc_page_header::schedule_copied_reset;
use crate::design_system::{copy_text_to_clipboard, use_design_system};
use crate::docs_data::{
    block_source, component_source, highlighted_block_source, highlighted_component_source,
};
use crate::routes::Route;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockMeta {
    pub name: &'static str,
    pub snake: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub iframe_height: u32,
    pub dependencies: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CategoryMeta {
    slug: Option<&'static str>,
    label: &'static str,
    description: &'static str,
}

const CATEGORIES: &[CategoryMeta] = &[
    CategoryMeta {
        slug: None,
        label: "Featured",
        description: "Curated application shells, sidebars, dashboards, and authentication screens.",
    },
    CategoryMeta {
        slug: Some("dashboard"),
        label: "Dashboard",
        description: "Full application dashboard layouts with charts, KPI cards, and interactive data tables.",
    },
    CategoryMeta {
        slug: Some("sidebar"),
        label: "Sidebar",
        description: "Responsive sidebar navigation layouts with collapsible groups, inset panels, and icon rails.",
    },
    CategoryMeta {
        slug: Some("login"),
        label: "Login",
        description: "Authentication sign-in layouts across centered cards, split columns, and minimal forms.",
    },
    CategoryMeta {
        slug: Some("signup"),
        label: "Signup",
        description: "Account registration layouts matching every login layout variant.",
    },
];

const FEATURED_BLOCKS: &[&str] = &[
    "dashboard-01",
    "sidebar-07",
    "sidebar-03",
    "login-03",
    "login-04",
];

pub const ALL_BLOCKS: &[BlockMeta] = &[
    BlockMeta {
        name: "dashboard-01",
        snake: "dashboard_01",
        title: "Dashboard 01",
        description: "A full application dashboard with sidebar navigation, KPI summary cards, interactive chart, and data table.",
        category: "dashboard",
        iframe_height: 920,
        dependencies: &[
            "sidebar",
            "card",
            "chart",
            "data-table",
            "badge",
            "button",
            "avatar",
            "dropdown-menu",
            "separator",
        ],
    },
    BlockMeta {
        name: "sidebar-01",
        snake: "sidebar_01",
        title: "Sidebar 01",
        description: "A simple sidebar with navigation sections and a workspace version switcher.",
        category: "sidebar",
        iframe_height: 760,
        dependencies: &["sidebar", "breadcrumb", "dropdown-menu", "separator"],
    },
    BlockMeta {
        name: "sidebar-02",
        snake: "sidebar_02",
        title: "Sidebar 02",
        description: "A sidebar with collapsible navigation sections and workspace switcher.",
        category: "sidebar",
        iframe_height: 760,
        dependencies: &[
            "sidebar",
            "breadcrumb",
            "collapsible",
            "dropdown-menu",
            "separator",
        ],
    },
    BlockMeta {
        name: "sidebar-03",
        snake: "sidebar_03",
        title: "Sidebar 03",
        description: "A sidebar with nested sub-menu items and structured documentation hierarchy.",
        category: "sidebar",
        iframe_height: 760,
        dependencies: &["sidebar", "breadcrumb", "separator"],
    },
    BlockMeta {
        name: "sidebar-04",
        snake: "sidebar_04",
        title: "Sidebar 04",
        description: "A floating sidebar variant with elevated border and nested navigation items.",
        category: "sidebar",
        iframe_height: 760,
        dependencies: &["sidebar", "breadcrumb", "separator"],
    },
    BlockMeta {
        name: "sidebar-05",
        snake: "sidebar_05",
        title: "Sidebar 05",
        description: "A sidebar with collapsible sub-menus and quick-toggle disclosure controls.",
        category: "sidebar",
        iframe_height: 760,
        dependencies: &["sidebar", "breadcrumb", "collapsible", "separator"],
    },
    BlockMeta {
        name: "sidebar-06",
        snake: "sidebar_06",
        title: "Sidebar 06",
        description: "A sidebar with dropdown menus and an embedded opt-in card in the footer.",
        category: "sidebar",
        iframe_height: 760,
        dependencies: &[
            "sidebar",
            "breadcrumb",
            "button",
            "card",
            "dropdown-menu",
            "separator",
        ],
    },
    BlockMeta {
        name: "sidebar-07",
        snake: "sidebar_07",
        title: "Sidebar 07",
        description: "A sidebar that collapses to an icon rail with team switcher and user profile menu.",
        category: "sidebar",
        iframe_height: 760,
        dependencies: &[
            "sidebar",
            "avatar",
            "breadcrumb",
            "collapsible",
            "dropdown-menu",
            "separator",
        ],
    },
    BlockMeta {
        name: "login-01",
        snake: "login_01",
        title: "Login 01",
        description: "A simple centered login card with email, password, and social login action.",
        category: "login",
        iframe_height: 680,
        dependencies: &["button", "card", "field", "input"],
    },
    BlockMeta {
        name: "login-02",
        snake: "login_02",
        title: "Login 02",
        description: "A two-column split login page with brand header and visual cover panel.",
        category: "login",
        iframe_height: 680,
        dependencies: &["button", "field", "input"],
    },
    BlockMeta {
        name: "login-03",
        snake: "login_03",
        title: "Login 03",
        description: "A login card on a muted backdrop with brand mark and social provider buttons.",
        category: "login",
        iframe_height: 680,
        dependencies: &["button", "card", "field", "input"],
    },
    BlockMeta {
        name: "login-04",
        snake: "login_04",
        title: "Login 04",
        description: "A split-card login screen combining form fields with a side visual panel.",
        category: "login",
        iframe_height: 680,
        dependencies: &["button", "card", "field", "input"],
    },
    BlockMeta {
        name: "login-05",
        snake: "login_05",
        title: "Login 05",
        description: "A minimal borderless login form focused on email and OAuth providers.",
        category: "login",
        iframe_height: 680,
        dependencies: &["button", "field", "input"],
    },
    BlockMeta {
        name: "signup-01",
        snake: "signup_01",
        title: "Signup 01",
        description: "A centered account registration card with validation hints and social signup.",
        category: "signup",
        iframe_height: 700,
        dependencies: &["button", "card", "field", "input"],
    },
    BlockMeta {
        name: "signup-02",
        snake: "signup_02",
        title: "Signup 02",
        description: "A two-column split registration layout with brand header and cover panel.",
        category: "signup",
        iframe_height: 700,
        dependencies: &["button", "field", "input"],
    },
    BlockMeta {
        name: "signup-03",
        snake: "signup_03",
        title: "Signup 03",
        description: "A signup card on a muted canvas with brand mark and password confirmation.",
        category: "signup",
        iframe_height: 700,
        dependencies: &["button", "card", "field", "input"],
    },
    BlockMeta {
        name: "signup-04",
        snake: "signup_04",
        title: "Signup 04",
        description: "A split-card registration screen pairing form inputs with an editorial side panel.",
        category: "signup",
        iframe_height: 700,
        dependencies: &["button", "card", "field", "input"],
    },
    BlockMeta {
        name: "signup-05",
        snake: "signup_05",
        title: "Signup 05",
        description: "A minimal borderless signup form with streamlined onboarding fields.",
        category: "signup",
        iframe_height: 700,
        dependencies: &["button", "field", "input"],
    },
];

fn find_block(name: &str) -> Option<&'static BlockMeta> {
    ALL_BLOCKS.iter().find(|b| b.name == name)
}

fn blocks_for_category(category: Option<&str>) -> Vec<&'static BlockMeta> {
    match category {
        None => FEATURED_BLOCKS
            .iter()
            .filter_map(|name| find_block(name))
            .collect(),
        Some(cat) => ALL_BLOCKS.iter().filter(|b| b.category == cat).collect(),
    }
}

fn category_meta(category: Option<&str>) -> Option<&'static CategoryMeta> {
    CATEGORIES.iter().find(|c| c.slug == category)
}

fn validate_style(style: &str) -> &str {
    if STYLES.contains(&style) {
        style
    } else {
        "nova"
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockViewMode {
    Preview,
    Code,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ViewportSize {
    Desktop,
    Tablet,
    Mobile,
}

impl ViewportSize {
    fn as_str(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Tablet => "tablet",
            Self::Mobile => "mobile",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop 100%",
            Self::Tablet => "Tablet 60%",
            Self::Mobile => "Mobile 30%",
        }
    }

    fn percent(self) -> &'static str {
        match self {
            Self::Desktop => "100%",
            Self::Tablet => "60%",
            Self::Mobile => "30%",
        }
    }

    fn frame_width_class(self) -> &'static str {
        match self {
            Self::Desktop => "w-full",
            Self::Tablet => "w-full max-w-[768px]",
            Self::Mobile => "w-full max-w-[390px]",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectedFile {
    Block,
    UiDep(&'static str),
}

/// Featured building blocks gallery at `/blocks`.
#[component]
pub fn BlocksIndex() -> Element {
    rsx! {
        BlocksGallery { active_category: None }
    }
}

/// Category-filtered building blocks gallery at `/blocks/:category`.
#[component]
pub fn BlocksCategory(category: String) -> Element {
    rsx! {
        BlocksGallery { active_category: Some(category) }
    }
}

#[component]
fn BlocksGallery(active_category: Option<String>) -> Element {
    let active_cat_ref = match active_category.as_deref() {
        Some("featured") | None => None,
        other => other,
    };
    let meta = category_meta(active_cat_ref);
    let blocks = blocks_for_category(active_cat_ref);

    let (page_title, page_desc, canonical_path) = match active_cat_ref {
        None => (
            "Blocks — shadcn-dioxus".to_string(),
            "Clean, modern building blocks for Dioxus applications. Copy and paste into your apps."
                .to_string(),
            "/blocks".to_string(),
        ),
        Some(cat) => {
            let label = meta.map(|m| m.label).unwrap_or(cat);
            let desc = meta
                .map(|m| m.description.to_string())
                .unwrap_or_else(|| format!("Browse {label} building blocks for shadcn-dioxus."));
            (
                format!("{label} Blocks — shadcn-dioxus"),
                desc,
                format!("/blocks/{cat}"),
            )
        }
    };

    rsx! {
        PageHead {
            title: page_title,
            description: page_desc.clone(),
            canonical_path: Some(canonical_path),
        }
        div {
            class: "container-wrapper py-8",
            div {
                class: "container",
                div {
                    class: "min-w-0 space-y-8",
                    "data-blocks-category": active_cat_ref.unwrap_or("featured"),

            // Page header
            header {
                class: "space-y-2 border-b border-border pb-6",
                h1 {
                    class: "text-3xl font-semibold tracking-tight text-foreground sm:text-4xl",
                    "Building Blocks for Dioxus"
                }
                p {
                    class: "max-w-2xl text-sm leading-6 text-muted-foreground sm:text-base",
                    "{page_desc}"
                }
            }

            // Category navigation tabs
            nav {
                aria_label: "Block categories",
                class: "flex flex-wrap items-center gap-1.5 border-b border-border pb-4",
                for cat in CATEGORIES.iter() {
                    {
                        let is_active = cat.slug == active_cat_ref;
                        let link_class = if is_active {
                            "inline-flex h-8 items-center rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground shadow-xs transition-colors"
                        } else {
                            "inline-flex h-8 items-center rounded-md border border-transparent px-3 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                        };
                        let count = blocks_for_category(cat.slug).len();
                        let key_str = cat.slug.unwrap_or("featured");

                        match cat.slug {
                            None => rsx! {
                                Link {
                                    key: "{key_str}",
                                    to: Route::BlocksIndex {},
                                    class: "{link_class}",
                                    "aria-current": if is_active { "page" } else { "false" },
                                    span { "{cat.label}" }
                                    span {
                                        class: if is_active {
                                            "ml-1.5 rounded-sm bg-primary-foreground/20 px-1.5 py-0.5 text-[10px] font-semibold"
                                        } else {
                                            "ml-1.5 rounded-sm bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground"
                                        },
                                        "{count}"
                                    }
                                }
                            },
                            Some(slug) => rsx! {
                                Link {
                                    key: "{key_str}",
                                    to: Route::BlocksCategory { category: slug.to_string() },
                                    class: "{link_class}",
                                    "aria-current": if is_active { "page" } else { "false" },
                                    span { "{cat.label}" }
                                    span {
                                        class: if is_active {
                                            "ml-1.5 rounded-sm bg-primary-foreground/20 px-1.5 py-0.5 text-[10px] font-semibold"
                                        } else {
                                            "ml-1.5 rounded-sm bg-muted px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground"
                                        },
                                        "{count}"
                                    }
                                }
                            },
                        }
                    }
                }
            }

            // Block list or unknown category empty state
            if blocks.is_empty() {
                div {
                    class: "flex flex-col items-center justify-center gap-3 rounded-xl border border-border bg-card p-12 text-center",
                    h2 {
                        class: "text-lg font-semibold text-foreground",
                        "Category not found"
                    }
                    p {
                        class: "max-w-md text-sm text-muted-foreground",
                        "No blocks are registered under this category."
                    }
                    Link {
                        to: Route::BlocksIndex {},
                        class: "inline-flex h-8 items-center rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground transition-opacity hover:opacity-90",
                        "View Featured Blocks"
                    }
                }
            } else {
                div {
                    class: "space-y-12",
                    for block in blocks.into_iter() {
                        BlockCard {
                            key: "{block.name}",
                            block,
                        }
                    }
                }
            }
            // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
            {()}
                }
            }
        }
    }
}

#[component]
fn BlockCard(block: &'static BlockMeta) -> Element {
    let mut last_name = use_signal(|| block.name);
    let mut view_mode = use_signal(|| BlockViewMode::Preview);
    let mut viewport = use_signal(|| ViewportSize::Desktop);
    let mut selected_file = use_signal(|| SelectedFile::Block);
    let mut cli_copied = use_signal(|| false);
    let mut code_copied = use_signal(|| false);

    if *last_name.peek() != block.name {
        last_name.set(block.name);
        view_mode.set(BlockViewMode::Preview);
        viewport.set(ViewportSize::Desktop);
        selected_file.set(SelectedFile::Block);
        cli_copied.set(false);
        code_copied.set(false);
    }

    let ds = use_design_system();
    let current_style_owned = ds.current().style;
    let active_style = validate_style(&current_style_owned);
    let view_url = format!("/view/{active_style}/{}", block.name);
    let cli_cmd = format!("shadcn-dioxus add {}", block.name);
    let cli_for_copy = cli_cmd.clone();

    let mode = view_mode();
    let current_vp = viewport();
    let current_file = selected_file();

    let (active_file_path, active_raw, active_highlighted) = match current_file {
        SelectedFile::Block => (
            format!("components/blocks/{}.rs", block.snake),
            block_source(block.name),
            highlighted_block_source(block.name),
        ),
        SelectedFile::UiDep(dep) => (
            format!("components/ui/{}.rs", dep.replace('-', "_")),
            component_source(dep),
            highlighted_component_source(dep),
        ),
    };

    rsx! {
        section {
            id: "{block.name}",
            class: "space-y-3",
            "data-block-card": "{block.name}",

            // Block heading + description
            div {
                class: "flex flex-wrap items-baseline justify-between gap-2",
                div {
                    class: "space-y-0.5",
                    h2 {
                        class: "text-lg font-semibold tracking-tight text-foreground",
                        "{block.title}"
                    }
                    p {
                        class: "text-sm text-muted-foreground",
                        "{block.description}"
                    }
                }
                span {
                    class: "font-mono text-xs text-muted-foreground",
                    "{block.name}"
                }
            }

            // Card container
            div {
                class: "overflow-hidden rounded-xl border border-border bg-card shadow-xs",

                // Card toolbar
                div {
                    class: "flex flex-wrap items-center justify-between gap-2 border-b border-border bg-muted/40 px-3 py-2",

                    // Left: Preview / Code segmented toggle
                    div {
                        class: "inline-flex items-center gap-1 rounded-md bg-muted p-0.5",
                        role: "group",
                        "aria-label": "View mode",
                        button {
                            r#type: "button",
                            "aria-pressed": if mode == BlockViewMode::Preview { "true" } else { "false" },
                            "data-block-tab": "preview",
                            class: if mode == BlockViewMode::Preview {
                                "rounded-sm bg-background px-2.5 py-1 text-xs font-medium text-foreground shadow-xs transition-colors"
                            } else {
                                "rounded-sm px-2.5 py-1 text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
                            },
                            onclick: move |_| view_mode.set(BlockViewMode::Preview),
                            "Preview"
                        }
                        button {
                            r#type: "button",
                            "aria-pressed": if mode == BlockViewMode::Code { "true" } else { "false" },
                            "data-block-tab": "code",
                            class: if mode == BlockViewMode::Code {
                                "rounded-sm bg-background px-2.5 py-1 text-xs font-medium text-foreground shadow-xs transition-colors"
                            } else {
                                "rounded-sm px-2.5 py-1 text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
                            },
                            onclick: move |_| view_mode.set(BlockViewMode::Code),
                            "Code"
                        }
                    }

                    // Right: Viewport switcher, Open in New Tab, Copy CLI
                    div {
                        class: "flex flex-wrap items-center gap-2",

                        // Viewport width switcher
                        if mode == BlockViewMode::Preview {
                            div {
                                class: "inline-flex items-center gap-0.5 rounded-md border border-input bg-background p-0.5",
                                role: "group",
                                "aria-label": "Viewport width",
                                for vp in [ViewportSize::Desktop, ViewportSize::Tablet, ViewportSize::Mobile] {
                                    {
                                        let is_vp = current_vp == vp;
                                        let btn_cls = if is_vp {
                                            "inline-flex h-6 items-center gap-1 rounded-sm bg-accent px-2 text-xs font-medium text-foreground transition-colors"
                                        } else {
                                            "inline-flex h-6 items-center gap-1 rounded-sm px-2 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent/50 hover:text-foreground"
                                        };
                                        let vp_pct = vp.percent();
                                        rsx! {
                                            button {
                                                key: "{vp.as_str()}",
                                                r#type: "button",
                                                title: "{vp.label()}",
                                                "aria-label": "{vp.label()}",
                                                "aria-pressed": if is_vp { "true" } else { "false" },
                                                "data-viewport": "{vp.as_str()}",
                                                class: "{btn_cls}",
                                                onclick: move |_| viewport.set(vp),
                                                ViewportIcon { size: vp }
                                                span {
                                                    class: "hidden sm:inline",
                                                    "{vp_pct}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Open in New Tab link
                        a {
                            href: "{view_url}",
                            target: "_blank",
                            rel: "noreferrer",
                            title: "Open {block.title} in new tab",
                            class: "inline-flex h-7 items-center gap-1.5 rounded-md border border-input bg-background px-2.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                            ExternalLink { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                            span { class: "hidden md:inline", "Open in New Tab" }
                        }

                        // Copy CLI button
                        button {
                            r#type: "button",
                            title: "Copy CLI command: {cli_cmd}",
                            class: "inline-flex h-7 items-center gap-1.5 rounded-md border border-input bg-background px-2.5 font-mono text-xs text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                            onclick: move |_| {
                                copy_text_to_clipboard(&cli_for_copy);
                                cli_copied.set(true);
                                schedule_copied_reset(cli_copied);
                            },
                            if cli_copied() {
                                Check { class: "h-3.5 w-3.5 text-foreground", "aria-hidden": "true" }
                                span { class: "font-sans font-medium text-foreground", "Copied" }
                            } else {
                                Terminal { class: "h-3.5 w-3.5 shrink-0", "aria-hidden": "true" }
                                span { class: "hidden sm:inline", "{cli_cmd}" }
                                span { class: "font-sans font-medium sm:hidden", "Copy CLI" }
                            }
                        }
                    }
                }

                // Card body: Preview mode or Code mode
                if mode == BlockViewMode::Preview {
                    div {
                        class: "bg-muted/30 p-2 sm:p-4",
                        div {
                            class: "mx-auto overflow-hidden rounded-lg border border-border bg-background shadow-xs transition-[max-width] duration-200 {current_vp.frame_width_class()}",
                            "data-preview-frame": "{current_vp.as_str()}",
                            iframe {
                                src: "{view_url}",
                                class: "block w-full border-0 bg-background",
                                style: "height: {block.iframe_height}px;",
                                title: "{block.title} preview",
                            }
                        }
                    }
                } else {
                    div {
                        class: "grid grid-cols-1 divide-y divide-border md:grid-cols-[240px_minmax(0,1fr)] md:divide-x md:divide-y-0",
                        "data-block-code-viewer": "{block.name}",

                        // Left pane: File Tree
                        aside {
                            aria_label: "Block files",
                            class: "bg-muted/20 p-3",
                            div {
                                class: "mb-2 px-2 text-[11px] font-semibold tracking-wider text-muted-foreground uppercase",
                                "Files"
                            }

                            // components/blocks/ group
                            div {
                                class: "space-y-1",
                                div {
                                    class: "flex items-center gap-1.5 px-2 py-1 font-mono text-[11px] font-medium text-muted-foreground",
                                    FolderIcon {}
                                    span { "components/blocks" }
                                }
                                button {
                                    r#type: "button",
                                    "data-file-tree-item": "components/blocks/{block.snake}.rs",
                                    class: if current_file == SelectedFile::Block {
                                        "flex w-full items-center gap-2 rounded-md bg-accent px-3 py-1.5 text-left font-mono text-xs font-medium text-foreground transition-colors"
                                    } else {
                                        "flex w-full items-center gap-2 rounded-md px-3 py-1.5 text-left font-mono text-xs text-muted-foreground transition-colors hover:bg-accent/50 hover:text-foreground"
                                    },
                                    onclick: move |_| {
                                        selected_file.set(SelectedFile::Block);
                                        code_copied.set(false);
                                    },
                                    FileCode { class: "h-3.5 w-3.5 shrink-0", "aria-hidden": "true" }
                                    span { class: "truncate", "{block.snake}.rs" }
                                }
                            }

                            // components/ui/ group
                            if !block.dependencies.is_empty() {
                                div {
                                    class: "mt-3 space-y-1",
                                    div {
                                        class: "flex items-center gap-1.5 px-2 py-1 font-mono text-[11px] font-medium text-muted-foreground",
                                        FolderIcon {}
                                        span { "components/ui" }
                                    }
                                    for dep in block.dependencies.iter().copied() {
                                        {
                                            let dep_file = format!("{}.rs", dep.replace('-', "_"));
                                            let is_selected = current_file == SelectedFile::UiDep(dep);
                                            let item_cls = if is_selected {
                                                "flex w-full items-center gap-2 rounded-md bg-accent px-3 py-1.5 text-left font-mono text-xs font-medium text-foreground transition-colors"
                                            } else {
                                                "flex w-full items-center gap-2 rounded-md px-3 py-1.5 text-left font-mono text-xs text-muted-foreground transition-colors hover:bg-accent/50 hover:text-foreground"
                                            };
                                            rsx! {
                                                button {
                                                    key: "{dep}",
                                                    r#type: "button",
                                                    "data-file-tree-item": "components/ui/{dep_file}",
                                                    class: "{item_cls}",
                                                    onclick: move |_| {
                                                        selected_file.set(SelectedFile::UiDep(dep));
                                                        code_copied.set(false);
                                                    },
                                                    FileCode { class: "h-3.5 w-3.5 shrink-0", "aria-hidden": "true" }
                                                    span { class: "truncate", "{dep_file}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Right pane: Syntax-highlighted code viewer + Copy Source button
                        div {
                            class: "flex min-w-0 flex-col bg-muted/10",
                            div {
                                class: "flex items-center justify-between gap-2 border-b border-border bg-muted/30 px-4 py-2",
                                div {
                                    class: "flex min-w-0 items-center gap-2 text-xs text-muted-foreground",
                                    FileCode { class: "h-3.5 w-3.5 shrink-0", "aria-hidden": "true" }
                                    span {
                                        class: "truncate font-mono text-foreground",
                                        "{active_file_path}"
                                    }
                                }
                                if let Some(raw) = active_raw {
                                    button {
                                        r#type: "button",
                                        class: "inline-flex h-7 shrink-0 items-center gap-1.5 rounded-md border border-input bg-background px-2.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                                        onclick: move |_| {
                                            copy_text_to_clipboard(raw);
                                            code_copied.set(true);
                                            schedule_copied_reset(code_copied);
                                        },
                                        if code_copied() {
                                            Check { class: "h-3.5 w-3.5 text-foreground", "aria-hidden": "true" }
                                            span { "Copied" }
                                        } else {
                                            Copy { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                            span { "Copy Source" }
                                        }
                                    }
                                }
                            }

                            if let Some(html) = active_highlighted {
                                div {
                                    class: "max-h-[600px] overflow-auto",
                                    pre {
                                        class: "code-block-scroll p-4 font-mono text-[13px] leading-relaxed text-foreground",
                                        code {
                                            dangerous_inner_html: "{html}",
                                        }
                                    }
                                }
                            } else if let Some(raw) = active_raw {
                                div {
                                    class: "max-h-[600px] overflow-auto",
                                    pre {
                                        class: "code-block-scroll p-4 font-mono text-[13px] leading-relaxed text-foreground",
                                        code { "{raw}" }
                                    }
                                }
                            } else {
                                div {
                                    class: "p-6 text-sm text-muted-foreground",
                                    "Source for "
                                    code {
                                        class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground",
                                        "{active_file_path}"
                                    }
                                    " is not available."
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ViewportIcon(size: ViewportSize) -> Element {
    match size {
        ViewportSize::Desktop => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                class: "h-3.5 w-3.5",
                "viewBox": "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                "stroke-width": "2",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                "aria-hidden": "true",
                rect { width: "20", height: "14", x: "2", y: "3", rx: "2" }
                line { x1: "8", x2: "16", y1: "21", y2: "21" }
                line { x1: "12", x2: "12", y1: "17", y2: "21" }
            }
        },
        ViewportSize::Tablet => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                class: "h-3.5 w-3.5",
                "viewBox": "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                "stroke-width": "2",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                "aria-hidden": "true",
                rect { width: "16", height: "20", x: "4", y: "2", rx: "2", ry: "2" }
                line { x1: "12", x2: "12.01", y1: "18", y2: "18" }
            }
        },
        ViewportSize::Mobile => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                class: "h-3.5 w-3.5",
                "viewBox": "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                "stroke-width": "2",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                "aria-hidden": "true",
                rect { width: "14", height: "20", x: "5", y: "2", rx: "2", ry: "2" }
                path { d: "M12 18h.01" }
            }
        },
    }
}

#[component]
fn FolderIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            class: "h-3.5 w-3.5 shrink-0",
            "viewBox": "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            "stroke-width": "2",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            path { d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" }
        }
    }
}
