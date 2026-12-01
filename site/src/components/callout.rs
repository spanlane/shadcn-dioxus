use dioxus::prelude::*;
use dioxus_icons::lucide::{Info, Lightbulb, TriangleAlert};

/// Styled documentation callout box supporting `note`, `tip`, and `warning` variants.
#[component]
pub fn Callout(kind: String, html: String) -> Element {
    let normalized = kind.trim().to_ascii_lowercase();
    let (container_cls, badge_cls, label) = match normalized.as_str() {
        "tip" => (
            "my-6 flex gap-3 rounded-lg border border-emerald-500/30 bg-emerald-500/5 p-4 text-sm text-foreground",
            "text-emerald-600 dark:text-emerald-400",
            "Tip",
        ),
        "warning" => (
            "my-6 flex gap-3 rounded-lg border border-amber-500/30 bg-amber-500/5 p-4 text-sm text-foreground",
            "text-amber-600 dark:text-amber-400",
            "Warning",
        ),
        _ => (
            "my-6 flex gap-3 rounded-lg border border-border bg-muted/40 p-4 text-sm text-foreground",
            "text-muted-foreground",
            "Note",
        ),
    };

    rsx! {
        div {
            role: "note",
            "data-callout-kind": "{normalized}",
            class: "{container_cls}",
            div {
                class: "mt-0.5 shrink-0 {badge_cls}",
                match normalized.as_str() {
                    "tip" => rsx! { Lightbulb { class: "h-4 w-4", "aria-hidden": "true" } },
                    "warning" => rsx! { TriangleAlert { class: "h-4 w-4", "aria-hidden": "true" } },
                    _ => rsx! { Info { class: "h-4 w-4", "aria-hidden": "true" } },
                }
            }
            div {
                class: "min-w-0 flex-1 space-y-1",
                div {
                    class: "text-xs font-semibold tracking-wide uppercase {badge_cls}",
                    "{label}"
                }
                div {
                    class: "prose-shadcn [&>p]:my-1.5 [&>p:first-child]:mt-0 [&>p:last-child]:mb-0",
                    dangerous_inner_html: "{html}",
                }
            }
        }
    }
}
