use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
    DialogTrigger,
};

#[component]
pub fn DialogNoCloseButton() -> Element {
    rsx! {
        Dialog {
            DialogTrigger {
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
            DialogContent {
                show_close_button: false,
                DialogHeader {
                    DialogTitle { "No Close Button" }
                    DialogDescription {
                        "This dialog doesn't have a close button in the top-end corner. Press Escape or click outside to dismiss."
                    }
                }
            }
        }
    }
}
