use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Sheet};

#[component]
pub fn SheetNoCloseButton() -> Element {
    rsx! {
        Sheet::Root {
            Sheet::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open Sheet"
                        }
                    }
                }),
            }
            Sheet::Content {
                show_close_button: false,
                Sheet::Header {
                    Sheet::Title { "No Close Button" }
                    Sheet::Description {
                        "This sheet doesn't have a close button in the top-right corner. Click outside to close."
                    }
                }
            }
        }
    }
}
