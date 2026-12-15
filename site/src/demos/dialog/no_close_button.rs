use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Dialog};

#[component]
pub fn DialogNoCloseButton() -> Element {
    rsx! {
        Dialog::Root {
            Dialog::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "No Close Button"
                        }
                    }
                }),
            }
            Dialog::Content {
                show_close_button: false,
                Dialog::Header {
                    Dialog::Title { "No Close Button" }
                    Dialog::Description {
                        "This dialog doesn't have a close button in the top-end corner. Press Escape or click outside to dismiss."
                    }
                }
            }
        }
    }
}
