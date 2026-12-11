use dioxus::prelude::*;
use shadcn_dioxus::icons::{Info, TriangleAlert};
use shadcn_dioxus::{Alert, AlertDescription, AlertTitle, cn};

use crate::components::doc_renderer::DocRenderer;
use crate::docs_data::DocBlock;

/// Monochrome surface documentation callout built on registry [`Alert`].
/// Supports recursive [`DocBlock`] bodies (paragraphs, lists, nested code blocks).
#[component]
pub fn Callout(
    #[props(default = "note".to_string())] kind: String,
    #[props(default)] title: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(default)] icon: Option<String>,
    blocks: &'static [DocBlock],
) -> Element {
    let normalized = kind.trim().to_ascii_lowercase();
    let variant = if normalized.is_empty() {
        "note"
    } else {
        normalized.as_str()
    };

    let merged_class = cn([
        "not-typeset mt-6 w-auto rounded-2xl border-surface bg-surface text-surface-foreground md:-mx-1 **:[a]:font-medium **:[a]:underline **:[a]:decoration-current/30 **:[a]:hover:decoration-current **:[code]:border",
        class.as_deref().unwrap_or(""),
    ]);

    let icon_kind = icon
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase);

    rsx! {
        Alert {
            "data-variant": "{variant}",
            class: "{merged_class}",
            match icon_kind.as_deref() {
                Some("info") => rsx! { Info { class: "size-4" } },
                Some("warning") | Some("alert") => rsx! { TriangleAlert { class: "size-4" } },
                _ => rsx! {},
            }
            if let Some(title_text) = title.filter(|t| !t.trim().is_empty()) {
                AlertTitle { "{title_text}" }
            }
            AlertDescription {
                class: "text-card-foreground/80 space-y-2 [&>p]:leading-relaxed",
                DocRenderer {
                    blocks,
                }
            }
        }
    }
}
