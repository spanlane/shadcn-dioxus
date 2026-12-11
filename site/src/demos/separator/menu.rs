use dioxus::prelude::*;
use shadcn_dioxus::{Separator, SeparatorOrientation};

#[component]
pub fn SeparatorMenu() -> Element {
    rsx! {
        div { class: "flex items-center gap-2 text-sm md:gap-4",
            div { class: "flex flex-col gap-1",
                span { class: "font-medium", "Settings" }
                span { class: "text-xs text-muted-foreground", "Manage preferences" }
            }
            Separator { orientation: SeparatorOrientation::Vertical }
            div { class: "flex flex-col gap-1",
                span { class: "font-medium", "Account" }
                span { class: "text-xs text-muted-foreground", "Profile & security" }
            }
            Separator {
                orientation: SeparatorOrientation::Vertical,
                class: "hidden md:block",
            }
            div { class: "hidden flex-col gap-1 md:flex",
                span { class: "font-medium", "Help" }
                span { class: "text-xs text-muted-foreground", "Support & docs" }
            }
        }
    }
}
