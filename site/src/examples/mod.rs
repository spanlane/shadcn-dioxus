use dioxus::prelude::*;

#[cfg(feature = "demo-examples")]
pub mod authentication;
#[cfg(feature = "demo-examples")]
pub mod dashboard;
#[cfg(feature = "demo-examples")]
pub mod playground;
#[cfg(feature = "demo-examples")]
pub mod rtl;
#[cfg(feature = "demo-examples")]
pub mod tasks;

#[cfg(feature = "demo-examples")]
pub use authentication::AuthenticationExample;
#[cfg(feature = "demo-examples")]
pub use dashboard::DashboardExample;
#[cfg(feature = "demo-examples")]
pub use playground::PlaygroundExample;
#[cfg(feature = "demo-examples")]
pub use rtl::RtlExample;
#[cfg(feature = "demo-examples")]
pub use tasks::TasksExample;

/// Static metadata for a full-page interactive showcase under `/examples/:slug`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExampleMeta {
    pub slug: &'static str,
    pub label: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub is_new: bool,
}

/// Ordered catalog of all 5 Wave C3 interactive examples.
pub const EXAMPLES: &[ExampleMeta] = &[
    ExampleMeta {
        slug: "dashboard",
        label: "Dashboard",
        title: "Dashboard",
        description: "Analytics workspace with KPI cards, date-range switching, interactive charts, and recent sales.",
        is_new: false,
    },
    ExampleMeta {
        slug: "tasks",
        label: "Tasks",
        title: "Tasks",
        description: "Issue tracker backed by the pure-Rust DataTable with sorting, filtering, row selection, and pagination.",
        is_new: false,
    },
    ExampleMeta {
        slug: "playground",
        label: "Playground",
        title: "Playground",
        description: "Interactive AI prompt studio with model selection, mode tabs, parameter sliders, and deterministic completions.",
        is_new: false,
    },
    ExampleMeta {
        slug: "authentication",
        label: "Authentication",
        title: "Authentication",
        description: "Split-screen sign-in and account registration flow built with Card, Field, Input, and Separator.",
        is_new: false,
    },
    ExampleMeta {
        slug: "rtl",
        label: "RTL",
        title: "Right-to-Left (RTL)",
        description: "Bidirectional interface wrapped in DirectionProvider(Rtl) and dir=\"rtl\" exercising mirrored controls and cn-rtl-flip.",
        is_new: true,
    },
];

/// Resolves an example slug to its metadata, falling back to `"dashboard"`.
pub fn find_example(slug: &str) -> &'static ExampleMeta {
    EXAMPLES
        .iter()
        .find(|item| item.slug == slug)
        .unwrap_or(&EXAMPLES[0])
}

/// Renders the interactive showcase example for `slug`, or a placeholder when
/// the `demo-examples` Cargo feature is disabled.
#[cfg(feature = "demo-examples")]
pub fn render_example(slug: &str) -> Element {
    match slug {
        "tasks" => rsx! { TasksExample {} },
        "playground" => rsx! { PlaygroundExample {} },
        "authentication" => rsx! { AuthenticationExample {} },
        "rtl" => rsx! { RtlExample {} },
        _ => rsx! { DashboardExample {} },
    }
}

/// Renders a lightweight placeholder when `demo-examples` is disabled.
#[cfg(not(feature = "demo-examples"))]
pub fn render_example(slug: &str) -> Element {
    rsx! {
        div {
            class: "flex min-h-[240px] items-center justify-center p-8 text-sm text-muted-foreground",
            "Example `{slug}` disabled in current feature build (enable `demo-examples`)."
        }
    }
}
