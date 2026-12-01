use dioxus::prelude::*;
use shadcn_dioxus::icons::ChevronsUpDown;
use shadcn_dioxus::{Collapsible, CollapsibleContent, CollapsibleTrigger};

#[component]
pub fn CollapsibleDemo() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        Collapsible {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            class: "flex w-full max-w-sm flex-col gap-2",
            div {
                class: "flex items-center justify-between gap-4 px-4",
                h4 {
                    class: "text-sm font-semibold",
                    "@dioxus starred 3 repositories"
                }
                CollapsibleTrigger {
                    class: "inline-flex size-8 items-center justify-center rounded-md hover:bg-accent hover:text-accent-foreground",
                    "aria-label": "Toggle repositories",
                    ChevronsUpDown {}
                }
            }
            div {
                class: "rounded-md border px-4 py-2 font-mono text-sm",
                "dioxus-labs/dioxus"
            }
            CollapsibleContent {
                class: "flex flex-col gap-2",
                div {
                    class: "rounded-md border px-4 py-2 font-mono text-sm",
                    "monoxus/primitives"
                }
                div {
                    class: "rounded-md border px-4 py-2 font-mono text-sm",
                    "shadcn-dioxus/registry"
                }
            }
        }
    }
}
