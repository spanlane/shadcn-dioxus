use dioxus::prelude::*;
use shadcn_dioxus::{Alert, AlertDescription, AlertTitle};

/// Monochrome surface documentation callout built on registry [`Alert`].
#[component]
pub fn Callout(
    #[props(default = "note".to_string())] kind: String,
    #[props(default)] title: Option<String>,
    html: String,
) -> Element {
    let normalized = kind.trim().to_ascii_lowercase();
    let variant = if normalized.is_empty() {
        "note"
    } else {
        normalized.as_str()
    };

    rsx! {
        Alert {
            "data-variant": "{variant}",
            class: "not-typeset mt-6 w-auto rounded-2xl border-surface bg-surface text-surface-foreground md:-mx-1 **:[a]:font-medium **:[a]:underline **:[a]:decoration-current/30 **:[a]:hover:decoration-current **:[code]:border",
            if let Some(title_text) = title.filter(|t| !t.trim().is_empty()) {
                AlertTitle { "{title_text}" }
            }
            AlertDescription {
                class: "text-card-foreground/80",
                dangerous_inner_html: "{html}",
            }
        }
    }
}
