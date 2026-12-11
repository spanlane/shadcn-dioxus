use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle,
    SheetTrigger,
};

#[component]
pub fn SheetNoCloseButton() -> Element {
    rsx! {
        Sheet {
            SheetTrigger {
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
            SheetContent {
                show_close_button: false,
                SheetHeader {
                    SheetTitle { "No Close Button" }
                    SheetDescription {
                        "This sheet doesn't have a close button in the top-right corner. Click outside to close."
                    }
                }
            }
        }
    }
}
