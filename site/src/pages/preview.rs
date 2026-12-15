use dioxus::prelude::*;

use crate::components::PageHead;
use crate::demos::render_demo;
use crate::design_system::PresetScope;

/// Chromeless full-bleed component preview route at `/preview/:name`.
#[component]
pub fn Preview(name: String) -> Element {
    rsx! {
        PageHead {
            title: format!("{name} — Preview — shadcn-dioxus"),
            description: format!("Live interactive preview of {name} in shadcn-dioxus."),
            canonical_path: Some(format!("/preview/{name}")),
            robots: Some("noindex, follow".to_string()),
        }
        PresetScope {
            portal_id: "preset-portal",
            class: "min-h-screen w-full",
            div {
                class: "flex min-h-screen w-full items-center justify-center bg-background p-6 text-foreground",
                "data-preview-name": "{name}",
                {render_demo(&name)}
            }
        }
    }
}
