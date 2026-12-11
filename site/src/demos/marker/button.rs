use dioxus::prelude::*;
use dioxus_icons::lucide::{GitBranch, RotateCcw};
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{Marker, MarkerContent, MarkerIcon};

#[component]
pub fn MarkerButton() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a { href: "#links-and-buttons", ..attrs,
                            MarkerIcon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                            MarkerContent { "View the pull request" }
                        }
                    }
                }),
            }
            Marker {
                class: "cursor-pointer transition-colors hover:text-foreground",
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        button {
                            r#type: "button",
                            onclick: move |_| {
                                let _ = toast::message("You clicked the revert button", None);
                            },
                            ..attrs,
                            MarkerIcon { RotateCcw { class: "size-4", "aria-hidden": "true" } }
                            MarkerContent { "Revert this change" }
                        }
                    }
                }),
            }
        }
    }
}
