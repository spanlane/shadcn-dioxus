use dioxus::prelude::*;
use shadcn_dioxus::Kbd;

#[component]
pub fn KbdGroupExample() -> Element {
    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            p {
                class: "text-sm text-muted-foreground",
                "Use "
                Kbd::Group {
                    Kbd::Root { "Ctrl + B" }
                    Kbd::Root { "Ctrl + K" }
                }
                " to open the command palette"
            }
        }
    }
}
