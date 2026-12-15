use dioxus::prelude::*;
use dioxus_icons::lucide::{GitBranch, RotateCcw};
use shadcn_dioxus::Marker;
use shadcn_dioxus::sonner::toast;

#[component]
pub fn MarkerButton() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker::Root {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a { href: "#links-and-buttons", ..attrs,
                            Marker::Icon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                            Marker::Content { "View the pull request" }
                        }
                    }
                }),
            }
            Marker::Root {
                class: "cursor-pointer transition-colors hover:text-foreground",
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        button {
                            r#type: "button",
                            onclick: move |_| {
                                let _ = toast::message("You clicked the revert button", None);
                            },
                            ..attrs,
                            Marker::Icon { RotateCcw { class: "size-4", "aria-hidden": "true" } }
                            Marker::Content { "Revert this change" }
                        }
                    }
                }),
            }
        }
    }
}
